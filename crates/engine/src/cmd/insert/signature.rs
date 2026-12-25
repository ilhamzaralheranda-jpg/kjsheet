//! Insert › Signature: a hand-drawn (mouse/pen) or typed signature, rasterised to a
//! transparent PNG and placed as a floating picture at the active cell, so it can be
//! moved, resized and deleted like any picture and round-trips through XLSX as an image.
//!
//! The typed style is drawn from an original single-stroke letter set defined below —
//! no font file is bundled, downloaded or needed. It is a slanted stroke rendering,
//! stated as such in the dialog, not a handwriting font.

use super::{
    Anchor, EngineError, Image, Json, PROTECTED, Result, Session, bad, bool_param, cell_param, edit, f64_param, json, ok, str_param,
};

/// The logical canvas the dialog draws on and `strokes` coordinates live in.
pub const CANVAS_W: f32 = 480.0;
pub const CANVAS_H: f32 = 180.0;

const MAX_STROKES: usize = 200;
const MAX_POINTS: usize = 20_000;
const MAX_NAME_CHARS: usize = 80;
/// A signature picture supplied ready-made (`pngBase64`, from a photo or scan the
/// dialog cleaned up): the decoded PNG may be at most this large, and this many
/// pixels on a side, so a hostile or accidental huge image is refused up front.
const MAX_PNG_BYTES: usize = 5 * 1024 * 1024;
const MAX_PNG_SIDE: u32 = 4000;
/// Raster pixels per canvas unit.
const SCALE: f32 = 2.0;

pub type Stroke = Vec<(f32, f32)>;

#[cfg(test)]
pub(super) fn compiled() -> bool {
    true
}

fn parse_color(p: &Json) -> Result<(u8, u8, u8)> {
    let Some(text) = str_param(p, "color") else { return Ok((0x1F, 0x38, 0x64)) };
    let hex = text.strip_prefix('#').unwrap_or(text);
    let value = u32::from_str_radix(hex, 16).ok().filter(|_| hex.len() == 6);
    match value {
        Some(v) => Ok(((v >> 16) as u8, (v >> 8) as u8, v as u8)),
        None => Err(bad("insert.signature", "`color` must be \"#RRGGBB\"")),
    }
}

fn parse_strokes(p: &Json) -> Result<Option<Vec<Stroke>>> {
    let Some(raw) = p.get("strokes") else { return Ok(None) };
    let Some(list) = raw.as_array() else { return Err(bad("insert.signature", "`strokes` must be an array of strokes")) };
    if list.len() > MAX_STROKES {
        return Err(bad("insert.signature", format!("at most {MAX_STROKES} strokes")));
    }
    let mut strokes = Vec::new();
    let mut points = 0usize;
    for stroke in list {
        let Some(pts) = stroke.as_array() else { return Err(bad("insert.signature", "each stroke must be an array of [x, y] points")) };
        points += pts.len();
        if points > MAX_POINTS {
            return Err(bad("insert.signature", format!("at most {MAX_POINTS} points")));
        }
        let mut out = Vec::with_capacity(pts.len());
        for pt in pts {
            let xy = pt.as_array().filter(|a| a.len() == 2).and_then(|a| Some((a[0].as_f64()?, a[1].as_f64()?)));
            let Some((x, y)) = xy.filter(|(x, y)| x.is_finite() && y.is_finite()) else {
                return Err(bad("insert.signature", "each point must be [x, y] numbers"));
            };
            out.push(((x as f32).clamp(-60.0, CANVAS_W + 60.0), (y as f32).clamp(-60.0, CANVAS_H + 60.0)));
        }
        if !out.is_empty() {
            strokes.push(out);
        }
    }
    Ok(Some(strokes))
}

/// A ready-made signature picture: `pngBase64` decoded and validated as a PNG of
/// sane size. Returns the PNG bytes and pixel size, or `None` when the parameter
/// is absent or empty (the drawn/typed paths then apply).
fn parse_png(p: &Json) -> Result<Option<(Vec<u8>, u32, u32)>> {
    let Some(text) = str_param(p, "pngBase64").map(str::trim).filter(|t| !t.is_empty()) else { return Ok(None) };
    // Refuse before decoding: base64 text is a third longer than the picture.
    if text.len() > MAX_PNG_BYTES / 3 * 4 + 4 {
        return Err(bad("insert.signature", "`pngBase64` is larger than 5 MB"));
    }
    let bytes = crate::io::base64_decode(text).ok_or_else(|| bad("insert.signature", "`pngBase64` is not valid base64"))?;
    if bytes.len() > MAX_PNG_BYTES {
        return Err(bad("insert.signature", "`pngBase64` is larger than 5 MB"));
    }
    if !bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Err(bad("insert.signature", "`pngBase64` must be a PNG picture"));
    }
    // Decode (not just the header) so a truncated or corrupt PNG is refused here
    // rather than placed as a broken picture; the size limits bound the work.
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(&bytes), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_PNG_SIDE);
    limits.max_image_height = Some(MAX_PNG_SIDE);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader.decode().map_err(|_| bad("insert.signature", "`pngBase64` is not a readable PNG picture"))?;
    let (w, h) = (decoded.width(), decoded.height());
    if w == 0 || h == 0 || w > MAX_PNG_SIDE || h > MAX_PNG_SIDE {
        return Err(bad("insert.signature", format!("`pngBase64` must be at most {MAX_PNG_SIDE} pixels on a side")));
    }
    Ok(Some((bytes, w, h)))
}

pub(super) fn insert_signature(s: &mut Session, p: &Json) -> Result<Json> {
    let drawn = parse_strokes(p)?;
    let picture = parse_png(p)?;
    let name = str_param(p, "name").unwrap_or("").trim().to_string();
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(bad("insert.signature", format!("`name` is longer than {MAX_NAME_CHARS} characters")));
    }
    let has_ink = drawn.as_ref().is_some_and(|strokes| strokes.iter().map(Vec::len).sum::<usize>() >= 2);
    if picture.is_none() && !has_ink && name.is_empty() {
        // Menu-style invocation (the ribbon button, a bare command): the dialog collects
        // the drawing or the typed name, as Insert Picture does for its file.
        if drawn.is_some() {
            return Err(bad("insert.signature", "draw a signature or give a `name` to type"));
        }
        s.ui_requests.push(crate::UiRequest::Dialog("signature".into(), json!({})));
        return ok();
    }
    // A supplied picture wins over strokes/name: it is already the signature, so
    // ink colour, thickness and the printed name do not apply to it.
    let (png, px_w, px_h, default_width) = match picture {
        Some((png, w, h)) => (png, w, h, (w as f32).min(180.0)),
        None => {
            let color = parse_color(p)?;
            let thickness = f64_param(p, "thickness").unwrap_or(3.0);
            if !thickness.is_finite() || !(0.5..=12.0).contains(&thickness) {
                return Err(bad("insert.signature", "`thickness` must be between 0.5 and 12"));
            }
            let print_name = bool_param(p, "printName").unwrap_or(false) && !name.is_empty();
            let strokes = if has_ink { drawn.unwrap_or_default() } else { typed_strokes(&name) };
            if strokes.is_empty() {
                return Err(bad("insert.signature", "`name` has no letters that can be drawn"));
            }
            let (png, w, h) = rasterize(&strokes, color, thickness as f32, print_name.then_some(name.as_str()))
                .ok_or_else(|| bad("insert.signature", "the signature could not be drawn"))?;
            (png, w, h, 180.0)
        }
    };
    let d = s.doc()?;
    if d.wb.active().is_some_and(|sh| sh.is_protected()) {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    let id = d.wb.next_object_id();
    let at = cell_param(s, p, "at")?.unwrap_or(d.selection.active);
    let width = f64_param(p, "width").unwrap_or(f64::from(default_width)).clamp(24.0, 720.0) as f32;
    let height = f64_param(p, "height").map(|v| v.clamp(8.0, 720.0) as f32).unwrap_or(width * px_h as f32 / px_w.max(1) as f32);
    let label = str_param(p, "label").unwrap_or("").trim();
    let alt = str_param(p, "alt").map(str::to_string).unwrap_or_else(|| {
        if !name.is_empty() {
            format!("Signature of {name}")
        } else if !label.is_empty() {
            format!("Signature: {label}")
        } else {
            "Signature".into()
        }
    });
    let img = Image {
        id,
        anchor: Anchor { cell: at, dx: 0.0, dy: 0.0, width, height, mode: gridcraft_model::AnchorMode::MoveOnly },
        data: png.into(),
        mime: "image/png".into(),
        alt,
    };
    let sheet = d.wb.active_sheet();
    edit(s, |cx| {
        cx.sheet_mut(sheet)?.images.push(img);
        Ok(json!({"image": id, "cell": at.a1(), "width": width, "height": height}))
    })
}

/// Rasterises strokes (canvas coordinates) to a transparent PNG, cropped to the ink
/// with padding. `printed_name` adds the name in small upright stroke letters under
/// the signature. Returns the PNG and its pixel size.
pub fn rasterize(strokes: &[Stroke], color: (u8, u8, u8), thickness: f32, printed_name: Option<&str>) -> Option<(Vec<u8>, u32, u32)> {
    let (mut min_x, mut min_y, mut max_x, mut max_y) = bounds(strokes)?;
    // The printed name is stamped thinner than the signature, as in the preview.
    let mut groups: Vec<(&[Stroke], f32)> = vec![(strokes, thickness)];
    let printed = printed_name.map(|name| printed_strokes(name, (min_x + max_x) / 2.0, max_y + 16.0)).unwrap_or_default();
    if !printed.is_empty() {
        if let Some((a, b, c, d)) = bounds(&printed) {
            min_x = min_x.min(a);
            min_y = min_y.min(b);
            max_x = max_x.max(c);
            max_y = max_y.max(d);
        }
        groups.push((&printed, (thickness * 0.55).max(1.2)));
    }
    let pad = thickness.max(2.0) + 8.0;
    let (ox, oy) = (min_x - pad, min_y - pad);
    let w = (((max_x - min_x + 2.0 * pad) * SCALE).ceil() as u32).clamp(8, 2400);
    let h = (((max_y - min_y + 2.0 * pad) * SCALE).ceil() as u32).clamp(8, 1200);
    let mut alpha = vec![0u8; (w * h) as usize];
    for (group, group_thickness) in &groups {
        let radius = (group_thickness * SCALE / 2.0).max(0.6);
        for stroke in *group {
            // A lone point is a dot (the dot of an i, a pen tap).
            let segments: Vec<((f32, f32), (f32, f32))> = if stroke.len() == 1 {
                vec![(stroke[0], stroke[0])]
            } else {
                stroke.windows(2).map(|pair| (pair[0], pair[1])).collect()
            };
            for (a, b) in segments {
                let a = ((a.0 - ox) * SCALE, (a.1 - oy) * SCALE);
                let b = ((b.0 - ox) * SCALE, (b.1 - oy) * SCALE);
                stamp_segment(&mut alpha, w, h, a, b, radius);
            }
        }
    }
    if alpha.iter().all(|a| *a == 0) {
        return None;
    }
    let mut image = image::RgbaImage::new(w, h);
    for (px, a) in image.pixels_mut().zip(alpha.iter()) {
        *px = image::Rgba([color.0, color.1, color.2, *a]);
    }
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).ok()?;
    Some((bytes.into_inner(), w, h))
}

fn bounds(strokes: &[Stroke]) -> Option<(f32, f32, f32, f32)> {
    let mut it = strokes.iter().flat_map(|s| s.iter());
    let first = it.next()?;
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (first.0, first.1, first.0, first.1);
    for (x, y) in it {
        min_x = min_x.min(*x);
        min_y = min_y.min(*y);
        max_x = max_x.max(*x);
        max_y = max_y.max(*y);
    }
    Some((min_x, min_y, max_x, max_y))
}

/// Stamps a round-joined, anti-aliased thick segment into the alpha mask.
fn stamp_segment(alpha: &mut [u8], w: u32, h: u32, a: (f32, f32), b: (f32, f32), radius: f32) {
    let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let steps = (len / (radius * 0.5).max(0.5)).ceil().max(1.0) as u32;
    let reach = radius + 1.0;
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let (cx, cy) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let x0 = (cx - reach).floor().max(0.0) as u32;
        let y0 = (cy - reach).floor().max(0.0) as u32;
        let x1 = ((cx + reach).ceil() as i64).min(i64::from(w) - 1);
        let y1 = ((cy + reach).ceil() as i64).min(i64::from(h) - 1);
        for y in y0..=(y1.max(0) as u32) {
            for x in x0..=(x1.max(0) as u32) {
                let dist = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let cover = ((radius + 0.5 - dist).clamp(0.0, 1.0) * 255.0) as u8;
                let slot = &mut alpha[(y * w + x) as usize];
                *slot = (*slot).max(cover);
            }
        }
    }
}

/// The typed signature: the name in slanted stroke letters with a flourish under it,
/// laid out in canvas coordinates. The dialog preview draws exactly these strokes.
pub fn typed_strokes(name: &str) -> Vec<Stroke> {
    layout_name(name, true)
}

/// The printed name under a signature: small upright stroke letters centred on
/// `center_x`, their cap top at `top`. Used by the rasteriser and the preview.
pub fn printed_strokes(name: &str, center_x: f32, top: f32) -> Vec<Stroke> {
    let unit = 30.0;
    let width = name_width(name, unit);
    place_name(name, unit, center_x - width / 2.0, top + 0.72 * unit, 0.0)
}

fn layout_name(name: &str, flourish: bool) -> Vec<Stroke> {
    // Cap height about 84 canvas units, shrinking to fit the canvas width.
    let mut unit = 116.0;
    let width = name_width(name, unit);
    if width > CANVAS_W - 48.0 {
        unit *= (CANVAS_W - 48.0) / width;
    }
    let width = name_width(name, unit);
    let x0 = (CANVAS_W - width) / 2.0;
    let baseline = 112.0;
    let mut strokes = place_name(name, unit, x0, baseline, 0.22);
    if flourish && !strokes.is_empty() {
        // A signature swoosh: down from the left, sweeping up past the last letter.
        let y = baseline + 26.0;
        let mut swoosh = Vec::new();
        for i in 0..=24 {
            let t = i as f32 / 24.0;
            let x = x0 - 14.0 + (width + 44.0) * t;
            let yy = y - 16.0 * (t * std::f32::consts::PI).sin() + 10.0 * t;
            swoosh.push((x, yy));
        }
        strokes.push(swoosh);
    }
    strokes
}

fn name_width(name: &str, unit: f32) -> f32 {
    name.chars().map(|c| (glyph_width(c) + 0.14) * unit).sum::<f32>() - 0.14 * unit
}

/// Places the name's stroke letters with the baseline at `baseline`, starting at `x0`;
/// `slant` leans them like handwriting (0 = upright print).
fn place_name(name: &str, unit: f32, x0: f32, baseline: f32, slant: f32) -> Vec<Stroke> {
    let mut out = Vec::new();
    let mut x = x0;
    for c in name.chars() {
        for stroke in glyph(fold(c)) {
            out.push(
                stroke
                    .iter()
                    .map(|(gx, gy)| {
                        let px = x + gx * unit;
                        let py = baseline - (0.72 - gy) * unit;
                        (px + (baseline - py) * slant, py)
                    })
                    .collect(),
            );
        }
        x += (glyph_width(c) + 0.14) * unit;
    }
    out
}

/// Accented Latin letters draw as their base letter; anything else is a space.
fn fold(c: char) -> char {
    match c {
        'à'..='å' | 'À'..='Å' => 'a',
        'è'..='ë' | 'È'..='Ë' => 'e',
        'ì'..='ï' | 'Ì'..='Ï' => 'i',
        'ò'..='ö' | 'Ò'..='Ö' => 'o',
        'ù'..='ü' | 'Ù'..='Ü' => 'u',
        'ý' | 'ÿ' | 'Ý' => 'y',
        'ñ' | 'Ñ' => 'n',
        'ç' | 'Ç' => 'c',
        _ => c,
    }
}

fn glyph_width(c: char) -> f32 {
    match fold(c) {
        ' ' => 0.42,
        'i' | 'j' | 'l' | 'I' | '.' | ',' | '\'' | '!' => 0.30,
        'f' | 't' | 'r' | 'J' => 0.42,
        'm' | 'w' | 'M' | 'W' => 0.88,
        _ => 0.62,
    }
}

/// An elliptical arc in glyph space, angles in degrees (0 = right, 90 = bottom).
fn arc(cx: f32, cy: f32, rx: f32, ry: f32, from: f32, to: f32) -> Stroke {
    let steps = 14;
    (0..=steps)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / steps as f32).to_radians();
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

fn line(pts: &[(f32, f32)]) -> Stroke {
    pts.to_vec()
}

/// One letter of the original single-stroke set. Glyph space: cap top y=0, x-height
/// top y=0.28, baseline y=0.72, descenders to y=1.0; x runs 0..width.
fn glyph(c: char) -> Vec<Stroke> {
    match c {
        'A' => vec![line(&[(0.0, 0.72), (0.31, 0.0), (0.62, 0.72)]), line(&[(0.14, 0.48), (0.48, 0.48)])],
        'B' => vec![
            line(&[(0.0, 0.0), (0.0, 0.72)]),
            line(&[(0.0, 0.0), (0.32, 0.0), (0.45, 0.10), (0.45, 0.25), (0.32, 0.35), (0.0, 0.35)]),
            line(&[(0.0, 0.35), (0.36, 0.35), (0.49, 0.47), (0.49, 0.61), (0.36, 0.72), (0.0, 0.72)]),
        ],
        'C' => vec![arc(0.32, 0.36, 0.30, 0.36, -52.0, -308.0)],
        'D' => vec![line(&[(0.0, 0.0), (0.0, 0.72)]), line(&[(0.0, 0.0), (0.30, 0.0), (0.54, 0.18), (0.54, 0.54), (0.30, 0.72), (0.0, 0.72)])],
        'E' => vec![
            line(&[(0.52, 0.0), (0.0, 0.0), (0.0, 0.72), (0.52, 0.72)]),
            line(&[(0.0, 0.36), (0.42, 0.36)]),
        ],
        'F' => vec![line(&[(0.52, 0.0), (0.0, 0.0), (0.0, 0.72)]), line(&[(0.0, 0.36), (0.42, 0.36)])],
        'G' => vec![arc(0.32, 0.36, 0.30, 0.36, -52.0, -300.0), line(&[(0.62, 0.44), (0.38, 0.44)]), line(&[(0.62, 0.44), (0.62, 0.64), (0.46, 0.72)])],
        'H' => vec![line(&[(0.0, 0.0), (0.0, 0.72)]), line(&[(0.62, 0.0), (0.62, 0.72)]), line(&[(0.0, 0.36), (0.62, 0.36)])],
        'I' => vec![line(&[(0.15, 0.0), (0.15, 0.72)]), line(&[(0.0, 0.0), (0.30, 0.0)]), line(&[(0.0, 0.72), (0.30, 0.72)])],
        'J' => vec![line(&[(0.42, 0.0), (0.42, 0.54), (0.30, 0.72), (0.10, 0.72), (0.0, 0.58)])],
        'K' => vec![line(&[(0.0, 0.0), (0.0, 0.72)]), line(&[(0.56, 0.0), (0.02, 0.40)]), line(&[(0.20, 0.30), (0.58, 0.72)])],
        'L' => vec![line(&[(0.0, 0.0), (0.0, 0.72), (0.52, 0.72)])],
        'M' => vec![line(&[(0.0, 0.72), (0.0, 0.0), (0.44, 0.44), (0.88, 0.0), (0.88, 0.72)])],
        'N' => vec![line(&[(0.0, 0.72), (0.0, 0.0), (0.62, 0.72), (0.62, 0.0)])],
        'O' | '0' => vec![arc(0.31, 0.36, 0.30, 0.36, 0.0, 360.0)],
        'P' => vec![line(&[(0.0, 0.72), (0.0, 0.0), (0.34, 0.0), (0.50, 0.12), (0.50, 0.28), (0.34, 0.40), (0.0, 0.40)])],
        'Q' => vec![arc(0.31, 0.36, 0.30, 0.36, 0.0, 360.0), line(&[(0.38, 0.52), (0.64, 0.78)])],
        'R' => vec![
            line(&[(0.0, 0.72), (0.0, 0.0), (0.34, 0.0), (0.50, 0.12), (0.50, 0.28), (0.34, 0.40), (0.0, 0.40)]),
            line(&[(0.28, 0.40), (0.56, 0.72)]),
        ],
        'S' => vec![line(&[
            (0.52, 0.14), (0.36, 0.02), (0.16, 0.02), (0.04, 0.14), (0.08, 0.28), (0.30, 0.36), (0.50, 0.44), (0.54, 0.58), (0.42, 0.70),
            (0.18, 0.72), (0.04, 0.62),
        ])],
        'T' => vec![line(&[(0.0, 0.0), (0.62, 0.0)]), line(&[(0.31, 0.0), (0.31, 0.72)])],
        'U' => vec![line(&[(0.0, 0.0), (0.0, 0.50), (0.14, 0.70), (0.48, 0.70), (0.62, 0.50), (0.62, 0.0)])],
        'V' => vec![line(&[(0.0, 0.0), (0.31, 0.72), (0.62, 0.0)])],
        'W' => vec![line(&[(0.0, 0.0), (0.20, 0.72), (0.44, 0.18), (0.68, 0.72), (0.88, 0.0)])],
        'X' => vec![line(&[(0.0, 0.0), (0.62, 0.72)]), line(&[(0.62, 0.0), (0.0, 0.72)])],
        'Y' => vec![line(&[(0.0, 0.0), (0.31, 0.36), (0.62, 0.0)]), line(&[(0.31, 0.36), (0.31, 0.72)])],
        'Z' => vec![line(&[(0.02, 0.0), (0.60, 0.0), (0.02, 0.72), (0.60, 0.72)])],
        'a' => vec![arc(0.25, 0.50, 0.24, 0.22, 0.0, 360.0), line(&[(0.50, 0.28), (0.50, 0.72)])],
        'b' => vec![line(&[(0.02, 0.0), (0.02, 0.72)]), arc(0.30, 0.50, 0.26, 0.22, 0.0, 360.0)],
        'c' => vec![arc(0.28, 0.50, 0.26, 0.22, -48.0, -312.0)],
        'd' => vec![arc(0.26, 0.50, 0.25, 0.22, 0.0, 360.0), line(&[(0.52, 0.0), (0.52, 0.72)])],
        'e' => vec![
            line(&[(0.04, 0.50), (0.52, 0.50)]),
            line(&[(0.52, 0.50), (0.44, 0.34), (0.24, 0.28), (0.08, 0.38), (0.04, 0.56), (0.14, 0.70), (0.36, 0.72), (0.52, 0.62)]),
        ],
        'f' => vec![line(&[(0.40, 0.08), (0.26, 0.0), (0.16, 0.12), (0.16, 0.72)]), line(&[(0.02, 0.32), (0.32, 0.32)])],
        'g' => vec![arc(0.26, 0.50, 0.25, 0.22, 0.0, 360.0), line(&[(0.52, 0.28), (0.52, 0.80), (0.40, 0.98), (0.16, 1.0), (0.04, 0.88)])],
        'h' => vec![line(&[(0.0, 0.0), (0.0, 0.72)]), line(&[(0.0, 0.46), (0.14, 0.30), (0.38, 0.30), (0.52, 0.46), (0.52, 0.72)])],
        'i' => vec![line(&[(0.15, 0.10)]), line(&[(0.15, 0.28), (0.15, 0.72)])],
        'j' => vec![line(&[(0.22, 0.10)]), line(&[(0.22, 0.28), (0.22, 0.80), (0.10, 0.98), (0.0, 0.90)])],
        'k' => vec![line(&[(0.0, 0.0), (0.0, 0.72)]), line(&[(0.48, 0.28), (0.04, 0.54)]), line(&[(0.18, 0.46), (0.50, 0.72)])],
        'l' => vec![line(&[(0.20, 0.0), (0.12, 0.36), (0.12, 0.68), (0.22, 0.72)])],
        'm' => vec![
            line(&[(0.0, 0.72), (0.0, 0.28)]),
            line(&[(0.0, 0.44), (0.12, 0.30), (0.30, 0.30), (0.40, 0.44), (0.40, 0.72)]),
            line(&[(0.40, 0.44), (0.52, 0.30), (0.70, 0.30), (0.82, 0.44), (0.82, 0.72)]),
        ],
        'n' => vec![line(&[(0.0, 0.72), (0.0, 0.28)]), line(&[(0.0, 0.44), (0.14, 0.30), (0.38, 0.30), (0.52, 0.44), (0.52, 0.72)])],
        'o' => vec![arc(0.28, 0.50, 0.27, 0.22, 0.0, 360.0)],
        'p' => vec![line(&[(0.02, 1.0), (0.02, 0.28)]), arc(0.30, 0.50, 0.26, 0.22, 0.0, 360.0)],
        'q' => vec![arc(0.26, 0.50, 0.25, 0.22, 0.0, 360.0), line(&[(0.52, 0.28), (0.52, 1.0)])],
        'r' => vec![line(&[(0.0, 0.72), (0.0, 0.28)]), line(&[(0.0, 0.44), (0.12, 0.30), (0.30, 0.30), (0.40, 0.40)])],
        's' => vec![line(&[
            (0.44, 0.38), (0.30, 0.28), (0.12, 0.30), (0.05, 0.42), (0.16, 0.52), (0.36, 0.58), (0.42, 0.66), (0.28, 0.72), (0.08, 0.68),
        ])],
        't' => vec![line(&[(0.20, 0.06), (0.20, 0.62), (0.30, 0.72), (0.40, 0.70)]), line(&[(0.02, 0.32), (0.38, 0.32)])],
        'u' => vec![line(&[(0.0, 0.28), (0.0, 0.58), (0.12, 0.72), (0.38, 0.72), (0.52, 0.56), (0.52, 0.28)]), line(&[(0.52, 0.56), (0.52, 0.72)])],
        'v' => vec![line(&[(0.0, 0.28), (0.28, 0.72), (0.56, 0.28)])],
        'w' => vec![line(&[(0.0, 0.28), (0.18, 0.72), (0.42, 0.34), (0.64, 0.72), (0.84, 0.28)])],
        'x' => vec![line(&[(0.02, 0.28), (0.54, 0.72)]), line(&[(0.54, 0.28), (0.02, 0.72)])],
        'y' => vec![
            line(&[(0.0, 0.28), (0.0, 0.58), (0.12, 0.72), (0.38, 0.72), (0.52, 0.56), (0.52, 0.28)]),
            line(&[(0.52, 0.56), (0.40, 0.92), (0.16, 1.0), (0.04, 0.92)]),
        ],
        'z' => vec![line(&[(0.04, 0.28), (0.50, 0.28), (0.04, 0.72), (0.50, 0.72)])],
        '1' => vec![line(&[(0.12, 0.14), (0.32, 0.0), (0.32, 0.72)]), line(&[(0.12, 0.72), (0.52, 0.72)])],
        '2' => vec![line(&[(0.06, 0.16), (0.20, 0.02), (0.42, 0.02), (0.54, 0.16), (0.48, 0.34), (0.04, 0.72), (0.56, 0.72)])],
        '3' => vec![
            line(&[(0.08, 0.10), (0.28, 0.0), (0.46, 0.08), (0.46, 0.24), (0.28, 0.36), (0.10, 0.36)]),
            line(&[(0.28, 0.36), (0.48, 0.44), (0.50, 0.60), (0.36, 0.72), (0.12, 0.72), (0.04, 0.62)]),
        ],
        '4' => vec![line(&[(0.42, 0.72), (0.42, 0.0), (0.02, 0.50), (0.58, 0.50)])],
        '5' => vec![line(&[(0.52, 0.0), (0.10, 0.0), (0.08, 0.32), (0.36, 0.30), (0.52, 0.44), (0.50, 0.62), (0.34, 0.72), (0.10, 0.70), (0.04, 0.60)])],
        '6' => vec![line(&[(0.48, 0.10), (0.28, 0.0), (0.10, 0.20), (0.04, 0.50)]), arc(0.30, 0.54, 0.26, 0.19, 0.0, 360.0)],
        '7' => vec![line(&[(0.04, 0.0), (0.56, 0.0), (0.26, 0.72)])],
        '8' => vec![arc(0.30, 0.18, 0.22, 0.18, 0.0, 360.0), arc(0.30, 0.54, 0.26, 0.19, 0.0, 360.0)],
        '9' => vec![arc(0.30, 0.20, 0.26, 0.20, 0.0, 360.0), line(&[(0.56, 0.20), (0.52, 0.54), (0.34, 0.72), (0.12, 0.70)])],
        '.' => vec![line(&[(0.14, 0.70)])],
        ',' => vec![line(&[(0.18, 0.68), (0.10, 0.84)])],
        '\'' => vec![line(&[(0.16, 0.0), (0.10, 0.16)])],
        '-' => vec![line(&[(0.06, 0.42), (0.50, 0.42)])],
        '(' => vec![arc(0.42, 0.36, 0.30, 0.38, 110.0, 250.0)],
        ')' => vec![arc(0.16, 0.36, 0.30, 0.38, -70.0, 70.0)],
        '/' => vec![line(&[(0.08, 0.78), (0.50, -0.06)])],
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;
    use serde_json::json;

    fn scribble() -> Json {
        // A fictional signature: two sweeping strokes and a dot.
        json!([[[40.0, 120.0], [110.0, 40.0], [170.0, 130.0], [240.0, 55.0], [330.0, 115.0], [420.0, 80.0]],
               [[60.0, 150.0], [220.0, 138.0], [400.0, 148.0]], [[300.0, 45.0]]])
    }

    #[test]
    fn rasterised_signature_is_transparent_with_ink() {
        let strokes = vec![vec![(20.0, 90.0), (120.0, 30.0), (220.0, 95.0), (320.0, 45.0)]];
        let (png, w, h) = rasterize(&strokes, (0x1F, 0x38, 0x64), 3.0, Some("Contoh Fiktif")).unwrap();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']), "a PNG");
        let img = image::load_from_memory(&png).unwrap().into_rgba8();
        assert_eq!((img.width(), img.height()), (w, h));
        assert_eq!(img.get_pixel(0, 0)[3], 0, "transparent corner");
        let ink = img.pixels().filter(|p| p[3] > 200).count();
        assert!(ink > 500, "the stroke and printed name drew ink: {ink}");
        assert!(img.pixels().any(|p| p[3] > 200 && p[0] == 0x1F && p[2] == 0x64), "ink colour kept");
        // A typed name alone also draws, and an empty drawing does not.
        assert!(!typed_strokes("Contoh Fiktif").is_empty());
        assert!(rasterize(&[], (0, 0, 0), 3.0, None).is_none());
    }

    #[test]
    fn signature_inserts_moves_resizes_deletes_and_undoes() {
        let mut s = Session::new();
        s.new_workbook();
        let r = s
            .execute("insert.signature", json!({"strokes": scribble(), "name": "Contoh Fiktif", "printName": true, "at": "C3"}))
            .unwrap();
        let id = r["image"].as_u64().unwrap() as u32;
        let images = |s: &Session| s.active().unwrap().wb.active().unwrap().images.clone();
        assert_eq!(images(&s).len(), 1);
        let img = &images(&s)[0];
        assert_eq!(img.anchor.cell.a1(), "C3");
        assert_eq!(img.mime, "image/png");
        assert!(img.anchor.width > 100.0 && img.anchor.height > 20.0 && img.anchor.height < img.anchor.width);
        // Move + resize through the object commands the grid drags use, then delete.
        s.execute("object.move", json!({"kind": "image", "id": id, "at": "E5", "width": 240.0, "height": 90.0})).unwrap();
        assert_eq!(images(&s)[0].anchor.cell.a1(), "E5");
        assert_eq!(images(&s)[0].anchor.width, 240.0);
        s.execute("object.delete", json!({"kind": "image", "id": id})).unwrap();
        assert!(images(&s).is_empty());
        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(images(&s).len(), 1, "undo brings the deleted signature back");
        s.execute("edit.undo", json!({})).unwrap();
        s.execute("edit.undo", json!({})).unwrap();
        assert!(images(&s).is_empty(), "undo removes the inserted signature");
        s.execute("edit.redo", json!({})).unwrap();
        assert_eq!(images(&s).len(), 1);
    }

    #[test]
    fn signature_round_trips_through_xlsx_as_a_picture() {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("insert.signature", json!({"name": "Contoh Fiktif", "at": "B4", "width": 200.0})).unwrap();
        let before = s.active().unwrap().wb.active().unwrap().images[0].clone();
        let bytes = gridcraft_xlsx::write_xlsx(&s.active().unwrap().wb).unwrap();
        let (reopened, _) = gridcraft_xlsx::read_xlsx(&bytes).unwrap();
        let images = &reopened.active().unwrap().images;
        assert_eq!(images.len(), 1, "the signature picture survives save and reopen");
        let after = &images[0];
        assert_eq!(after.mime, "image/png");
        assert_eq!(after.data, before.data, "the PNG itself is preserved");
        assert_eq!(after.anchor.cell.a1(), "B4");
        assert!((after.anchor.width - before.anchor.width).abs() < 2.0, "width {} vs {}", after.anchor.width, before.anchor.width);
        assert!((after.anchor.height - before.anchor.height).abs() < 2.0, "height {} vs {}", after.anchor.height, before.anchor.height);
    }

    #[test]
    fn png_signature_inserts_and_round_trips_through_xlsx() {
        // A ready-made transparent PNG, as the dialog's From Picture mode produces.
        let strokes = vec![vec![(20.0, 90.0), (120.0, 30.0), (220.0, 95.0), (320.0, 45.0)]];
        let (png, px_w, px_h) = rasterize(&strokes, (0x1F, 0x38, 0x64), 3.0, None).unwrap();
        let encoded = crate::io::base64_encode(&png);
        let mut s = Session::new();
        s.new_workbook();
        s.execute("insert.signature", json!({"pngBase64": encoded, "label": "Contoh Fiktif", "at": "C3"})).unwrap();
        let images = &s.active().unwrap().wb.active().unwrap().images;
        assert_eq!(images.len(), 1, "the picture signature is placed");
        let img = &images[0];
        assert_eq!(img.mime, "image/png");
        assert_eq!(img.anchor.cell.a1(), "C3");
        assert_eq!(&*img.data, png.as_slice(), "the supplied PNG is placed as-is");
        assert!(img.anchor.width <= 180.0, "default width is capped: {}", img.anchor.width);
        let ratio = img.anchor.height / img.anchor.width;
        assert!((ratio - px_h as f32 / px_w as f32).abs() < 0.01, "height stays proportional: {ratio}");
        assert_eq!(img.alt, "Signature: Contoh Fiktif");
        // Undo removes it, redo restores it, like the drawn path.
        s.execute("edit.undo", json!({})).unwrap();
        assert!(s.active().unwrap().wb.active().unwrap().images.is_empty());
        s.execute("edit.redo", json!({})).unwrap();
        // And it survives save and reopen as a picture.
        let before = s.active().unwrap().wb.active().unwrap().images[0].clone();
        let bytes = gridcraft_xlsx::write_xlsx(&s.active().unwrap().wb).unwrap();
        let (reopened, _) = gridcraft_xlsx::read_xlsx(&bytes).unwrap();
        let images = &reopened.active().unwrap().images;
        assert_eq!(images.len(), 1, "the picture signature survives save and reopen");
        assert_eq!(images[0].data, before.data, "the PNG itself is preserved");
        assert_eq!(images[0].anchor.cell.a1(), "C3");
        assert!((images[0].anchor.width - before.anchor.width).abs() < 2.0);
        assert!((images[0].anchor.height - before.anchor.height).abs() < 2.0);
    }

    #[test]
    fn bad_png_signature_input_is_refused_and_inserts_nothing() {
        let mut s = Session::new();
        s.new_workbook();
        // Not base64, base64 of non-PNG bytes, and a PNG header with no picture.
        let not_png = crate::io::base64_encode(b"this is not a picture");
        let header_only = crate::io::base64_encode(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3]);
        for bad_params in [
            json!({"pngBase64": "!!! not base64 !!!"}),
            json!({"pngBase64": not_png}),
            json!({"pngBase64": header_only}),
        ] {
            assert!(s.execute("insert.signature", bad_params).is_err());
        }
        assert!(s.active().unwrap().wb.active().unwrap().images.is_empty());
        assert!(s.take_ui_requests().is_empty(), "bad picture input is an error, not the dialog");
    }

    #[test]
    fn bare_signature_command_opens_the_dialog_and_bad_input_inserts_nothing() {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("insert.signature", json!({})).unwrap();
        assert!(matches!(s.take_ui_requests().as_slice(), [crate::UiRequest::Dialog(name, _)] if name == "signature"));
        for bad_params in [
            json!({"strokes": []}),
            json!({"strokes": [[[1.0, 2.0]]]}),
            json!({"name": "Contoh", "color": "navy"}),
            json!({"name": "Contoh", "thickness": 99.0}),
            json!({"strokes": "scribble"}),
        ] {
            assert!(s.execute("insert.signature", bad_params).is_err());
        }
        assert!(s.active().unwrap().wb.active().unwrap().images.is_empty());
    }
}
