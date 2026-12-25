//! Open-path profile (fictional data only): the perf_big synthetic workbook
//! (~1M cells, ~400k formulas, 40k defined names) with cached values filled,
//! timing graph rebuild alone vs a full recalculation, and rebuild without
//! the defined names. `cargo run --release -p gridcraft-calc --example
//! open_profile -- [--rows N] [--reps N]`

#![allow(clippy::disallowed_methods)] // a native-only benchmark: wasm never runs it

use std::sync::Arc;
use std::time::{Duration, Instant};

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, RangeRef, Value};
use gridcraft_model::{AutoFilter, Cell, DefinedName, Formula, Sheet, Workbook};

fn build(rows: u32, names: u32) -> Workbook {
    let mut wb = Workbook::new();
    let mut sh = Sheet::new("Data");
    let headers = ["Kategori", "Bahan", "Act", "Total", "Total110", "Cabang", "Unit", "Kelas", "Sisa", "Selisih"];
    for (c, h) in headers.iter().enumerate() {
        sh.cells.set(CellRef::new(0, c as u32), Cell::value(Value::Text((*h).into())));
    }
    for i in 0..rows {
        let r = i + 1;
        let n = r + 1;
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
        let mut list = wb.names_mut();
        for i in 0..names {
            list.push(DefinedName { name: format!("Nama{i}"), scope: None, formula: format!("Data!$B${}", i + 2), comment: String::new(), hidden: false });
        }
    }
    wb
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

    let t = Instant::now();
    let mut wb = build(rows, 40_000);
    let cells: usize = wb.sheets.iter().map(|s| s.cells.len()).sum();
    println!("synthetic: {rows} rows, {cells} cells, {} names, build {:?}", wb.names.len(), t.elapsed());

    // Fill cached values, as a file saved by Excel would hold them.
    let t = Instant::now();
    Calc::new().recalc_all(&mut wb);
    println!("first recalc_all (fills cached values): {:?}", t.elapsed());

    let mut no_names = wb.clone();
    no_names.names_mut().clear();

    let time = |label: &str, f: &mut dyn FnMut() -> usize| {
        let mut times = Vec::new();
        let mut n = 0;
        for _ in 0..reps {
            let t = Instant::now();
            n = f();
            times.push(t.elapsed());
        }
        println!("{label:<28} median {:>10.1?}  reps {:?}  cells {n}", median(times.clone()), times);
    };

    time("clone workbook", &mut || {
        let c = wb.clone();
        c.sheets.len()
    });
    time("rebuild (graph only)", &mut || {
        let mut calc = Calc::new();
        calc.rebuild(&wb);
        calc.circular.len()
    });
    time("rebuild, no defined names", &mut || {
        let mut calc = Calc::new();
        calc.rebuild(&no_names);
        calc.circular.len()
    });
    time("recalc_all (clone+eval)", &mut || {
        let mut c = wb.clone();
        let mut calc = Calc::new();
        calc.recalc_all(&mut c);
        calc.last_recalc_cells
    });
    // A workbook whose formulas have no cached values at all (library-generated).
    let mut bare = build(rows, 40_000);
    time("recalc_all, no cached", &mut || {
        let mut c = bare.clone();
        let mut calc = Calc::new();
        calc.recalc_all(&mut c);
        calc.last_recalc_cells
    });
    let _ = &mut bare;

    // The 0.23.0 open path on the cached workbook: scan only, graph deferred;
    // then the deferred graph build the first edit (or a background thread) pays.
    time("open_cached (scan, lazy)", &mut || {
        let mut c = wb.clone();
        let mut calc = Calc::new();
        let evaluated = calc.open_cached(&mut c);
        assert!(calc.calc_pending());
        evaluated
    });
    time("open_cached+ensure_built", &mut || {
        let mut c = wb.clone();
        let mut calc = Calc::new();
        calc.open_cached(&mut c);
        let t = Instant::now();
        calc.ensure_built(&c);
        // Report the build alone by returning its microseconds as the "cells".
        t.elapsed().as_micros() as usize
    });
    // One volatile cell in the big workbook: graph build + its closure at open.
    let mut volatile = wb.clone();
    volatile.sheet_mut(2).unwrap().cells.set(
        CellRef::new(0, 0),
        Cell { value: Value::Number(1.0), ..Cell::formula(Formula::new("=NOW()")) },
    );
    time("open_cached, 1 volatile", &mut || {
        let mut c = volatile.clone();
        let mut calc = Calc::new();
        calc.open_cached(&mut c)
    });
}
