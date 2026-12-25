//! Frame-time harness for a large fictional workbook (0.23.0 smooth audit):
//! ~1M cells, ~400k formulas, 40k defined names, an autofilter — the profile
//! of `crates/engine/examples/perf_big.rs`. Times whole UI frames (logic + ui,
//! no GPU present) at 1600x900: first frames after open, steady frames,
//! scrolling frames (new cells each frame), and frames with a whole column
//! selected (status-bar statistics). Medians are printed; the VM is shared,
//! so read the numbers as indicative, not as a Windows 11 promise.
//!
//! `cargo run --release -p gridcraft-ui-egui --example frame_bench -- [--rows N] [--frames N]`

#![allow(clippy::disallowed_methods)] // a native-only benchmark: wasm never runs it

use std::sync::Arc;
use std::time::{Duration, Instant};

use gridcraft_engine::core::{CellRef, RangeRef, Value};
use gridcraft_engine::model::{AutoFilter, Cell, DefinedName, Formula, Sheet, Workbook};
use gridcraft_engine::{DocState, Session, Trust};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

fn build(rows: u32) -> Workbook {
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

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let rows: u32 = flag("--rows").and_then(|v| v.parse().ok()).unwrap_or(100_000);
    let frames: usize = flag("--frames").and_then(|v| v.parse().ok()).unwrap_or(30).max(5);

    let t = Instant::now();
    let wb = build(rows);
    let cells: usize = wb.sheets.iter().map(|s| s.cells.len()).sum();
    println!("synthetic: {rows} data rows, {cells} cells, {} defined names, build {:?}", wb.names.len(), t.elapsed());
    let t = Instant::now();
    let mut session = Session::new();
    session.add_document(DocState::new(wb, None, "sintetis.xlsx".into(), Trust::Local));
    println!("calc on attach: {:?}", t.elapsed());

    let mut app = SheetApp::new(session, Default::default());
    app.window_controls = true;
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 900.0));
    let mut time = 0.0f64;
    let mut frame = |app: &mut SheetApp| -> Duration {
        time += 1.0 / 60.0;
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(time), focused: true, ..Default::default() };
        let t = Instant::now();
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        });
        let dt = t.elapsed();
        // No renderer consumes the font atlas upload here.
        out.textures_delta.clear();
        std::hint::black_box(out.shapes.len());
        dt
    };

    // First frames after open (font binding, sheet-line index, first paint).
    let first: Vec<Duration> = (0..6).map(|_| frame(&mut app)).collect();
    println!("first frames: {:?}", first.iter().map(|d| format!("{:.1}ms", d.as_secs_f64() * 1e3)).collect::<Vec<_>>());

    let steady: Vec<Duration> = (0..frames).map(|_| frame(&mut app)).collect();
    println!("steady frame (same view): median {:.2}ms", median(steady).as_secs_f64() * 1e3);

    // Scrolling: jump ~40 rows per frame so every frame paints new cells.
    let mut scroll = Vec::new();
    for i in 0..frames {
        if let Some(v) = app.view_mut() {
            v.scroll.y = (i as f32) * 600.0;
        }
        scroll.push(frame(&mut app));
    }
    println!("scroll frame (new cells): median {:.2}ms", median(scroll).as_secs_f64() * 1e3);

    // Whole-column selection: status-bar statistics over 100k cells.
    app.run("selection.set", json!({"range": "B:B"})).expect("select column");
    let _ = frame(&mut app);
    let mut colsel = Vec::new();
    for i in 0..frames {
        if let Some(v) = app.view_mut() {
            v.scroll.y = (i as f32) * 600.0;
        }
        colsel.push(frame(&mut app));
    }
    println!("scroll frame, column B selected: median {:.2}ms", median(colsel).as_secs_f64() * 1e3);

    // What the two 0.23.0 caches avoid paying per frame (measured directly):
    // status-bar statistics over the whole column, and cloning every defined
    // name for the Name Box dropdown.
    {
        let d = app.session.active().unwrap();
        let sh = d.wb.active().unwrap();
        let ranges = d.selection.ranges.clone();
        let mut stats = Vec::new();
        for _ in 0..frames {
            let t = Instant::now();
            std::hint::black_box(gridcraft_engine::display::stats(sh, &ranges));
            stats.push(t.elapsed());
        }
        println!("avoided per frame: selection statistics rescan median {:.2}ms", median(stats).as_secs_f64() * 1e3);
        let mut names = Vec::new();
        for _ in 0..frames {
            let t = Instant::now();
            std::hint::black_box(d.wb.names.iter().filter(|n| !n.hidden).map(|n| n.name.clone()).collect::<Vec<_>>());
            names.push(t.elapsed());
        }
        println!("avoided per frame: defined-names clone median {:.2}ms", median(names).as_secs_f64() * 1e3);
    }

    // Back to one cell, deep in the sheet.
    app.run("selection.set", json!({"cell": "B50000"})).expect("select cell");
    if let Some(v) = app.view_mut() {
        v.scroll.y = 50_000.0 * 15.0;
    }
    let deep: Vec<Duration> = (0..frames).map(|_| frame(&mut app)).collect();
    println!("steady frame at row 50000: median {:.2}ms", median(deep).as_secs_f64() * 1e3);
}
