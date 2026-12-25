//! Signature dialog (Insert › Signature, and the Signature tab's Add group):
//! draw with the mouse or pen on a canvas, type a name (rendered in slanted
//! stroke letters by the engine — no handwriting font is bundled, and the
//! dialog says so), or take a signature from a picture file (a photo or scan
//! whose light background is made transparent here). Inserting runs
//! `insert.signature`, which places a transparent PNG as a floating picture at
//! the active cell. Ticking "Save to the signature library" also keeps it in
//! the local signature library (see Manage Signatures) — this device only,
//! never sent anywhere. It is a picture of a signature, not a cryptographic
//! digital signature, and the dialog says that too.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::Cursor;
use std::sync::{Arc, Mutex};

use egui::{Color32, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, vec2};
use gridcraft_engine::cmd::insert::signature::{CANVAS_H, CANVAS_W, Stroke as SigStroke, printed_strokes, typed_strokes};

use super::{Dialog, Json, SheetApp, json};
use crate::theme::Tokens;

/// Ink choices: (label, hex). The first is the default navy ink.
const INKS: [(&str, &str); 4] = [("Navy ink", "#1F3864"), ("Black ink", "#111111"), ("Blue ink", "#1F5FC9"), ("Green ink", "#12803C")];

/// A picture signature is stored at most this wide (and this tall): plenty for
/// a floating picture a few centimetres across, small in the preferences file.
const IMAGE_MAX_W: u32 = 960;
const IMAGE_MAX_H: u32 = 1200;
/// Refuse a source file bigger than this before decoding it (as Insert
/// Picture does for its browser picks).
const IMAGE_MAX_BYTES: usize = 16 * 1024 * 1024;

fn strokes_of(d: &Dialog) -> Vec<SigStroke> {
    let Some(list) = d.values.get("strokes").and_then(Json::as_array) else { return Vec::new() };
    list.iter()
        .filter_map(|stroke| {
            stroke.as_array().map(|pts| {
                pts.iter()
                    .filter_map(|pt| {
                        let xy = pt.as_array()?;
                        Some((xy.first()?.as_f64()? as f32, xy.get(1)?.as_f64()? as f32))
                    })
                    .collect()
            })
        })
        .collect()
}

fn store_strokes(d: &mut Dialog, strokes: &[SigStroke]) {
    let value: Vec<Vec<[f32; 2]>> = strokes.iter().map(|s| s.iter().map(|(x, y)| [*x, *y]).collect()).collect();
    d.values.insert("strokes".into(), json!(value));
}

fn ink_color(hex: &str) -> Color32 {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0x1F3864);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn text_of<'a>(d: &'a Dialog, key: &str) -> &'a str {
    d.values.get(key).and_then(Json::as_str).unwrap_or("")
}

/// The library label this signature will be kept under: what the user typed,
/// else the printed/typed name, else the picture's file name. Empty lets the
/// library apply its own fallback.
fn effective_label(d: &Dialog) -> String {
    let label = text_of(d, "label").trim();
    if !label.is_empty() {
        return label.into();
    }
    let name = text_of(d, "name").trim();
    if !name.is_empty() {
        return name.into();
    }
    let file = text_of(d, "imageFileName").trim();
    std::path::Path::new(file).file_stem().and_then(std::ffi::OsStr::to_str).unwrap_or("").trim().into()
}

/// The command params for OK: drawn strokes, the typed name, or the cleaned-up
/// picture PNG — never more than one of them.
pub(super) fn params(d: &Dialog) -> Json {
    let mode = text_of(d, "mode");
    let mut p = json!({
        "name": if mode == "image" { "" } else { text_of(d, "name") },
        "label": effective_label(d),
        "printName": d.values.get("printName").and_then(Json::as_bool).unwrap_or(false),
        "color": d.values.get("color").and_then(Json::as_str).unwrap_or("#1F3864"),
        "thickness": d.values.get("thickness").and_then(Json::as_f64).unwrap_or(3.0),
        "at": d.values.get("at").cloned().unwrap_or(Json::Null),
    });
    match mode {
        "image" => p["pngBase64"] = json!(text_of(d, "pngBase64")),
        "type" => {}
        _ => p["strokes"] = d.values.get("strokes").cloned().unwrap_or_else(|| json!([])),
    }
    p
}

/// After a successful insert, keeps the signature in the local signature
/// library when the user ticked "Save to the signature library". Local only:
/// nothing is sent anywhere, and Manage Signatures can rename or remove it.
pub(super) fn remember(app: &mut SheetApp, d: &Dialog) {
    // Absent means the dialog was opened asking to keep it (the Signature tab
    // and the manager pass the tick on); only an explicit untick skips saving.
    if d.values.get("saveForReuse").and_then(Json::as_bool) == Some(false) {
        return;
    }
    let mode = text_of(d, "mode");
    let png = text_of(d, "pngBase64").trim();
    if mode == "image" && png.is_empty() {
        return;
    }
    app.ui.add_signature(crate::SavedSignature {
        strokes: if mode == "draw" {
            strokes_of(d).iter().map(|s| s.iter().map(|(x, y)| [*x, *y]).collect()).collect()
        } else {
            Vec::new()
        },
        name: if mode == "image" { String::new() } else { text_of(d, "name").into() },
        print_name: d.values.get("printName").and_then(Json::as_bool).unwrap_or(false),
        color: d.values.get("color").and_then(Json::as_str).unwrap_or("#1F3864").into(),
        thickness: d.values.get("thickness").and_then(Json::as_f64).unwrap_or(3.0) as f32,
        label: effective_label(d),
        image_png_base64: (mode == "image" && !png.is_empty()).then(|| png.to_string()),
        ..Default::default()
    });
}

/// A signature picture cleaned up for insertion and for the library.
struct ProcessedImage {
    png_base64: String,
    width: u32,
    height: u32,
}

/// Turns a photo/scan of a signature into a transparent PNG: downscaled,
/// light background made transparent from luminance (only when the picture
/// has essentially no alpha of its own — a PNG that is already transparent
/// is kept as it is), cropped to the ink. Errors are English catalog keys;
/// the dialog translates them and stays open.
fn process_signature_image(bytes: &[u8]) -> Result<ProcessedImage, &'static str> {
    if bytes.len() > IMAGE_MAX_BYTES {
        return Err("That picture is too large. Choose a PNG or JPEG no larger than 16 MB.");
    }
    let format = image::guess_format(bytes).map_err(|_| "That file is not a PNG or JPEG picture.")?;
    if !matches!(format, image::ImageFormat::Png | image::ImageFormat::Jpeg) {
        return Err("That file is not a PNG or JPEG picture.");
    }
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8000);
    limits.max_image_height = Some(8000);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader
        .decode()
        .map_err(|_| "That picture could not be read. Choose another PNG or JPEG file.")?;
    let mut rgba = decoded.into_rgba8();
    if rgba.width() > IMAGE_MAX_W || rgba.height() > IMAGE_MAX_H {
        let scale = (IMAGE_MAX_W as f32 / rgba.width() as f32).min(IMAGE_MAX_H as f32 / rgba.height() as f32);
        let (w, h) = (
            ((rgba.width() as f32 * scale).round() as u32).max(1),
            ((rgba.height() as f32 * scale).round() as u32).max(1),
        );
        rgba = image::imageops::resize(&rgba, w, h, image::imageops::FilterType::Triangle);
    }
    // Alpha from luminance, only for a picture that is (nearly) fully opaque:
    // paper white (luminance ≥ 248) becomes fully transparent, dark ink
    // (≤ 40) stays fully opaque, and the ramp between keeps anti-aliased
    // edges soft instead of fringed.
    let total = u64::from(rgba.width()) * u64::from(rgba.height());
    let translucent = rgba.pixels().filter(|p| p[3] < 250).count() as u64;
    if total == 0 || translucent * 100 < total {
        for px in rgba.pixels_mut() {
            let lum = 0.2126 * f32::from(px[0]) + 0.7152 * f32::from(px[1]) + 0.0722 * f32::from(px[2]);
            let alpha = ((248.0 - lum) / (248.0 - 40.0) * 255.0).clamp(0.0, 255.0);
            px[3] = (alpha * f32::from(px[3]) / 255.0) as u8;
        }
    }
    // Crop to the ink, with a little paper margin left around it.
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (u32::MAX, u32::MAX, 0u32, 0u32);
    for (x, y, px) in rgba.enumerate_pixels() {
        if px[3] > 10 {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    if min_x == u32::MAX {
        return Err("No signature ink was found in that picture. Choose a picture with a dark signature on a light background.");
    }
    let pad = 10u32;
    let x0 = min_x.saturating_sub(pad);
    let y0 = min_y.saturating_sub(pad);
    let x1 = (max_x + pad).min(rgba.width() - 1);
    let y1 = (max_y + pad).min(rgba.height() - 1);
    let cropped = image::imageops::crop_imm(&rgba, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image();
    let (width, height) = (cropped.width(), cropped.height());
    let mut png = Cursor::new(Vec::new());
    cropped
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|_| "That picture could not be read. Choose another PNG or JPEG file.")?;
    Ok(ProcessedImage { png_base64: gridcraft_engine::io::base64_encode(&png.into_inner()), width, height })
}

/// Takes a picked picture file into the dialog: cleans it up, or records why
/// not. A failed pick clears any earlier picture, so Insert can never place
/// a different signature than the preview and error describe.
fn accept_picture(d: &mut Dialog, bytes: &[u8], file_name: &str) {
    d.values.insert("imageFileName".into(), json!(file_name));
    match process_signature_image(bytes) {
        Ok(done) => {
            d.values.insert("pngBase64".into(), json!(done.png_base64));
            d.values.insert("imageWidth".into(), json!(done.width));
            d.values.insert("imageHeight".into(), json!(done.height));
            d.values.remove("imageError");
            if text_of(d, "label").trim().is_empty() {
                let stem = std::path::Path::new(file_name).file_stem().and_then(std::ffi::OsStr::to_str).unwrap_or("").trim();
                if !stem.is_empty() {
                    d.values.insert("label".into(), json!(stem));
                }
            }
        }
        Err(key) => {
            d.values.remove("pngBase64");
            d.values.insert("imageError".into(), json!(key));
        }
    }
}

/// The preview texture for the cleaned-up picture, decoded once per picture
/// (kept in the egui context), never per frame.
fn preview_texture(ctx: &egui::Context, png_base64: &str) -> Option<TextureHandle> {
    type Cache = Arc<Mutex<Option<(u64, Option<TextureHandle>)>>>;
    let mut hasher = DefaultHasher::new();
    png_base64.hash(&mut hasher);
    let fingerprint = hasher.finish();
    let cache = ctx.data_mut(|data| data.get_temp_mut_or_default::<Cache>(egui::Id::unique("kjsheet.signature_dialog_preview")).clone());
    let mut slot = cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((seen, texture)) = &*slot
        && *seen == fingerprint
    {
        return texture.clone();
    }
    let texture = gridcraft_engine::io::base64_decode(png_base64)
        .and_then(|bytes| image::load_from_memory_with_format(&bytes, image::ImageFormat::Png).ok())
        .map(|img| {
            let rgba = img.into_rgba8();
            let color = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
            ctx.load_texture("signature picture preview", color, egui::TextureOptions::LINEAR)
        });
    *slot = Some((fingerprint, texture.clone()));
    texture
}

/// Paints strokes in `card`. With `fit`, the ink's own bounds fill the card (the
/// printed-name preview); without, canvas coordinates map onto the card as drawn.
fn paint_strokes(ui: &egui::Ui, card: Rect, strokes: &[SigStroke], color: Color32, thickness: f32, fit: bool) {
    let (scale, origin) = if fit {
        let mut bounds: Option<(f32, f32, f32, f32)> = None;
        for (x, y) in strokes.iter().flat_map(|s| s.iter()) {
            bounds = Some(match bounds {
                None => (*x, *y, *x, *y),
                Some((a, b, c, d)) => (a.min(*x), b.min(*y), c.max(*x), d.max(*y)),
            });
        }
        match bounds {
            Some((min_x, min_y, max_x, max_y)) => {
                let scale = ((card.width() - 24.0) / (max_x - min_x).max(1.0)).min((card.height() - 10.0) / (max_y - min_y).max(1.0));
                (scale, card.center() - vec2((min_x + max_x) / 2.0, (min_y + max_y) / 2.0) * scale)
            }
            None => (1.0, card.min),
        }
    } else {
        let scale = (card.width() / CANVAS_W).min(card.height() / CANVAS_H);
        (scale, card.center() - vec2(CANVAS_W, CANVAS_H) * scale / 2.0)
    };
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

pub(super) fn signature(app: &mut SheetApp, ui: &mut egui::Ui, d: &mut Dialog, confirm: &mut bool, open: &mut bool) {
    let lang = app.ui.language;
    let t = Tokens::get(ui.ctx());
    // A browser picture pick lands in this dialog's private inbox, as Insert
    // Picture's does; a late result cannot affect a later dialog.
    let arrived = d.picture_inbox.as_ref().and_then(|inbox| inbox.lock().unwrap_or_else(std::sync::PoisonError::into_inner).pop());
    if let Some((name, bytes)) = arrived {
        d.picture_inbox = None;
        accept_picture(d, &bytes, &name);
    }
    let mut mode = d.values.get("mode").and_then(Json::as_str).unwrap_or("draw").to_string();
    if !matches!(mode.as_str(), "draw" | "type" | "image") {
        mode = "draw".into();
    }
    ui.horizontal(|ui| {
        for (value, label) in [("draw", "Draw"), ("type", "Type name"), ("image", "From picture")] {
            if ui.selectable_label(mode == value, lang.tr(label)).clicked() {
                mode = value.into();
            }
        }
    });
    d.values.insert("mode".into(), json!(mode));
    let typed = mode == "type";
    let from_picture = mode == "image";
    let mut name = d.values.get("name").and_then(Json::as_str).unwrap_or("").to_string();
    let color_hex = d.values.get("color").and_then(Json::as_str).unwrap_or("#1F3864").to_string();
    let ink = ink_color(&color_hex);
    let mut thickness = d.values.get("thickness").and_then(Json::as_f64).unwrap_or(3.0) as f32;
    let mut strokes = strokes_of(d);

    ui.add_space(6.0);
    if from_picture {
        ui.label(lang.tr("Choose a PNG or JPEG picture of your signature:"));
        ui.horizontal(|ui| {
            if app.services.pick_picture_async.is_some() {
                let file = text_of(d, "imageFileName");
                ui.label(if file.is_empty() { lang.tr("No picture selected") } else { file });
            } else {
                let mut path = text_of(d, "imagePath").to_string();
                let field = ui.add(egui::TextEdit::singleline(&mut path).desired_width(300.0).hint_text(lang.tr("Picture file path (PNG or JPEG):")));
                if field.changed() {
                    d.values.insert("imagePath".into(), json!(path.clone()));
                }
                if ui.add_enabled(!path.trim().is_empty(), t.secondary_button(lang.tr("Load picture"))).clicked() {
                    let file_name = std::path::Path::new(path.trim())
                        .file_name()
                        .and_then(std::ffi::OsStr::to_str)
                        .unwrap_or("")
                        .to_string();
                    match std::fs::read(path.trim()) {
                        Ok(bytes) => accept_picture(d, &bytes, &file_name),
                        Err(_) => {
                            d.values.remove("pngBase64");
                            d.values.insert("imageFileName".into(), json!(file_name));
                            d.values.insert(
                                "imageError".into(),
                                json!("That file could not be opened. Check the path and try again."),
                            );
                        }
                    }
                }
            }
            if (app.services.pick_picture.is_some() || app.services.pick_picture_async.is_some())
                && ui.add(t.secondary_button(lang.tr("Browse…"))).clicked()
            {
                if let Some(start) = &app.services.pick_picture_async {
                    let inbox = crate::Inbox::default();
                    start(inbox.clone());
                    d.picture_inbox = Some(inbox);
                } else if let Some(pick) = &app.services.pick_picture
                    && let Some(path) = pick()
                {
                    d.values.insert("imagePath".into(), json!(path.clone()));
                    let file_name = std::path::Path::new(&path).file_name().and_then(std::ffi::OsStr::to_str).unwrap_or("").to_string();
                    match std::fs::read(&path) {
                        Ok(bytes) => accept_picture(d, &bytes, &file_name),
                        Err(_) => {
                            d.values.remove("pngBase64");
                            d.values.insert("imageFileName".into(), json!(file_name));
                            d.values.insert(
                                "imageError".into(),
                                json!("That file could not be opened. Check the path and try again."),
                            );
                        }
                    }
                }
            }
        });
        ui.label(
            egui::RichText::new(lang.tr(
                "A white or light background is made transparent. This works best with a dark signature on light paper.",
            ))
            .small()
            .color(t.text_dim),
        );
        if let Some(error) = d.values.get("imageError").and_then(Json::as_str) {
            ui.label(egui::RichText::new(lang.tr(error)).color(t.danger));
        }
        ui.add_space(6.0);
        // Preview card: the sheet's colour in both themes, exactly the PNG inserted.
        let (card, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
        ui.painter().rect_filled(card, 6.0, t.grid_bg);
        ui.painter().rect_stroke(card, 6.0, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
        let png_base64 = text_of(d, "pngBase64").to_string();
        match (!png_base64.is_empty()).then(|| preview_texture(ui.ctx(), &png_base64)).flatten() {
            Some(texture) => {
                let size = texture.size_vec2();
                let scale = ((card.width() - 32.0) / size.x.max(1.0)).min((card.height() - 24.0) / size.y.max(1.0)).min(1.0);
                let rect = Rect::from_center_size(card.center(), size * scale);
                ui.painter().image(texture.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
            None => {
                ui.painter().text(card.center(), egui::Align2::CENTER_CENTER, lang.tr("Preview"), crate::theme::ui_font(12.0), t.sheet_control_text);
            }
        }
    } else if typed {
        ui.label(lang.tr("Name:"));
        ui.add(egui::TextEdit::singleline(&mut name).desired_width(f32::INFINITY).hint_text(lang.tr("Your name")));
        ui.label(
            egui::RichText::new(lang.tr("Typed names are drawn in slanted stroke letters made by the app, not a handwriting font."))
                .small()
                .color(t.text_dim),
        );
        ui.add_space(6.0);
        // Preview card: the sheet's colour in both themes, exactly the strokes inserted.
        let (card, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
        ui.painter().rect_filled(card, 6.0, t.grid_bg);
        ui.painter().rect_stroke(card, 6.0, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
        let preview = typed_strokes(name.trim());
        if preview.is_empty() {
            ui.painter().text(card.center(), egui::Align2::CENTER_CENTER, lang.tr("Preview"), crate::theme::ui_font(12.0), t.sheet_control_text);
        } else {
            paint_strokes(ui, card, &preview, ink, thickness, false);
        }
    } else {
        ui.label(lang.tr("Draw your signature with the mouse or a pen:"));
        let width = ui.available_width();
        let (card, resp) = ui.allocate_exact_size(vec2(width, width * CANVAS_H / CANVAS_W), Sense::drag());
        ui.painter().rect_filled(card, 6.0, t.grid_bg);
        ui.painter().rect_stroke(card, 6.0, Stroke::new(1.0, if resp.hovered() { t.accent } else { t.input_border }), StrokeKind::Inside);
        // A faint baseline to sign on, like paper.
        let base_y = card.top() + card.height() * 0.78;
        ui.painter().line_segment([Pos2::new(card.left() + 24.0, base_y), Pos2::new(card.right() - 24.0, base_y)], Stroke::new(1.0, t.separator));
        if strokes.is_empty() && !resp.dragged() {
            ui.painter().text(
                card.center(),
                egui::Align2::CENTER_CENTER,
                lang.tr("Sign here"),
                crate::theme::ui_font(14.0),
                t.sheet_control_text,
            );
        }
        let to_canvas = |pos: Pos2| {
            (
                ((pos.x - card.left()) / card.width() * CANVAS_W).clamp(0.0, CANVAS_W),
                ((pos.y - card.top()) / card.height() * CANVAS_H).clamp(0.0, CANVAS_H),
            )
        };
        if resp.drag_started()
            && let Some(pos) = resp.interact_pointer_pos()
        {
            strokes.push(vec![to_canvas(pos)]);
        }
        if resp.dragged()
            && let Some(pos) = resp.interact_pointer_pos()
        {
            let point = to_canvas(pos);
            let total: usize = strokes.iter().map(Vec::len).sum();
            if let Some(last) = strokes.last_mut() {
                // Thin the points: a new one only once the pen has really moved.
                let moved = last.last().is_none_or(|(x, y)| (point.0 - x).hypot(point.1 - y) >= 1.6);
                if moved && total < 20_000 {
                    last.push(point);
                }
            }
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Canvas, ui.is_enabled(), lang.tr("Signature drawing area")));
        paint_strokes(ui, card, &strokes, ink, thickness, false);
        store_strokes(d, &strokes);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.add_enabled(!strokes.is_empty(), t.secondary_button(lang.tr("Clear drawing"))).clicked() {
                strokes.clear();
                store_strokes(d, &strokes);
            }
            if ui.add_enabled(!strokes.is_empty(), t.secondary_button(lang.tr("Undo stroke"))).clicked() {
                strokes.pop();
                store_strokes(d, &strokes);
            }
        });
        ui.add_space(6.0);
        ui.label(lang.tr("Name printed under the signature (optional):"));
        ui.add(egui::TextEdit::singleline(&mut name).desired_width(f32::INFINITY).hint_text(lang.tr("Your name")));
    }
    d.values.insert("name".into(), json!(name));

    if !from_picture {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(lang.tr("Ink:"));
            for (label, hex) in INKS {
                let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                ui.painter().circle_filled(rect.center(), 9.0, ink_color(hex));
                if color_hex.eq_ignore_ascii_case(hex) {
                    ui.painter().circle_stroke(rect.center(), 12.0, Stroke::new(2.0, t.accent));
                }
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), color_hex.eq_ignore_ascii_case(hex), lang.tr(label)));
                if resp.on_hover_text(lang.tr(label)).clicked() {
                    d.values.insert("color".into(), json!(hex));
                }
            }
            ui.add_space(12.0);
            ui.label(lang.tr("Thickness:"));
            for (label, value) in [("Thin", 1.8f32), ("Medium", 3.0), ("Thick", 4.6)] {
                if ui.selectable_label((thickness - value).abs() < 0.6, lang.tr(label)).clicked() {
                    thickness = value;
                    d.values.insert("thickness".into(), json!(thickness));
                }
            }
        });

        let mut print_name = d.values.get("printName").and_then(Json::as_bool).unwrap_or(false);
        if ui.checkbox(&mut print_name, lang.tr("Print the name under the signature")).changed() {
            d.values.insert("printName".into(), json!(print_name));
        }
        if print_name && !name.trim().is_empty() && !typed {
            // Small preview of the printed line, in the same stroke letters as the PNG.
            let (card, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
            ui.painter().rect_filled(card, 6.0, t.grid_bg);
            ui.painter().rect_stroke(card, 6.0, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            let printed = printed_strokes(name.trim(), CANVAS_W / 2.0, 52.0);
            paint_strokes(ui, card, &printed, ink, 1.6, true);
        }
    }

    // The library label is its own field, apart from the printed name: it is
    // how the signature is listed in the tab and the manager.
    ui.add_space(8.0);
    let mut label = text_of(d, "label").to_string();
    let hint = if !name.trim().is_empty() {
        name.trim().to_string()
    } else if !text_of(d, "imageFileName").trim().is_empty() {
        effective_label(d)
    } else {
        lang.tr("Signature").to_string()
    };
    ui.horizontal(|ui| {
        ui.label(format!("{}:", lang.tr("Signature name")));
        if ui.add(egui::TextEdit::singleline(&mut label).desired_width(260.0).hint_text(hint)).changed() {
            d.values.insert("label".into(), json!(label.clone()));
        }
    });
    let mut save = d.values.get("saveForReuse").and_then(Json::as_bool).unwrap_or(true);
    if ui.checkbox(&mut save, lang.tr("Save to the signature library on this device")).changed() {
        d.values.insert("saveForReuse".into(), json!(save));
    }
    ui.label(
        egui::RichText::new(lang.tr("Saved signatures are managed in Manage Signatures on the Signature tab."))
            .small()
            .color(t.text_dim),
    );
    ui.label(
        egui::RichText::new(lang.tr("The signature is inserted as a picture over the cells. You can move, resize or delete it like any picture."))
            .small()
            .color(t.text_dim),
    );
    ui.label(
        egui::RichText::new(lang.tr("This is a picture of a signature, not a cryptographic digital signature."))
            .small()
            .color(t.text_dim),
    );

    let ready = if from_picture {
        !text_of(d, "pngBase64").trim().is_empty()
    } else if typed {
        !typed_strokes(name.trim()).is_empty()
    } else {
        strokes.iter().map(Vec::len).sum::<usize>() >= 2
    };
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add_enabled(ready, t.primary_button(lang.tr("Insert"))).clicked() {
                *confirm = true;
            }
            if ui.add(t.secondary_button(lang.tr("Cancel"))).clicked() {
                *open = false;
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;

    /// A fictional signature photo: dark strokes on white paper, as PNG bytes.
    fn signature_photo_png() -> Vec<u8> {
        let mut img = image::RgbaImage::from_pixel(400, 200, image::Rgba([255, 255, 255, 255]));
        for i in 0..260 {
            let x = 60 + i;
            let y = 100 + ((i as f32 / 18.0).sin() * 34.0) as i32;
            for dy in -2..=2 {
                img.put_pixel(x, (y + dy) as u32, image::Rgba([20, 30, 90, 255]));
            }
        }
        let mut bytes = Cursor::new(Vec::new());
        img.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn picture_signature_is_cleaned_to_transparent_ink() {
        let done = process_signature_image(&signature_photo_png()).unwrap();
        assert!(done.width < 400 && done.height < 200, "cropped to the ink: {}x{}", done.width, done.height);
        let png = gridcraft_engine::io::base64_decode(&done.png_base64).unwrap();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']), "a PNG");
        let img = image::load_from_memory(&png).unwrap().into_rgba8();
        assert_eq!(img.get_pixel(0, 0)[3], 0, "the white paper became transparent");
        assert!(img.pixels().filter(|p| p[3] > 200).count() > 500, "the ink stayed opaque");
        // A JPEG of the same signature cleans up the same way.
        let rgb = image::load_from_memory(&signature_photo_png()).unwrap().into_rgb8();
        let mut jpeg = Cursor::new(Vec::new());
        rgb.write_to(&mut jpeg, image::ImageFormat::Jpeg).unwrap();
        assert!(process_signature_image(&jpeg.into_inner()).is_ok());
        // Blank paper and non-pictures are refused with a message, not a crash.
        let blank = image::RgbaImage::from_pixel(80, 40, image::Rgba([255, 255, 255, 255]));
        let mut blank_png = Cursor::new(Vec::new());
        blank.write_to(&mut blank_png, image::ImageFormat::Png).unwrap();
        assert!(process_signature_image(&blank_png.into_inner()).is_err(), "no ink, no signature");
        assert!(process_signature_image(b"not a picture at all").is_err());
        assert!(process_signature_image(&[]).is_err());
    }

    #[test]
    fn signature_dialog_params_insert_and_remember_in_the_library() {
        assert_eq!(Language::Id.tr("Signature"), "Tanda Tangan");
        assert_eq!(Language::Id.tr("Clear drawing"), "Bersihkan");
        let mut session = gridcraft_engine::Session::default();
        session.new_workbook();
        let mut app = SheetApp::new(session, Default::default());
        // Typed mode: params carry the name and the library label, not strokes;
        // inserting places a picture and remembering adds it to the library.
        let mut d = Dialog::open(&mut app, "signature", json!({"mode": "type", "name": "Contoh Fiktif"})).unwrap();
        d.values.insert("label".into(), json!("Tanda Tangan Utama"));
        d.values.insert("saveForReuse".into(), json!(true));
        let p = params(&d);
        assert!(p.get("strokes").is_none());
        assert_eq!(p["label"], "Tanda Tangan Utama");
        app.run("insert.signature", p).unwrap();
        assert_eq!(app.session.active().unwrap().wb.active().unwrap().images.len(), 1);
        remember(&mut app, &d);
        assert_eq!(app.ui.signatures.len(), 1, "kept in the library, not over one saved slot");
        let saved = &app.ui.signatures[0];
        assert_eq!(saved.label, "Tanda Tangan Utama");
        assert_eq!(saved.name, "Contoh Fiktif");
        assert!(saved.strokes.is_empty(), "a typed signature keeps no strokes");
        assert!(saved.image_png_base64.is_none());
        assert!(saved.is_default, "the first kept signature is the default");
        // Picture mode: params carry the cleaned PNG, and remembering keeps it.
        let mut d = Dialog::open(&mut app, "signature", json!({"mode": "image"})).unwrap();
        accept_picture(&mut d, &signature_photo_png(), "ttd-contoh.png");
        assert!(d.values.get("imageError").is_none());
        assert_eq!(text_of(&d, "label"), "ttd-contoh", "the label defaults to the file name");
        d.values.insert("saveForReuse".into(), json!(true));
        let p = params(&d);
        assert!(p.get("strokes").is_none());
        assert!(!p["pngBase64"].as_str().unwrap().is_empty());
        app.run("insert.signature", p).unwrap();
        assert_eq!(app.session.active().unwrap().wb.active().unwrap().images.len(), 2);
        remember(&mut app, &d);
        assert_eq!(app.ui.signatures.len(), 2, "the library grows; nothing is overwritten");
        assert!(app.ui.signatures[1].image_png_base64.is_some());
        assert_eq!(app.ui.signatures[1].label, "ttd-contoh");
        // Unticked, nothing is kept.
        d.values.insert("saveForReuse".into(), json!(false));
        remember(&mut app, &d);
        assert_eq!(app.ui.signatures.len(), 2);
        // A picture that cannot be read records an error and clears the PNG.
        accept_picture(&mut d, b"junk", "rusak.png");
        assert!(d.values.get("imageError").is_some());
        assert!(d.values.get("pngBase64").is_none());
    }
}
