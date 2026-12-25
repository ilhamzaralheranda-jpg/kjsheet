//! Renders the whole GridCraft window offscreen (wgpu, no window) to a PNG.
//!
//! `cargo run --release -p gridcraft-ui-egui --example snapshot -- [--sample sales] [--in file.xlsx]
//!  [--size 1440x900] [--scale 2] [--cmd 'id={json}']... [--tab Insert] [--dark] [--language en|es|zh|ja|ko|ru|pt|de|cs|fr|tr]
//!  [--pane name] [--object id] [--dialog 'name={json}'] [--quick-analysis formatting|charts|totals|tables|sparklines] [--refedit key=A1:B2] [--hf-edit header|footer]
//!  [--pivot-filter 'PivotTable1:Region'] out.png`
//!
//! `--pivot-filter Pivot:Field` opens that field's PivotTable filter dropdown, as
//! clicking its button on the report does.
//!
//! `--refedit key=range` collapses the open dialog to its reference box `key`, then selects
//! `range` on the grid, as a person picking a range for that box does.

use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut sample = None;
    let mut input = None;
    let mut size = (1440.0f32, 900.0f32);
    let mut scale = 2.0f32;
    let mut cmds: Vec<String> = vec![];
    let mut tab = None;
    let mut dark = false;
    let mut pane: Option<String> = None;
    let mut chart: Option<u32> = None;
    let mut dialog: Option<String> = None;
    let mut language: Option<String> = None;
    let mut hf_edit: Option<String> = None;
    let mut quick: Option<String> = None;
    let mut refedit: Option<String> = None;
    let mut backstage: Option<String> = None;
    let mut recent: Vec<String> = vec![];
    let mut pinned: Vec<String> = vec![];
    let mut pivot_filter: Option<String> = None;
    let mut loading: Option<String> = None;
    let mut loading_pending: Option<String> = None;
    let mut calc_pending = false;
    let mut big: Option<u32> = None;
    let mut goto: Option<String> = None;
    let mut filter_menu: Option<String> = None;
    let mut header_menu: Option<String> = None;
    let mut inspector = false;
    // `--signatures` seeds a fictional signature library (0.26.0 screenshots).
    let mut signatures = false;
    // `--switch-windows` opens the title bar's Ganti Jendela list (0.27.0 screenshots).
    let mut switch_windows = false;
    let mut out = "snapshot.png".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--sample" => {
                i += 1;
                sample = args.get(i).cloned();
            }
            "--in" => {
                i += 1;
                input = args.get(i).cloned();
            }
            "--size" => {
                i += 1;
                if let Some((w, h)) = args.get(i).and_then(|s| s.split_once('x')) {
                    size = (w.parse().unwrap_or(1440.0), h.parse().unwrap_or(900.0));
                }
            }
            "--scale" => {
                i += 1;
                scale = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(2.0);
            }
            "--cmd" => {
                i += 1;
                if let Some(c) = args.get(i) {
                    cmds.push(c.clone());
                }
            }
            "--tab" => {
                i += 1;
                tab = args.get(i).cloned();
            }
            "--dark" => dark = true,
            "--pane" => {
                i += 1;
                pane = args.get(i).cloned();
            }
            // Selects a floating object of any kind by id (`--chart` is the older spelling).
            "--object" | "--chart" => {
                i += 1;
                chart = args.get(i).and_then(|s| s.parse().ok());
            }
            "--dialog" => {
                i += 1;
                dialog = args.get(i).cloned();
            }
            "--quick-analysis" => {
                i += 1;
                quick = args.get(i).cloned();
            }
            "--refedit" => {
                i += 1;
                refedit = args.get(i).cloned();
            }
            "--hf-edit" => {
                i += 1;
                hf_edit = args.get(i).cloned();
            }
            "--backstage" => {
                i += 1;
                backstage = args.get(i).cloned();
            }
            "--recent" => {
                i += 1;
                if let Some(p) = args.get(i) {
                    recent.push(p.clone());
                }
            }
            "--pinned" => {
                i += 1;
                if let Some(p) = args.get(i) {
                    pinned.push(p.clone());
                }
            }
            "--language" => {
                i += 1;
                language = args.get(i).cloned();
            }
            "--pivot-filter" => {
                i += 1;
                pivot_filter = args.get(i).cloned();
            }
            "--loading" => {
                i += 1;
                loading = args.get(i).cloned();
            }
            // An open still inside the overlay delay: no overlay (0.23.0).
            "--loading-pending" => {
                i += 1;
                loading_pending = args.get(i).cloned();
            }
            // The status bar's "Menghitung…" indicator (0.23.0).
            "--calc-pending" => calc_pending = true,
            // A synthetic fictional workbook of N data rows x 10 columns.
            "--big" => {
                i += 1;
                big = args.get(i).and_then(|v| v.parse().ok());
            }
            "--goto" => {
                i += 1;
                goto = args.get(i).cloned();
            }
            "--filter-menu" => {
                i += 1;
                filter_menu = args.get(i).cloned();
            }
            "--header-menu" => {
                i += 1;
                header_menu = args.get(i).cloned();
            }
            "--inspector" => inspector = true,
            "--signatures" => signatures = true,
            "--switch-windows" => switch_windows = true,
            other => out = other.to_string(),
        }
        i += 1;
    }
    // Catalog the installed fonts first (the app scans in the background from its first frame), so
    // the workbook's fonts are drawn in their own faces, not a substitute.
    let _ = gridcraft_ui_egui::fonts::catalog();
    let mut session = Session::new();
    // The open result, so compatibility warnings show as the app's non-modal
    // info bar in the snapshot instead of being dropped here.
    let mut open_result = None;
    if let Some(rows) = big {
        session.add_document(gridcraft_engine::DocState::new(big_workbook(rows), None, "sintetis-besar.xlsx".into(), gridcraft_engine::Trust::Local));
    } else if let Some(p) = &input {
        open_result = Some(session.execute("file.open", json!({"path": p})).expect("open"));
    } else if let Some(s) = &sample {
        session.execute("file.new", json!({"sample": s})).expect("sample");
    } else {
        session.new_workbook();
    }
    for c in &cmds {
        let (id, p) = c.split_once('=').map(|(a, b)| (a.to_string(), serde_json::from_str(b).unwrap_or(json!({})))).unwrap_or((c.clone(), json!({})));
        if let Err(e) = session.execute(&id, p) {
            eprintln!("{id}: {e}");
        }
    }
    let mut harness =
        egui_kittest::Harness::builder().with_size(egui::vec2(size.0, size.1)).with_pixels_per_point(scale).with_max_steps(12).wgpu().build_ui_state(
            move |ui, app: &mut SheetApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                if switch_windows {
                    // Menu-style, as the key tip / command search runs it. Asked
                    // here, inside the frame: set before the first frame, the
                    // per-window UI state swap parks the request unseen.
                    app.run_or_alert("view.switchWindows", json!({}));
                }
                app.ui(ui);
            },
            {
                let mut app = SheetApp::new(session, Default::default());
                // Mirror the desktop: frameless window, title bar carries window controls.
                app.window_controls = true;
                app.ui.dark = dark;
                if let Some(code) = &language
                    && let Some(l) = gridcraft_ui_egui::i18n::Language::parse(code)
                {
                    app.ui.language = l;
                }
                if let Some(r) = &open_result {
                    app.show_open_warnings(r);
                }
                if let Some(t) = tab {
                    app.ui.ribbon_tab = t;
                }
                if let Some(page) = &backstage {
                    use gridcraft_ui_egui::backstage::Page;
                    app.open_backstage(match page.as_str() {
                        "options" => Page::Options,
                        "new" => Page::New,
                        "open" => Page::Open,
                        _ => Page::Home,
                    });
                }
                app.ui.recent = recent;
                app.ui.pinned = pinned;
                if signatures {
                    // Fictional library: drawn, typed, and picture signatures.
                    let wave: Vec<[f32; 2]> = (0..=60).map(|i| { let x = 60.0 + i as f32 * 6.0; [x, 95.0 + (i as f32 * 0.55).sin() * 34.0 - i as f32 * 0.35] }).collect();
                    let flourish: Vec<[f32; 2]> = (0..=40).map(|i| { let x = 90.0 + i as f32 * 8.0; [x, 140.0 - (i as f32 * 0.3).sin() * 10.0] }).collect();
                    let mut drawn = gridcraft_ui_egui::SavedSignature { label: "Tanda Tangan Saya".into(), name: "Contoh Fiktif".into(), print_name: true, color: "#1F3864".into(), thickness: 3.0, strokes: vec![wave, flourish], ..Default::default() };
                    drawn.created_at = 1_767_225_600; // 1 Jan 2026
                    app.ui.add_signature(drawn);
                    let mut typed = gridcraft_ui_egui::SavedSignature { label: "Untuk Surat Resmi".into(), name: "Contoh Fiktif".into(), print_name: false, color: "#111111".into(), thickness: 2.4, ..Default::default() };
                    typed.created_at = 1_767_398_400;
                    app.ui.add_signature(typed);
                    let strokes: Vec<Vec<(f32, f32)>> = vec![(0..=50).map(|i| { let x = 70.0 + i as f32 * 7.0; (x, 90.0 + (i as f32 * 0.7).cos() * 28.0) }).collect()];
                    if let Some((png, _, _)) = gridcraft_engine::cmd::insert::signature::rasterize(&strokes, (0x12, 0x80, 0x3C), 3.0, None) {
                        let mut pic = gridcraft_ui_egui::SavedSignature { label: "Hasil Pindaian".into(), color: "#12803C".into(), thickness: 3.0, image_png_base64: Some(gridcraft_engine::io::base64_encode(&png)), ..Default::default() };
                        pic.created_at = 1_767_571_200;
                        app.ui.add_signature(pic);
                    }
                }
                app.grid.pane = pane;
                app.ui.inspector_open = inspector;
                if let Some(spec) = &pivot_filter
                    && let Some((pivot, field)) = spec.split_once(':')
                {
                    app.grid.pivot_filter_menu = Some(gridcraft_ui_egui::grid::PivotFilterMenu::new(
                        pivot.to_string(),
                        field.to_string(),
                        egui::pos2(520.0, 300.0),
                    ));
                }
                if let Some(name) = &loading {
                    app.loading.show_static(name, gridcraft_engine::cmd::file::OpenStage::Calculating);
                }
                if let Some(name) = &loading_pending {
                    app.loading.show_static_pending(name, gridcraft_engine::cmd::file::OpenStage::Reading);
                }
                app.loading.calc_pending_forced = calc_pending;
                if let Some(cell) = &goto {
                    let _ = app.run("selection.set", json!({"cell": cell}));
                    app.grid.ensure_visible = true;
                }
                if let Some(col) = &filter_menu {
                    let col = gridcraft_engine::core::letters_to_col(col).unwrap_or(0);
                    app.grid.filter_menu = Some((col, 0, egui::pos2(560.0, 260.0)));
                }
                if let Some(kind) = &header_menu {
                    app.grid.header_menu = Some((egui::pos2(420.0, 240.0), kind == "rows"));
                }
                app.select_object_id(chart);
                if let Some(d) = &dialog {
                    let (name, p) =
                        d.split_once('=').map(|(a, b)| (a, serde_json::from_str(b).unwrap_or(json!({})))).unwrap_or((d.as_str(), json!({})));
                    app.open_dialog(name, p);
                }
                if let Some(name) = &quick {
                    use gridcraft_ui_egui::quick_analysis::Tab;
                    app.grid.quick_analysis.tab = match name.as_str() {
                        "charts" => Tab::Charts,
                        "totals" => Tab::Totals,
                        "tables" => Tab::Tables,
                        "sparklines" => Tab::Sparklines,
                        _ => Tab::Formatting,
                    };
                    if let Err(e) = gridcraft_ui_egui::quick_analysis::toggle(&mut app, Some(true)) {
                        eprintln!("quick analysis: {e}");
                    }
                }
                // Page Layout view: edit the first page's centre header (or footer) section.
                let active = app.session.active().and_then(|d| d.wb.active().cloned().map(|s| (d.wb.active_sheet(), s)));
                if let (Some(part), Some((si, sh))) = (&hf_edit, active) {
                    let zone = gridcraft_engine::paper::HfZone { footer: part == "footer", section: 1 };
                    gridcraft_ui_egui::paper_view::begin(&mut app, si, &sh, (0, 0), zone);
                }
                app
            },
        );
    // The workbook's installed fonts bind once the font scan is done; frames past the first few
    // apply them, so the snapshot shows them as the app does.
    harness.run_steps(14);
    if let Some((key, range)) = refedit.as_deref().and_then(|r| r.split_once('=')) {
        let app = harness.state_mut();
        if let Some(mut d) = app.dialog.take() {
            d.collapse_to(app, key);
            app.dialog = Some(d);
        }
        app.session.execute("selection.set", json!({"range": range})).expect("select");
        harness.run_steps(8);
    }
    let img = harness.render().expect("render");
    img.save(&out).expect("save png");
    eprintln!("wrote {out} ({}x{})", img.width(), img.height());
}

/// A synthetic fictional workbook: `rows` data rows x 10 columns with
/// formulas and an autofilter, for large-workbook screenshots (0.23.0).
fn big_workbook(rows: u32) -> gridcraft_engine::model::Workbook {
    use std::sync::Arc;

    use gridcraft_engine::core::{CellRef, RangeRef, Value};
    use gridcraft_engine::model::{AutoFilter, Cell, Formula, Sheet, Workbook};

    let mut wb = Workbook::new();
    let mut sh = Sheet::new("Data");
    let headers = ["Kategori", "Bahan", "Act", "Total", "Total110", "Cabang", "Unit", "Kelas", "Sisa", "Selisih"];
    for (c, h) in headers.iter().enumerate() {
        sh.cells.set(CellRef::new(0, c as u32), Cell::value(Value::Text((*h).into())));
    }
    for i in 0..rows {
        let r = i + 1;
        let n = r + 1;
        sh.cells.set(CellRef::new(r, 0), Cell::value(Value::Text(format!("KAT-{}", i % 50).into())));
        sh.cells.set(CellRef::new(r, 1), Cell::value(Value::Number(((i * 37) % 100_000) as f64 + 1.0)));
        sh.cells.set(CellRef::new(r, 2), Cell::value(Value::Number(((i * 91) % 50_000) as f64)));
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
    wb
}
