//! The Signature tab, between Automate and Help: add a signature (drawn,
//! typed, or from a picture), insert a saved one from the local library, and
//! manage that library. The library itself lives in `app.ui.signatures`
//! (this device only); inserting goes through `insert_library_signature`, so
//! a signature lands as a floating picture at the active cell, selected.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, vec2};
use gridcraft_engine::cmd::insert::signature::{CANVAS_H, CANVAS_W, typed_strokes};

use super::controls::sep;
use super::{Icon, SheetApp, Tokens, Ui, big_button, big_split_button, json, small_button, theme};
use crate::SavedSignature;

/// Two lines for a big button, split after the first word of the translated
/// label ("Tanda Tangan Baru" → "Tanda\nTangan Baru"), as Insert's Signature
/// button already does. `big_button` translates again, which leaves an
/// already-translated label untouched.
fn two_lines(app: &SheetApp, key: &str) -> String {
    app.ui.language.tr(key).replacen(' ', "\n", 1)
}

fn ink_color(hex: &str) -> Color32 {
    let v = u32::from_str_radix(hex.trim().trim_start_matches('#'), 16).unwrap_or(0x1F3864);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Decoded preview textures by signature id + image fingerprint, kept in the
/// egui context so a stored PNG is decoded once, not per frame. `None`
/// remembers a decode that failed, so a broken image is not retried either.
type PreviewCache = Arc<Mutex<HashMap<String, Option<TextureHandle>>>>;

fn preview_texture(ctx: &egui::Context, sig: &SavedSignature, png_base64: &str) -> Option<TextureHandle> {
    let head: String = png_base64.chars().take(48).collect();
    let tail: String = png_base64.chars().rev().take(48).collect();
    let key = format!("{}:{}:{head}:{tail}", sig.id, png_base64.len());
    let cache = ctx.data_mut(|data| data.get_temp_mut_or_default::<PreviewCache>(egui::Id::unique("kjsheet.signature_tab_previews")).clone());
    let mut entries = cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(texture) = entries.get(&key) {
        return texture.clone();
    }
    // Thumbnail before uploading: the row is a few centimetres wide, so the
    // full stored PNG never becomes a full-size texture.
    let texture = gridcraft_engine::io::base64_decode(png_base64)
        .and_then(|bytes| image::load_from_memory_with_format(&bytes, image::ImageFormat::Png).ok())
        .map(|img| {
            let thumb = img.thumbnail(240, 120).into_rgba8();
            let color = egui::ColorImage::from_rgba_unmultiplied([thumb.width() as usize, thumb.height() as usize], thumb.as_raw());
            ctx.load_texture("signature preview", color, egui::TextureOptions::LINEAR)
        });
    entries.insert(key, texture.clone());
    texture
}

/// Paints a saved signature fitted into `card`: its picture when it has one,
/// else its strokes (drawn, or the typed name's stroke letters), mini.
fn paint_preview(ui: &Ui, card: Rect, sig: &SavedSignature) {
    let t = Tokens::get(ui.ctx());
    ui.painter().rect_filled(card, 4.0, t.grid_bg);
    ui.painter().rect_stroke(card, 4.0, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    if let Some(png) = sig.image_png_base64.as_deref().filter(|p| !p.trim().is_empty()) {
        if let Some(texture) = preview_texture(ui.ctx(), sig, png) {
            let size = texture.size_vec2();
            let scale = ((card.width() - 10.0) / size.x.max(1.0)).min((card.height() - 8.0) / size.y.max(1.0)).min(1.0);
            let rect = Rect::from_center_size(card.center(), size * scale);
            ui.painter().image(texture.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        return;
    }
    let strokes: Vec<Vec<(f32, f32)>> = if sig.strokes.iter().any(|s| !s.is_empty()) {
        sig.strokes.iter().map(|s| s.iter().map(|[x, y]| (*x, *y)).collect()).collect()
    } else {
        typed_strokes(sig.name.trim())
    };
    let mut bounds: Option<(f32, f32, f32, f32)> = None;
    for (x, y) in strokes.iter().flat_map(|s| s.iter()) {
        bounds = Some(match bounds {
            None => (*x, *y, *x, *y),
            Some((a, b, c, d)) => (a.min(*x), b.min(*y), c.max(*x), d.max(*y)),
        });
    }
    let Some((min_x, min_y, max_x, max_y)) = bounds else { return };
    // Fit the ink into the card, never upscaling past the canvas mapping by
    // much, so a tiny scribble stays tiny.
    let fit = ((card.width() - 14.0) / (max_x - min_x).max(1.0)).min((card.height() - 8.0) / (max_y - min_y).max(1.0));
    let scale = fit.min((card.width() / CANVAS_W).min(card.height() / CANVAS_H) * 1.6);
    let origin = card.center() - vec2((min_x + max_x) / 2.0, (min_y + max_y) / 2.0) * scale;
    let thickness = if sig.thickness > 0.0 { sig.thickness } else { 3.0 };
    let painter = ui.painter().with_clip_rect(card);
    for stroke in &strokes {
        if stroke.len() == 1 {
            painter.circle_filled(origin + vec2(stroke[0].0, stroke[0].1) * scale, (thickness * scale / 2.0).max(0.8), ink_color(&sig.color));
        } else if stroke.len() > 1 {
            let pts: Vec<Pos2> = stroke.iter().map(|(x, y)| origin + vec2(*x, *y) * scale).collect();
            painter.add(egui::epaint::PathShape::line(
                pts,
                egui::epaint::PathStroke::new((thickness * scale).max(0.8), ink_color(&sig.color)),
            ));
        }
    }
}

/// One saved-signature row in the Insert dropdown: preview, label, and the
/// Default badge. Returns true when clicked.
fn signature_row(app: &SheetApp, ui: &mut Ui, sig: &SavedSignature) -> bool {
    let t = Tokens::get(ui.ctx());
    let lang = app.ui.language;
    let (rect, resp) = ui.allocate_exact_size(vec2(300.0, 52.0), Sense::click());
    if resp.hovered() || resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 6.0, t.cmd_hover);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.shrink(1.0), 6.0, Stroke::new(1.5, t.focus_ring), StrokeKind::Inside);
    }
    let card = Rect::from_min_size(pos2(rect.left() + 6.0, rect.top() + 6.0), vec2(104.0, 40.0));
    paint_preview(ui, card, sig);
    let label = if sig.label.trim().is_empty() { lang.tr("Signature") } else { sig.label.trim() };
    // Keep the label clear of the Default badge on the right.
    let shown: String = if label.chars().count() > 22 {
        label.chars().take(21).collect::<String>() + "…"
    } else {
        label.to_string()
    };
    ui.painter().text(
        pos2(card.right() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        shown,
        theme::ui_font(12.5),
        t.text,
    );
    if sig.is_default {
        let badge = lang.tr("Default");
        let font = theme::ui_bold(10.0);
        let w = ui.painter().layout_no_wrap(badge.to_string(), font.clone(), t.text).size().x + 12.0;
        let pill = Rect::from_min_size(pos2(rect.right() - w - 6.0, rect.center().y - 9.0), vec2(w, 18.0));
        ui.painter().rect_filled(pill, 9.0, t.accent_soft);
        ui.painter().text(pill.center(), Align2::CENTER_CENTER, badge, font, t.accent_text);
    }
    let name = if sig.is_default { format!("{label} ({})", lang.tr("Default")) } else { label.to_string() };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name.clone()));
    resp.clicked()
}

fn pos2(x: f32, y: f32) -> Pos2 {
    Pos2::new(x, y)
}

/// Draws the Signature tab: Add (new drawn/typed, or from a picture), Insert
/// (the default signature, or pick a saved one), Manage (the library manager
/// and which signature is the default).
pub(super) fn signature_tab(app: &mut SheetApp, ui: &mut Ui) {
    app.ui.ensure_signature_library();
    let lang = app.ui.language;

    // Add.
    let label = two_lines(app, "New Signature");
    if big_button(ui, Icon::Signature, &label, "Draw or type a new signature", false).clicked() {
        app.open_dialog("signature", json!({"mode": "draw", "saveForReuse": true}));
    }
    let label = two_lines(app, "From Picture");
    if big_button(ui, Icon::Picture, &label, "Make a signature from a PNG or JPEG picture", false).clicked() {
        app.open_dialog("signature", json!({"mode": "image", "saveForReuse": true}));
    }
    sep(ui);

    // Insert: the main part inserts the default signature (or opens the Add
    // dialog when the library is still empty); the arrow lists every saved
    // signature with a preview.
    let label = two_lines(app, "Insert Signature");
    let (main, arrow) = big_split_button(ui, Icon::Signature, &label, "Insert your default signature at the active cell");
    if main.clicked() {
        match app.ui.default_signature().cloned() {
            Some(sig) => crate::insert_library_signature(app, &sig),
            None => app.open_dialog("signature", json!({"mode": "draw", "saveForReuse": true})),
        }
    }
    egui::Popup::menu(&arrow).show(|ui| {
        ui.set_width(312.0);
        if app.ui.signatures.is_empty() {
            ui.label(lang.tr("No saved signatures yet"));
            if ui.button(lang.tr("New Signature")).clicked() {
                app.open_dialog("signature", json!({"mode": "draw", "saveForReuse": true}));
                ui.close();
            }
            return;
        }
        ui.label(egui::RichText::new(lang.tr("Saved signatures")).small().color(Tokens::get(ui.ctx()).text_dim));
        // Clone the list for the popup: inserting needs `app` mutably, and
        // the popup only exists while it is open.
        let signatures = app.ui.signatures.clone();
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            for sig in &signatures {
                if signature_row(app, ui, sig) {
                    crate::insert_library_signature(app, sig);
                    ui.close();
                }
            }
        });
    });
    sep(ui);

    // Manage: the manager dialog, plus choosing the default signature right
    // here (the tab has no persistent selection for rename/delete buttons;
    // those live in the manager, on the card they act on).
    let label = two_lines(app, "Manage");
    if big_button(ui, Icon::Signature, &label, "Rename, duplicate, delete or choose the default signature", false).clicked() {
        app.open_dialog("signatureManager", json!({}));
    }
    ui.vertical(|ui| {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(lang.tr("Default signature:")).small().color(Tokens::get(ui.ctx()).text_dim));
        let current = app
            .ui
            .default_signature()
            .map(|sig| {
                let label = if sig.label.trim().is_empty() { lang.tr("Signature") } else { sig.label.trim() };
                let mut short: String = label.chars().take(20).collect();
                if label.chars().count() > 20 {
                    short.push('…');
                }
                short
            })
            .unwrap_or_else(|| lang.tr("No saved signatures yet").to_string());
        let pick = small_button(ui, Icon::Check, &current, "Choose which signature Insert Signature places first", true);
        egui::Popup::menu(&pick).show(|ui| {
            ui.set_width(260.0);
            if app.ui.signatures.is_empty() {
                ui.label(lang.tr("No saved signatures yet"));
                if ui.button(lang.tr("New Signature")).clicked() {
                    app.open_dialog("signature", json!({"mode": "draw", "saveForReuse": true}));
                    ui.close();
                }
                return;
            }
            let choices: Vec<(String, String, bool)> = app
                .ui
                .signatures
                .iter()
                .map(|sig| {
                    let label = if sig.label.trim().is_empty() { lang.tr("Signature").to_string() } else { sig.label.trim().to_string() };
                    (sig.id.clone(), label, sig.is_default)
                })
                .collect();
            for (id, label, is_default) in choices {
                let text = if is_default { format!("{label}  ({})", lang.tr("Default")) } else { label };
                if ui.selectable_label(is_default, text).clicked() {
                    app.ui.set_default_signature(&id);
                    ui.close();
                }
            }
        });
    });
}
