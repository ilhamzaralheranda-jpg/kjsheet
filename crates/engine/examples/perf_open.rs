//! Opening a large workbook, stage by stage (fictional data only).
//!
//! Two synthetic profiles, both saved to XLSX bytes first (untimed):
//!
//! - `ilham`: the 0.21.1 profile — 100.000 data rows × 10 columns ≈ 1M cells, ~400k
//!   formulas, 40.000 defined names, an autofilter and a SUBTOTAL sheet.
//! - `excel`: closer to a workbook Excel itself saved — a large shared-strings table
//!   (unique names/addresses plus repeated categories), rich styles/formats on most
//!   cells, merged cells, conditional formatting, data validation, freeze panes,
//!   autofilter, several sheets, 40.000 defined names and a PivotTable over the data.
//!
//! Each rep measures, separately: (a) decompressing every zip part, (b–e) the reader's
//! own stages via `gridcraft_xlsx::read_xlsx_with_profile` (package, workbook part,
//! styles, shared strings, each sheet split into XML parse / model conversion /
//! features, pivots, defined names, rest), and (f) the engine's
//! `open_bytes_with_region` total (parse + imported-row fitting, no calculation) plus a
//! full `file.open` session open (parse + first calculation) for reference.
//! Medians of `--reps` (default 3) are printed.
//!
//! `cargo run --release -p gridcraft-engine --example perf_open -- [--variant ilham|excel|both] [--rows N] [--reps N]`

#![allow(clippy::disallowed_methods)] // a native-only benchmark: wasm never runs it

use std::sync::Arc;
use std::time::{Duration, Instant};

use gridcraft_core::{CellRef, RangeRef, Value};
use gridcraft_engine::model::{
    AutoFilter, BorderLine, Borders, Cell, CfOperator, CfRule, Color, CondFormat, DefinedName, Fill, Formula, HAlign, NumFmt, PivotField,
    PivotTable, PivotValue, Sheet, Style, StyleId, Validation, ValidationKind, Workbook,
};
use gridcraft_engine::{DocState, Session, Trust};
use gridcraft_xlsx::OpenProfile;
use serde_json::json;

fn cell(value: Value, style: StyleId) -> Cell {
    Cell { value, formula: None, style, py: None }
}

fn formula_cell(text: &str, cached: Value, style: StyleId) -> Cell {
    Cell { value: cached, formula: Some(Arc::new(Formula::new(text))), style, py: None }
}

fn add_names(wb: &mut Workbook, sheet: &str, count: u32) {
    let mut names = wb.names_mut();
    for i in 0..count {
        names.push(DefinedName {
            name: format!("Nama{i}"),
            scope: None,
            formula: format!("{sheet}!$B${}", i + 2),
            comment: String::new(),
            hidden: false,
        });
    }
}

/// The 0.21.1 synthetic profile (`perf_big.rs`), with cached formula results as a saved
/// file holds them.
fn build_ilham(rows: u32) -> Workbook {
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
        let total = bahan + act;
        let sisa = ((i * 53) % 20_000) as f64;
        sh.cells.set(CellRef::new(r, 0), Cell::value(Value::Text(format!("KAT-{}", i % 50).into())));
        sh.cells.set(CellRef::new(r, 1), Cell::value(Value::Number(bahan)));
        sh.cells.set(CellRef::new(r, 2), Cell::value(Value::Number(act)));
        sh.cells.set(CellRef::new(r, 3), formula_cell(&format!("=B{n}+C{n}"), Value::Number(total), StyleId::DEFAULT));
        sh.cells.set(CellRef::new(r, 4), formula_cell(&format!("=D{n}*1.1"), Value::Number(total * 1.1), StyleId::DEFAULT));
        sh.cells.set(CellRef::new(r, 5), Cell::value(Value::Text(format!("CBG-{}", i % 12).into())));
        sh.cells.set(CellRef::new(r, 6), Cell::value(Value::Number((i % 40) as f64)));
        sh.cells.set(
            CellRef::new(r, 7),
            formula_cell(&format!("=IF(B{n}>50000,\"BESAR\",\"KECIL\")"), Value::Text(if bahan > 50_000.0 { "BESAR" } else { "KECIL" }.into()), StyleId::DEFAULT),
        );
        sh.cells.set(CellRef::new(r, 8), Cell::value(Value::Number(sisa)));
        sh.cells.set(CellRef::new(r, 9), formula_cell(&format!("=I{n}-B{n}"), Value::Number(sisa - bahan), StyleId::DEFAULT));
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
    add_names(&mut wb, "Data", 40_000);
    wb
}

/// A workbook shaped like one Excel saved: big shared strings, styled cells everywhere,
/// merges, conditional formatting, validation, freeze panes, several sheets, a pivot.
fn build_excel(rows: u32) -> Workbook {
    let mut wb = Workbook::new();
    // ~48 style combinations: number formats × fills × font/border/alignment variants.
    let fmts = ["General", "#,##0", "\"Rp\"#,##0", "#,##0.00", "dd/mm/yyyy", "0.0%", "#,##0;[Red]-#,##0", "@"];
    let fills = [None, Some(0xFFF2CC), Some(0xDDEBF7), Some(0xE2EFDA), Some(0xFCE4EC), Some(0xEDEDED)];
    let mut styles: Vec<StyleId> = Vec::new();
    for (fi, fmt) in fmts.iter().enumerate() {
        for (gi, fill) in fills.iter().enumerate() {
            let id = wb.styles.derive(StyleId::DEFAULT, |s| {
                s.num_fmt = NumFmt::new(fmt);
                if let Some(rgb) = fill {
                    s.fill = Fill::solid(Color::Rgb(*rgb));
                }
                s.font.bold = (fi + gi) % 7 == 0;
                s.font.italic = (fi * 3 + gi) % 11 == 0;
                s.font.size = 10.0 + ((fi + gi) % 3) as f32;
                if (fi + gi) % 5 == 0 {
                    s.font.color = Color::Rgb(0x9C0006);
                }
                if gi % 2 == 0 {
                    s.borders = Borders { left: BorderLine::thin(), right: BorderLine::thin(), top: BorderLine::thin(), bottom: BorderLine::thin(), ..Default::default() };
                }
                s.align.h = [HAlign::General, HAlign::Left, HAlign::Center, HAlign::Right][(fi + gi) % 4];
                s.align.wrap = (fi + gi) % 6 == 0;
            });
            styles.push(id);
        }
    }
    let header_style = wb.styles.derive(StyleId::DEFAULT, |s| {
        s.font.bold = true;
        s.font.color = Color::Rgb(0xFFFFFF);
        s.fill = Fill::solid(Color::Rgb(0x2E75B6));
        s.align.h = HAlign::Center;
    });
    let title_style = wb.styles.derive(StyleId::DEFAULT, |s| {
        s.font.bold = true;
        s.font.size = 16.0;
    });
    let pick = |i: u32, c: u32| styles[((i * 7 + c * 13) % styles.len() as u32) as usize];

    let mut sh = Sheet::new("Data");
    let headers = [
        "No", "Nama Pelanggan", "Alamat", "Kota", "Kategori", "Status", "Tanggal", "Pokok", "Bunga", "Total", "Bayar", "Sisa", "Persen", "Catatan",
    ];
    for (c, h) in headers.iter().enumerate() {
        sh.cells.set(CellRef::new(0, c as u32), cell(Value::Text((*h).into()), header_style));
    }
    let cities = ["Kota Fiktif A", "Kota Fiktif B", "Kota Fiktif C", "Kota Fiktif D", "Kota Fiktif E", "Kota Fiktif F"];
    let status = ["Lancar", "Menunggak", "Janji Bayar", "Kunjungan", "Lunas", "Proses"];
    let notes = ["Sudah dihubungi", "Minta tenggang", "Bayar sebagian", "Alamat berubah", "Titip pesan", "Jadwal ulang", "-", "Prioritas"];
    for i in 0..rows {
        let r = i + 1;
        let n = r + 1;
        let pokok = ((i * 37) % 900_000) as f64 + 100_000.0;
        let bunga = pokok * 0.02;
        let total = pokok + bunga;
        let bayar = ((i * 91) % 500_000) as f64;
        let sisa = total - bayar;
        let set = |sh: &mut Sheet, c: u32, v: Value| sh.cells.set(CellRef::new(r, c), cell(v, pick(i, c)));
        set(&mut sh, 0, Value::Number(f64::from(i + 1)));
        set(&mut sh, 1, Value::Text(format!("Pelanggan Fiktif {:06}", i).into()));
        set(&mut sh, 2, Value::Text(format!("Jalan Contoh No. {} RT {:02} RW {:02}", i % 500 + 1, i % 12 + 1, i % 8 + 1).into()));
        set(&mut sh, 3, Value::Text(cities[(i % 6) as usize].into()));
        set(&mut sh, 4, Value::Text(format!("Kategori-{:02}", i % 50).into()));
        set(&mut sh, 5, Value::Text(status[(i % 6) as usize].into()));
        set(&mut sh, 6, Value::Number(45_000.0 + f64::from(i % 700)));
        set(&mut sh, 7, Value::Number(pokok));
        sh.cells.set(CellRef::new(r, 8), formula_cell(&format!("=H{n}*2%"), Value::Number(bunga), pick(i, 8)));
        sh.cells.set(CellRef::new(r, 9), formula_cell(&format!("=H{n}+I{n}"), Value::Number(total), pick(i, 9)));
        set(&mut sh, 10, Value::Number(bayar));
        sh.cells.set(CellRef::new(r, 11), formula_cell(&format!("=J{n}-K{n}"), Value::Number(sisa), pick(i, 11)));
        sh.cells.set(
            CellRef::new(r, 12),
            formula_cell(&format!("=IF(J{n}=0,0,K{n}/J{n})"), Value::Number(if total == 0.0 { 0.0 } else { bayar / total }), pick(i, 12)),
        );
        let note = if i % 10 == 0 { format!("Catatan khusus baris {i}: perlu tindak lanjut") } else { notes[(i % 8) as usize].to_string() };
        set(&mut sh, 13, Value::Text(note.into()));
    }
    sh.autofilter = Some(AutoFilter { range: RangeRef::new(CellRef::new(0, 0), CellRef::new(rows, 13)), criteria: vec![] });
    sh.freeze = Some((1, 2));
    let cf_style = |rgb: u32| {
        let mut s = Style::default();
        s.fill = Fill::solid(Color::Rgb(rgb));
        s.font.bold = true;
        Box::new(s)
    };
    let rng = |c0: u32, c1: u32| vec![RangeRef::new(CellRef::new(1, c0), CellRef::new(rows, c1))];
    sh.cond_formats = vec![
        CondFormat { ranges: rng(11, 11), rule: CfRule::CellIs { op: CfOperator::Greater, a: "500000".into(), b: None, style: cf_style(0xFFC7CE) }, priority: 1, stop_if_true: false },
        CondFormat { ranges: rng(12, 12), rule: CfRule::CellIs { op: CfOperator::Less, a: "0.5".into(), b: None, style: cf_style(0xFFEB9C) }, priority: 2, stop_if_true: false },
        CondFormat { ranges: rng(5, 5), rule: CfRule::ContainsText { text: "Menunggak".into(), style: cf_style(0xFFC7CE) }, priority: 3, stop_if_true: false },
        CondFormat { ranges: rng(0, 13), rule: CfRule::Expression { formula: "MOD(ROW(),2)=0".into(), style: cf_style(0xF2F2F2) }, priority: 4, stop_if_true: false },
        CondFormat { ranges: rng(7, 10), rule: CfRule::CellIs { op: CfOperator::Between, a: "100000".into(), b: Some("900000".into()), style: cf_style(0xC6EFCE) }, priority: 5, stop_if_true: true },
        CondFormat { ranges: rng(13, 13), rule: CfRule::Blanks { style: cf_style(0xDDEBF7) }, priority: 6, stop_if_true: false },
    ];
    sh.validations = vec![
        Validation { ranges: rng(5, 5), kind: ValidationKind::List, f1: "\"Lancar,Menunggak,Janji Bayar,Kunjungan,Lunas,Proses\"".into(), ..Default::default() },
        Validation { ranges: rng(7, 7), kind: ValidationKind::Decimal, op: CfOperator::GreaterOrEqual, f1: "0".into(), ..Default::default() },
        Validation { ranges: rng(6, 6), kind: ValidationKind::Date, op: CfOperator::Between, f1: "45000".into(), f2: Some("46000".into()), ..Default::default() },
    ];
    wb.sheets = vec![Arc::new(sh)];

    // Summary sheet: merged titles, totals, and the PivotTable.
    let mut sum = Sheet::new("Ringkasan");
    sum.cells.set(CellRef::new(0, 0), cell(Value::Text("Laporan Fiktif — Ringkasan".into()), title_style));
    sum.merges.push(RangeRef::new(CellRef::new(0, 0), CellRef::new(0, 5)));
    for k in 0..40u32 {
        let r = 2 + k;
        sum.cells.set(CellRef::new(r, 0), cell(Value::Text(format!("Kelompok ringkasan {k}").into()), pick(k, 0)));
        sum.merges.push(RangeRef::new(CellRef::new(r, 0), CellRef::new(r, 2)));
        sum.cells.set(
            CellRef::new(r, 3),
            formula_cell(&format!("=SUM(Data!J{}:J{})", k * 100 + 2, k * 100 + 101), Value::Number(1_000_000.0 + f64::from(k)), pick(k, 3)),
        );
    }
    sum.cells.set(CellRef::new(1, 0), Cell::value(Value::Text("Subtotal terlihat".into())));
    sum.cells.set(CellRef::new(1, 3), Cell::formula(Formula::new("=SUBTOTAL(109,Data!J2:J1000000)")));
    sum.pivots.push(PivotTable {
        id: 1,
        name: "PivotRingkasan".into(),
        source: format!("Data!$A$1:$N${}", rows + 1),
        anchor: CellRef::new(45, 0),
        rows: vec![PivotField { source_col: "Kategori".into(), ..Default::default() }],
        columns: vec![PivotField { source_col: "Status".into(), ..Default::default() }],
        values: vec![PivotValue { source_col: "Total".into(), name: "Sum of Total".into(), ..Default::default() }],
        ..Default::default()
    });
    wb.sheets.push(Arc::new(sum));

    // Reference + archive sheets.
    let mut referensi = Sheet::new("Referensi");
    for i in 0..5_000u32 {
        referensi.cells.set(CellRef::new(i, 0), cell(Value::Text(format!("Kode-{:05}", i).into()), pick(i, 0)));
        referensi.cells.set(CellRef::new(i, 1), cell(Value::Text(format!("Keterangan referensi fiktif {i}").into()), pick(i, 1)));
        referensi.cells.set(CellRef::new(i, 2), cell(Value::Number(f64::from(i % 997)), pick(i, 2)));
    }
    referensi.freeze = Some((1, 0));
    wb.sheets.push(Arc::new(referensi));
    let mut arsip = Sheet::new("Arsip");
    arsip.cells.set(CellRef::new(0, 0), cell(Value::Text("Arsip fiktif".into()), title_style));
    arsip.merges.push(RangeRef::new(CellRef::new(0, 0), CellRef::new(0, 7)));
    for i in 0..10_000u32 {
        let r = i + 1;
        arsip.cells.set(CellRef::new(r, 0), cell(Value::Text(format!("Arsip-{:05}", i).into()), pick(i, 0)));
        for c in 1..8u32 {
            arsip.cells.set(CellRef::new(r, c), cell(Value::Number(f64::from((i * (c + 3)) % 10_000)), pick(i, c)));
        }
    }
    wb.sheets.push(Arc::new(arsip));
    wb.sheets.push(Arc::new(Sheet::new("Catatan")));
    add_names(&mut wb, "Data", 40_000);
    wb
}

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn run(variant: &str, wb: &Workbook, reps: usize) {
    let cells: usize = wb.sheets.iter().map(|s| s.cells.len()).sum();
    let t = Instant::now();
    // Calculate first, as a workbook saved by Excel carries cached results and
    // no fullCalcOnLoad; writing the raw build would mark needs_calc and the
    // open would (correctly) recalculate everything.
    let calculated = DocState::new(wb.clone(), None, "sintetis.xlsx".into(), Trust::Local);
    let bytes = gridcraft_xlsx::write_xlsx(&calculated.wb).expect("write xlsx");
    println!("\n== {variant}: {cells} cells, {} sheets, {} defined names, xlsx {} bytes (write {:?})", wb.sheets.len(), wb.names.len(), bytes.len(), t.elapsed());

    // (a) decompression per part.
    let mut part_times: Vec<Vec<Duration>> = Vec::new();
    let mut part_meta = Vec::new();
    for rep in 0..reps {
        let parts = gridcraft_xlsx::profile_parts(&bytes).expect("profile parts");
        if rep == 0 {
            part_meta = parts.iter().map(|p| (p.name.clone(), p.compressed, p.uncompressed)).collect();
            part_times = vec![Vec::new(); parts.len()];
        }
        for (i, p) in parts.iter().enumerate() {
            part_times[i].push(p.decompress);
        }
    }
    let mut parts: Vec<_> = part_meta.iter().zip(&part_times).map(|(m, t)| (m.clone(), median(t.clone()))).collect();
    parts.sort_by_key(|(_, d)| std::cmp::Reverse(*d));
    let unzip_total: Duration = parts.iter().map(|(_, d)| *d).sum();
    println!("(a) unzip all parts: {:8.1} ms median-sum; largest:", ms(unzip_total));
    for ((name, comp, uncomp), d) in parts.iter().take(8) {
        println!("      {name:<45} {comp:>10} -> {uncomp:>10} bytes  {:7.1} ms", ms(*d));
    }

    // (b–e) reader stages.
    let mut profiles: Vec<OpenProfile> = Vec::new();
    let mut checked = None;
    for _ in 0..reps {
        let mut profile = OpenProfile::default();
        let (back, report) = gridcraft_xlsx::read_xlsx_with_profile(&bytes, gridcraft_xlsx::ReadOptions::default(), &mut profile).expect("read xlsx");
        profiles.push(profile);
        checked = Some((back, report));
    }
    let stage = |f: &dyn Fn(&OpenProfile) -> Duration| median(profiles.iter().map(f).collect());
    println!("(b-e) reader stages (median of {reps}):");
    println!("      {:<28} {:8.1} ms", "package_open", ms(stage(&|p| p.package_open)));
    println!("      {:<28} {:8.1} ms", "workbook_part", ms(stage(&|p| p.workbook_part)));
    println!("      {:<28} {:8.1} ms", "(c) styles", ms(stage(&|p| p.styles)));
    println!("      {:<28} {:8.1} ms", "(b) shared_strings", ms(stage(&|p| p.shared_strings)));
    for (i, s) in profiles[0].sheets.iter().enumerate() {
        let craft = median(profiles.iter().map(|p| p.sheets[i].craft_parse).collect());
        let convert = median(profiles.iter().map(|p| p.sheets[i].convert).collect());
        let features = median(profiles.iter().map(|p| p.sheets[i].features).collect());
        let wall = median(profiles.iter().map(|p| p.sheets[i].total()).collect());
        println!(
            "      (e) sheet {:<18} {:8.1} ms  (xml+unzip {:.1} / convert {:.1} / features {:.1}; {} cells)",
            s.name,
            ms(wall),
            ms(craft),
            ms(convert),
            ms(features),
            s.cells
        );
    }
    println!("      {:<28} {:8.1} ms", "pivots", ms(stage(&|p| p.pivots)));
    println!("      {:<28} {:8.1} ms", "(d) defined_names", ms(stage(&|p| p.defined_names)));
    println!("      {:<28} {:8.1} ms", "rest", ms(stage(&|p| p.rest)));
    println!("      {:<28} {:8.1} ms", "reader total", ms(stage(&|p| p.total)));

    // (f) engine totals.
    let mut open_times = Vec::new();
    for _ in 0..reps {
        let t = Instant::now();
        let (back, _) =
            gridcraft_engine::io::open_bytes_with_region("sintetis.xlsx", &bytes, None, false, &gridcraft_core::region::ID_ID).expect("open_bytes");
        open_times.push(t.elapsed());
        std::hint::black_box(back.sheets.len());
    }
    println!("(f) {:<28} {:8.1} ms", "open_bytes_with_region", ms(median(open_times)));

    let b64 = gridcraft_engine::io::base64_encode(&bytes);
    let mut session_times = Vec::new();
    for _ in 0..reps {
        let mut s = Session::new();
        let t = Instant::now();
        s.execute("file.open", json!({ "name": "sintetis.xlsx", "base64": b64 })).expect("file.open");
        session_times.push(t.elapsed());
        let _ = std::hint::black_box(s.doc().map(|d| d.wb.sheets.len()));
    }
    println!("    {:<28} {:8.1} ms  (parse + first calculation)", "file.open session", ms(median(session_times)));
    let _ = DocState::new(wb.clone(), None, "x".into(), Trust::Local);

    // Round-trip sanity of what was read back.
    let (back, report) = checked.expect("checked");
    let back_cells: usize = back.sheets.iter().map(|s| s.cells.len()).sum();
    let pivots: usize = back.sheets.iter().map(|s| s.pivots.len()).sum();
    let merges: usize = back.sheets.iter().map(|s| s.merges.len()).sum();
    let cfs: usize = back.sheets.iter().map(|s| s.cond_formats.len()).sum();
    let vals: usize = back.sheets.iter().map(|s| s.validations.len()).sum();
    println!(
        "check: {} sheets, {back_cells} cells, {} names, {pivots} pivots, {merges} merges, {cfs} CF, {vals} validations, freeze {:?}, warnings {} {:?}",
        back.sheets.len(),
        back.names.len(),
        back.sheets[0].freeze,
        report.warnings.len(),
        report.warnings.iter().take(3).collect::<Vec<_>>()
    );
    println!(
        "check: Data!B2={:?} Data!D2/J2 formula={:?}",
        back.sheets[0].value(CellRef::new(1, 1)),
        back.sheets[0].cells.get(CellRef::new(1, 3)).and_then(|c| c.formula.as_ref().map(|f| f.text.clone()))
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let variant = flag("--variant").unwrap_or_else(|| "both".into());
    let reps: usize = flag("--reps").and_then(|v| v.parse().ok()).unwrap_or(3).max(1);
    if variant == "ilham" || variant == "both" {
        let rows: u32 = flag("--rows").and_then(|v| v.parse().ok()).unwrap_or(100_000);
        run("ilham", &build_ilham(rows), reps);
    }
    if variant == "excel" || variant == "both" {
        let rows: u32 = flag("--rows").and_then(|v| v.parse().ok()).unwrap_or(60_000);
        run("excel", &build_excel(rows), reps);
    }
}
