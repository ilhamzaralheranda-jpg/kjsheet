//! File tab Backstage view (#174): a full-window page that replaces the ribbon, formula bar, grid
//! and sheet tabs until Esc or the back arrow returns to the sheet.
//!
//! A navigation column on the left picks a page (Home, New, Open, Info, Save As, Print, Export,
//! Options); Save and Close act at once. Every action runs an existing command through
//! [`SheetApp::run`] or an existing dialog through [`SheetApp::open_dialog`]; the state here is
//! UI-only and never saved. Recent workbooks are listed by path, with when each was last changed:
//! that is asked of the file system on a thread of its own, never while drawing, and only the
//! files' metadata is read. No workbook is opened until the user picks one.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use egui::{Align2, Color32, Key, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Value as Json, json};

use crate::SheetApp;
use crate::i18n::{self, Language};
use crate::icons::{self, Icon};
use crate::theme::{self, Tokens};

mod options;
mod print;

use options::options;
use print::print;

/// Width of the navigation column.
const NAV_W: f32 = 196.0;
/// Width of the content column (pages are left-aligned like a document, not stretched).
const CONTENT_W: f32 = 760.0;

/// A Backstage page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    New,
    Open,
    Info,
    SaveAs,
    Print,
    Export,
    Options,
}

impl Page {
    pub const ALL: [Page; 8] = [Page::Home, Page::New, Page::Open, Page::Info, Page::SaveAs, Page::Print, Page::Export, Page::Options];

    /// The id `ui.backstage` and `ui.dialog {"name": "backstage", "page": …}` take.
    pub fn id(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::New => "new",
            Page::Open => "open",
            Page::Info => "info",
            Page::SaveAs => "saveAs",
            Page::Print => "print",
            Page::Export => "export",
            Page::Options => "options",
        }
    }

    pub fn parse(id: &str) -> Option<Page> {
        let id = id.trim();
        Page::ALL.into_iter().find(|p| p.id().eq_ignore_ascii_case(id))
    }

    /// English label (navigation entry and page heading); translated when drawn.
    pub fn label(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::New => "New",
            Page::Open => "Open",
            Page::Info => "Info",
            Page::SaveAs => "Save As",
            Page::Print => "Print",
            Page::Export => "Export",
            Page::Options => "Options",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Page::Home => Icon::Home,
            Page::New => Icon::NewFile,
            Page::Open => Icon::OpenFolder,
            Page::Info => Icon::Info,
            Page::SaveAs => Icon::Save,
            Page::Print => Icon::Print,
            Page::Export => Icon::Share,
            Page::Options => Icon::Settings,
        }
    }
}

/// What a print preview was built for: document, revision, scope, the selection when it is
/// the scope, and fit to page.
type PreviewKey = (u64, u64, PrintScope, String, bool);

/// What File › Print › Settings prints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrintScope {
    ActiveSheets,
    EntireWorkbook,
    /// The selected cells of the active sheet.
    Selection,
}

impl PrintScope {
    const ALL: [PrintScope; 3] = [PrintScope::ActiveSheets, PrintScope::EntireWorkbook, PrintScope::Selection];

    fn label(self) -> &'static str {
        match self {
            PrintScope::ActiveSheets => "Print Active Sheets",
            PrintScope::EntireWorkbook => "Print Entire Workbook",
            PrintScope::Selection => "Print Selection",
        }
    }
}

/// Document properties shown on the Info page: (`file.properties` key, label).
const PROPERTIES: [(&str, &str); 6] = [
    ("title", "Title"),
    ("subject", "Subject"),
    ("author", "Author"),
    ("company", "Company"),
    ("keywords", "Keywords"),
    ("description", "Description"),
];

/// The open Backstage view.
#[derive(Clone, Debug)]
pub struct Backstage {
    pub page: Page,
    /// Info: property drafts while a field is being edited (committed when it loses focus).
    props: [String; 6],
    /// Focus at the end of the previous frame, before egui clears it on Esc.
    text_edit_focused: bool,
    /// Print: what to print (the Settings menu's first choice).
    pub print_scope: PrintScope,
    /// Print: fit each sheet on one page.
    pub fit_to_page: bool,
    /// Print: the previewed page (0-based).
    preview_page: usize,
    /// Print: the preview for (document, revision, scope, the selection when it is the scope, fit to page).
    preview: Option<(PreviewKey, Json)>,
    /// Save As: the chosen file type (an extension from [`SAVE_TYPES`]).
    pub save_format: &'static str,
    /// Save can open this same page as a fallback without requesting a new host file.
    save_as_explicit: bool,
    /// Home and Open: when the recent workbooks were last changed.
    recent: RecentFiles,
    /// Home and Open: the Terakhir Dibuka filter tab (Semua / Disematkan).
    recent_filter: RecentFilter,
}

/// The Terakhir Dibuka filter tabs. There is no "Dibagikan" (shared) tab: kjsheet is
/// local without an account, so nothing is shared with the user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum RecentFilter {
    #[default]
    All,
    Pinned,
}

/// Save As file types: (extension, label). The first is the workbook itself; the others are
/// exports that leave the workbook's own file and unsaved state alone.
pub const SAVE_TYPES: [(&str, &str); 4] =
    [("xlsx", "Excel Workbook (*.xlsx)"), ("csv", "CSV UTF-8 (Comma delimited) (*.csv)"), ("html", "Web Page (*.html)"), ("pdf", "PDF (*.pdf)")];

impl Backstage {
    pub(crate) fn clear_recent_metadata(&mut self) {
        self.recent = RecentFiles::default();
    }

    pub fn new(page: Page) -> Backstage {
        Backstage {
            page,
            props: Default::default(),
            text_edit_focused: false,
            print_scope: PrintScope::ActiveSheets,
            fit_to_page: false,
            preview_page: 0,
            preview: None,
            save_format: "xlsx",
            save_as_explicit: true,
            recent: RecentFiles::default(),
            recent_filter: RecentFilter::All,
        }
    }

    pub(crate) fn select_page(&mut self, page: Page, save_as_explicit: bool) {
        self.page = page;
        self.save_as_explicit = save_as_explicit;
    }
}

/// What a click asked for, applied after drawing.
#[derive(Default)]
struct Outcome {
    close: bool,
    page: Option<Page>,
    ordinary_save: bool,
}

/// Draws the Backstage view in place of the ribbon, formula bar, grid and sheet tabs.
pub fn show(app: &mut SheetApp, ui: &mut Ui) {
    let Some(mut bs) = app.backstage.take() else { return };
    let ctx = ui.ctx().clone();
    // Esc inside a text field leaves the field; it closes the view only from outside one.
    let typing = bs.text_edit_focused;
    let t = Tokens::get(&ctx);
    let lang = app.ui.language;
    let mut clear_recent = false;
    let mut out = Outcome::default();
    #[cfg(not(target_arch = "wasm32"))]
    let mut exit = false;
    // Backstage navigation on the ink chrome, like the title bar.
    let (nav_bg, nav_text, nav_sel) = (t.chrome, t.on_chrome, t.chrome2);
    egui::Panel::left("backstage_nav")
        .exact_size(NAV_W)
        .resizable(false)
        .frame(egui::Frame::NONE.fill(nav_bg).inner_margin(egui::Margin { left: 0, right: 0, top: 10, bottom: 10 }))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if nav_item(ui, Icon::Back, lang.tr("Back"), false, nav_text, nav_sel).clicked() {
                out.close = true;
            }
            ui.add_space(10.0);
            for page in [Page::Home, Page::New, Page::Open] {
                if nav_item(ui, page.icon(), lang.tr(page.label()), bs.page == page, nav_text, nav_sel).clicked() {
                    out.page = Some(page);
                }
            }
            nav_separator(ui, nav_text);
            if nav_item(ui, Page::Info.icon(), lang.tr("Info"), bs.page == Page::Info, nav_text, nav_sel).clicked() {
                out.page = Some(Page::Info);
            }
            if nav_item(ui, Icon::Save, lang.tr("Save"), false, nav_text, nav_sel).clicked() {
                save(app, &mut out);
            }
            for page in [Page::SaveAs, Page::Print, Page::Export] {
                if nav_item(ui, page.icon(), lang.tr(page.label()), bs.page == page, nav_text, nav_sel).clicked() {
                    out.page = Some(page);
                }
            }
            if nav_item(ui, Icon::Close, lang.tr("Close"), false, nav_text, nav_sel).clicked() {
                // A cell still being edited is part of the workbook; Close keeps the unsaved prompt.
                if app.commit_edit(0, 0, false, false) {
                    app.run_or_alert("file.close", json!({}));
                    out.close = true;
                }
            }
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    exit = nav_item(ui, Icon::Close, lang.tr("Exit"), false, nav_text, nav_sel).clicked();
                }
                for page in [Page::Options] {
                    if nav_item(ui, page.icon(), lang.tr(page.label()), bs.page == page, nav_text, nav_sel).clicked() {
                        out.page = Some(page);
                    }
                }
            });
        });
    egui::CentralPanel::default().frame(egui::Frame::NONE.fill(t.ribbon)).show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::NONE.inner_margin(egui::Margin { left: 44, right: 32, top: 26, bottom: 32 }).show(ui, |ui| {
                ui.set_max_width(CONTENT_W);
                ui.label(RichText::new(lang.tr(bs.page.label())).font(theme::ui_bold(22.0)).color(t.text_strong));
                ui.add_space(18.0);
                match bs.page {
                    Page::Home => home(app, ui, &mut bs, &mut out, &mut clear_recent),
                    Page::New => new_page(app, ui, &mut out),
                    Page::Open => open_page(app, ui, &mut bs, &mut out, &mut clear_recent),
                    Page::Info => info(app, ui, &mut bs),
                    Page::SaveAs => save_as(app, ui, &mut bs, &mut out),
                    Page::Print => print(app, ui, &mut bs, &mut out),
                    Page::Export => export(app, ui, &mut out),
                    Page::Options => options(app, ui),
                }
            });
        });
    });
    #[cfg(not(target_arch = "wasm32"))]
    if exit {
        app.backstage = None;
        app.request_quit(&ctx);
        return;
    }
    bs.text_edit_focused = ctx.text_edit_focused();
    if !typing && app.dialog.is_none() && app.message.is_none() && !egui::Popup::is_any_open(&ctx) && crate::framework::consume_escape(&ctx) {
        out.close = true;
    }
    if let Some(page) = out.page {
        bs.select_page(page, !out.ordinary_save);
    }
    // A command run from a page may itself have opened (or replaced) the view; keep that.
    if out.close {
        app.backstage = None;
    } else if app.backstage.is_none() {
        app.backstage = Some(bs);
    }
    if clear_recent {
        app.run_or_alert("ui.clearRecentFiles", json!({}));
        ctx.request_repaint();
    }
}

/// Save: saves a workbook that has a file and returns to the sheet; a new workbook goes to the
/// Save As page first, like Excel's.
fn save(app: &mut SheetApp, out: &mut Outcome) {
    if !app.commit_edit(0, 0, false, false) {
        return;
    }
    if app.session.active().is_some_and(|d| d.path.is_some()) {
        app.run_or_alert("file.save", json!({}));
        out.close = true;
    } else {
        out.ordinary_save = true;
        out.page = Some(Page::SaveAs);
    }
}

// ---------------------------------------------------------------- navigation

/// Allocates and paints one Backstage navigation row: selected or hover fill, icon, label and button semantics. Returns the row's click response.
fn nav_item(ui: &mut Ui, icon: Icon, label: &str, selected: bool, text: Color32, sel: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(NAV_W, 38.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    let p = ui.painter();
    let t = Tokens::get(ui.ctx());
    let fg = if selected { t.on_brand } else { text };
    if selected {
        // Active page: kunyit pill with ink text on the ink band.
        p.rect_filled(rect.shrink2(vec2(10.0, 3.0)), 999.0, t.brand);
    } else if resp.hovered() {
        p.rect_filled(rect.shrink2(vec2(10.0, 3.0)), 999.0, sel);
    }
    icons::paint(p, Rect::from_center_size(pos2(rect.left() + 30.0, rect.center().y), vec2(17.0, 17.0)), icon, fg);
    p.text(pos2(rect.left() + 50.0, rect.center().y), Align2::LEFT_CENTER, label, theme::ui_font(14.0), fg);
    resp
}

fn nav_separator(ui: &mut Ui, text: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(NAV_W, 17.0), Sense::hover());
    let y = rect.center().y;
    ui.painter().line_segment([pos2(rect.left() + 20.0, y), pos2(rect.right() - 20.0, y)], Stroke::new(1.0, text.gamma_multiply(0.35)));
}

// ---------------------------------------------------------------- shared pieces

fn section(ui: &mut Ui, lang: Language, title: &str) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(6.0);
    ui.label(RichText::new(lang.tr(title)).font(theme::ui_bold(15.0)).color(t.text));
    ui.add_space(8.0);
}

fn dim(ui: &mut Ui, text: &str) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new(text).font(theme::ui_font(12.5)).color(t.text_dim))
}

/// A new-workbook tile: a small sheet drawn in code over its name.
fn tile(ui: &mut Ui, label: &str, sample: Option<usize>) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(150.0, 140.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let p = ui.painter();
    let thumb = Rect::from_min_size(rect.min, vec2(rect.width(), 104.0));
    p.rect_filled(thumb, 9.0, t.grid_bg);
    let edge = if resp.hovered() { Stroke::new(2.0, t.accent_ink) } else { Stroke::new(1.0, t.separator) };
    let inner = thumb.shrink(10.0);
    let (rows, cols) = (7, 4);
    let (rh, cw) = (inner.height() / rows as f32, inner.width() / cols as f32);
    if let Some(i) = sample {
        // A header band and a few "values" so each sample reads differently from a blank book.
        p.rect_filled(Rect::from_min_size(inner.min, vec2(inner.width(), rh)), 0.0, t.accent_soft);
        for r in 1..rows {
            let len = ((r * (i + 2) * 7 + i * 3) % 10) as f32 / 10.0;
            let bar = Rect::from_min_size(
                pos2(inner.left() + cw + 3.0, inner.top() + r as f32 * rh + 3.0),
                vec2((cw * 3.0 - 6.0) * (0.25 + 0.75 * len), rh - 6.0),
            );
            p.rect_filled(bar, 1.0, [t.t_angka, t.t_rupiah, t.t_tanggal, t.t_status][(r + i) % 4].gamma_multiply(0.75));
        }
    }
    for r in 0..=rows {
        let y = inner.top() + r as f32 * rh;
        p.line_segment([pos2(inner.left(), y), pos2(inner.right(), y)], Stroke::new(1.0, t.gridline));
    }
    for c in 0..=cols {
        let x = inner.left() + c as f32 * cw;
        p.line_segment([pos2(x, inner.top()), pos2(x, inner.bottom())], Stroke::new(1.0, t.gridline));
    }
    p.rect_stroke(thumb, 9.0, edge, StrokeKind::Inside);
    let galley = p.layout(label.to_string(), theme::ui_font(12.5), t.text, rect.width());
    p.galley(pos2(rect.left(), thumb.bottom() + 6.0), galley, t.text);
    resp
}

/// Blank workbook and the built-in samples.
fn new_tiles(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome) {
    let lang = app.ui.language;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(18.0, 14.0);
        if tile(ui, lang.tr("Blank workbook"), None).clicked() {
            app.run_or_alert("file.new", json!({}));
            out.close = true;
        }
        for (i, (name, title)) in gridcraft_engine::sample::SAMPLES.iter().enumerate() {
            if tile(ui, lang.tr(title), Some(i)).clicked() {
                app.run_or_alert("file.new", json!({"sample": name}));
                out.close = true;
            }
        }
    });
}

/// File name and folder of a recent path, split as text.
fn split_path(path: &str) -> (String, String) {
    let p = std::path::Path::new(path);
    let name = p.file_name().and_then(std::ffi::OsStr::to_str).unwrap_or(path).to_string();
    let folder = p.parent().and_then(std::path::Path::to_str).unwrap_or("").to_string();
    (name, folder)
}

/// Width of the Terakhir Diubah column.
const MODIFIED_W: f32 = 150.0;
/// Width of the Ukuran column.
const SIZE_W: f32 = 76.0;
/// Width of the pin + overflow-menu column.
const ACTIONS_W: f32 = 64.0;

/// What a recent-row action asked for, applied after drawing the table.
enum RecentAction {
    Open(String),
    Pin(String, bool),
    Remove(String),
}

/// The paths the table shows: pinned first (in recent order), then the rest; the
/// Disematkan tab shows only pinned. `limit` caps the Semua tab on Beranda.
fn recent_paths(recent: &[String], pinned: &[String], filter: RecentFilter, limit: usize) -> Vec<String> {
    let is_pinned = |path: &String| pinned.iter().any(|x| x == path);
    let mut paths: Vec<String> = recent.iter().filter(|path| is_pinned(path)).cloned().collect();
    if filter == RecentFilter::All {
        paths.extend(recent.iter().filter(|path| !is_pinned(path)).cloned());
        paths.truncate(limit);
    }
    paths
}

/// Terakhir Dibuka as a table (Nama | Lokasi | Terakhir Diubah | Ukuran) with a file icon,
/// a pin toggle and an overflow menu per row, under Semua / Disematkan filter tabs.
/// Opening a row is the user's explicit choice; a missing file is shown dimmed with
/// "Tidak tersedia" and clicking it reports the error instead of crashing.
fn recent_list(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome, limit: usize) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    // Filter tabs (no Dibagikan tab: local app, no account, nothing shared).
    ui.horizontal(|ui| {
        for (filter, label) in [(RecentFilter::All, "All"), (RecentFilter::Pinned, "Pinned")] {
            if ui.selectable_label(bs.recent_filter == filter, lang.tr(label)).clicked() {
                bs.recent_filter = filter;
            }
        }
    });
    ui.add_space(6.0);
    if app.ui.recent.is_empty() {
        let empty = dim(ui, lang.tr("No recent workbooks yet."));
        ui.ctx().accesskit_node_builder(empty.id, |node| node.set_live(egui::accesskit::Live::Polite));
        return;
    }
    let paths = recent_paths(&app.ui.recent, &app.ui.pinned, bs.recent_filter, limit);
    if paths.is_empty() {
        dim(ui, lang.tr("No pinned workbooks yet. Pin a workbook to keep it here."));
        return;
    }
    let width = ui.available_width().min(CONTENT_W);
    // What the file system has said so far; the rest arrives in later frames (see `RecentFiles`).
    let known = bs.recent.known(ui.ctx(), &app.ui.recent);
    // Narrow windows keep Nama/Lokasi and drop the date/size columns.
    let wide = !cfg!(target_arch = "wasm32") && width >= 560.0;
    let (modified_w, size_w) = if wide { (MODIFIED_W, SIZE_W) } else { (0.0, 0.0) };
    let name_w = (width * 0.30).clamp(150.0, 240.0);
    let loc_x = name_w + 42.0;
    let modified_x = width - ACTIONS_W - size_w - modified_w;
    let size_x = width - ACTIONS_W - size_w;
    // Header row.
    let (head, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
    let hp = ui.painter();
    let head_font = theme::ui_bold(11.5);
    hp.text(pos2(head.left() + 42.0, head.center().y), Align2::LEFT_CENTER, lang.tr("Name"), head_font.clone(), t.text_dim);
    hp.text(pos2(head.left() + loc_x, head.center().y), Align2::LEFT_CENTER, lang.tr("Location"), head_font.clone(), t.text_dim);
    if wide {
        hp.text(pos2(head.left() + modified_x, head.center().y), Align2::LEFT_CENTER, lang.tr("Modified"), head_font.clone(), t.text_dim);
        hp.text(pos2(head.left() + size_x, head.center().y), Align2::LEFT_CENTER, lang.tr("Size"), head_font, t.text_dim);
    }
    hp.line_segment([pos2(head.left(), head.bottom()), pos2(head.right(), head.bottom())], Stroke::new(1.0, t.ribbon_border));
    let now = crate::now_ms() / 1000.0;
    let mut action: Option<RecentAction> = None;
    for path in paths {
        let (name, folder) = split_path(&path);
        let pinned = app.ui.pinned.iter().any(|x| x == &path);
        let meta = known.get(&path);
        let missing = matches!(meta, Some(Meta::Unknown));
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 46.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(rect, 4.0, t.hover);
        }
        let name_color = if missing { t.text_disabled } else { t.text };
        icons::paint(p, Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(20.0, 20.0)), Icon::Book, name_color);
        // Nama and Lokasi are clipped to their columns instead of running under the next one.
        let clip = |x0: f32, x1: f32| Rect::from_min_max(pos2(rect.left() + x0, rect.top()), pos2(rect.left() + x1 - 8.0, rect.bottom()));
        let name_p = p.with_clip_rect(clip(42.0, loc_x).intersect(p.clip_rect()));
        name_p.text(pos2(rect.left() + 42.0, rect.center().y), Align2::LEFT_CENTER, &name, theme::ui_font(13.5), name_color);
        let loc_end = if wide { modified_x } else { width - ACTIONS_W };
        let loc_p = p.with_clip_rect(clip(loc_x, loc_end).intersect(p.clip_rect()));
        loc_p.text(pos2(rect.left() + loc_x, rect.center().y), Align2::LEFT_CENTER, &folder, theme::ui_font(12.0), t.text_dim);
        if wide {
            let (when, size) = match meta {
                Some(Meta::At { seconds, bytes }) => (format_modified(lang, *seconds, now), format_size(lang, *bytes)),
                Some(Meta::Unknown) => (lang.tr("Not available").to_string(), "—".to_string()),
                None => (String::new(), String::new()),
            };
            let when_color = if missing { t.text_disabled } else { t.text_dim };
            p.text(pos2(rect.left() + modified_x, rect.center().y), Align2::LEFT_CENTER, when, theme::ui_font(12.0), when_color);
            p.text(pos2(rect.left() + size_x, rect.center().y), Align2::LEFT_CENTER, size, theme::ui_font(12.0), when_color);
        }
        p.line_segment([pos2(rect.left(), rect.bottom()), pos2(rect.right(), rect.bottom())], Stroke::new(1.0, t.gridline));
        let resp = resp.on_hover_text(if missing {
            format!("{path}\n{}", lang.tr("File not found"))
        } else {
            path.clone()
        });
        if resp.clicked() {
            action = Some(RecentAction::Open(path.clone()));
        }
        // Pin toggle and overflow menu, drawn over the row's right end.
        let pin_rect = Rect::from_center_size(pos2(rect.right() - ACTIONS_W + 16.0, rect.center().y), vec2(28.0, 28.0));
        let pin_resp = ui.interact(pin_rect, ui.scope_id().with(("recent_pin", &path)), Sense::click());
        pin_resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, pinned, lang.tr(if pinned { "Unpin" } else { "Pin" })));
        if pin_resp.hovered() {
            ui.painter().rect_filled(pin_rect, 4.0, t.pressed);
        }
        paint_pin(ui.painter(), pin_rect.center(), if pinned { t.accent_ink } else { t.text_dim }, pinned);
        if pin_resp.on_hover_text(lang.tr(if pinned { "Unpin" } else { "Pin" })).clicked() {
            action = Some(RecentAction::Pin(path.clone(), !pinned));
        }
        let menu_rect = Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), vec2(28.0, 28.0));
        let menu_resp = ui.interact(menu_rect, ui.scope_id().with(("recent_menu", &path)), Sense::click());
        menu_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        if menu_resp.hovered() {
            ui.painter().rect_filled(menu_rect, 4.0, t.pressed);
        }
        icons::paint(ui.painter(), Rect::from_center_size(menu_rect.center(), vec2(16.0, 16.0)), Icon::More, t.text_dim);
        egui::Popup::menu(&menu_resp).show(|ui| {
            ui.set_min_width(190.0);
            if ui.button(lang.tr("Open")).clicked() {
                action = Some(RecentAction::Open(path.clone()));
                ui.close();
            }
            if ui.button(lang.tr(if pinned { "Unpin" } else { "Pin" })).clicked() {
                action = Some(RecentAction::Pin(path.clone(), !pinned));
                ui.close();
            }
            if ui.button(lang.tr("Remove from list")).clicked() {
                action = Some(RecentAction::Remove(path.clone()));
                ui.close();
            }
        });
    }
    match action {
        Some(RecentAction::Open(path)) => {
            app.open_path(&path);
            if app.session.active().and_then(|d| d.path.as_deref()) == Some(path.as_str()) {
                out.close = true;
            }
        }
        Some(RecentAction::Pin(path, on)) => app.run_or_alert("ui.pinRecentFile", json!({"path": path, "on": on})),
        Some(RecentAction::Remove(path)) => app.run_or_alert("ui.removeRecentFile", json!({"path": path})),
        None => {}
    }
}

/// A thumbtack, filled kunyit-ink when pinned and outlined dim otherwise.
fn paint_pin(p: &egui::Painter, center: egui::Pos2, color: Color32, filled: bool) {
    let head = Rect::from_center_size(pos2(center.x, center.y - 3.0), vec2(11.0, 7.0));
    if filled {
        p.rect_filled(head, 2.0, color);
    } else {
        p.rect_stroke(head, 2.0, Stroke::new(1.2, color), StrokeKind::Inside);
    }
    p.line_segment([pos2(center.x - 6.0, center.y + 1.0), pos2(center.x + 6.0, center.y + 1.0)], Stroke::new(1.4, color));
    p.line_segment([pos2(center.x, center.y + 1.0), pos2(center.x, center.y + 8.0)], Stroke::new(1.4, color));
}

/// Terakhir Diubah: an Indonesian local date ("21 Des 2026, 07.17") in Bahasa Indonesia;
/// other languages keep the age in words, which needs no time zone.
fn format_modified(lang: Language, seconds: f64, now: f64) -> String {
    if lang != Language::Id {
        return age(lang, now - seconds);
    }
    let Some(at) = chrono::DateTime::from_timestamp(seconds as i64, 0) else {
        return lang.tr("Not available").to_string();
    };
    let local = at.with_timezone(&chrono::Local);
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];
    use chrono::{Datelike, Timelike};
    format!(
        "{} {} {}, {:02}.{:02}",
        local.day(),
        MONTHS[(local.month0() as usize).min(11)],
        local.year(),
        local.hour(),
        local.minute()
    )
}

/// Ukuran in B/KB/MB/GB with one decimal; Bahasa Indonesia writes the decimal comma.
fn format_size(lang: Language, bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        return format!("{bytes} B");
    }
    let text = format!("{value:.1}");
    let text = if lang == Language::Id { text.replace('.', ",") } else { text };
    format!("{text} {}", UNITS[unit])
}

/// What the file system said about a recent workbook.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Meta {
    /// When it was last changed (seconds since 1970) and how large it is.
    At { seconds: f64, bytes: u64 },
    /// It can't be reached: moved, deleted, or on a drive that is away.
    Unknown,
}

/// One thread at a time asks about recent workbooks, so a drive that never answers holds up one
/// thread, not one for every time the view is opened.
static ASKING: AtomicBool = AtomicBool::new(false);

/// When the listed workbooks were last changed and how large they are, as far as the file
/// system has answered.
///
/// Asking can take long (a network drive that is asleep, a share that is away), so it is never
/// done while drawing: a thread asks, and the list shows each answer as it comes back. Only the
/// files' metadata is read. A view opened anew asks anew.
#[derive(Clone, Debug, Default)]
pub struct RecentFiles {
    /// The list the answers are for.
    asked: Vec<String>,
    found: Arc<Mutex<HashMap<String, Meta>>>,
}

impl RecentFiles {
    /// What is known this frame about the files in `recent`; starts asking when the list is new.
    fn known(&mut self, ctx: &egui::Context, recent: &[String]) -> HashMap<String, Meta> {
        if self.asked != recent && !ASKING.swap(true, Ordering::SeqCst) {
            self.asked = recent.to_vec();
            if !ask(ctx.clone(), recent.to_vec(), self.found.clone()) {
                ASKING.store(false, Ordering::SeqCst);
            }
        }
        self.found.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// Starts the thread that asks. Returns whether it started.
#[cfg(not(target_arch = "wasm32"))]
fn ask(ctx: egui::Context, paths: Vec<String>, found: Arc<Mutex<HashMap<String, Meta>>>) -> bool {
    /// Lets the next list ask, however the thread ends.
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            ASKING.store(false, Ordering::SeqCst);
        }
    }
    let asking = std::thread::Builder::new().name("gridcraft-recent-files".into()).spawn(move || {
        let _done = Done;
        for path in paths {
            let answer = match std::fs::metadata(&path) {
                Ok(m) => match m.modified().ok().and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok()) {
                    Some(since) => Meta::At { seconds: since.as_secs_f64(), bytes: m.len() },
                    None => Meta::Unknown,
                },
                Err(_) => Meta::Unknown,
            };
            found.lock().unwrap_or_else(PoisonError::into_inner).insert(path, answer);
            ctx.request_repaint();
        }
    });
    asking.is_ok()
}

/// The web build has no file system to ask.
#[cfg(target_arch = "wasm32")]
fn ask(_ctx: egui::Context, _paths: Vec<String>, _found: Arc<Mutex<HashMap<String, Meta>>>) -> bool {
    false
}

/// How long ago, in words. The clock's time zone isn't known here, so the list tells ages rather
/// than dates, which could be a day out. From two days on the counts are never one, so each
/// language needs one form of "days", "weeks", "months" and "years".
fn age(lang: Language, seconds: f64) -> String {
    const DAY: f64 = 86_400.0;
    let s = if seconds.is_finite() { seconds.max(0.0) } else { 0.0 };
    let counted = |pattern: &str, n: f64| lang.tr(pattern).replace("{n}", &(n.floor() as u64).to_string());
    if s < 60.0 {
        lang.tr("Just now").to_string()
    } else if s < 3600.0 {
        counted("{n} min ago", s / 60.0)
    } else if s < DAY {
        counted("{n} h ago", s / 3600.0)
    } else if s < 2.0 * DAY {
        lang.tr("Yesterday").to_string()
    } else if s < 14.0 * DAY {
        counted("{n} days ago", s / DAY)
    } else if s < 61.0 * DAY {
        counted("{n} weeks ago", s / (7.0 * DAY))
    } else if s < 731.0 * DAY {
        counted("{n} months ago", s / (30.44 * DAY))
    } else {
        counted("{n} years ago", s / (365.25 * DAY))
    }
}

/// A large clickable row (icon, title, one-line description).
fn action_row(ui: &mut Ui, icon: Icon, title: &str, detail: &str) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let width = ui.available_width().min(CONTENT_W);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 56.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, 4.0, t.hover);
    }
    icons::paint(p, Rect::from_center_size(pos2(rect.left() + 24.0, rect.center().y), vec2(24.0, 24.0)), icon, t.text);
    p.text(pos2(rect.left() + 52.0, rect.center().y - 9.0), Align2::LEFT_CENTER, title, theme::ui_bold(13.5), t.text);
    p.text(pos2(rect.left() + 52.0, rect.center().y + 10.0), Align2::LEFT_CENTER, detail, theme::ui_font(12.0), t.text_dim);
    resp
}

/// A bordered square command button (Browse…, Print, Protect Workbook).
fn square_button(ui: &mut Ui, icon: Icon, label: &str) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(96.0, 88.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let p = ui.painter();
    p.rect_filled(rect, 6.0, if resp.hovered() { t.hover } else { t.ribbon });
    p.rect_stroke(rect, 6.0, Stroke::new(1.0, if resp.hovered() { t.accent_ink } else { t.separator }), StrokeKind::Inside);
    icons::paint(p, Rect::from_center_size(pos2(rect.center().x, rect.top() + 32.0), vec2(30.0, 30.0)), icon, t.text);
    let galley = p.layout(label.to_string(), theme::ui_font(12.0), t.text, rect.width() - 8.0);
    p.galley(pos2(rect.center().x - galley.size().x / 2.0, rect.top() + 56.0), galley, t.text);
    resp
}

// ---------------------------------------------------------------- pages

fn home(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome, clear_recent: &mut bool) {
    let lang = app.ui.language;
    // Professional start screen: brand, primary actions, familiar shortcuts.
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new("kjsheet").font(theme::ui_bold(22.0)).color(t.text));
    dim(ui, lang.tr("A local spreadsheet for remedial and operations work — no account, no ads."));
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        if square_button(ui, Icon::NewFile, lang.tr("New Workbook")).clicked() {
            app.run_or_alert("file.new", json!({}));
            out.close = true;
        }
        ui.add_space(10.0);
        if square_button(ui, Icon::OpenFolder, lang.tr("Open File")).clicked() {
            out.page = Some(Page::Open);
        }
    });
    ui.add_space(8.0);
    dim(ui, lang.tr("Ctrl+N New workbook · Ctrl+O Open · Ctrl+S Save · Ctrl+Z Undo · F2 Edit cell"));
    ui.add_space(16.0);
    section(ui, lang, "Template");
    new_tiles(app, ui, out);
    ui.add_space(22.0);
    section(ui, lang, "Recent");
    clear_recent_button(app, ui, clear_recent);
    recent_list(app, ui, bs, out, 8);
    if app.ui.recent.len() > 8 {
        ui.add_space(6.0);
        if ui.link(lang.tr("More workbooks")).clicked() {
            out.page = Some(Page::Open);
        }
    }
}

fn new_page(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome) {
    new_tiles(app, ui, out);
}

fn open_page(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome, clear_recent: &mut bool) {
    let lang = app.ui.language;
    if square_button(ui, Icon::OpenFolder, lang.tr("Browse…")).clicked() {
        let before = app.session.active().map(|d| d.uid);
        app.open_dialog("open", json!({}));
        // Desktop pickers return at once; the web picker delivers later (see `SheetApp::logic`).
        if app.session.active().map(|d| d.uid) != before {
            out.close = true;
        }
    }
    ui.add_space(22.0);
    section(ui, lang, "Recent");
    clear_recent_button(app, ui, clear_recent);
    recent_list(app, ui, bs, out, usize::MAX);
}

fn clear_recent_button(app: &mut SheetApp, ui: &mut Ui, clear_recent: &mut bool) {
    if !cfg!(target_arch = "wasm32") {
        let lang = app.ui.language;
        let clear = egui::Button::new(lang.tr("Clear recent files")).min_size(vec2(0.0, 24.0));
        if ui.add_enabled(!app.ui.recent.is_empty(), clear).clicked() {
            *clear_recent = true;
        }
    }
}

/// Review › Protect Workbook and File › Info › Protect Workbook: the protect dialog (with an
/// optional password) when the structure is open; when it's locked, the password prompt if one
/// was set, else unprotect right away.
pub fn protect_workbook(app: &mut SheetApp) {
    let (on, password) = app.session.active().map(|d| (d.wb.protected_structure, d.wb.structure_password.is_some())).unwrap_or((false, false));
    if !on {
        app.open_dialog("protectWorkbook", json!({}));
    } else if password {
        app.open_dialog("unprotectWorkbook", json!({}));
    } else {
        app.run_or_alert("review.protectWorkbook", json!({"on": false}));
    }
}

/// Shows the workbook title, path, sheet count and structure protection, plus editable document properties. Committing a changed field after it loses focus runs `file.properties`.
fn info(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage) {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let Some(d) = app.session.active() else {
        dim(ui, lang.tr("No workbook is open."));
        return;
    };
    let title = d.display_title();
    let path = d.path.clone();
    let sheets = d.wb.sheets.len();
    let protected = d.wb.protected_structure;
    let current: Vec<String> = {
        let pr = &d.wb.props;
        vec![pr.title.clone(), pr.subject.clone(), pr.author.clone(), pr.company.clone(), pr.keywords.clone(), pr.description.clone()]
    };
    ui.horizontal(|ui| {
        icons::paint(ui.painter(), Rect::from_min_size(ui.cursor().min, vec2(28.0, 28.0)), Icon::Book, t.text);
        ui.add_space(38.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(&title).font(theme::ui_bold(16.0)).color(t.text));
            match &path {
                Some(p) => dim(ui, p),
                None => dim(ui, lang.tr("Not saved yet")),
            };
        });
    });
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        if square_button(ui, Icon::Lock, lang.tr("Protect Workbook")).clicked() {
            protect_workbook(app);
        }
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(lang.tr("Protect Workbook")).font(theme::ui_bold(13.5)).color(t.text));
            let text = if protected {
                "Sheet structure is locked: sheets can't be added, moved, renamed or deleted."
            } else {
                "Lock the sheet structure so sheets can't be added, moved, renamed or deleted."
            };
            dim(ui, lang.tr(text));
        });
    });
    ui.add_space(22.0);
    section(ui, lang, "Properties");
    egui::Grid::new("backstage_props").num_columns(2).spacing(vec2(18.0, 8.0)).show(ui, |ui| {
        ui.label(RichText::new(lang.tr("Location")).color(t.text_dim));
        ui.label(path.as_deref().unwrap_or(lang.tr("Not saved yet")));
        ui.end_row();
        ui.label(RichText::new(lang.tr("Sheets")).color(t.text_dim));
        ui.label(sheets.to_string());
        ui.end_row();
        for (i, (key, label)) in PROPERTIES.iter().enumerate() {
            let (Some(draft), Some(saved)) = (bs.props.get_mut(i), current.get(i)) else { continue };
            let label = ui.label(RichText::new(lang.tr(label)).color(t.text_dim));
            let id = ui.make_persistent_id(("backstage_prop", *key));
            // Show the workbook's value unless the field is being edited (undo, another window).
            if !ui.ctx().memory(|m| m.has_focus(id)) {
                draft.clone_from(saved);
            }
            let resp = ui.add(egui::TextEdit::singleline(draft).id(id).desired_width(360.0)).labelled_by(label.id);
            if resp.lost_focus() && draft != saved {
                let mut params = serde_json::Map::new();
                params.insert((*key).to_string(), json!(draft.clone()));
                app.run_or_alert("file.properties", Json::Object(params));
            }
            ui.end_row();
        }
    });
}

/// Draws the Save As type picker and action: xlsx opens the `saveAs` dialog, other types export, and the page closes when the save/export succeeds (or a web download handles it).
fn save_as(app: &mut SheetApp, ui: &mut Ui, bs: &mut Backstage, out: &mut Outcome) {
    let lang = app.ui.language;
    dim(ui, lang.tr("Save the workbook under another name or in another folder."));
    ui.add_space(14.0);
    let fmt = bs.save_format;
    let current = SAVE_TYPES.iter().find(|(ext, _)| *ext == fmt).map_or("Excel Workbook (*.xlsx)", |(_, label)| *label);
    ui.horizontal(|ui| {
        let label = ui.label(lang.tr("Save as type"));
        egui::ComboBox::from_id_salt("backstage_save_type")
            .width(280.0)
            .selected_text(lang.tr(current))
            .show_ui(ui, |ui| {
                for (ext, label) in SAVE_TYPES {
                    if ui.selectable_label(fmt == ext, lang.tr(label)).clicked() {
                        bs.save_format = ext;
                    }
                }
            })
            .response
            .labelled_by(label.id);
    });
    ui.add_space(14.0);
    // Desktop: the system Save dialog. Web: the file downloads.
    let web = app.services.pick_save.is_none() && app.services.download.is_some();
    let label = if web { format!("{} (.{fmt})", lang.tr("Download")) } else { lang.tr("Browse…").to_string() };
    if square_button(ui, Icon::OpenFolder, &label).clicked() && app.commit_edit(0, 0, false, false) {
        if fmt == "xlsx" {
            let before = app.session.active().map(|d| (d.path.clone(), d.is_dirty()));
            app.open_dialog("saveAs", json!({"saveAs": bs.save_as_explicit}));
            let after = app.session.active().map(|d| (d.path.clone(), d.is_dirty()));
            // A question about what the save would lose shows over the sheet.
            let asking = app.dialog.as_ref().is_some_and(|d| d.name() == "saveLoss");
            if after != before || asking || app.services.pick_save.is_none() {
                out.close = true;
            }
        } else if export_as(app, fmt) {
            out.close = true;
        }
    }
    ui.add_space(18.0);
    dim(ui, lang.tr("A CSV file, web page or PDF is a copy: the workbook keeps its own file."));
}

fn export(app: &mut SheetApp, ui: &mut Ui, out: &mut Outcome) {
    let lang = app.ui.language;
    if action_row(ui, Icon::Paper, lang.tr("Create PDF"), lang.tr("Save the sheet as a PDF document that keeps its page layout.")).clicked()
        && export_as(app, "pdf")
    {
        out.close = true;
    }
    ui.add_space(14.0);
    section(ui, lang, "Change File Type");
    for (fmt, icon, title, detail) in [
        ("csv", Icon::TextColumns, "CSV (Comma delimited)", "Save the active sheet as comma-separated text."),
        ("html", Icon::Link, "Web Page (.html)", "Save the workbook as a web page."),
    ] {
        if action_row(ui, icon, lang.tr(title), lang.tr(detail)).clicked() && export_as(app, fmt) {
            out.close = true;
        }
    }
}

/// Exports the active workbook as `pdf`, `csv` or `html`: through the save picker on the desktop,
/// as a browser download on the web. Returns whether a file was written or handed over.
pub fn export_as(app: &mut SheetApp, fmt: &str) -> bool {
    if !app.commit_edit(0, 0, false, false) {
        return false;
    }
    let id = match fmt {
        "pdf" => "file.exportPdf",
        "csv" => "file.exportCsv",
        "html" => "file.exportHtml",
        _ => return false,
    };
    let title = app.session.active().map(|d| d.display_title()).unwrap_or_else(|| "Book1".into());
    let stem = std::path::Path::new(&title).file_stem().and_then(std::ffi::OsStr::to_str).unwrap_or("Book1").to_string();
    if let Some(pick) = &app.services.pick_save {
        let Some(path) = pick(&format!("{stem}.{fmt}")) else { return false };
        // The picker may suggest a workbook extension; the export writes the chosen format.
        let path = std::path::Path::new(&path).with_extension(fmt).to_string_lossy().into_owned();
        return match app.run(id, json!({"path": path})) {
            Ok(_) => true,
            Err(e) => {
                app.message = Some(("kjsheet".into(), crate::clean_error(&e)));
                false
            }
        };
    }
    if app.services.download.is_none() {
        app.message = Some(("kjsheet".into(), "Exporting needs a file picker, which this window doesn't have.".into()));
        return false;
    }
    if fmt == "pdf" {
        // Without a path the PDF comes back as bytes, which `SheetApp::run` hands to the browser.
        return match app.run(id, json!({})) {
            Ok(_) => true,
            Err(e) => {
                app.message = Some(("kjsheet".into(), crate::clean_error(&e)));
                false
            }
        };
    }
    app.store_view_state();
    match app.session.run("file.saveBytes", json!({"format": fmt})) {
        Ok(r) => {
            let bytes = r.get("base64").and_then(Json::as_str).and_then(gridcraft_engine::io::base64_decode);
            let name = r.get("name").and_then(Json::as_str).map_or_else(|| format!("{stem}.{fmt}"), str::to_string);
            match (bytes, &app.services.download) {
                (Some(b), Some(dl)) => {
                    dl(&name, &b);
                    true
                }
                _ => false,
            }
        }
        Err(e) => {
            app.message = Some(("kjsheet".into(), crate::clean_error(&e)));
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages_are_told_in_words() {
        const DAY: f64 = 86_400.0;
        for (seconds, words) in [
            (0.0, "Just now"),
            (59.9, "Just now"),
            (60.0, "1 min ago"),
            (150.0, "2 min ago"),
            (3600.0, "1 h ago"),
            (23.9 * 3600.0, "23 h ago"),
            (DAY, "Yesterday"),
            (1.99 * DAY, "Yesterday"),
            // From here on a count is never one.
            (2.0 * DAY, "2 days ago"),
            (13.9 * DAY, "13 days ago"),
            (14.0 * DAY, "2 weeks ago"),
            (60.9 * DAY, "8 weeks ago"),
            (61.0 * DAY, "2 months ago"),
            (730.9 * DAY, "24 months ago"),
            (731.0 * DAY, "2 years ago"),
            (4000.0 * DAY, "10 years ago"),
            // A clock that is behind the file's, or a number that isn't one.
            (-5.0, "Just now"),
            (f64::NAN, "Just now"),
            (f64::NEG_INFINITY, "Just now"),
            (f64::INFINITY, "Just now"),
        ] {
            assert_eq!(age(Language::En, seconds), words, "{seconds}");
        }
        assert!(age(Language::En, f64::MAX).ends_with(" years ago"));
        // Other languages put the count where their own words want it.
        for lang in Language::ALL {
            assert!(age(lang, 3.0 * DAY).contains('3'), "{lang:?}: {}", age(lang, 3.0 * DAY));
            for seconds in [10.0, 600.0, 7200.0, 1.5 * DAY, 5.0 * DAY, 30.0 * DAY, 200.0 * DAY, 2000.0 * DAY] {
                let words = age(lang, seconds);
                assert!(!words.is_empty() && !words.contains('{'), "{lang:?} {seconds}: {words}");
            }
        }
    }

    #[test]
    fn the_recent_list_learns_when_its_files_were_last_changed() {
        let dir = std::env::temp_dir().join(format!("gridcraft-recent-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let there = dir.join("There.xlsx").to_string_lossy().into_owned();
        let gone = dir.join("Gone.xlsx").to_string_lossy().into_owned();
        std::fs::write(&there, b"a file, if not a workbook").unwrap();
        let ctx = egui::Context::default();
        let recent = vec![there.clone(), gone.clone()];
        let mut files = RecentFiles::default();
        // Nothing is read while drawing: the answers arrive from a thread, in later frames.
        let mut known = HashMap::new();
        for _ in 0..2_000 {
            known = files.known(&ctx, &recent);
            if known.len() == recent.len() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(matches!(known.get(&there), Some(Meta::At { seconds, bytes }) if *seconds > 1.0e9 && *bytes > 0), "{known:?}");
        assert_eq!(known.get(&gone), Some(&Meta::Unknown));
        // The same list is not asked about twice; an empty one is never asked about.
        assert_eq!(files.known(&ctx, &recent), known);
        assert!(RecentFiles::default().known(&ctx, &[]).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recent_table_orders_pinned_first_and_filters() {
        let recent = vec!["a.xlsx".to_string(), "b.xlsx".to_string(), "c.xlsx".to_string()];
        let pinned = vec!["c.xlsx".to_string()];
        assert_eq!(recent_paths(&recent, &pinned, RecentFilter::All, 8), ["c.xlsx", "a.xlsx", "b.xlsx"]);
        assert_eq!(recent_paths(&recent, &pinned, RecentFilter::All, 2), ["c.xlsx", "a.xlsx"]);
        assert_eq!(recent_paths(&recent, &pinned, RecentFilter::Pinned, 8), ["c.xlsx"]);
        assert!(recent_paths(&recent, &[], RecentFilter::Pinned, 8).is_empty());
    }

    #[test]
    fn recent_size_and_date_read_indonesian() {
        assert_eq!(format_size(Language::Id, 512), "512 B");
        assert_eq!(format_size(Language::Id, 1536), "1,5 KB");
        assert_eq!(format_size(Language::Id, 5 * 1024 * 1024), "5,0 MB");
        assert_eq!(format_size(Language::En, 1536), "1.5 KB");
        // A December 2026 instant; the local day may shift by zone, but the
        // Indonesian shape (day, short month, year, HH.MM) always holds.
        let text = format_modified(Language::Id, 1_797_000_000.0, 1_797_000_000.0);
        assert!(text.contains(" Des 2026, ") || text.contains(" Des 2026,"), "{text}");
        assert_eq!(format_modified(Language::En, 1000.0, 1000.0), "Just now");
    }

    #[test]
    fn page_ids_round_trip_and_unknown_ids_are_refused() {
        for page in Page::ALL {
            assert_eq!(Page::parse(page.id()), Some(page));
        }
        assert_eq!(Page::parse(" SAVEAS "), Some(Page::SaveAs));
        assert_eq!(Page::parse("feedback"), None);
        assert_eq!(Page::parse(""), None);
    }

    #[test]
    fn recent_paths_split_without_touching_the_disk() {
        assert_eq!(split_path("/home/me/Budget.xlsx"), ("Budget.xlsx".into(), "/home/me".into()));
        assert_eq!(split_path("Budget.xlsx"), ("Budget.xlsx".into(), "".into()));
    }
}
