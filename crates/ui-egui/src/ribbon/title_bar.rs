use super::controls::{control_keytip, invoke, menu_focus, popup_command};
use super::{
    Color32, Icon, Rect, Sense, SheetApp, Stroke, StrokeKind, Tokens, Ui, icon_button_on_chrome, json, pos2, theme, theme_choices, vec2,
};

/// macOS draws the window into the title bar (`with_fullsize_content_view`) and AppKit paints the
/// traffic lights itself, centred in its standard 28 pt title-bar band. Moving them would take
/// AppKit calls (`unsafe`, forbidden here), so on macOS the title bar is that band: the lights sit
/// vertically centred in it, with the controls beside them (#170).
const MAC: bool = cfg!(target_os = "macos");

pub const MAC_TITLE_BAR: f32 = 28.0;

/// The traffic lights as AppKit lays them out: button diameter, centre-to-centre pitch and the
/// first button's left edge (8–10 pt depending on the macOS version; the larger value keeps the
/// gap after them from shrinking).
const MAC_LIGHT: f32 = 12.0;

const MAC_LIGHT_PITCH: f32 = 20.0;

const MAC_LIGHTS_LEFT: f32 = 10.0;

/// Where title-bar content starts on macOS: the end of the three lights plus the gap the lights
/// keep from the top of the window.
pub const MAC_CONTENT_LEFT: f32 = MAC_LIGHTS_LEFT + 2.0 * MAC_LIGHT_PITCH + MAC_LIGHT + (MAC_TITLE_BAR - MAC_LIGHT) / 2.0;

/// Leave room for the macOS traffic lights when the content extends into the title bar.
pub const TITLE_LEFT_PAD: f32 = if MAC { MAC_CONTENT_LEFT } else { 8.0 };

pub(super) const TITLE_BAR_H: f32 = if MAC { MAC_TITLE_BAR } else { 42.0 };

/// The tallest title-bar controls, smaller on macOS to keep a margin in the shorter bar.
pub(super) const TITLE_CONTROL_H: f32 = if MAC { 22.0 } else { 28.0 };

/// Draws the title bar on the dark ink chrome: logo + name, Quick Access Toolbar,
/// file name with its kunyit unsaved dot, the centred command-search pill,
/// AutoSave switch, Save, the kunyit Ganti Jendela pill standing on its own at
/// the top right and (frameless) window controls.
pub fn title_bar(app: &mut SheetApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let ch = TITLE_CONTROL_H;
    egui::Panel::top("title_bar").exact_size(TITLE_BAR_H).frame(egui::Frame::NONE.fill(t.chrome)).show(ui, |ui| {
        let rect = ui.max_rect();
        let wide = rect.width() >= 1280.0;
        // Dragging the empty title area moves the window.
        let bg = ui.interact(rect, ui.scope_id().with("drag_title"), Sense::click_and_drag());
        if bg.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if bg.double_clicked() {
            let max = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
        }
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.add_space(if MAC { TITLE_LEFT_PAD } else { 12.0 });
            let (logo, logo_resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            theme::logo(ui.painter(), logo);
            logo_resp.on_hover_text("kjsheet");
            if wide && !MAC {
                ui.add_space(6.0);
                ui.label(egui::RichText::new("kjsheet").font(theme::ui_bold(13.5)).color(t.on_chrome));
            }
            ui.add_space(8.0);
            // Quick Access Toolbar: Home, Save, Undo, Redo, Print, customize dropdown.
            let __k = icon_button_on_chrome(ui, Icon::Home, "Home", vec2(26.0, ch), true);
            control_keytip(app, ui, &__k, "start");
            if __k.clicked() {
                app.open_dialog("start", json!({}));
            }
            if icon_button_on_chrome(ui, Icon::Save, "Save", vec2(26.0, ch), true).clicked()
                && app.commit_edit(0, 0, false, false)
            {
                app.run_or_alert("file.save", json!({}));
            }
            let can_undo = gridcraft_engine::cmd::can_undo(&app.session).is_ok();
            let can_redo = gridcraft_engine::cmd::can_redo(&app.session).is_ok();
            let undo = icon_button_on_chrome(ui, Icon::Undo, "Undo", vec2(26.0, ch), can_undo);
            undo.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, can_undo, "Undo"));
            if undo.clicked() && can_undo {
                app.run_or_alert("edit.undo", json!({}));
            }
            let undo_list = icon_button_on_chrome(ui, Icon::Chevron, "Undo list", vec2(14.0, ch), can_undo);
            egui::Popup::menu(&undo_list).show(|ui| {
                let labels: Vec<String> = if can_undo {
                    app.session.active().map(|d| d.undo.iter().rev().take(20).map(|e| e.label.clone()).collect()).unwrap_or_default()
                } else {
                    Vec::new()
                };
                if labels.is_empty() {
                    ui.label("Can't Undo");
                }
                for (i, l) in labels.iter().enumerate() {
                    if ui.button(format!("Undo {l}")).clicked() {
                        app.run_or_alert("edit.undo", json!({"steps": i + 1}));
                    }
                }
            });
            let redo = icon_button_on_chrome(ui, Icon::Redo, "Redo", vec2(26.0, ch), can_redo);
            redo.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, can_redo, "Redo"));
            if redo.clicked() && can_redo {
                app.run_or_alert("edit.redo", json!({}));
            }
            if icon_button_on_chrome(ui, Icon::Print, "Print…", vec2(26.0, ch), true).clicked() {
                app.print_now(json!({}));
            }
            let more = icon_button_on_chrome(ui, Icon::Chevron, "More commands", vec2(18.0, ch), true);
            egui::Popup::menu(&more).show(|ui| {
                let lang = app.ui.language;
                for (label, id) in [
                    ("New Workbook", "file.new"),
                    ("Open…", "file.open"),
                    ("Save As…", "file.saveAs"),
                    ("Sort A to Z", "data.sortAscending"),
                    ("Calculate Now", "formulas.calculateNow"),
                ] {
                    if ui.button(lang.tr(label)).clicked() {
                        app.run_or_alert(id, json!({}));
                    }
                }
                if ui.button(lang.tr("Comments")).clicked() {
                    app.open_dialog("comments", json!({}));
                }
                ui.separator();
                theme_choices(app, ui);
            });
            // File name with the kunyit unsaved dot, truncated to its room.
            ui.add_space(10.0);
            let title = app.session.active().map(|d| d.display_title()).unwrap_or_default();
            let dirty = app.session.active().is_some_and(|d| d.is_dirty());
            let name_max = if wide { 240.0 } else { 130.0 };
            let (galley, _) = title_galleys(ui.painter(), &title, false, name_max, t.on_chrome);
            let name_w = galley.size().x;
            let (name_rect, name_resp) = ui.allocate_exact_size(vec2(name_w + if dirty { 14.0 } else { 0.0 }, ch), Sense::hover());
            ui.painter().galley(pos2(name_rect.left(), name_rect.center().y - galley.size().y / 2.0), galley, t.on_chrome);
            if dirty {
                ui.painter().circle_filled(pos2(name_rect.left() + name_w + 8.0, name_rect.center().y), 3.5, t.brand);
            }
            let tip = if dirty {
                format!("{title} — {}", app.ui.language.tr("Unsaved changes"))
            } else {
                title.clone()
            };
            name_resp.on_hover_text(tip);
            let left_end = ui.min_rect().right();
            let right = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if app.window_controls {
                    ui.add_space(3.0 * CONTROL_W - 6.0);
                }
                ui.add_space(2.0);
                // Ganti Jendela stands alone at the top right, just before the
                // window controls: always visible, no tab to open first.
                // The label stays down to 1150px (the search pill gives up its
                // room first), so it is whole at 1280/1600/1920.
                switch_windows_button(app, ui, &t, ch, rect.width() < 1150.0);
                let share = save_pill(app, ui, &t, ch);
                egui::Popup::menu(&share).show(|ui| {
                    if ui.button(app.ui.language.tr("Export as PDF…")).clicked() {
                        app.run_or_alert("file.exportPdf", json!({}));
                    }
                    for (label, fmt) in
                        [("Save a Copy as Excel Workbook (.xlsx)…", "xlsx"), ("Export as CSV…", "csv"), ("Export as Web Page (.html)…", "html")]
                    {
                        if ui.button(app.ui.language.tr(label)).clicked() {
                            app.open_dialog("saveCopy", json!({"format": fmt}));
                        }
                    }
                });
                // AutoSave switch, left of Save, divided from it.
                let on = app.ui.autosave;
                if wide {
                    ui.label(
                        egui::RichText::new(app.ui.language.tr(if on { "On" } else { "Off" }))
                            .font(theme::ui_font(11.5))
                            .color(t.on_chrome_muted),
                    );
                }
                let (r, resp) = ui.allocate_exact_size(vec2(28.0, 16.0), Sense::click());
                ui.painter().rect_filled(
                    r,
                    8.0,
                    if on { t.brand } else { Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 40) },
                );
                let knob = if on { pos2(r.right() - 8.0, r.center().y) } else { pos2(r.left() + 8.0, r.center().y) };
                ui.painter().circle_filled(knob, 6.0, if on { t.on_brand } else { Color32::WHITE });
                resp.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, app.ui.language.tr("AutoSave"))
                });
                if resp
                    .on_hover_text(app.ui.language.tr("AutoSave: save after every change (workbooks saved to a file)"))
                    .clicked()
                {
                    app.toggle_autosave();
                }
                if wide {
                    ui.label(
                        egui::RichText::new(app.ui.language.tr("AutoSave")).font(theme::ui_font(11.5)).color(t.on_chrome_muted),
                    );
                }
                ui.min_rect().left()
            });
            // Centred command-search pill in the room between the two groups;
            // a plain search button when the window is too narrow for the pill.
            let room = right.inner - left_end - 24.0;
            if room >= 170.0 {
                let w = room.min(420.0);
                let pill = Rect::from_center_size(rect.center(), vec2(w, 28.0));
                let resp = ui.interact(pill, ui.scope_id().with("command_search_pill"), Sense::click());
                ui.painter().rect_filled(pill, 14.0, t.chrome2);
                if resp.hovered() || resp.has_focus() {
                    ui.painter().rect_stroke(pill, 14.0, Stroke::new(1.0, t.on_chrome_muted), StrokeKind::Inside);
                }
                super::icons::paint(
                    ui.painter(),
                    Rect::from_center_size(pos2(pill.left() + 18.0, pill.center().y), vec2(14.0, 14.0)),
                    Icon::Search,
                    t.on_chrome_muted,
                );
                let label = format!("{}…", app.ui.language.tr("Search commands"));
                ui.painter().text(
                    pos2(pill.left() + 30.0, pill.center().y),
                    egui::Align2::LEFT_CENTER,
                    &label,
                    theme::ui_font(12.5),
                    t.on_chrome_muted,
                );
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, app.ui.language.tr("Search commands")));
                control_keytip(app, ui, &resp, "commandSearch");
                if resp.clicked() {
                    app.open_dialog("commandSearch", json!({}));
                }
            } else if room >= 34.0 {
                let at = Rect::from_center_size(rect.center(), vec2(28.0, ch));
                let resp = ui.interact(at, ui.scope_id().with("command_search_icon"), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(at, 6.0, t.chrome2);
                }
                super::icons::paint(ui.painter(), Rect::from_center_size(at.center(), vec2(16.0, 16.0)), Icon::Search, t.on_chrome_muted);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, app.ui.language.tr("Search commands")));
                if resp.clicked() {
                    app.open_dialog("commandSearch", json!({}));
                }
            }
        });
    });
}

/// One row of the Ganti Jendela list: the text drawn (a check on the active
/// window, a kunyit-style dot plus "Belum tersimpan" on an unsaved one) and
/// the name a screen reader hears, which spells both markers out in words.
fn window_row_text(lang: crate::i18n::Language, w: &crate::OpenWindow) -> (String, String) {
    let mut visual = format!("{} {}", if w.active { "✓" } else { "  " }, w.title);
    let mut accessible = w.title.clone();
    if w.active {
        accessible.push_str(&format!(" ({})", lang.tr("Active")));
    }
    if w.dirty {
        visual.push_str(&format!("  • {}", lang.tr("Unsaved")));
        accessible.push_str(&format!(" ({})", lang.tr("Unsaved")));
    }
    (visual, accessible)
}

/// Ganti Jendela: the kunyit pill at the top right of the title bar, before
/// the window controls. It opens the list of open documents/windows — the
/// active one checked, unsaved ones marked — and choosing one brings it
/// forward through the existing multi-document command (no new OS window).
/// Below 1150px the label drops and the icon plus chevron carry it, with the
/// full name still on the tooltip and in the accessibility tree.
fn switch_windows_button(app: &mut SheetApp, ui: &mut Ui, t: &Tokens, height: f32, compact: bool) {
    let lang = app.ui.language;
    let label = lang.tr("Switch Windows");
    let tw = if compact { 0.0 } else { ui.painter().layout_no_wrap(label.to_string(), theme::ui_bold(12.5), t.text).size().x };
    let width = if compact { 44.0 } else { 30.0 + tw + 20.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let radius = height / 2.0;
    let fill = if resp.hovered() || resp.is_pointer_button_down_on() { t.brand_dark } else { t.brand };
    ui.painter().rect_filled(rect, radius, fill);
    super::icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), vec2(17.0, 17.0)),
        Icon::SwitchWindow,
        t.on_brand,
    );
    if !compact {
        ui.painter().text(pos2(rect.left() + 28.0, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::ui_bold(12.5), t.on_brand);
    }
    // Chevron: this opens the list.
    let c = pos2(rect.right() - 11.0, rect.center().y);
    let stroke = Stroke::new(1.4, t.on_brand);
    ui.painter().line_segment([pos2(c.x - 3.5, c.y - 1.5), pos2(c.x, c.y + 2.0)], stroke);
    ui.painter().line_segment([pos2(c.x, c.y + 2.0), pos2(c.x + 3.5, c.y - 1.5)], stroke);
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.shrink(1.0), radius, Stroke::new(2.0, t.on_brand), StrokeKind::Inside);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    control_keytip(app, ui, &resp, "view.switchWindows");
    let resp = resp.on_hover_text(label);
    // A key tip or the command search asks for the list without a click.
    let forced = std::mem::take(&mut app.open_switch_windows) | invoke(app, "view.switchWindows");
    egui::Popup::menu(&resp)
        .align(egui::RectAlign::BOTTOM_END)
        .align_alternatives(&[egui::RectAlign::BOTTOM_START])
        .open_memory(popup_command(forced, resp.clicked()))
        .show(|ui| {
            ui.set_min_width(280.0);
            ui.set_max_width(360.0);
            let windows = app.open_windows();
            if windows.is_empty() {
                ui.label(lang.tr("No workbook is open."));
            }
            let mut buttons = Vec::new();
            for w in &windows {
                let (visual, accessible) = window_row_text(lang, w);
                let visual = theme::available_text(ui, &visual);
                let row = ui.add(egui::Button::selectable(w.active, visual).min_size(vec2(264.0, 26.0)));
                row.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, w.active, &accessible));
                if row.clicked() {
                    app.run_or_alert("view.switchWindows", json!({"window": w.window}));
                    ui.close();
                }
                buttons.push(row);
            }
            menu_focus(app, ui, &buttons);
        });
}

/// The header Save button: an outlined chrome button.
fn save_pill(app: &SheetApp, ui: &mut Ui, t: &Tokens, height: f32) -> egui::Response {
    let label = app.ui.language.tr("Save");
    let tw = ui.painter().layout_no_wrap(label.to_string(), theme::ui_bold(12.5), t.text).size().x;
    let (r, resp) = ui.allocate_exact_size(vec2(24.0 + tw + 16.0, height), Sense::click());
    let pill = r.shrink2(vec2(0.5, 0.5));
    if resp.hovered() || resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(pill, 6.0, t.chrome2);
    }
    ui.painter().rect_stroke(
        pill,
        6.0,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 41)),
        StrokeKind::Inside,
    );
    if resp.has_focus() {
        ui.painter().rect_stroke(pill, 6.0, Stroke::new(1.5, t.brand), StrokeKind::Inside);
    }
    super::icons::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 15.0, r.center().y), vec2(15.0, 15.0)), Icon::Save, t.on_chrome);
    ui.painter().text(pos2(r.left() + 26.0, r.center().y), egui::Align2::LEFT_CENTER, label, theme::ui_bold(12.5), t.on_chrome);
    super::icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(r.right() - 9.0, r.center().y + 1.0), vec2(10.0, 10.0)),
        Icon::Chevron,
        t.on_chrome_muted,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    resp.on_hover_text(app.ui.language.tr("Save locally or export a copy (no cloud sharing)"))
}

/// Lay out the title truncated to fit `max_w` together with the unsaved marker (when `dirty`).
fn title_galleys(
    painter: &egui::Painter,
    title: &str,
    dirty: bool,
    max_w: f32,
    color: Color32,
) -> (std::sync::Arc<egui::Galley>, Option<std::sync::Arc<egui::Galley>>) {
    let font = theme::ui_bold(13.0);
    let dot = dirty.then(|| painter.layout_no_wrap(" •".to_string(), font.clone(), color));
    let dot_w = dot.as_ref().map_or(0.0, |g| g.size().x);
    let mut job = egui::text::LayoutJob::simple_singleline(title.to_string(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width((max_w - dot_w).max(0.0));
    (painter.layout_job(job), dot)
}

/// Width of one window-control button on the title bar.
pub const CONTROL_W: f32 = 46.0;
const CONTROL_TITLE_H: f32 = 42.0;
const RESIZE_BAND: f32 = 5.0;

/// Draw application controls and edge resizing for frameless windows.
pub fn window_frame(app: &mut SheetApp, ctx: &egui::Context) {
    if !app.window_controls {
        return;
    }
    let (maximized, fullscreen) = ctx.input(|i| (i.viewport().maximized.unwrap_or(false), i.viewport().fullscreen.unwrap_or(false)));
    if fullscreen {
        return;
    }
    let t = Tokens::get(ctx);
    let screen = ctx.content_rect();
    let controls = egui::Rect::from_min_size(egui::pos2(screen.max.x - 3.0 * CONTROL_W, screen.min.y), egui::vec2(3.0 * CONTROL_W, CONTROL_TITLE_H));
    egui::Area::new(egui::Id::unique("gc_window_controls")).order(egui::Order::Foreground).fixed_pos(controls.min).show(ctx, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
        ui.horizontal(|ui| {
            for kind in ["minimize", "maximize", "close"] {
                let (r, resp) = ui.allocate_exact_size(egui::vec2(CONTROL_W, CONTROL_TITLE_H), egui::Sense::click());
                let label = app.ui.language.tr(match kind {
                    "minimize" => "Minimize",
                    "maximize" if maximized => "Restore Down",
                    "maximize" => "Maximize",
                    _ => "Close",
                });
                let hot = resp.hovered() || resp.is_pointer_button_down_on();
                if hot {
                    ui.painter().rect_filled(
                        r,
                        0.0,
                        if kind == "close" {
                            egui::Color32::from_rgb(0xC0, 0x45, 0x2B)
                        } else {
                            t.chrome2
                        },
                    );
                }
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                let m = r.center();
                let stroke = egui::Stroke::new(1.0, if kind == "close" && hot { egui::Color32::WHITE } else if hot { t.on_chrome } else { t.on_chrome_muted });
                match kind {
                    "minimize" => {
                        ui.painter().line_segment([egui::pos2(m.x - 5.0, m.y), egui::pos2(m.x + 5.0, m.y)], stroke);
                    }
                    "maximize" if maximized => {
                        let front = egui::Rect::from_min_size(egui::pos2(m.x - 5.0, m.y - 3.0), egui::vec2(8.0, 8.0));
                        ui.painter().rect_stroke(front, 0.0, stroke, egui::StrokeKind::Inside);
                        ui.painter().line_segment([egui::pos2(m.x - 3.0, m.y - 5.0), egui::pos2(m.x + 5.0, m.y - 5.0)], stroke);
                        ui.painter().line_segment([egui::pos2(m.x + 5.0, m.y - 5.0), egui::pos2(m.x + 5.0, m.y + 3.0)], stroke);
                    }
                    "maximize" => {
                        ui.painter().rect_stroke(r.shrink(15.0), 0.0, stroke, egui::StrokeKind::Inside);
                    }
                    _ => {
                        ui.painter().line_segment([m - egui::vec2(5.0, 5.0), m + egui::vec2(5.0, 5.0)], stroke);
                        ui.painter().line_segment([m + egui::vec2(5.0, -5.0), m - egui::vec2(5.0, -5.0)], stroke);
                    }
                }
                if resp.on_hover_text(label).clicked() {
                    match kind {
                        "minimize" => app.run_or_alert("ui.window.minimize", json!({})),
                        "maximize" => app.run_or_alert("ui.window.maximize", json!({"on": !maximized})),
                        "close" => app.run_or_alert("ui.window.close", json!({})),
                        _ => {}
                    }
                }
            }
        });
    });
    if maximized {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let l = pos.x <= screen.min.x + RESIZE_BAND;
    let r = pos.x >= screen.max.x - RESIZE_BAND;
    let top = pos.y <= screen.min.y + RESIZE_BAND;
    let b = pos.y >= screen.max.y - RESIZE_BAND;
    let dir = match (l, r, top, b) {
        (true, false, true, false) => Some(egui::viewport::ResizeDirection::NorthWest),
        (false, true, true, false) => Some(egui::viewport::ResizeDirection::NorthEast),
        (true, false, false, true) => Some(egui::viewport::ResizeDirection::SouthWest),
        (false, true, false, true) => Some(egui::viewport::ResizeDirection::SouthEast),
        (true, false, _, _) => Some(egui::viewport::ResizeDirection::West),
        (false, true, _, _) => Some(egui::viewport::ResizeDirection::East),
        (_, _, true, false) => Some(egui::viewport::ResizeDirection::North),
        (_, _, false, true) => Some(egui::viewport::ResizeDirection::South),
        _ => None,
    };
    if let Some(dir) = dir
        && ctx.input(|i| i.pointer.primary_pressed())
        && !controls.contains(pos)
    {
        let direction = match dir {
            egui::ResizeDirection::North => "north",
            egui::ResizeDirection::South => "south",
            egui::ResizeDirection::East => "east",
            egui::ResizeDirection::West => "west",
            egui::ResizeDirection::NorthEast => "northeast",
            egui::ResizeDirection::NorthWest => "northwest",
            egui::ResizeDirection::SouthEast => "southeast",
            egui::ResizeDirection::SouthWest => "southwest",
        };
        app.run_or_alert("ui.window.beginResize", json!({"direction": direction}));
    }
    app.flush_viewport_commands(ctx);
}

#[cfg(test)]
mod title_bar_tests {
    use super::*;

    #[test]
    fn mac_title_bar_centres_and_clears_the_traffic_lights() {
        // The lights are centred in the bar, and content keeps the same gap after them.
        let margin = (MAC_TITLE_BAR - MAC_LIGHT) / 2.0;
        let lights_end = MAC_LIGHTS_LEFT + 2.0 * MAC_LIGHT_PITCH + MAC_LIGHT;
        assert_eq!(MAC_CONTENT_LEFT - lights_end, margin);
    }

    /// Lay out a title in a real egui frame, checking baselines and returning (text, width, dot width).
    fn layout_title(title: &str, dirty: bool, max_w: f32) -> (String, f32, f32) {
        let ctx = egui::Context::default();
        ctx.set_fonts(theme::font_definitions());
        let mut out = (String::new(), 0.0, 0.0);
        let mut frame = ctx.run_ui(egui::RawInput::default(), |ui| {
            let (galley, dot) = title_galleys(ui.painter(), title, dirty, max_w, Color32::WHITE);
            for row in &galley.rows {
                if let Some(first) = row.glyphs.first() {
                    assert!(row.glyphs.iter().all(|glyph| (glyph.pos.y - first.pos.y).abs() < 0.01), "title glyphs share a baseline: {title:?}");
                }
            }
            // The glyphs actually drawn: `galley.text()` is the untruncated source.
            let shown = galley.rows.iter().flat_map(|r| r.glyphs.iter().map(|g| g.chr)).collect();
            out = (shown, galley.size().x, dot.map_or(0.0, |d| d.size().x));
        });
        frame.textures_delta.clear(); // nothing consumes the atlas in a headless test
        out
    }

    #[test]
    fn long_title_is_truncated_with_an_ellipsis() {
        let long = format!("资产清单2026第4季度-{}-中文 (1).xlsx", "3FMyNTYg2gDaANiAAACq20AAAAQMBqug".repeat(4));
        let (text, w, _) = layout_title(&long, false, 300.0);
        assert!(text.ends_with('…'), "truncated title ends with an ellipsis: {text:?}");
        assert!(text.chars().count() < long.chars().count());
        assert!(w <= 300.0, "title stays within its room: {w}");
    }

    #[test]
    fn short_title_is_left_whole() {
        let (text, _, _) = layout_title("Book1.xlsx", false, 300.0);
        assert_eq!(text, "Book1.xlsx");
    }

    #[test]
    fn unsaved_dot_survives_truncation() {
        let long = "a very long workbook name ".repeat(20);
        let (text, w, dot_w) = layout_title(&long, true, 200.0);
        assert!(dot_w > 0.0, "the unsaved marker is laid out");
        assert!(text.ends_with('…'));
        assert!(w + dot_w <= 200.0, "title and marker fit together: {}", w + dot_w);
    }

    #[test]
    fn no_room_draws_nothing_but_does_not_crash() {
        let (_, w, _) = layout_title("Book1.xlsx", true, 0.0);
        assert!(w <= 20.0, "a zero-width slot leaves at most the ellipsis: {w}");
    }

    /// An Indonesian app whose Book1 has unsaved changes and Book2 is active.
    fn app_with_two_books() -> SheetApp {
        let mut session = gridcraft_engine::Session::new();
        session.new_workbook();
        session.execute("cell.set", json!({"cell": "A1", "input": "contoh"})).expect("edit Book1");
        session.execute("file.new", json!({})).expect("Book2");
        let mut app = SheetApp::new(session, Default::default());
        app.ui.language = crate::i18n::Language::Id;
        app.window_controls = true;
        app
    }

    fn title_harness(app: SheetApp, width: f32) -> egui_kittest::Harness<'static, SheetApp> {
        egui_kittest::Harness::builder().with_size(vec2(width, 200.0)).build_ui_state(
            |ui, app: &mut SheetApp| {
                ui.ctx().set_fonts(theme::pinned_font_definitions());
                crate::i18n::set_current(ui.ctx(), app.ui.language);
                title_bar(app, ui);
            },
            app,
        )
    }

    #[test]
    fn ganti_jendela_lists_open_documents_with_markers_and_switches() {
        use egui_kittest::kittest::Queryable;
        let mut h = title_harness(app_with_two_books(), 1600.0);
        h.run_steps(3);
        // The button stands in the title bar itself; no tab needs opening.
        h.get_by_label("Ganti Jendela").click();
        h.run_steps(3);
        h.get_by_label("Book2 (Aktif)");
        h.get_by_label("Book1 (Belum tersimpan)").click();
        h.run_steps(3);
        let windows = h.state().open_windows();
        assert_eq!(windows.len(), 2);
        assert!(windows[0].active && windows[0].dirty, "Book1 is now active and still unsaved: {windows:?}");
        assert!(!windows[1].active, "Book2 gave up the active marker: {windows:?}");
        assert_eq!(h.state().session.active().map(|d| d.display_title()).as_deref(), Some("Book1"));
    }

    #[test]
    fn ganti_jendela_command_opens_the_header_list_without_changing_tab() {
        use egui_kittest::kittest::Queryable;
        let mut session = gridcraft_engine::Session::new();
        session.new_workbook();
        let mut app = SheetApp::new(session, Default::default());
        app.ui.language = crate::i18n::Language::Id;
        app.ui.ribbon_tab = "Home".into();
        // Menu-style (key tip / command search): one document still lists sensibly.
        app.run_or_alert("view.switchWindows", json!({}));
        assert_eq!(app.ui.ribbon_tab, "Home", "the list no longer drags the user to the View tab");
        let mut h = title_harness(app, 1280.0);
        h.run_steps(3);
        h.get_by_label("Book1 (Aktif)");
    }

    #[test]
    fn window_row_text_spells_out_active_and_unsaved() {
        let lang = crate::i18n::Language::Id;
        let w = crate::OpenWindow { window: 1, doc: 1, title: "Laporan.xlsx".into(), dirty: true, active: true };
        let (visual, accessible) = window_row_text(lang, &w);
        assert!(visual.starts_with('✓') && visual.contains("Laporan.xlsx") && visual.contains("Belum tersimpan"), "{visual}");
        assert_eq!(accessible, "Laporan.xlsx (Aktif) (Belum tersimpan)");
        let clean = crate::OpenWindow { dirty: false, active: false, ..w };
        assert_eq!(window_row_text(lang, &clean).1, "Laporan.xlsx");
    }
}
