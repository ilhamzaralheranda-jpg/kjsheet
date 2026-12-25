//! The design's left rail (52px) and right Inspector (300px).
//!
//! Every rail button runs a real command or toggles a real panel — no dead
//! buttons. The Inspector summarises the actual selection (range, numeric
//! statistics, a mini bar view of its first numeric values, and the active
//! cell's properties); its scan is capped and cached per (document, revision,
//! sheet, ranges) so it never walks a huge selection per frame. Both hide on
//! windows narrower than 1280px so the grid is never squeezed; the Inspector
//! is closed by default and its open state is remembered in preferences.

use egui::{Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;

use gridcraft_engine::core::Value;

use crate::SheetApp;
use crate::icons::{self, Icon};
use crate::theme::{self, Tokens};

/// Below this window width the rail and Inspector stay out of the grid's way.
const MIN_WIDTH: f32 = 1280.0;
/// Most cells the Inspector statistics scan reads.
const SCAN_CAP: usize = 200_000;

fn wide_enough(ui: &Ui) -> bool {
    ui.ctx().content_rect().width() >= MIN_WIDTH
}

/// The 52px sunken rail: Select / Table / Filter / Chart / Comments / History,
/// then Inspector and Settings at the bottom.
pub fn rail(app: &mut SheetApp, ui: &mut Ui) {
    if !wide_enough(ui) {
        return;
    }
    let t = Tokens::get(ui.ctx());
    egui::Panel::left("rail")
        .exact_size(52.0)
        .frame(egui::Frame::NONE.fill(t.sunken))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            ui.painter().line_segment(
                [pos2(rect.right() - 0.5, rect.top()), pos2(rect.right() - 0.5, rect.bottom())],
                Stroke::new(1.0, t.separator),
            );
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                ui.spacing_mut().item_spacing.y = 4.0;
                let selecting = app.grid.pane.is_none() && !app.session.comments_pane;
                if rail_button(app, ui, Icon::Cursor, "Select", selecting) {
                    app.grid.pane = None;
                    if app.session.comments_pane {
                        app.run_or_alert("review.showComments", json!({"on": false}));
                    }
                }
                if rail_button(app, ui, Icon::Table, "Table", false) {
                    app.run_or_alert("insert.table", json!({}));
                }
                let filtering = app.session.active().and_then(|d| d.wb.active()).is_some_and(|sh| sh.autofilter.is_some());
                if rail_button(app, ui, Icon::Filter, "Filter", filtering) {
                    app.run_or_alert("data.filter", json!({}));
                }
                if rail_button(app, ui, Icon::Chart, "Chart", false) {
                    app.run_or_alert("insert.chart", json!({"type": "column"}));
                }
                let comments = app.session.comments_pane;
                if rail_button(app, ui, Icon::Comment, "Comments", comments) {
                    app.run_or_alert("review.showComments", json!({"on": !comments}));
                }
                if rail_button(app, ui, Icon::History, "History", false) {
                    app.open_dialog("journal", json!({}));
                }
                // Push Inspector + Settings to the bottom.
                let used = 8.0 + 6.0 * 42.0;
                let gap = (rect.height() - used - 2.0 * 42.0 - 8.0).max(8.0);
                ui.add_space(gap);
                let open = app.ui.inspector_open;
                if rail_button(app, ui, Icon::PanelRight, "Inspector", open) {
                    app.ui.inspector_open = !open;
                }
                if rail_button(app, ui, Icon::Settings, "Settings", false) {
                    app.open_backstage(crate::backstage::Page::Options);
                }
            });
        });
}

fn rail_button(app: &SheetApp, ui: &mut Ui, icon: Icon, label: &str, on: bool) -> bool {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::click());
    if on {
        ui.painter().rect_filled(rect, 9.0, t.sel_fill);
        let bar = Rect::from_min_max(pos2(rect.left() - 7.0, rect.top() + 9.0), pos2(rect.left() - 4.0, rect.bottom() - 9.0));
        ui.painter().rect_filled(bar, 1.5, t.brand);
    } else if resp.hovered() || resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 9.0, t.hover);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.shrink(1.0), 9.0, Stroke::new(1.5, t.focus_ring), StrokeKind::Inside);
    }
    let color = if on { t.text_strong } else if resp.hovered() { t.text } else { t.text_dim };
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(20.0, 20.0)), icon, color);
    let name = app.ui.language.tr(label);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    resp.on_hover_text(name).clicked()
}

/// Selection statistics, cached between frames.
#[derive(Clone, Debug, Default)]
struct Stats {
    cells: usize,
    numeric: usize,
    sum: f64,
    min: f64,
    max: f64,
    bars: Vec<f64>,
    capped: bool,
}

fn stats(app: &SheetApp, ctx: &egui::Context) -> Option<Stats> {
    let d = app.session.active()?;
    let sh = d.wb.active()?;
    let key = (d.uid, d.revision, d.wb.active_sheet(), d.selection.ranges.clone());
    let id = egui::Id::unique("inspector.stats");
    if let Some((kept, stats)) = ctx.data(|m| m.get_temp::<((u64, u64, usize, Vec<gridcraft_engine::core::RangeRef>), Stats)>(id))
        && kept == key
    {
        return Some(stats);
    }
    let mut stats = Stats { min: f64::INFINITY, max: f64::NEG_INFINITY, ..Default::default() };
    'scan: for range in &d.selection.ranges {
        for row in range.start.row..=range.end.row {
            for col in range.start.col..=range.end.col {
                if stats.cells >= SCAN_CAP {
                    stats.capped = true;
                    break 'scan;
                }
                stats.cells += 1;
                if let Value::Number(n) = sh.value(gridcraft_engine::core::CellRef::new(row, col))
                    && n.is_finite()
                {
                    stats.numeric += 1;
                    stats.sum += n;
                    stats.min = stats.min.min(n);
                    stats.max = stats.max.max(n);
                    if stats.bars.len() < 24 {
                        stats.bars.push(n);
                    }
                }
            }
        }
    }
    ctx.data_mut(|m| m.insert_temp(id, (key, stats.clone())));
    Some(stats)
}

/// The 300px Inspector: selection summary, statistics, mini bars, properties.
pub fn panel(app: &mut SheetApp, ui: &mut Ui) {
    if !app.ui.inspector_open || !wide_enough(ui) {
        return;
    }
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let max = (ui.available_width() / 2.0).max(300.0);
    egui::Panel::right("inspector_panel")
        .default_size(300.0)
        .max_size(max)
        .resizable(true)
        .frame(egui::Frame::NONE.fill(t.sunken).inner_margin(10))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            ui.painter().line_segment(
                [pos2(rect.left() + 0.5, rect.top()), pos2(rect.left() + 0.5, rect.bottom())],
                Stroke::new(1.0, t.separator),
            );
            // Header.
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                let (icon_rect, _) = ui.allocate_exact_size(vec2(16.0, 38.0), Sense::hover());
                icons::paint(ui.painter(), Rect::from_center_size(icon_rect.center(), vec2(16.0, 16.0)), Icon::PanelRight, t.accent_ink);
                ui.label(egui::RichText::new(lang.tr("Inspector")).font(theme::ui_bold(12.5)).color(t.text_strong));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(8.0);
                    if crate::widgets::icon_button(ui, Icon::Close, t.text_dim, "Close inspector", vec2(24.0, 24.0)).clicked() {
                        app.ui.inspector_open = false;
                    }
                });
            });
            ui.painter().line_segment(
                [pos2(rect.left(), rect.top() + 38.0), pos2(rect.right(), rect.top() + 38.0)],
                Stroke::new(1.0, t.separator),
            );
            let Some(d) = app.session.active() else { return };
            let Some(sh) = d.wb.active() else { return };
            let stats = stats(app, ui.ctx()).unwrap_or_default();
            let active = d.selection.active;
            let style = d.wb.styles.get(sh.style_id(active)).clone();
            let code = style.num_fmt.as_str().to_string();
            let fmt = |v: f64| {
                let kind = gridcraft_engine::numfmt::NumberFormat::parse_cached(&code).kind();
                let use_code = matches!(
                    kind,
                    gridcraft_engine::numfmt::FormatKind::Currency
                        | gridcraft_engine::numfmt::FormatKind::Accounting
                        | gridcraft_engine::numfmt::FormatKind::Number
                        | gridcraft_engine::numfmt::FormatKind::Percentage
                );
                gridcraft_engine::display::format(&Value::Number(v), if use_code { &code } else { "General" }, &d.wb).text
            };
            let ranges: Vec<String> = d.selection.ranges.iter().take(4).map(|r| r.a1()).collect();
            let range_text = if d.selection.ranges.len() > 4 {
                format!("{} +{}", ranges.join(", "), d.selection.ranges.len() - 4)
            } else {
                ranges.join(", ")
            };
            let bounds = d.selection.bounds();
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(10.0);
                card(ui, &t, |ui| {
                    card_title(ui, &t, lang.tr("Summary"));
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(&range_text)
                                .font(egui::FontId::new(15.0, egui::FontFamily::Name(theme::MONO.into())))
                                .color(t.text_strong),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "{} {} × {} {}",
                                bounds.height(),
                                lang.tr("rows"),
                                bounds.width(),
                                lang.tr("columns")
                            ))
                            .font(theme::ui_font(11.5))
                            .color(t.text_dim),
                        );
                    });
                    if stats.capped {
                        ui.label(
                            egui::RichText::new(lang.tr("Statistics cover the first part of this selection."))
                                .font(theme::ui_font(11.5))
                                .color(t.danger),
                        );
                    }
                    ui.add_space(8.0);
                    let mono = egui::FontId::new(13.5, egui::FontFamily::Name(theme::MONO.into()));
                    let dash = "—".to_string();
                    let cells: [(&str, String, bool); 4] = [
                        ("Sum", if stats.numeric > 0 { fmt(stats.sum) } else { dash.clone() }, true),
                        ("Average", if stats.numeric > 0 { fmt(stats.sum / stats.numeric as f64) } else { dash.clone() }, false),
                        ("Minimum", if stats.numeric > 0 { fmt(stats.min) } else { dash.clone() }, false),
                        ("Maximum", if stats.numeric > 0 { fmt(stats.max) } else { dash }, false),
                    ];
                    egui::Grid::new("inspector_stats").num_columns(2).spacing(vec2(8.0, 8.0)).show(ui, |ui| {
                        for (i, (label, value, hl)) in cells.iter().enumerate() {
                            egui::Frame::NONE
                                .fill(if *hl { t.brand_soft } else { t.sunken })
                                .stroke(Stroke::new(1.0, if *hl { t.amber_border } else { t.line_soft }))
                                .corner_radius(6.0)
                                .inner_margin(egui::Margin::symmetric(9, 8))
                                .show(ui, |ui| {
                                    ui.set_width(104.0);
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(lang.tr(label).to_uppercase())
                                                .font(theme::ui_bold(10.0))
                                                .color(t.text_faint),
                                        );
                                        ui.label(
                                            egui::RichText::new(value)
                                                .font(mono.clone())
                                                .color(if *hl { t.accent_text } else { t.text_strong }),
                                        );
                                    });
                                });
                            if i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "{}: {} · {}: {}",
                            lang.tr("Count"),
                            stats.numeric,
                            lang.tr("Cells"),
                            stats.cells
                        ))
                        .font(theme::ui_font(11.5))
                        .color(t.text_dim),
                    );
                });
                if stats.bars.len() >= 2 {
                    ui.add_space(10.0);
                    card(ui, &t, |ui| {
                        card_title(ui, &t, lang.tr("Distribution"));
                        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
                        let lo = stats.bars.iter().copied().fold(f64::INFINITY, f64::min);
                        let hi = stats.bars.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                        let span = (hi - lo).max(f64::EPSILON);
                        let n = stats.bars.len() as f32;
                        let bw = (rect.width() - 5.0 * (n - 1.0)) / n;
                        for (i, v) in stats.bars.iter().enumerate() {
                            let frac = ((v - lo) / span) as f32;
                            let h = 6.0 + frac * (rect.height() - 8.0);
                            let x = rect.left() + i as f32 * (bw + 5.0);
                            let bar = Rect::from_min_max(pos2(x, rect.bottom() - h), pos2(x + bw, rect.bottom()));
                            ui.painter().rect_filled(bar, 2.0, if *v == hi { t.brand } else if t.dark { t.separator } else { t.text_disabled });
                        }
                    });
                }
                ui.add_space(10.0);
                card(ui, &t, |ui| {
                    card_title(ui, &t, lang.tr("Properties"));
                    let kind = gridcraft_engine::numfmt::NumberFormat::parse_cached(&code).kind();
                    let type_label = match sh.value(active) {
                        Value::Number(_) if code.contains("Rp") => "Rupiah",
                        Value::Number(_) => match kind {
                            gridcraft_engine::numfmt::FormatKind::Currency | gridcraft_engine::numfmt::FormatKind::Accounting => {
                                if code.contains("Rp") { "Rupiah" } else { "Currency" }
                            }
                            gridcraft_engine::numfmt::FormatKind::Date | gridcraft_engine::numfmt::FormatKind::Time => "Date",
                            _ => "Number",
                        },
                        Value::Bool(_) => "Status",
                        Value::Text(_) => "Text",
                        _ => "—",
                    };
                    for (label, value) in [
                        (lang.tr("Sheets"), sh.name.clone()),
                        (lang.tr("Active cell"), active.a1()),
                        (lang.tr("Type"), lang.tr(type_label).to_string()),
                        (lang.tr("Number format"), code.clone()),
                        (lang.tr("Font"), format!("{} {}", style.font.name, style.font.size)),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(label).font(theme::ui_font(12.5)).color(t.text_dim));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(value).font(theme::ui_bold(12.5)).color(t.text_strong));
                            });
                        });
                        ui.add_space(2.0);
                    }
                });
                ui.add_space(12.0);
            });
        });
}

fn card(ui: &mut Ui, t: &Tokens, body: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        egui::Frame::NONE
            .fill(t.raised)
            .stroke(Stroke::new(1.0, t.separator))
            .corner_radius(9.0)
            .inner_margin(egui::Margin::symmetric(11, 10))
            .show(ui, |ui| {
                ui.set_width(254.0);
                ui.vertical(|ui| body(ui));
            });
        ui.add_space(12.0);
    });
}

fn card_title(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.label(egui::RichText::new(text.to_uppercase()).font(theme::ui_bold(10.0)).color(t.text_faint));
    ui.add_space(6.0);
}
