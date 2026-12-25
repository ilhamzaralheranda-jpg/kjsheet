//! Enter/commit performance harness (fictional data only), 0.27.0: what pressing Enter
//! after typing in a large workbook costs, stage by stage. Extends the `perf_big`
//! profile (~1M cells, ~400k formulas, 40k defined names, autofilter) with the
//! things a real operational file carries on the Enter path: whole-column
//! SUM/SUBTOTAL/COUNTIFS/SUMIFS aggregates, a dataBar + cellIs conditional format
//! over the data, rich number formats, and (in a variant) a volatile TODAY() per
//! row. Scenarios: a plain edit with no dependents, an edit feeding row formulas
//! only, an edit feeding the aggregates, the first edit after a cached open (graph
//! still pending / built in the background / racing the background build),
//! consecutive Enters, undo/redo, formula input, the CF statistics a paint builds,
//! and the XLSX serialisation an autosave runs. Median of `--reps`, release.
//!
//! `cargo run --release -p gridcraft-engine --example perf_enter -- [--rows N] [--reps N] [--filter NAME]`
//! Set GRIDCRAFT_PROFILE=1 for the commit/recalc split inside each edit.

#![allow(clippy::disallowed_methods)] // a native-only benchmark: wasm never runs it

use std::sync::Arc;
use std::time::{Duration, Instant};

use gridcraft_core::{CellRef, RangeRef, Value};
use gridcraft_engine::model::{AutoFilter, Cell, CfRule, CfValueKind, Color, CondFormat, DefinedName, Formula, Sheet, Workbook};
use gridcraft_engine::{DocState, Session, Trust};
use serde_json::{Value as Json, json};

#[derive(Clone, Copy, PartialEq)]
enum Variant {
    /// Row formulas + whole-column aggregates + CF (the full profile).
    Full,
    /// Row formulas only: no aggregates, no CF.
    RowOnly,
    /// Full plus a volatile =TODAY() in column K of every row.
    Volatile,
}

fn build(rows: u32, variant: Variant) -> Workbook {
    let mut wb = Workbook::new();
    wb.region = gridcraft_engine::find_region("id-ID").expect("region");
    // Rich formats: a few thousand-row style variety like a real file.
    let money = wb.styles.derive(Default::default(), |s| s.num_fmt = gridcraft_model::NumFmt::new("#,##0"));
    let pct = wb.styles.derive(Default::default(), |s| s.num_fmt = gridcraft_model::NumFmt::new("0.00%"));
    let mut sh = Sheet::new("Data");
    let headers = ["Kategori", "Bahan", "Act", "Total", "Total110", "Cabang", "Unit", "Kelas", "Sisa", "Selisih", "Tgl"];
    for (c, h) in headers.iter().enumerate() {
        sh.cells.set(CellRef::new(0, c as u32), Cell::value(Value::Text((*h).into())));
    }
    for i in 0..rows {
        let r = i + 1;
        let n = r + 1;
        let bahan = ((i * 37) % 100_000) as f64 + 1.0;
        let act = ((i * 91) % 50_000) as f64;
        sh.cells.set(CellRef::new(r, 0), Cell::value(Value::Text(format!("KAT-{}", i % 50).into())));
        let mut b = Cell::value(Value::Number(bahan));
        b.style = money;
        sh.cells.set(CellRef::new(r, 1), b);
        sh.cells.set(CellRef::new(r, 2), Cell::value(Value::Number(act)));
        let mut d = Cell::formula(Formula::new(&format!("=B{n}+C{n}")));
        d.style = money;
        sh.cells.set(CellRef::new(r, 3), d);
        let mut e = Cell::formula(Formula::new(&format!("=D{n}*1.1")));
        e.style = pct;
        sh.cells.set(CellRef::new(r, 4), e);
        sh.cells.set(CellRef::new(r, 5), Cell::value(Value::Text(format!("CBG-{}", i % 12).into())));
        sh.cells.set(CellRef::new(r, 6), Cell::value(Value::Number((i % 40) as f64)));
        sh.cells.set(CellRef::new(r, 7), Cell::formula(Formula::new(&format!("=IF(B{n}>50000,\"BESAR\",\"KECIL\")"))));
        sh.cells.set(CellRef::new(r, 8), Cell::value(Value::Number(((i * 53) % 20_000) as f64)));
        sh.cells.set(CellRef::new(r, 9), Cell::formula(Formula::new(&format!("=I{n}-B{n}"))));
        if variant == Variant::Volatile {
            sh.cells.set(CellRef::new(r, 10), Cell::formula(Formula::new("=TODAY()")));
        }
    }
    sh.autofilter = Some(AutoFilter { range: RangeRef::new(CellRef::new(0, 0), CellRef::new(rows, 9)), criteria: vec![] });
    if variant != Variant::RowOnly {
        sh.cond_formats.push(CondFormat {
            ranges: vec![RangeRef::new(CellRef::new(1, 3), CellRef::new(rows, 3))],
            rule: CfRule::data_bar(CfValueKind::AutoMin, CfValueKind::AutoMax, Color::Rgb(0x638EC6), true),
            priority: 1,
            stop_if_true: false,
        });
        sh.cond_formats.push(CondFormat {
            ranges: vec![RangeRef::new(CellRef::new(1, 1), CellRef::new(rows, 1))],
            rule: CfRule::CellIs {
                op: gridcraft_engine::model::CfOperator::Greater,
                a: "90000".into(),
                b: None,
                style: Box::new(Default::default()),
            },
            priority: 2,
            stop_if_true: false,
        });
    }
    wb.sheets = vec![Arc::new(sh)];
    let mut sum = Sheet::new("Ringkasan");
    if variant != Variant::RowOnly {
        let aggs = [
            ("Subtotal terlihat", "=SUBTOTAL(109,Data!D2:D1000000)"),
            ("Total semua", "=SUM(Data!D2:D1000000)"),
            ("Hitung kategori", "=COUNTIFS(Data!A2:A1000000,\"KAT-1\",Data!B2:B1000000,\">50000\")"),
            ("Jumlah kategori", "=SUMIFS(Data!D2:D1000000,Data!A2:A1000000,\"KAT-1\")"),
            ("Rata-rata", "=AVERAGE(Data!D2:D1000000)"),
        ];
        for (i, (label, f)) in aggs.iter().enumerate() {
            sum.cells.set(CellRef::new(i as u32, 0), Cell::value(Value::Text((*label).into())));
            sum.cells.set(CellRef::new(i as u32, 1), Cell::formula(Formula::new(f)));
        }
    }
    wb.sheets.push(Arc::new(sum));
    wb.sheets.push(Arc::new(Sheet::new("Catatan")));
    {
        let mut names = wb.names_mut();
        for i in 0..40_000u32 {
            names.push(DefinedName { name: format!("Nama{i}"), scope: None, formula: format!("Data!$B${}", i + 2), comment: String::new(), hidden: false });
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

fn report(name: &str, times: Vec<Duration>, recalc: usize) {
    println!("{:<26} median {:>10.2?}  reps {:?}  last_recalc_cells {recalc}", name, median(times.clone()), times);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let rows: u32 = flag("--rows").and_then(|v| v.parse().ok()).unwrap_or(100_000);
    let reps: usize = flag("--reps").and_then(|v| v.parse().ok()).unwrap_or(5).max(1);
    let only = flag("--filter");
    let want = |name: &str| only.as_deref().is_none_or(|f| name.contains(f));

    let t = Instant::now();
    let full = build(rows, Variant::Full);
    let cells: usize = full.sheets.iter().map(|s| s.cells.len()).sum();
    println!("synthetic full: {rows} data rows, {cells} cells, {} defined names, build {:?}", full.names.len(), t.elapsed());
    let row_only = build(rows, Variant::RowOnly);
    let volatile = build(rows, Variant::Volatile);

    // A calculated copy for the cached-open scenarios: values as a saved file holds them.
    let calculated = DocState::new(full.clone(), None, "sintetis.xlsx".into(), Trust::Local);
    let calculated_wb = (*calculated.wb).clone();

    type Op = fn(&mut Session);
    let scenarios: Vec<(&str, &Workbook, Op, Op)> = vec![
        // Plain value in F (text, nothing reads it): commit overhead alone.
        ("editNoDeps", &full, |_| {}, |s| exec(s, "cell.set", json!({"cell": "F50000", "input": "CBG-99"}))),
        // B feeds D/E/H/J of its row plus every aggregate.
        ("editAggregates", &full, |_| {}, |s| exec(s, "cell.set", json!({"cell": "B50000", "input": "12345"}))),
        // Same edit without aggregates/CF: row dependents only.
        ("editRowDeps", &row_only, |_| {}, |s| exec(s, "cell.set", json!({"cell": "B50000", "input": "12345"}))),
        // Formula input (parse + defined-name case scan).
        ("editFormulaInput", &full, |_| {}, |s| exec(s, "cell.set", json!({"cell": "B50000", "input": "=C50000+1"}))),
        // Text input into a numeric column.
        ("editTextInput", &full, |_| {}, |s| exec(s, "cell.set", json!({"cell": "F50000", "input": "catatan fiktif"}))),
        // Volatile TODAY() per row: Excel semantics recalculate them all per edit.
        ("editVolatile", &volatile, |_| {}, |s| exec(s, "cell.set", json!({"cell": "F50000", "input": "CBG-99"}))),
        (
            "undo",
            &full,
            |s| exec(s, "cell.set", json!({"cell": "B50000", "input": "12345"})),
            |s| exec(s, "edit.undo", json!({})),
        ),
        (
            "redo",
            &full,
            |s| {
                exec(s, "cell.set", json!({"cell": "B50000", "input": "12345"}));
                exec(s, "edit.undo", json!({}));
            },
            |s| exec(s, "edit.redo", json!({})),
        ),
    ];
    for (name, wb, prep, op) in scenarios {
        if !want(name) {
            continue;
        }
        let mut times = Vec::new();
        let mut recalc = 0;
        for _ in 0..reps {
            let mut s = session(wb);
            prep(&mut s);
            let t = Instant::now();
            op(&mut s);
            times.push(t.elapsed());
            recalc = s.doc().map(|d| d.calc.last_recalc_cells).unwrap_or(0);
        }
        report(name, times, recalc);
    }

    // Consecutive Enters down column B (input session): total and per edit.
    if want("consecutive20") {
        let mut times = Vec::new();
        for _ in 0..reps {
            let mut s = session(&full);
            let t = Instant::now();
            for i in 0..20u32 {
                exec(&mut s, "cell.set", json!({"cell": format!("B{}", 50_000 + i), "input": format!("{}", 10_000 + i)}));
            }
            times.push(t.elapsed() / 20);
        }
        report("consecutive20(per edit)", times, 0);
    }

    // First edit after a cached open: graph pending, edit pays the build.
    if want("firstEditPending") {
        let mut times = Vec::new();
        let mut recalc = 0;
        for _ in 0..reps {
            let mut s = Session::new();
            s.add_document(DocState::from_file(calculated_wb.clone(), None, "sintetis.xlsx".into(), Trust::FromFile));
            assert!(s.doc().unwrap().calc_pending(), "graph should be pending");
            let t = Instant::now();
            exec(&mut s, "cell.set", json!({"cell": "B50000", "input": "12345"}));
            times.push(t.elapsed());
            recalc = s.doc().map(|d| d.calc.last_recalc_cells).unwrap_or(0);
            // The dependents must be right even though the graph was pending.
            let d = s.doc().unwrap();
            let sh = d.wb.sheet(0).unwrap();
            let c = match sh.value(CellRef::new(49_999, 2)) {
                Value::Number(n) => n,
                v => panic!("C50000 {v:?}"),
            };
            assert_eq!(sh.value(CellRef::new(49_999, 3)), Value::Number(12345.0 + c), "D50000 after first edit");
        }
        report("firstEditPending", times, recalc);
    }

    // First edit after the background graph build finished and installed.
    if want("firstEditBgDone") {
        let mut times = Vec::new();
        for _ in 0..reps {
            let mut s = Session::new();
            s.add_document(DocState::from_file(calculated_wb.clone(), None, "sintetis.xlsx".into(), Trust::FromFile));
            let (snapshot, mut calc) = s.doc().unwrap().background_calc().expect("pending");
            calc.ensure_built(&snapshot);
            assert!(s.doc_mut().unwrap().install_background_calc(&snapshot, calc));
            let t = Instant::now();
            exec(&mut s, "cell.set", json!({"cell": "B50000", "input": "12345"}));
            times.push(t.elapsed());
        }
        report("firstEditBgDone", times, 0);
    }

    // First edit racing the background build (the user types at once).
    if want("firstEditBgRace") {
        let mut times = Vec::new();
        for _ in 0..reps {
            let mut s = Session::new();
            s.add_document(DocState::from_file(calculated_wb.clone(), None, "sintetis.xlsx".into(), Trust::FromFile));
            let (snapshot, mut calc) = s.doc().unwrap().background_calc().expect("pending");
            let bg = std::thread::spawn(move || {
                calc.ensure_built(&snapshot);
                calc
            });
            let t = Instant::now();
            exec(&mut s, "cell.set", json!({"cell": "B50000", "input": "12345"}));
            times.push(t.elapsed());
            let _ = bg.join();
        }
        report("firstEditBgRace", times, 0);
    }

    // What one paint's CF statistics cost when the cache is cold (dataBar over the
    // whole column): the first visible dataBar cell builds them.
    if want("cfStatsCold") {
        let mut times = Vec::new();
        for _ in 0..reps {
            let mut cache = gridcraft_engine::cf::CfCache::new();
            let t = Instant::now();
            let look = cache.look(&calculated_wb, 0, CellRef::new(1, 3));
            times.push(t.elapsed());
            assert!(look.is_some_and(|l| l.bar.is_some()), "dataBar look");
        }
        report("cfStatsCold", times, 0);
    }

    // XLSX serialisation: what a synchronous autosave runs on the UI thread.
    if want("saveBytes") {
        let mut times = Vec::new();
        let mut len = 0;
        for _ in 0..reps {
            let t = Instant::now();
            let bytes = gridcraft_engine::io::save_bytes(&calculated_wb, "sintetis.xlsx").expect("save");
            times.push(t.elapsed());
            len = bytes.len();
        }
        println!("saveBytes xlsx {len} bytes");
        report("saveBytes", times, 0);
    }
}
