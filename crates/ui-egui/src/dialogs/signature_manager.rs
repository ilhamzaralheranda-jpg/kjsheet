//! Manage Signatures: the signature library as paper cards — preview, label,
//! date kept, and the actions (insert, make default, rename, duplicate, delete).
//! Everything here edits `app.ui.signatures`, which is what the preferences file
//! saves; deleting a card really removes it from that file. Adding goes through
//! the Signature dialog, which closes this one first.

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex};

use egui::{Color32, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, vec2};
use gridcraft_engine::cmd::insert::signature::{CANVAS_H, CANVAS_W, Stroke as SigStroke, typed_strokes};

use super::{Dialog, Json, SheetApp, json};
use crate::SavedSignature;
use crate::theme::Tokens;

/// Decoded preview textures by signature id + image fingerprint, kept in the
/// egui context so a PNG is decoded once, not per frame. `None` remembers a
/// decode that failed, so a broken image is not retried every frame either.
type PreviewCache = Arc<Mutex<HashMap<String, Option<TextureHandle>>>>;

fn ink_color(hex: &str) -> Color32 {
    let v = u32::from_str_radix(hex.trim().trim_start_matches('#'), 16).unwrap_or(0x1F3864);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Paints strokes fitted into `card` (the ink's own bounds fill it), the small
/// copy of the Signature dialog's preview painter this manager needs.
fn paint_strokes(ui: &egui::Ui, card: Rect, strokes: &[SigStroke], color: Color32, thickness: f32) {
    let mut bounds: Option<(f32, f32, f32, f32)> = None;
    for (x, y) in strokes.iter().flat_map(|s| s.iter()) {
        bounds = Some(match bounds {
            None => (*x, *y, *x, *y),
            Some((a, b, c, d)) => (a.min(*x), b.min(*y), c.max(*x), d.max(*y)),
        });
    }
    let Some((min_x, min_y, max_x, max_y)) = bounds else { return };
    // Never upscale past the canvas mapping, so a tiny scribble stays tiny.
    let fit = ((card.width() - 32.0) / (max_x - min_x).max(1.0)).min((card.height() - 16.0) / (max_y - min_y).max(1.0));
    let scale = fit.min((card.width() / CANVAS_W).min(card.height() / CANVAS_H) * 1.6);
    let origin = card.center() - vec2((min_x + max_x) / 2.0, (min_y + max_y) / 2.0) * scale;
    let painter = ui.painter().with_clip_rect(card);
    for stroke in strokes {
        if stroke.len() == 1 {
            painter.circle_filled(origin + vec2(stroke[0].0, stroke[0].1) * scale, (thickness * scale / 2.0).max(1.0), color);
        } else if stroke.len() > 1 {
            let pts: Vec<Pos2> = stroke.iter().map(|(x, y)| origin + vec2(*x, *y) * scale).collect();
            painter.add(egui::epaint::PathShape::line(pts, egui::epaint::PathStroke::new((thickness * scale).max(1.0), color)));
        }
    }
}

/// The preview texture for an image signature, decoded once and thumbnailed.
fn preview_texture(ctx: &egui::Context, sig: &SavedSignature, png_base64: &str) -> Option<TextureHandle> {
    // Id + length + the ends of the payload: enough to tell two images apart
    // without hashing megabytes on every frame.
    let head: String = png_base64.chars().take(48).collect();
    let tail: String = png_base64.chars().rev().take(48).collect();
    let key = format!("{}:{}:{head}:{tail}", sig.id, png_base64.len());
    let cache = ctx.data_mut(|data| data.get_temp_mut_or_default::<PreviewCache>(egui::Id::unique("kjsheet.signature_previews")).clone());
    let mut cache = cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(hit) = cache.get(&key) {
        return hit.clone();
    }
    let texture = decode_thumbnail(png_base64).map(|image| ctx.load_texture(format!("signature {}", sig.id), image, egui::TextureOptions::LINEAR));
    cache.insert(key, texture.clone());
    texture
}

fn decode_thumbnail(png_base64: &str) -> Option<egui::ColorImage> {
    let bytes = gridcraft_engine::io::base64_decode(png_base64)?;
    if bytes.len() > 16 * 1024 * 1024 {
        return None;
    }
    let format = image::guess_format(&bytes).ok()?;
    if format != image::ImageFormat::Png {
        return None;
    }
    let (w, h) = image::ImageReader::with_format(Cursor::new(&bytes), format).into_dimensions().ok()?;
    if w == 0 || h == 0 || w > 8192 || h > 8192 || u64::from(w) * u64::from(h) > 16_000_000 {
        return None;
    }
    let mut reader = image::ImageReader::with_format(Cursor::new(&bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader.decode().ok()?;
    let thumb = if w > 640 || h > 320 { decoded.thumbnail(640, 320) } else { decoded };
    let rgba = thumb.into_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}

/// `dd/mm/yyyy` in local time, or an em dash when the date is unknown.
fn kept_date(created_at: i64) -> String {
    use chrono::Datelike;
    if created_at <= 0 {
        return "—".into();
    }
    match chrono::DateTime::from_timestamp(created_at, 0) {
        Some(at) => {
            let local = at.with_timezone(&chrono::Local);
            format!("{:02}/{:02}/{}", local.day(), local.month(), local.year())
        }
        None => "—".into(),
    }
}

pub(super) fn signature_manager(app: &mut SheetApp, ui: &mut egui::Ui, d: &mut Dialog, open: &mut bool) {
    let lang = app.ui.language;
    let t = Tokens::get(ui.ctx());
    app.ui.ensure_signature_library();
    let signatures = app.ui.signatures.clone();
    let renaming = d.values.get("renamingId").and_then(Json::as_str).unwrap_or("").to_string();
    let confirming_delete = d.values.get("confirmDeleteId").and_then(Json::as_str).unwrap_or("").to_string();

    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(lang.tr("Saved signatures")).strong().color(t.text_strong));
        ui.label(egui::RichText::new(signatures.len().to_string()).color(t.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(t.primary_button(lang.tr("Add a new signature"))).clicked() {
                *open = false;
                app.open_dialog("signature", json!({"mode": "draw", "saveForReuse": true}));
            }
        });
    });
    ui.add_space(8.0);

    if signatures.is_empty() {
        egui::Frame::new()
            .fill(t.raised)
            .stroke(Stroke::new(1.0, t.line_soft))
            .corner_radius(12.0)
            .inner_margin(egui::Margin::same(20))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(lang.tr("No saved signatures yet")).strong().size(15.0).color(t.text_strong));
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(lang.tr("Draw, type, or add an image of your signature once, then insert it whenever you need it."))
                            .color(t.text_dim),
                    );
                    ui.add_space(10.0);
                    if ui.add(t.primary_button(lang.tr("Create your first signature"))).clicked() {
                        *open = false;
                        app.open_dialog("signature", json!({"mode": "draw", "saveForReuse": true}));
                    }
                });
            });
    } else {
        egui::ScrollArea::vertical().max_height(470.0).show(ui, |ui| {
            for sig in &signatures {
                signature_card(app, ui, d, open, sig, &t, &renaming, &confirming_delete);
                ui.add_space(10.0);
            }
        });
    }

    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(lang.tr(
            "These are signature pictures, not a cryptographic digital signature or certificate. They are kept only on this device.",
        ))
        .small()
        .color(t.text_dim),
    );
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(t.secondary_button(lang.tr("Close"))).clicked() {
                *open = false;
            }
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn signature_card(
    app: &mut SheetApp,
    ui: &mut egui::Ui,
    d: &mut Dialog,
    open: &mut bool,
    sig: &SavedSignature,
    t: &Tokens,
    renaming: &str,
    confirming_delete: &str,
) {
    let lang = app.ui.language;
    let border = if sig.is_default { Stroke::new(1.5, t.amber_border) } else { Stroke::new(1.0, t.line_soft) };
    egui::Frame::new().fill(t.raised).stroke(border).corner_radius(12.0).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
        // Preview on paper, whatever the theme.
        let (card, _) = ui.allocate_exact_size(vec2(ui.available_width(), 104.0), Sense::hover());
        ui.painter().rect_filled(card, 8.0, t.grid_bg);
        ui.painter().rect_stroke(card, 8.0, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
        let ink = ink_color(&sig.color);
        let thickness = if sig.thickness > 0.0 { sig.thickness } else { 3.0 };
        if let Some(png) = sig.image_png_base64.as_deref().filter(|p| !p.trim().is_empty()) {
            match preview_texture(ui.ctx(), sig, png) {
                Some(texture) => {
                    let size = texture.size_vec2();
                    let scale = ((card.width() - 24.0) / size.x.max(1.0)).min((card.height() - 16.0) / size.y.max(1.0)).min(1.0);
                    let rect = Rect::from_center_size(card.center(), size * scale);
                    ui.painter().image(texture.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                None => {
                    ui.painter().text(card.center(), egui::Align2::CENTER_CENTER, lang.tr("No preview"), crate::theme::ui_font(12.0), t.sheet_control_text);
                }
            }
        } else if sig.strokes.iter().any(|s| !s.is_empty()) {
            let strokes: Vec<SigStroke> = sig.strokes.iter().map(|s| s.iter().map(|[x, y]| (*x, *y)).collect()).collect();
            paint_strokes(ui, card, &strokes, ink, thickness);
        } else {
            let strokes = typed_strokes(sig.name.trim());
            if strokes.is_empty() {
                ui.painter().text(card.center(), egui::Align2::CENTER_CENTER, lang.tr("No preview"), crate::theme::ui_font(12.0), t.sheet_control_text);
            } else {
                paint_strokes(ui, card, &strokes, ink, thickness);
            }
        }

        ui.add_space(8.0);
        if renaming == sig.id {
            let mut draft = d.values.get("renameDraft").and_then(Json::as_str).unwrap_or(&sig.label).to_string();
            ui.horizontal(|ui| {
                let edit = ui.add(egui::TextEdit::singleline(&mut draft).desired_width(280.0).hint_text(lang.tr("Signature name")));
                let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.add_enabled(!draft.trim().is_empty(), t.primary_button(lang.tr("Save"))).clicked() || (enter && !draft.trim().is_empty()) {
                    app.ui.rename_signature(&sig.id, &draft);
                    d.values.remove("renamingId");
                    d.values.remove("renameDraft");
                    ui.ctx().request_repaint();
                }
                if ui.add(t.secondary_button(lang.tr("Cancel"))).clicked() {
                    d.values.remove("renamingId");
                    d.values.remove("renameDraft");
                }
            });
            d.values.insert("renameDraft".into(), json!(draft));
        } else {
            ui.horizontal(|ui| {
                let label = if sig.label.trim().is_empty() { lang.tr("Signature") } else { sig.label.trim() };
                ui.label(egui::RichText::new(label).strong().size(15.0).color(t.text_strong));
                if sig.is_default {
                    ui.label(egui::RichText::new(format!(" {} ", lang.tr("Default"))).small().strong().color(t.accent_text).background_color(t.amber_soft));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{} {}", lang.tr("Kept:"), kept_date(sig.created_at))).small().color(t.text_dim));
                });
            });
        }

        ui.add_space(8.0);
        if confirming_delete == sig.id {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(lang.tr("Delete this signature from this device?")).color(t.danger));
                let delete = egui::Button::new(egui::RichText::new(lang.tr("Delete")).color(Color32::WHITE).strong())
                    .fill(t.danger)
                    .stroke(Stroke::NONE)
                    .corner_radius(Tokens::RADIUS_INNER)
                    .min_size(vec2(0.0, Tokens::CONTROL_MD));
                if ui.add(delete).clicked() {
                    app.ui.remove_signature(&sig.id);
                    d.values.remove("confirmDeleteId");
                    ui.ctx().request_repaint();
                }
                if ui.add(t.secondary_button(lang.tr("Cancel"))).clicked() {
                    d.values.remove("confirmDeleteId");
                }
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                if ui.add(t.primary_button(lang.tr("Insert"))).clicked() {
                    crate::insert_library_signature(app, sig);
                    *open = false;
                }
                if ui.add_enabled(!sig.is_default, t.secondary_button(lang.tr("Make default"))).clicked() {
                    app.ui.set_default_signature(&sig.id);
                    ui.ctx().request_repaint();
                }
                if ui.add(t.secondary_button(lang.tr("Rename"))).clicked() {
                    d.values.insert("renamingId".into(), json!(sig.id));
                    d.values.insert("renameDraft".into(), json!(sig.label));
                    d.values.remove("confirmDeleteId");
                }
                if ui.add(t.secondary_button(lang.tr("Duplicate"))).clicked() {
                    app.ui.duplicate_signature(&sig.id);
                    ui.ctx().request_repaint();
                }
                let delete = egui::Button::new(egui::RichText::new(lang.tr("Delete")).color(t.danger))
                    .fill(t.raised)
                    .stroke(Stroke::new(1.0, t.input_border))
                    .corner_radius(Tokens::RADIUS_INNER)
                    .min_size(vec2(0.0, Tokens::CONTROL_MD));
                if ui.add(delete).clicked() {
                    d.values.insert("confirmDeleteId".into(), json!(sig.id));
                    d.values.remove("renamingId");
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::kept_date;

    #[test]
    fn kept_date_formats_dd_mm_yyyy_and_dashes_unknown() {
        assert_eq!(kept_date(0), "—");
        assert_eq!(kept_date(-5), "—");
        // 2026-12-23 12:00 UTC; the local date may sit a day either side.
        let shown = kept_date(1_798_027_200);
        assert!(shown.ends_with("/2026") && shown.len() == 10, "{shown}");
    }
}
