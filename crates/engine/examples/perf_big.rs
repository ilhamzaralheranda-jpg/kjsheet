//! Big-workbook performance harness (fictional data only): ~1M cells, ~400k formulas,
//! 40k defined names, an autofilter and a SUBTOTAL sheet — the profile of a large
//! operational workbook. Times the operations a user feels: open, hide/unhide a
//! column, build the filter dropdown list, apply a filter, clear a range, delete a
//! row/column, insert a sheet. Each rep starts from a freshly calculated session
//! (setup untimed); the median of `--reps` is printed.
//!
//! `cargo run --release -p gridcraft-engine --example perf_big -- [--rows N] [--reps N] [--filter NAME]`

#![allow(clippy::disallowed_methods)] // a native-only benchmark: wasm never runs it

use std::sync::Arc;
use std::time::{Duration, Instant};

use gridcraft_core::{CellRef, RangeRef, Value};
use gridcraft_engine::model::{AutoFilter, Cell, DefinedName, Formula, Sheet, Workbook};
use gridcraft_engine::{DocState, Session, Trust};
use serde_json::{Value as Json, json};

fn build(rows: u32) -> Workbook {
    let mut wb = Workbook::new();
    let mut sh = Sheet::new("Data");
    let headers = ["Kategori", "Bahan", "Act", "Total", "Total110", "Cabang", "Unit", "Kelas", "Sisa", "Selisih"];
    for (c, h) in headers.iter().enumerate() {
        sh.cells.set(CellRef::new(0, c as u32), Cell::value(Value::Text((*h).into())));
    }
    for i in 0..rows {
        let r = i + 1;
        let n = r + 1; // Excel row number
        let bahan = ((i * 37) % 100_000) as f64 + 1.0;
        let act = ((i * 91) % 50_000) as f64;
        sh.cells.set(CellRef::new(r, 0), Cell::value(Value::Text(format!("KAT-{}", i % 50).into())));
        sh.cells.set(CellRef::new(r, 1), Cell::value(Value::Number(bahan)));
        sh.cells.set(CellRef::new(r, 2), Cell::value(Value::Number(act)));
        sh.cells.set(CellRef::new(r, 3), Cell::formula(Formula::new(&format!("=B{n}+C{n}"))));
        sh.cells.set(CellRef::new(r, 4), Cell::formula(Formula::new(&format!("=D{n}*1.1"))));
        sh.cells.set(CellRef::new(r, 5), Cell::value(Value::Text(format!("CBG-{}", i % 12).into())));
        sh.cells.set(CellRef::new(r, 6), Cell::value(Value::Number((i % 40) as f64)));
        sh.cells.set(CellRef::new(r, 7), Cell::formula(Formula::new(&format!("=IF(B{n}>50000,\"BESAR\",\"KECIL\")"))));
        sh.cells.set(CellRef::new(r, 8), Cell::value(Value::Number(((i * 53) % 20_000) as f64)));
        sh.cells.set(CellRef::new(r, 9), Cell::formula(Formula::new(&format!("=I{n}-B{n}"))));
    }
    sh.autofilter = Some(AutoFilter { range: RangeRef::new(CellRef::new(0, 0), CellRef::new(rows, 9)), criteria: vec![] });
    wb.sheets = vec![Arc::new(sh)];
    let mut sum = Sheet::new("Ringkasan");
    sum.cells.set(CellRef::new(0, 0), Cell::value(Value::Text("Subtotal terlihat".into())));
    sum.cells.set(CellRef::new(0, 1), Cell::formula(Formula::new("=SUBTOTAL(109,Data!D2:D1000000)")));
    sum.cells.set(CellRef::new(1, 0), Cell::value(Value::Text("Total semua".into())));
    sum.cells.set(CellRef::new(1, 1), Cell::formula(Formula::new("=SUM(Data!D2:D1000000)")));
    wb.sheets.push(Arc::new(sum));
    wb.sheets.push(Arc::new(Sheet::new("Catatan")));
    {
        let mut names = wb.names_mut();
        for i in 0..40_000u32 {
            names.push(DefinedName {
                name: format!("Nama{i}"),
                scope: None,
                formula: format!("Data!$B${}", i + 2),
                comment: String::new(),
                hidden: false,
            });
        }
    }
    wb
}

fn session(wb: &Workbook) -> Session {
    let mut s = Session::new();
    s.add_document(DocState::new(wb.clone(), None, "sintetis.xlsx".into(), Trust::Local));
    s
}

fn exec(s: &mut Session, id: &str, p: Json) {
    s.execute(id, p).unwrap_or_else(|e| panic!("{id}: {e}"));
}

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let rows: u32 = flag("--rows").and_then(|v| v.parse().ok()).unwrap_or(100_000);
    let reps: usize = flag("--reps").and_then(|v| v.parse().ok()).unwrap_or(3).max(1);
    let only = flag("--filter");

    let t = Instant::now();
    let wb = build(rows);
    let cells: usize = wb.sheets.iter().map(|s| s.cells.len()).sum();
    println!("synthetic: {rows} data rows, {cells} cells, {} defined names, build {:?}", wb.names.len(), t.elapsed());

    let t = Instant::now();
    // Calculate first: a saved workbook carries cached results and no
    // fullCalcOnLoad, like a file Excel saved.
    let calculated = DocState::new(wb.clone(), None, "sintetis.xlsx".into(), Trust::Local);
    let bytes = gridcraft_engine::io::save_bytes(&calculated.wb, "sintetis.xlsx").expect("save xlsx");
    let b64 = gridcraft_engine::io::base64_encode(&bytes);
    println!("xlsx: {} bytes (save+encode {:?})", bytes.len(), t.elapsed());

    // (name, prep, op) — prep runs untimed on the fresh session.
    type Op = fn(&mut Session);
    let scenarios: Vec<(&str, Op, Op)> = vec![
        ("hideColumn", |_| {}, |s| exec(s, "home.hideColumns", json!({"cols": "C:C"}))),
        ("unhideColumn", |s| exec(s, "home.hideColumns", json!({"cols": "C:C"})), |s| exec(s, "home.unhideColumns", json!({"cols": "C:C"}))),
        ("hideRow", |_| {}, |s| exec(s, "home.hideRows", json!({"rows": "50000:50000"}))),
        (
            "filterChoices",
            |_| {},
            |s| {
                let d = s.doc().unwrap();
                let choices = gridcraft_engine::cmd::data::filter_choices(&d.wb, 0, 0);
                assert_eq!(choices.len(), 50);
            },
        ),
        ("filterApply", |_| {}, |s| exec(s, "data.filterBy", json!({"column": "A", "values": ["KAT-1"]}))),
        ("clearRange10k", |_| {}, |s| exec(s, "edit.clearContents", json!({"range": "B2:B10001"}))),
        ("deleteRow", |_| {}, |s| exec(s, "home.deleteRows", json!({"rows": "50000:50000"}))),
        ("deleteColumn", |_| {}, |s| exec(s, "home.deleteColumns", json!({"cols": "I:I"}))),
        ("insertSheet", |_| {}, |s| exec(s, "home.insertSheet", json!({}))),
        ("editCell", |_| {}, |s| exec(s, "cell.set", json!({"cell": "B2", "input": "12345"}))),
    ];

    if only.as_deref().is_none_or(|f| "open".contains(f)) {
        let mut times = Vec::new();
        for _ in 0..reps {
            let mut s = Session::new();
            let t = Instant::now();
            exec(&mut s, "file.open", json!({"name": "sintetis.xlsx", "base64": b64}));
            times.push(t.elapsed());
            let d = s.doc().unwrap();
            println!("  open check: {} sheets, subtotal {:?}", d.wb.sheets.len(), d.wb.sheet(1).map(|sh| sh.value(CellRef::new(0, 1))));
        }
        println!("{:<16} median {:>10.1?}  reps {:?}", "open.xlsx", median(times.clone()), times);
    }

    for (name, prep, op) in scenarios {
        if only.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        let mut times = Vec::new();
        let mut recalc = 0;
        for _ in 0..reps {
            let mut s = session(&wb);
            prep(&mut s);
            let t = Instant::now();
            op(&mut s);
            times.push(t.elapsed());
            recalc = s.doc().map(|d| d.calc.last_recalc_cells).unwrap_or(0);
        }
        println!("{:<16} median {:>10.1?}  reps {:?}  last_recalc_cells {recalc}", name, median(times.clone()), times);
    }
}
