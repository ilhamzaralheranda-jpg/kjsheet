//! A frozen picture of a copied range: the cells as they look, rasterised to PNG
//! without egui, so Copy can put an image on the system clipboard and Paste
//! Special ▸ Picture can drop the same image back as a floating picture.
//!
//! Text is drawn from the bundled Plus Jakarta Sans / IBM Plex Mono faces (SIL
//! OFL 1.1, `assets/fonts/`, the same bytes the UI embeds) through skrifa
//! outlines: size, bold, italic (sheared), colour, underline and strike follow
//! the cell, but the workbook's own font family is approximated — a mono face
//! name gets Plex Mono, everything else Jakarta Sans. There is no shaping:
//! kerning, ligatures and right-to-left reordering are not applied, so Arabic
//! or Hebrew text draws in logical order. Fills, borders, alignment, wrap,
//! merges, table styles and conditional formats (data bars, colour scales,
//! differential styles, a simple icon marker) come from the same effective
//! look print uses ([`crate::cmd::print::draw::cell_look`]).

use std::collections::HashMap;
use std::sync::Arc;

use gridcraft_core::{CellRef, RangeRef, Value};
use gridcraft_model::{
    BorderLine, BorderStyle, HAlign, Sheet, Style, Underline, VAlign, VertAlign, Workbook,
};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};

/// Preferred raster scale: two device pixels per grid unit, so the picture
/// stays crisp when shown at the range's own size.
const PREFERRED_SCALE: f32 = 2.0;
/// Caps that keep a huge copy from freezing or running out of memory: at most
/// this many pixels on a side and in total; past them the picture is scaled
/// down (`scaled`) while its placed size still follows the source range.
pub const MAX_SIDE_PX: u32 = 4096;
pub const MAX_PIXELS: u64 = 16_000_000;
/// Above this many cells the picture paints only cells that hold something
/// (plus merges and pictures), so a sparse million-row copy stays cheap;
/// style-only empty cells and table/CF fills on empty cells are then missed.
const FULL_PAINT_CELLS: u64 = 250_000;
/// Most characters of one cell drawn; a longer text is cut (it could not be
/// read at cell size anyway) so a 32k-character cell cannot stall a copy.
const MAX_CELL_CHARS: usize = 4_000;

const JAKARTA: &[u8] = include_bytes!("../../../assets/fonts/PlusJakartaSans-Regular.ttf");
const JAKARTA_BOLD: &[u8] = include_bytes!("../../../assets/fonts/PlusJakartaSans-Bold.ttf");
const PLEX_MONO: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexMono-Regular.ttf");
const PLEX_MONO_MEDIUM: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexMono-Medium.ttf");

/// One frozen range picture, taken at copy time.
#[derive(Clone, Debug)]
pub struct RangePicture {
    pub png: Arc<Vec<u8>>,
    /// PNG pixel size.
    pub px_width: u32,
    pub px_height: u32,
    /// Placed size in grid units: the source range's column widths and row
    /// heights, whatever the raster scale.
    pub width: f32,
    pub height: f32,
    /// The raster was scaled below the preferred resolution to fit the caps.
    pub scaled: bool,
}

/// Renders `range` of sheet `sheet` as it looks in `wb` (the clipboard's frozen
/// snapshot). `None` when the range has no visible size (every row or column
/// hidden) or the PNG cannot be encoded.
pub fn render(wb: &Workbook, sheet: usize, range: RangeRef) -> Option<RangePicture> {
    let sh = wb.sheet(sheet)?;
    let cols: Vec<(u32, f32, f32)> = {
        let mut out = Vec::with_capacity(range.width().min(16_384) as usize);
        let mut x = 0.0f32;
        for col in range.start.col..=range.end.col {
            let w = sh.col_width(col).max(0.0);
            out.push((col, x, w));
            x += w;
        }
        out
    };
    let rows: Vec<(u32, f32, f32)> = {
        let mut out = Vec::new();
        let mut y = 0.0f32;
        for row in range.start.row..=range.end.row {
            let h = sh.row_height(row).max(0.0);
            out.push((row, y, h));
            y += h;
            if out.len() > 1_048_576 {
                break;
            }
        }
        out
    };
    let width = cols.last().map_or(0.0, |&(_, x, w)| x + w);
    let height = rows.last().map_or(0.0, |&(_, y, h)| y + h);
    if width < 1.0 || height < 1.0 {
        return None;
    }
    let scale = PREFERRED_SCALE
        .min(MAX_SIDE_PX as f32 / width)
        .min(MAX_SIDE_PX as f32 / height)
        .min((MAX_PIXELS as f32 / (width * height)).sqrt())
        .max(0.001);
    let px_width = ((width * scale).round() as u32).clamp(1, MAX_SIDE_PX);
    let px_height = ((height * scale).round() as u32).clamp(1, MAX_SIDE_PX);
    let scaled = scale < PREFERRED_SCALE - 0.001;
    // Draw in grid units; the canvas maps them to device pixels.
    let mut painter = Painter::new(px_width, px_height, px_width as f32 / width, px_height as f32 / height);
    painter.fill_rect(Rect::new(0.0, 0.0, width, height), [255, 255, 255], None);
    let geom = Geom { cols: &cols, rows: &rows, range };
    paint_cells(&mut painter, wb, sheet, sh, &geom);
    paint_floating_images(&mut painter, sh, &geom);
    let img = image::RgbaImage::from_raw(px_width, px_height, painter.buf)?;
    let mut bytes = std::io::Cursor::new(Vec::new());
    img.write_to(&mut bytes, image::ImageFormat::Png).ok()?;
    Some(RangePicture { png: Arc::new(bytes.into_inner()), px_width, px_height, width, height, scaled })
}

struct Geom<'a> {
    cols: &'a [(u32, f32, f32)],
    rows: &'a [(u32, f32, f32)],
    range: RangeRef,
}

impl Geom<'_> {
    fn col(&self, col: u32) -> Option<(f32, f32)> {
        self.cols.get(col.checked_sub(self.range.start.col)? as usize).map(|&(_, x, w)| (x, w))
    }
    fn row(&self, row: u32) -> Option<(f32, f32)> {
        self.rows.get(row.checked_sub(self.range.start.row)? as usize).map(|&(_, y, h)| (y, h))
    }
    fn rect(&self, r: RangeRef) -> Option<Rect> {
        let (x, _) = self.col(r.start.col)?;
        let (y, _) = self.row(r.start.row)?;
        let (ex, ew) = self.col(r.end.col)?;
        let (ey, eh) = self.row(r.end.row)?;
        Some(Rect::new(x, y, ex + ew - x, ey + eh - y))
    }
    fn cell_rect(&self, c: CellRef) -> Option<Rect> {
        self.rect(RangeRef::cell(c))
    }
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }
    fn right(&self) -> f32 {
        self.x + self.w
    }
    fn bottom(&self) -> f32 {
        self.y + self.h
    }
    fn intersect(&self, o: Rect) -> Option<Rect> {
        let x = self.x.max(o.x);
        let y = self.y.max(o.y);
        let r = self.right().min(o.right());
        let b = self.bottom().min(o.bottom());
        (r > x && b > y).then(|| Rect::new(x, y, r - x, b - y))
    }
    fn inset(&self, dx: f32, dy: f32) -> Rect {
        Rect::new(self.x + dx, self.y + dy, (self.w - 2.0 * dx).max(0.0), (self.h - 2.0 * dy).max(0.0))
    }
}

/// The cells worth painting, in reading order, merges collapsed to their
/// top-left cell with the merged rectangle.
fn paint_cells(p: &mut Painter, wb: &Workbook, sheet: usize, sh: &Sheet, geom: &Geom<'_>) {
    let range = geom.range;
    // Merged areas touching the range, clipped to it; covered cells are skipped.
    let mut merges: HashMap<CellRef, RangeRef> = HashMap::new();
    let mut covered: std::collections::HashSet<CellRef> = Default::default();
    for m in &sh.merges {
        let Some(clip) = m.intersection(&range) else { continue };
        // The content lives at the merge's own top-left, even when the copy
        // starts inside the merge; then the clipped top-left shows it.
        merges.insert(clip.start, clip);
        if clip.count() <= FULL_PAINT_CELLS {
            for row in clip.start.row..=clip.end.row {
                for col in clip.start.col..=clip.end.col {
                    let c = CellRef::new(row, col);
                    if c != clip.start {
                        covered.insert(c);
                    }
                }
            }
        }
    }
    let full = range.count() <= FULL_PAINT_CELLS;
    let mut cells: Vec<CellRef> = Vec::new();
    if full {
        for row in range.start.row..=range.end.row {
            for col in range.start.col..=range.end.col {
                cells.push(CellRef::new(row, col));
            }
        }
    } else {
        let mut seen: std::collections::HashSet<CellRef> = Default::default();
        let mut push = |c: CellRef, cells: &mut Vec<CellRef>| {
            if range.contains(c) && seen.insert(c) {
                cells.push(c);
            }
        };
        for (c, _) in sh.cells.iter_range(range) {
            push(c, &mut cells);
        }
        for c in sh.spill.keys().chain(sh.cell_pictures.keys()) {
            push(*c, &mut cells);
        }
        for c in merges.keys() {
            push(*c, &mut cells);
        }
        cells.sort();
    }
    // Gridlines first, under fills and borders, as the grid shows them.
    if sh.show_gridlines {
        let grid = [217, 217, 217];
        let whole = Rect::new(0.0, 0.0, geom.cols.last().map_or(0.0, |&(_, x, w)| x + w), geom.rows.last().map_or(0.0, |&(_, y, h)| y + h));
        // Boundaries closer together than a couple of device pixels would
        // merge into a solid wash (and a million-row copy would stamp a
        // million lines), so only spaced boundaries are drawn.
        let mut last = f32::NEG_INFINITY;
        for &(_, x, w) in geom.cols {
            if w > 0.0 && x > 0.0 && (x - last) * p.sx >= 2.0 {
                p.line(x, 0.0, x, whole.h, 1.0 / p.sx, grid, None, None);
                last = x;
            }
        }
        let mut last = f32::NEG_INFINITY;
        for &(_, y, h) in geom.rows {
            if h > 0.0 && y > 0.0 && (y - last) * p.sy >= 2.0 {
                p.line(0.0, y, whole.w, y, 1.0 / p.sy, grid, None, None);
                last = y;
            }
        }
        p.rect_stroke(whole.inset(0.5 / p.sx, 0.5 / p.sy), 1.0 / p.sx.min(p.sy), grid, None);
    }
    let mut cf = crate::cf::CfCache::new();
    // Fills and data bars, then text, then borders, so a neighbour's fill never
    // paints over text that overflows into it and borders stay on top.
    let mut looks: Vec<(CellRef, RangeRef, Rect, crate::cmd::print::draw::Look)> = Vec::with_capacity(cells.len());
    for c in cells {
        if covered.contains(&c) {
            continue;
        }
        let area = merges.get(&c).copied().unwrap_or_else(|| RangeRef::cell(c));
        let Some(rect) = geom.rect(area) else { continue };
        if rect.w <= 0.0 || rect.h <= 0.0 {
            continue;
        }
        // The look of a merged area is its top-left cell's; a copy starting
        // inside a merge reads the merge's own top-left.
        let look_at = sh.merge_at(c).map_or(c, |m| m.start);
        let look = crate::cmd::print::draw::cell_look(wb, sheet, sh, look_at, &mut cf);
        if let Some(fill) = look.fill {
            p.fill_rect(rect, fill, None);
        }
        if let Some(bar) = look.cf.as_ref().and_then(|l| l.bar) {
            paint_data_bar(p, rect, &bar);
        }
        looks.push((look_at, area, rect, look));
    }
    for (c, area, rect, look) in &looks {
        paint_cell_content(p, wb, sh, geom, *c, *area, *rect, look);
    }
    for (_, _, rect, look) in &looks {
        paint_borders(p, wb, *rect, &look.style);
    }
}

fn paint_data_bar(p: &mut Painter, rect: Rect, bar: &crate::cf::DataBarLook) {
    // Excel insets the bar a little from the cell edges.
    let inner = rect.inset(1.0, 2.0);
    if inner.w <= 0.0 || inner.h <= 0.0 {
        return;
    }
    let x0 = inner.x + bar.start.clamp(0.0, 1.0) * inner.w;
    let x1 = inner.x + bar.end.clamp(0.0, 1.0) * inner.w;
    if x1 > x0 {
        let bar_rect = Rect::new(x0, inner.y, x1 - x0, inner.h);
        if bar.gradient {
            // Fade towards white at the far end (the end away from the axis
            // side the bar grows from is approximated by the right end for a
            // bar starting at the left, the left end otherwise).
            let steps = 24;
            for i in 0..steps {
                let t = i as f32 / steps as f32;
                let fade = if bar.start <= 0.001 { t } else { 1.0 - t };
                let mix = |c: u8| (c as f32 + (255.0 - c as f32) * fade * 0.85) as u8;
                let seg = Rect::new(x0 + bar_rect.w * t, inner.y, bar_rect.w / steps as f32 + 0.5, inner.h);
                p.fill_rect(seg, [mix(bar.color[0]), mix(bar.color[1]), mix(bar.color[2])], Some(inner));
            }
        } else {
            p.fill_rect(bar_rect, bar.color, Some(inner));
        }
        if let Some(border) = bar.border {
            p.rect_stroke(bar_rect, 1.0, border, Some(inner));
        }
    }
    if let Some((at, color)) = bar.axis {
        let x = inner.x + at.clamp(0.0, 1.0) * inner.w;
        p.line(x, rect.y, x, rect.bottom(), 1.0, color, None, Some(rect));
    }
}

fn paint_cell_content(p: &mut Painter, wb: &Workbook, sh: &Sheet, geom: &Geom<'_>, c: CellRef, area: RangeRef, rect: Rect, look: &crate::cmd::print::draw::Look) {
    // An in-cell picture fills the cell instead of text.
    if let Some(picture) = sh.cell_pictures.get(&c) {
        if let Some(img) = p.decode_cached(&picture.data) {
            p.blit(&img, rect, Some(rect));
            return;
        }
    }
    if look.cf.as_ref().is_some_and(|l| l.hide_value) {
        paint_icon(p, rect, look);
        return;
    }
    let value = sh.value(c);
    let style = &look.style;
    let (text, mut color, numeric, fill_repeat) = if sh.show_formulas
        && let Some(f) = sh.cell(c).and_then(|x| x.formula.as_ref())
        && !crate::display::formula_hidden(wb, sh, c)
    {
        (format!("={}", f.text), None, false, None)
    } else {
        let formatted = crate::display::format(&value, style.num_fmt.as_str(), wb);
        (formatted.text, formatted.color.and_then(gridcraft_numfmt::FormatColor::rgb), formatted.numeric, formatted.fill)
    };
    if color.is_none() {
        color = style.font.color.resolve(&wb.theme);
    }
    let color = color.unwrap_or([0, 0, 0]);
    paint_icon(p, rect, look);
    if text.is_empty() {
        return;
    }
    let text: String = text.chars().take(MAX_CELL_CHARS).collect();
    paint_text(p, wb, sh, geom, area, rect, style, &text, color, numeric, fill_repeat, &value);
}

/// A conditional-format icon as a simple coloured marker (the icon sets
/// themselves are not drawn): green up, amber flat, red down by position.
fn paint_icon(p: &mut Painter, rect: Rect, look: &crate::cmd::print::draw::Look) {
    let Some((_, index)) = look.cf.as_ref().and_then(|l| l.icon.as_ref()) else { return };
    let size = (rect.h * 0.55).min(14.0);
    if size < 4.0 || rect.w < size + 4.0 {
        return;
    }
    let cx = rect.x + 3.0 + size / 2.0;
    let cy = rect.y + rect.h / 2.0;
    let (color, up) = match index {
        0 => ([192, 0, 0], false),
        1 => ([237, 170, 0], false),
        _ => ([0, 150, 60], true),
    };
    let pts = if up {
        vec![(cx, cy - size / 2.0), (cx + size / 2.0, cy + size / 2.0), (cx - size / 2.0, cy + size / 2.0)]
    } else if *index == 1 {
        vec![(cx + size / 2.0, cy), (cx, cy - size / 2.0), (cx - size / 2.0, cy), (cx, cy + size / 2.0)]
    } else {
        vec![(cx, cy + size / 2.0), (cx + size / 2.0, cy - size / 2.0), (cx - size / 2.0, cy - size / 2.0)]
    };
    p.fill_path(&[pts], color, Some(rect));
}

#[allow(clippy::too_many_arguments)]
fn paint_text(
    p: &mut Painter,
    wb: &Workbook,
    sh: &Sheet,
    geom: &Geom<'_>,
    area: RangeRef,
    rect: Rect,
    style: &Style,
    text: &str,
    color: [u8; 3],
    numeric: bool,
    fill_repeat: Option<(char, usize)>,
    value: &Value,
) {
    let face = Face::for_font(&style.font);
    let mut size = (style.font.size.max(1.0)) * 96.0 / 72.0;
    if style.font.vert != VertAlign::Baseline {
        size *= 0.65;
    }
    let pad = 2.0 + f32::from(style.align.indent) * size * 0.6;
    let avail_w = (rect.w - 2.0 * pad).max(1.0);
    // Repeat fill (`*x`): expand the fill character to the cell width.
    let text_owned;
    let text = match fill_repeat {
        Some((ch, pos)) if pos <= text.len() && text.is_char_boundary(pos) => {
            let rest = format!("{}{}", &text[..pos], &text[pos..]);
            let rest_w = p.text_width(face, size, &rest);
            let ch_w = p.text_width(face, size, &ch.to_string()).max(1.0);
            let n = ((avail_w - rest_w) / ch_w).floor().max(0.0) as usize;
            text_owned = format!("{}{}{}", &text[..pos], ch.to_string().repeat(n.min(500)), &text[pos..]);
            &text_owned
        }
        _ => text,
    };
    let rotated = style.align.rotation != 0;
    let wrap = style.align.wrap && !rotated;
    let mut lines: Vec<String> = Vec::new();
    if style.align.rotation == 255 {
        lines = text.chars().filter(|ch| *ch != '\n').map(|ch| ch.to_string()).collect();
    } else if wrap {
        for para in text.split('\n') {
            wrap_para(p, face, size, para, avail_w, &mut lines);
        }
    } else {
        lines = text.split('\n').map(str::to_string).collect();
    }
    if lines.is_empty() {
        return;
    }
    let line_h = size * 1.22;
    // Shrink to fit: one line scaled down to the cell, as Excel does.
    if style.align.shrink && !wrap && !rotated {
        let widest = lines.iter().map(|l| p.text_width(face, size, l)).fold(0.0f32, f32::max);
        if widest > avail_w && widest > 0.0 {
            size *= (avail_w / widest).max(0.2);
        }
    }
    let line_h = if style.align.shrink { size * 1.22 } else { line_h };
    // A number too wide for its cell shows ###, as in Excel.
    let is_number = matches!(value, Value::Number(_)) || numeric;
    if is_number && !wrap && !rotated && !style.align.shrink {
        let widest = lines.iter().map(|l| p.text_width(face, size, l)).fold(0.0f32, f32::max);
        if widest > avail_w + 0.5 {
            let hash_w = p.text_width(face, size, "#").max(1.0);
            let n = ((avail_w / hash_w).floor() as usize).clamp(1, 200);
            lines = vec!["#".repeat(n)];
        }
    }
    let total_h = line_h * lines.len() as f32;
    let top = match style.align.v {
        VAlign::Top => rect.y + 1.0,
        VAlign::Center | VAlign::Distributed => rect.y + (rect.h - total_h) / 2.0,
        VAlign::Bottom | VAlign::Justify => rect.bottom() - total_h - 1.0,
    };
    let vert_shift = match style.font.vert {
        VertAlign::Superscript => -size * 0.35,
        VertAlign::Subscript => size * 0.2,
        VertAlign::Baseline => 0.0,
    };
    // Text may overflow into empty neighbours when it is not wrapped.
    let clip = if wrap || rotated || is_number {
        rect
    } else {
        overflow_rect(sh, geom, area, rect, style, numeric)
    };
    let angle = if rotated && style.align.rotation != 255 { f32::from(style.align.rotation) } else { 0.0 };
    for (i, line) in lines.iter().enumerate() {
        let w = p.text_width(face, size, line);
        let x = match style.align.h {
            HAlign::Right => rect.right() - pad - w,
            HAlign::Center | HAlign::CenterAcross => rect.x + (rect.w - w) / 2.0,
            HAlign::General if numeric || matches!(value, Value::Number(_)) => rect.right() - pad - w,
            HAlign::General if matches!(value, Value::Bool(_) | Value::Error(_)) => rect.x + (rect.w - w) / 2.0,
            _ => rect.x + pad,
        };
        let baseline = top + line_h * i as f32 + size * 0.92 + vert_shift;
        if angle != 0.0 {
            let cx = rect.x + rect.w / 2.0;
            let cy = rect.y + rect.h / 2.0;
            p.draw_text_rotated(face, size, line, x, baseline, color, style.font.italic, Some(clip), (cx, cy), -angle.to_radians());
        } else {
            p.draw_text(face, size, line, x, baseline, color, style.font.italic, Some(clip));
        }
        if style.font.underline != Underline::None {
            let y = baseline + size * 0.14;
            p.line(x, y, x + w, y, (size / 14.0).max(0.7), color, None, Some(clip));
            if matches!(style.font.underline, Underline::Double | Underline::DoubleAccounting) {
                p.line(x, y + size * 0.12, x + w, y + size * 0.12, (size / 14.0).max(0.7), color, None, Some(clip));
            }
        }
        if style.font.strike {
            let y = baseline - size * 0.32;
            p.line(x, y, x + w, y, (size / 14.0).max(0.7), color, None, Some(clip));
        }
    }
    let _ = wb;
}

/// How far unwrapped text may spill: across neighbouring cells that hold
/// nothing (and are inside the copied range), in the direction it grows.
fn overflow_rect(sh: &Sheet, geom: &Geom<'_>, area: RangeRef, rect: Rect, style: &Style, numeric: bool) -> Rect {
    let right_aligned = style.align.h == HAlign::Right || (style.align.h == HAlign::General && numeric);
    let mut out = rect;
    if right_aligned {
        let mut col = area.start.col;
        while col > geom.range.start.col {
            col -= 1;
            if !sh.value(CellRef::new(area.start.row, col)).is_empty() {
                break;
            }
            if let Some((x, _)) = geom.col(col) {
                out.w += out.x - x;
                out.x = x;
            }
        }
    } else if matches!(style.align.h, HAlign::Left | HAlign::General | HAlign::Fill | HAlign::Justify) {
        let mut col = area.end.col;
        while col < geom.range.end.col {
            col += 1;
            if !sh.value(CellRef::new(area.start.row, col)).is_empty() {
                break;
            }
            if let Some((x, w)) = geom.col(col) {
                out.w = x + w - out.x;
            }
        }
    }
    out
}

fn wrap_para(p: &mut Painter, face: Face, size: f32, para: &str, avail_w: f32, lines: &mut Vec<String>) {
    if para.is_empty() {
        lines.push(String::new());
        return;
    }
    let mut line = String::new();
    for word in para.split(' ') {
        let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if p.text_width(face, size, &candidate) <= avail_w || line.is_empty() {
            // A single word wider than the cell is broken by characters.
            if line.is_empty() && p.text_width(face, size, word) > avail_w {
                let mut piece = String::new();
                for ch in word.chars() {
                    let next = format!("{piece}{ch}");
                    if p.text_width(face, size, &next) > avail_w && !piece.is_empty() {
                        lines.push(std::mem::take(&mut piece));
                        piece = ch.to_string();
                    } else {
                        piece = next;
                    }
                }
                line = piece;
            } else {
                line = candidate;
            }
        } else {
            lines.push(std::mem::take(&mut line));
            line = word.to_string();
        }
        if lines.len() > 2_000 {
            return;
        }
    }
    lines.push(line);
}

fn paint_borders(p: &mut Painter, wb: &Workbook, rect: Rect, style: &Style) {
    let b = &style.borders;
    paint_border_line(p, wb, b.left, rect.x, rect.y, rect.x, rect.bottom());
    paint_border_line(p, wb, b.right, rect.right(), rect.y, rect.right(), rect.bottom());
    paint_border_line(p, wb, b.top, rect.x, rect.y, rect.right(), rect.y);
    paint_border_line(p, wb, b.bottom, rect.x, rect.bottom(), rect.right(), rect.bottom());
    paint_border_line(p, wb, b.diag_down, rect.x, rect.y, rect.right(), rect.bottom());
    paint_border_line(p, wb, b.diag_up, rect.x, rect.bottom(), rect.right(), rect.y);
}

fn paint_border_line(p: &mut Painter, wb: &Workbook, line: BorderLine, x0: f32, y0: f32, x1: f32, y1: f32) {
    if line.style == BorderStyle::None {
        return;
    }
    let color = line.color.resolve(&wb.theme).unwrap_or([0, 0, 0]);
    let (width, dash): (f32, Option<(f32, f32)>) = match line.style {
        BorderStyle::Hair => (0.5, None),
        BorderStyle::Thin => (1.0, None),
        BorderStyle::Medium => (2.0, None),
        BorderStyle::Thick => (3.0, None),
        BorderStyle::Dashed | BorderStyle::MediumDashed => (if line.style == BorderStyle::Dashed { 1.0 } else { 2.0 }, Some((6.0, 3.0))),
        BorderStyle::Dotted => (1.0, Some((1.5, 2.5))),
        BorderStyle::DashDot | BorderStyle::MediumDashDot => (if line.style == BorderStyle::DashDot { 1.0 } else { 2.0 }, Some((8.0, 3.0))),
        BorderStyle::DashDotDot | BorderStyle::MediumDashDotDot => {
            (if line.style == BorderStyle::DashDotDot { 1.0 } else { 2.0 }, Some((8.0, 2.5)))
        }
        BorderStyle::SlantDashDot => (1.0, Some((8.0, 3.0))),
        BorderStyle::Double => {
            // Two thin lines offset either side of the edge.
            let (dx, dy) = if (x1 - x0).abs() > (y1 - y0).abs() { (0.0, 1.2) } else { (1.2, 0.0) };
            p.line(x0 - dx, y0 - dy, x1 - dx, y1 - dy, 1.0, color, None, None);
            p.line(x0 + dx, y0 + dy, x1 + dx, y1 + dy, 1.0, color, None, None);
            return;
        }
        BorderStyle::None => return,
    };
    p.line(x0, y0, x1, y1, width, color, dash, None);
}

/// Floating pictures anchored inside the range, clipped to it. Shapes, charts
/// and sparklines are not drawn.
fn paint_floating_images(p: &mut Painter, sh: &Sheet, geom: &Geom<'_>) {
    let whole = Rect::new(0.0, 0.0, geom.cols.last().map_or(0.0, |&(_, x, w)| x + w), geom.rows.last().map_or(0.0, |&(_, y, h)| y + h));
    for img in &sh.images {
        if !geom.range.contains(img.anchor.cell) {
            continue;
        }
        let Some(cell) = geom.cell_rect(img.anchor.cell) else { continue };
        let rect = Rect::new(cell.x + img.anchor.dx, cell.y + img.anchor.dy, img.anchor.width, img.anchor.height);
        if rect.w <= 0.0 || rect.h <= 0.0 || rect.intersect(whole).is_none() {
            continue;
        }
        if let Some(decoded) = p.decode_cached(&img.data) {
            p.blit(&decoded, rect, Some(whole));
        }
    }
}

fn decode_picture(data: &[u8]) -> Option<image::RgbaImage> {
    if data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let reader = image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format().ok()?;
    let (w, h) = reader.into_dimensions().ok()?;
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 16_000_000 {
        return None;
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    Some(reader.decode().ok()?.into_rgba8())
}

// ------------------------------------------------------------------- faces

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Face {
    Sans,
    SansBold,
    Mono,
    MonoBold,
}

impl Face {
    fn for_font(font: &gridcraft_model::Font) -> Face {
        let name = font.name.to_ascii_lowercase();
        let mono = ["mono", "courier", "consolas", "menlo", "typewriter"].iter().any(|m| name.contains(m));
        match (mono, font.bold) {
            (true, true) => Face::MonoBold,
            (true, false) => Face::Mono,
            (false, true) => Face::SansBold,
            (false, false) => Face::Sans,
        }
    }
    fn bytes(self) -> &'static [u8] {
        match self {
            Face::Sans => JAKARTA,
            Face::SansBold => JAKARTA_BOLD,
            Face::Mono => PLEX_MONO,
            Face::MonoBold => PLEX_MONO_MEDIUM,
        }
    }
}

/// One glyph's flattened outline in a 1000-unit em, y up from the baseline.
struct Glyph {
    advance: f32,
    contours: Vec<Vec<(f32, f32)>>,
}

struct Pen {
    contours: Vec<Vec<(f32, f32)>>,
    current: Vec<(f32, f32)>,
    point: (f32, f32),
    points: usize,
}

impl Pen {
    fn push(&mut self, x: f32, y: f32) {
        if self.points < 20_000 {
            self.current.push((x, y));
            self.points += 1;
        }
        self.point = (x, y);
    }
    fn curve(&mut self, c1: (f32, f32), c2: (f32, f32), end: (f32, f32)) {
        let start = self.point;
        let steps = 12;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let mt = 1.0 - t;
            let x = mt * mt * mt * start.0 + 3.0 * mt * mt * t * c1.0 + 3.0 * mt * t * t * c2.0 + t * t * t * end.0;
            let y = mt * mt * mt * start.1 + 3.0 * mt * mt * t * c1.1 + 3.0 * mt * t * t * c2.1 + t * t * t * end.1;
            self.push(x, y);
        }
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.current.len() > 1 {
            self.contours.push(std::mem::take(&mut self.current));
        } else {
            self.current.clear();
        }
        self.push(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.push(x, y);
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let start = self.point;
        self.curve(
            (start.0 + (cx - start.0) * 2.0 / 3.0, start.1 + (cy - start.1) * 2.0 / 3.0),
            (x + (cx - x) * 2.0 / 3.0, y + (cy - y) * 2.0 / 3.0),
            (x, y),
        );
    }
    fn curve_to(&mut self, cx: f32, cy: f32, dx: f32, dy: f32, x: f32, y: f32) {
        self.curve((cx, cy), (dx, dy), (x, y));
    }
    fn close(&mut self) {
        if self.current.len() > 1 {
            self.contours.push(std::mem::take(&mut self.current));
        } else {
            self.current.clear();
        }
    }
}

// ----------------------------------------------------------------- painter

struct Painter {
    buf: Vec<u8>,
    w: u32,
    h: u32,
    /// Device pixels per grid unit.
    sx: f32,
    sy: f32,
    glyphs: HashMap<(Face, char), Arc<Glyph>>,
    pictures: HashMap<(usize, usize), Option<Arc<image::RgbaImage>>>,
}

impl Painter {
    fn new(w: u32, h: u32, sx: f32, sy: f32) -> Painter {
        Painter { buf: vec![255; (w * h * 4) as usize], w, h, sx, sy, glyphs: HashMap::new(), pictures: HashMap::new() }
    }

    fn blend(&mut self, x: i32, y: i32, color: [u8; 3], alpha: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || alpha <= 0.0 {
            return;
        }
        let a = alpha.clamp(0.0, 1.0);
        let i = ((y as u32 * self.w + x as u32) * 4) as usize;
        if let Some(px) = self.buf.get_mut(i..i + 4) {
            for k in 0..3 {
                px[k] = (color[k] as f32 * a + px[k] as f32 * (1.0 - a)).round() as u8;
            }
            px[3] = 255;
        }
    }

    fn fill_rect(&mut self, r: Rect, color: [u8; 3], clip: Option<Rect>) {
        let r = match clip {
            Some(c) => match r.intersect(c) {
                Some(r) => r,
                None => return,
            },
            None => r,
        };
        let x0 = (r.x * self.sx).floor() as i32;
        let x1 = (r.right() * self.sx).ceil() as i32;
        let y0 = (r.y * self.sy).floor() as i32;
        let y1 = (r.bottom() * self.sy).ceil() as i32;
        for y in y0.max(0)..y1.min(self.h as i32) {
            let cov_y = ((r.bottom() * self.sy).min(y as f32 + 1.0) - (r.y * self.sy).max(y as f32)).clamp(0.0, 1.0);
            for x in x0.max(0)..x1.min(self.w as i32) {
                let cov_x = ((r.right() * self.sx).min(x as f32 + 1.0) - (r.x * self.sx).max(x as f32)).clamp(0.0, 1.0);
                self.blend(x, y, color, cov_x * cov_y);
            }
        }
    }

    fn rect_stroke(&mut self, r: Rect, width: f32, color: [u8; 3], clip: Option<Rect>) {
        self.line(r.x, r.y, r.right(), r.y, width, color, None, clip);
        self.line(r.x, r.bottom(), r.right(), r.bottom(), width, color, None, clip);
        self.line(r.x, r.y, r.x, r.bottom(), width, color, None, clip);
        self.line(r.right(), r.y, r.right(), r.bottom(), width, color, None, clip);
    }

    #[allow(clippy::too_many_arguments)]
    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, color: [u8; 3], dash: Option<(f32, f32)>, clip: Option<Rect>) {
        let len = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
        if len <= 0.0 || width <= 0.0 {
            return;
        }
        // Stamp along the segment at sub-pixel steps (device space).
        let dev_len = len * self.sx.max(self.sy);
        let steps = (dev_len * 2.0).ceil().clamp(1.0, 200_000.0) as u32;
        let radius = width / 2.0;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            if let Some((on, off)) = dash
                && (t * len) % (on + off) > on
            {
                continue;
            }
            let cx = x0 + (x1 - x0) * t;
            let cy = y0 + (y1 - y0) * t;
            self.stamp(cx, cy, radius, color, clip);
        }
    }

    fn stamp(&mut self, cx: f32, cy: f32, radius: f32, color: [u8; 3], clip: Option<Rect>) {
        let rx = (radius * self.sx).max(0.5);
        let ry = (radius * self.sy).max(0.5);
        let px = cx * self.sx;
        let py = cy * self.sy;
        let x0 = (px - rx - 1.0).floor() as i32;
        let x1 = (px + rx + 1.0).ceil() as i32;
        let y0 = (py - ry - 1.0).floor() as i32;
        let y1 = (py + ry + 1.0).ceil() as i32;
        for y in y0.max(0)..y1.min(self.h as i32) {
            for x in x0.max(0)..x1.min(self.w as i32) {
                if let Some(c) = clip {
                    let gx = (x as f32 + 0.5) / self.sx;
                    let gy = (y as f32 + 0.5) / self.sy;
                    if gx < c.x || gx > c.right() || gy < c.y || gy > c.bottom() {
                        continue;
                    }
                }
                let d = (((x as f32 + 0.5 - px) / rx).powi(2) + ((y as f32 + 0.5 - py) / ry).powi(2)).sqrt();
                self.blend(x, y, color, (1.5 - d).clamp(0.0, 1.0));
            }
        }
    }

    /// Even-odd scanline fill of polygons in grid units, anti-aliased with
    /// four vertical sub-samples and exact horizontal coverage.
    fn fill_path(&mut self, contours: &[Vec<(f32, f32)>], color: [u8; 3], clip: Option<Rect>) {
        // Edges in device pixels: (top, bottom, x at top, dx/dy).
        let mut edges: Vec<[f32; 4]> = Vec::new();
        let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
        for contour in contours {
            if contour.len() < 3 {
                continue;
            }
            for i in 0..contour.len() {
                let a = contour[i];
                let b = contour[(i + 1) % contour.len()];
                let (ax, ay) = (a.0 * self.sx, a.1 * self.sy);
                let (bx, by) = (b.0 * self.sx, b.1 * self.sy);
                if ay == by {
                    continue;
                }
                let (top, bottom, x_top, x_bottom) = if ay < by { (ay, by, ax, bx) } else { (by, ay, bx, ax) };
                min_y = min_y.min(top);
                max_y = max_y.max(bottom);
                edges.push([top, bottom, x_top, (x_bottom - x_top) / (bottom - top)]);
            }
        }
        if edges.is_empty() {
            return;
        }
        let (clip_x0, clip_x1, clip_y0, clip_y1) = match clip {
            Some(c) => (c.x * self.sx, c.right() * self.sx, c.y * self.sy, c.bottom() * self.sy),
            None => (0.0, self.w as f32, 0.0, self.h as f32),
        };
        let y_start = (min_y.floor() as i32).max(clip_y0.floor() as i32).max(0);
        let y_end = (max_y.ceil() as i32).min(clip_y1.ceil() as i32).min(self.h as i32);
        const SUB: usize = 4;
        let mut crossings: Vec<f32> = Vec::new();
        let mut coverage: HashMap<i32, f32> = HashMap::new();
        for y in y_start..y_end {
            coverage.clear();
            for sub in 0..SUB {
                let sy = y as f32 + (sub as f32 + 0.5) / SUB as f32;
                if sy < clip_y0 || sy > clip_y1 {
                    continue;
                }
                crossings.clear();
                for e in &edges {
                    if sy >= e[0] && sy < e[1] {
                        crossings.push(e[2] + e[3] * (sy - e[0]));
                    }
                }
                crossings.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                for pair in crossings.chunks_exact(2) {
                    let (mut xa, mut xb) = (pair[0], pair[1]);
                    xa = xa.max(clip_x0);
                    xb = xb.min(clip_x1);
                    if xb <= xa {
                        continue;
                    }
                    let mut x = xa.floor() as i32;
                    while (x as f32) < xb {
                        let cov = (xb.min(x as f32 + 1.0) - xa.max(x as f32)).clamp(0.0, 1.0) / SUB as f32;
                        if cov > 0.0 {
                            *coverage.entry(x).or_default() += cov;
                        }
                        x += 1;
                    }
                }
            }
            for (&x, &cov) in &coverage {
                self.blend(x, y, color, cov);
            }
        }
    }

    fn blit(&mut self, img: &image::RgbaImage, full: Rect, clip: Option<Rect>) {
        let dest = match clip {
            Some(c) => match full.intersect(c) {
                Some(d) => d,
                None => return,
            },
            None => full,
        };
        let x0 = (dest.x * self.sx).floor() as i32;
        let x1 = (dest.right() * self.sx).ceil() as i32;
        let y0 = (dest.y * self.sy).floor() as i32;
        let y1 = (dest.bottom() * self.sy).ceil() as i32;
        for y in y0.max(0)..y1.min(self.h as i32) {
            let v = ((y as f32 + 0.5) / self.sy - full.y) / full.h.max(0.001);
            let sy = (v * img.height() as f32).floor().clamp(0.0, img.height() as f32 - 1.0) as u32;
            for x in x0.max(0)..x1.min(self.w as i32) {
                let u = ((x as f32 + 0.5) / self.sx - full.x) / full.w.max(0.001);
                let sx = (u * img.width() as f32).floor().clamp(0.0, img.width() as f32 - 1.0) as u32;
                let px = img.get_pixel(sx, sy).0;
                self.blend(x, y, [px[0], px[1], px[2]], px[3] as f32 / 255.0);
            }
        }
    }

    /// Decodes a picture once per copy, however many cells show it.
    fn decode_cached(&mut self, data: &[u8]) -> Option<Arc<image::RgbaImage>> {
        let key = (data.as_ptr() as usize, data.len());
        if let Some(hit) = self.pictures.get(&key) {
            return hit.clone();
        }
        let decoded = decode_picture(data).map(Arc::new);
        if self.pictures.len() < 256 {
            self.pictures.insert(key, decoded.clone());
        }
        decoded
    }

    fn glyph(&mut self, face: Face, ch: char) -> Arc<Glyph> {
        if let Some(g) = self.glyphs.get(&(face, ch)) {
            return g.clone();
        }
        let glyph = Arc::new(load_glyph(face, ch));
        if self.glyphs.len() < 8_192 {
            self.glyphs.insert((face, ch), glyph.clone());
        }
        glyph
    }

    fn text_width(&mut self, face: Face, size: f32, text: &str) -> f32 {
        text.chars().map(|ch| self.glyph(face, ch).advance).sum::<f32>() * size / 1000.0
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text(&mut self, face: Face, size: f32, text: &str, x: f32, baseline: f32, color: [u8; 3], italic: bool, clip: Option<Rect>) {
        self.draw_text_rotated(face, size, text, x, baseline, color, italic, clip, (x, baseline), 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text_rotated(
        &mut self,
        face: Face,
        size: f32,
        text: &str,
        x: f32,
        baseline: f32,
        color: [u8; 3],
        italic: bool,
        clip: Option<Rect>,
        center: (f32, f32),
        angle: f32,
    ) {
        let k = size / 1000.0;
        let shear = if italic { 0.21 } else { 0.0 };
        let (sin, cos) = angle.sin_cos();
        let mut pen_x = x;
        for ch in text.chars() {
            let glyph = self.glyph(face, ch);
            if !glyph.contours.is_empty() {
                // Glyph space is y-up from the baseline; the canvas is y-down.
                // Italic shears x by the height above the baseline, then the
                // whole line rotates about the cell centre.
                let contours: Vec<Vec<(f32, f32)>> = glyph
                    .contours
                    .iter()
                    .map(|c| {
                        c.iter()
                            .map(|&(gx, gy)| {
                                let px = pen_x + gx * k + shear * gy * k;
                                let py = baseline - gy * k;
                                let (dx, dy) = (px - center.0, py - center.1);
                                (center.0 + dx * cos - dy * sin, center.1 + dx * sin + dy * cos)
                            })
                            .collect()
                    })
                    .collect();
                self.fill_path(&contours, color, clip);
            }
            pen_x += glyph.advance * k;
        }
    }
}

fn load_glyph(face: Face, ch: char) -> Glyph {
    let fallback = Glyph { advance: 500.0, contours: Vec::new() };
    let Ok(font) = FontRef::from_index(face.bytes(), 0) else { return fallback };
    let gid = font.charmap().map(ch).unwrap_or_default();
    let metrics = font.glyph_metrics(Size::new(1000.0), LocationRef::default());
    let advance = metrics.advance_width(gid).unwrap_or(500.0);
    let mut pen = Pen { contours: Vec::new(), current: Vec::new(), point: (0.0, 0.0), points: 0 };
    if let Some(outline) = font.outline_glyphs().get(gid) {
        let _ = outline.draw(DrawSettings::unhinted(Size::new(1000.0), LocationRef::default()), &mut pen);
    }
    if pen.current.len() > 1 {
        pen.contours.push(pen.current);
    }
    Glyph { advance, contours: pen.contours }
}

