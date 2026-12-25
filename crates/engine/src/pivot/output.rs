use super::items::{Acc, FieldItems, Node, is_collapsed};
use super::{
    BorderLine, BorderStyle, Color, Fill, HAlign, HashMap, MAX_COLS, MAX_OUTPUT_CELLS, MAX_ROWS, NumFmt, PivotDataCell, PivotField, PivotLayout,
    PivotTable, Style, Value,
};

// ---------------------------------------------------------------- output

/// What a report cell is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum CellKind {
    Empty,
    Header,
    RowLabel,
    ColLabel,
    Data,
    Subtotal,
    GrandTotal,
    Filter,
    Placeholder,
}

/// What a report row is (for row-wide styling).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum RowKind {
    Filter,
    Blank,
    Header,
    /// Item row; `true` for a parent item (bold).
    Item(bool),
    Subtotal,
    Grand,
    Placeholder,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutCell {
    pub value: Value,
    pub kind: CellKind,
    pub indent: u8,
    pub num_fmt: Option<String>,
}

impl OutCell {
    fn empty() -> OutCell {
        OutCell { value: Value::Empty, kind: CellKind::Empty, indent: 0, num_fmt: None }
    }
}

/// A computed report: a dense grid relative to its top-left, with row kinds.
#[derive(Clone, Debug)]
pub struct Output {
    pub grid: Vec<Vec<OutCell>>,
    pub row_kinds: Vec<RowKind>,
    /// Rows above the body (report filters plus a blank row).
    pub body_offset: u32,
    pub width: u32,
    /// Grid rows of the innermost (or collapsed) items: a PivotChart's categories.
    pub chart_rows: Vec<u32>,
    /// Grid columns of item (not total) values with their series names: a PivotChart's series.
    pub chart_cols: Vec<(u32, String)>,
    /// Grid column holding the innermost row labels (`None` without row fields).
    pub label_col: Option<u32>,
    /// Every value cell with the items that locate it (for GETPIVOTDATA).
    pub data: Vec<PivotDataCell>,
}

impl Output {
    pub fn height(&self) -> u32 {
        self.grid.len() as u32
    }
    /// Value at (row, col) relative to the top-left.
    pub fn value(&self, r: usize, c: usize) -> Value {
        self.grid.get(r).and_then(|row| row.get(c)).map(|x| x.value.clone()).unwrap_or_default()
    }
}

pub(super) struct Grid {
    pub(super) rows: Vec<Vec<OutCell>>,
    pub(super) kinds: Vec<RowKind>,
    pub(super) width: usize,
}

impl Grid {
    pub(super) fn push_row(&mut self, kind: RowKind) -> Result<usize, String> {
        if (self.rows.len() as u64 + 1) * self.width.max(1) as u64 > MAX_OUTPUT_CELLS || self.rows.len() as u64 >= MAX_ROWS as u64 {
            return Err("The PivotTable report is too large.".into());
        }
        self.rows.push(vec![OutCell::empty(); self.width]);
        self.kinds.push(kind);
        Ok(self.rows.len() - 1)
    }
    pub(super) fn set(&mut self, r: usize, c: usize, value: Value, kind: CellKind, indent: u8, fmt: Option<String>) {
        if let Some(cell) = self.rows.get_mut(r).and_then(|row| row.get_mut(c)) {
            *cell = OutCell { value, kind, indent, num_fmt: fmt };
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LineKind {
    Item(bool),
    Subtotal,
    Grand,
}

pub(super) struct Line {
    pub(super) kind: LineKind,
    /// A category of a PivotChart: an innermost (or collapsed) item.
    pub(super) leaf: bool,
    pub(super) path: Vec<u32>,
    pub(super) values: bool,
    /// (column, value, indent, number format)
    pub(super) labels: Vec<(usize, Value, u8, Option<String>)>,
    /// The value field of the line when Σ Values sits in Rows (`None`: one per data column).
    pub(super) vi: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ColKind {
    Leaf,
    Subtotal,
    Grand,
}

/// Longest item caption Excel keeps; a subtotal caption repeats its parent's label for every value
/// field at every level, so a long source label is cut rather than multiplied.
const MAX_CAPTION_LABEL_CHARS: usize = 255;

/// `label` (cut to [`MAX_CAPTION_LABEL_CHARS`]) and `suffix`, as in "East Total".
pub(super) fn caption(label: &str, suffix: &str) -> String {
    let mut out: String = label.chars().take(MAX_CAPTION_LABEL_CHARS).collect();
    out.push(' ');
    out.push_str(suffix);
    out
}

pub(super) struct ColSpec {
    pub(super) kind: ColKind,
    pub(super) path: Vec<u32>,
}

pub(super) struct Ctx<'a> {
    pub(super) pt: &'a PivotTable,
    pub(super) rows: Vec<&'a PivotField>,
    pub(super) row_items: Vec<FieldItems>,
    pub(super) row_fmts: Vec<String>,
    /// Depth of Σ Values among the row fields when it sits in Rows (two or more value fields).
    pub(super) vpos: Option<usize>,
    /// Value field captions.
    pub(super) val_names: Vec<String>,
}

/// A label cell of a report line: (column, value, indent, number format).
type Label = (usize, Value, u8, Option<String>);

/// Whether an axis field shows subtotals (its own setting, else the table's).
pub(super) fn shows_subtotals(pt: &PivotTable, f: Option<&&PivotField>) -> bool {
    f.and_then(|f| f.subtotal).unwrap_or(pt.subtotals)
}

impl Ctx<'_> {
    /// (shown value, number format, item label, shown label) of a row item.
    fn label_cell(&self, depth: usize, item: u32) -> (Value, Option<String>, String, String) {
        let Some(it) = self.row_items.get(depth).and_then(|fi| fi.get(item)) else {
            return (Value::Empty, None, String::new(), String::new());
        };
        let fmt = if it.formatted && it.caption.is_none() { self.row_fmts.get(depth).cloned() } else { None };
        (it.shown_value(), fmt, it.label.clone(), it.shown_label().to_string())
    }

    /// (column, indent) of a row level (Σ Values counts as a level) in Compact/Outline form.
    fn level_cell(&self, level: usize) -> (usize, u8) {
        if self.pt.layout == PivotLayout::Outline { (level, 0) } else { (0, level.min(250) as u8) }
    }

    /// Σ Values comes right here, at row field depth `depth` (`vi`: the value field already chosen above).
    fn values_here(&self, depth: usize, vi: Option<usize>) -> bool {
        vi.is_none() && self.vpos == Some(depth)
    }

    /// Per-value subtotal lines of an item with Σ Values below it ("East Sum of Sales").
    fn value_subtotals(&self, col: usize, indent: u8, label: &str, prefix: &[u32], out: &mut Vec<Line>) {
        for (vi, name) in self.val_names.iter().enumerate() {
            out.push(Line {
                kind: LineKind::Subtotal,
                leaf: false,
                path: prefix.to_vec(),
                values: true,
                labels: vec![(col, Value::text(caption(label, name)), indent, None)],
                vi: Some(vi),
            });
        }
    }

    /// The Σ Values level at row field depth `depth`: one item per value field, each followed by
    /// the row fields below it (`nodes`) or, innermost, holding that value.
    fn flatten_values(&self, nodes: &[Node], depth: usize, prefix: &mut Vec<u32>, repeat: &mut Vec<Label>, out: &mut Vec<Line>) {
        let (col, indent) = self.level_cell(depth);
        for (vi, name) in self.val_names.iter().enumerate() {
            let mut labels = repeat.clone();
            labels.push((col, Value::text(name.as_str()), indent, None));
            let leaf = nodes.is_empty();
            out.push(Line { kind: LineKind::Item(!leaf), leaf, path: prefix.clone(), values: leaf, labels, vi: Some(vi) });
            if !leaf {
                self.flatten(nodes, depth, Some(vi), prefix, repeat, out);
            }
        }
    }

    /// Compact and Outline rows. `repeat` holds the labels of enclosing items repeated on each
    /// row (Outline, Repeat Item Labels).
    pub(super) fn flatten(
        &self,
        nodes: &[Node],
        depth: usize,
        vi: Option<usize>,
        prefix: &mut Vec<u32>,
        repeat: &mut Vec<Label>,
        out: &mut Vec<Line>,
    ) {
        if self.values_here(depth, vi) {
            self.flatten_values(nodes, depth, prefix, repeat, out);
            return;
        }
        let n = self.rows.len();
        let outline = self.pt.layout == PivotLayout::Outline;
        let field = self.rows.get(depth);
        let subtotals = shows_subtotals(self.pt, field);
        // Σ Values still to come below this level: totals need one line per value field.
        let values_below = vi.is_none() && self.vpos.is_some();
        let (col, indent) = self.level_cell(depth + usize::from(vi.is_some() && self.vpos.is_some()));
        for node in nodes {
            prefix.push(node.item);
            let (v, fmt, label, shown) = self.label_cell(depth, node.item);
            let collapsed = depth + 1 < n && field.is_some_and(|f| is_collapsed(f, &label));
            let leaf = depth + 1 >= n || collapsed || node.children.is_empty();
            let mut labels = repeat.clone();
            labels.push((col, v.clone(), indent, fmt.clone()));
            let pushed = !leaf && outline && field.is_some_and(|f| f.repeat_labels);
            if leaf && !values_below {
                out.push(Line { kind: LineKind::Item(depth + 1 < n), leaf: true, path: prefix.clone(), values: true, labels, vi });
            } else if leaf {
                out.push(Line { kind: LineKind::Item(true), leaf: false, path: prefix.clone(), values: false, labels, vi });
                // Outline gives each level its own column, so the captions go in the Values
                // column even when the levels between are collapsed away.
                let level = if outline { self.vpos.unwrap_or(depth + 1) } else { depth + 1 };
                self.flatten_values(&[], level, prefix, repeat, out);
            } else if values_below {
                // Subtotals per value field, below the group (one line can't hold them all).
                out.push(Line { kind: LineKind::Item(true), leaf: false, path: prefix.clone(), values: false, labels, vi });
                if pushed {
                    repeat.push((col, v, indent, fmt));
                }
                self.flatten(&node.children, depth + 1, None, prefix, repeat, out);
                if pushed {
                    repeat.pop();
                }
                if subtotals {
                    self.value_subtotals(col, indent, &shown, prefix, out);
                }
            } else {
                let top = subtotals && self.pt.subtotals_top;
                out.push(Line { kind: LineKind::Item(true), leaf: false, path: prefix.clone(), values: top, labels, vi });
                if pushed {
                    repeat.push((col, v, indent, fmt));
                }
                self.flatten(&node.children, depth + 1, vi, prefix, repeat, out);
                if pushed {
                    repeat.pop();
                }
                if subtotals && !self.pt.subtotals_top {
                    out.push(Line {
                        kind: LineKind::Subtotal,
                        leaf: false,
                        path: prefix.clone(),
                        values: true,
                        labels: vec![(col, Value::text(caption(&shown, "Total")), indent, None)],
                        vi,
                    });
                }
            }
            prefix.pop();
        }
    }

    /// Tabular form of [`Self::flatten_values`]: the first line also carries the parents' labels.
    fn flatten_tabular_values(
        &self,
        nodes: &[Node],
        depth: usize,
        prefix: &mut Vec<u32>,
        pending: &[Label],
        repeat: &mut Vec<Label>,
        out: &mut Vec<Line>,
    ) {
        for (vi, name) in self.val_names.iter().enumerate() {
            let mut labels: Vec<Label> = if vi == 0 { pending.to_vec() } else { repeat.clone() };
            labels.push((depth, Value::text(name.as_str()), 0, None));
            if nodes.is_empty() {
                out.push(Line { kind: LineKind::Item(false), leaf: true, path: prefix.clone(), values: true, labels, vi: Some(vi) });
            } else {
                self.flatten_tabular(nodes, depth, Some(vi), prefix, &labels, repeat, out);
            }
        }
    }

    /// Tabular rows: an item's label sits on its first child's row (`pending`); `repeat` holds
    /// the labels of enclosing items repeated on the other rows (Repeat Item Labels).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn flatten_tabular(
        &self,
        nodes: &[Node],
        depth: usize,
        vi: Option<usize>,
        prefix: &mut Vec<u32>,
        pending: &[Label],
        repeat: &mut Vec<Label>,
        out: &mut Vec<Line>,
    ) {
        if self.values_here(depth, vi) {
            self.flatten_tabular_values(nodes, depth, prefix, pending, repeat, out);
            return;
        }
        let n = self.rows.len();
        let field = self.rows.get(depth);
        let values_below = vi.is_none() && self.vpos.is_some();
        let col = depth + usize::from(vi.is_some() && self.vpos.is_some());
        for (i, node) in nodes.iter().enumerate() {
            prefix.push(node.item);
            let (v, fmt, label, shown) = self.label_cell(depth, node.item);
            let mut labels: Vec<Label> = if i == 0 { pending.to_vec() } else { repeat.clone() };
            labels.push((col, v.clone(), 0, fmt.clone()));
            let collapsed = depth + 1 < n && field.is_some_and(|f| is_collapsed(f, &label));
            if depth + 1 >= n || collapsed || node.children.is_empty() {
                if values_below {
                    self.flatten_tabular_values(&[], self.vpos.unwrap_or(depth + 1), prefix, &labels, repeat, out);
                } else {
                    out.push(Line { kind: LineKind::Item(false), leaf: true, path: prefix.clone(), values: true, labels, vi });
                }
            } else {
                let pushed = field.is_some_and(|f| f.repeat_labels);
                if pushed {
                    repeat.push((col, v, 0, fmt));
                }
                self.flatten_tabular(&node.children, depth + 1, vi, prefix, &labels, repeat, out);
                if pushed {
                    repeat.pop();
                }
                let subtotals = shows_subtotals(self.pt, field);
                if subtotals && values_below {
                    self.value_subtotals(col, 0, &shown, prefix, out);
                } else if subtotals {
                    out.push(Line {
                        kind: LineKind::Subtotal,
                        leaf: false,
                        path: prefix.clone(),
                        values: true,
                        labels: vec![(col, Value::text(caption(&shown, "Total")), 0, None)],
                        vi,
                    });
                }
            }
            prefix.pop();
        }
    }
}

pub(super) fn flatten_cols(
    nodes: &[Node],
    depth: usize,
    fields: &[&PivotField],
    items: &[FieldItems],
    pt: &PivotTable,
    prefix: &mut Vec<u32>,
    out: &mut Vec<ColSpec>,
) {
    let n = fields.len();
    let field = fields.get(depth);
    for node in nodes {
        prefix.push(node.item);
        let label = items.get(depth).map(|fi| fi.label(node.item)).unwrap_or_default();
        let collapsed = depth + 1 < n && field.is_some_and(|f| is_collapsed(f, &label));
        if depth + 1 >= n || collapsed || node.children.is_empty() {
            out.push(ColSpec { kind: ColKind::Leaf, path: prefix.clone() });
        } else {
            flatten_cols(&node.children, depth + 1, fields, items, pt, prefix, out);
            if shows_subtotals(pt, field) {
                out.push(ColSpec { kind: ColKind::Subtotal, path: prefix.clone() });
            }
        }
        prefix.pop();
    }
}

pub(super) type AggMap = HashMap<(Vec<u32>, Vec<u32>), Vec<Acc>>;

/// Where a value field's numbers come from.
#[derive(Clone, Copy)]
pub(super) enum ValSrc {
    /// A source column.
    Col(usize),
    /// A calculated field (index into the PivotTable's calculated fields).
    Calc(usize),
}

/// True when `col_groups` distinct column leaves (plus the grand-total column) times `values` value fields
/// (at least one data column per group) already exceed the sheet width. This is a lower bound on the final column count.
pub(super) fn data_cols_exceed_sheet(col_groups: usize, grand_total: bool, values: usize) -> bool {
    (col_groups + usize::from(grand_total)).saturating_mul(values.max(1)) > MAX_COLS as usize
}

// ---------------------------------------------------------------- styling and writing

/// Colours for a PivotTable style name (our own palette, keyed by the familiar
/// `PivotStyleLight1…28 / Medium1…28 / Dark1…28` names, so a style a file names keeps its
/// family and accent). The header is a firm block of the accent in every family — Light
/// a mid tint with dark text, Medium the accent itself, Dark near-black — over softly
/// banded item rows, so the report reads as one table at a glance. A report whose style
/// names nothing known (or nothing at all) takes the house green.
pub(super) struct Look {
    header_fill: Color,
    header_font: Color,
    /// The strong rule colour (under the header, over the grand total).
    line: Color,
    /// The hairline between item rows and around the report.
    soft_line: Color,
    band_fill: Color,
    parent_fill: Color,
    subtotal_fill: Color,
    grand_fill: Color,
    grand_font: Color,
    filter_fill: Color,
}

pub(super) fn look(style: &str) -> Look {
    let rest = style.strip_prefix("PivotStyle").unwrap_or(style);
    let parsed = ["Light", "Medium", "Dark"].iter().find_map(|f| {
        let n = rest.strip_prefix(f)?.parse::<u32>().ok()?;
        (1..=28).contains(&n).then_some((*f, n))
    });
    let Some((fam, n)) = parsed else {
        // No style named: the professional spreadsheet green, as explicit colours so it
        // stays green whatever theme the workbook carries.
        let green = Color::rgb(0x21, 0x73, 0x46);
        return Look {
            header_fill: green,
            header_font: Color::Theme(0, 0),
            line: Color::rgb(0x1B, 0x5E, 0x38),
            soft_line: Color::rgb(0xB7, 0xD3, 0xBE),
            band_fill: Color::rgb(0xEA, 0xF3, 0xEC),
            parent_fill: Color::rgb(0xD9, 0xEA, 0xD9),
            subtotal_fill: Color::rgb(0xC4, 0xDF, 0xC6),
            grand_fill: green,
            grand_font: Color::Theme(0, 0),
            filter_fill: Color::rgb(0xEA, 0xF3, 0xEC),
        };
    };
    let k = (n - 1) % 7;
    let acc = if k == 0 { None } else { Some(3 + k as u8) };
    let tone = |tint: i16| match acc {
        Some(a) => Color::Theme(a, tint),
        None => Color::Theme(1, tint),
    };
    let (white, dark) = (Color::Theme(0, 0), Color::Theme(1, 0));
    // A mid tint of an accent takes dark text; the neutral column's mid tint is a grey
    // dark enough to take white.
    let mid_font = if acc.is_some() { dark } else { white };
    let common = Look {
        header_fill: tone(250),
        header_font: mid_font,
        line: tone(0),
        soft_line: tone(750),
        band_fill: tone(900),
        parent_fill: tone(800),
        subtotal_fill: tone(700),
        grand_fill: tone(400),
        grand_font: mid_font,
        filter_fill: tone(850),
    };
    match fam {
        "Dark" => Look { header_fill: dark, header_font: white, grand_fill: dark, grand_font: white, ..common },
        "Medium" => Look { header_fill: tone(0), header_font: white, subtotal_fill: tone(600), grand_fill: tone(0), grand_font: white, ..common },
        _ => common,
    }
}

/// Where a report cell sits, for [`cell_style`]: the facts the row and cell kinds alone
/// don't carry.
#[derive(Clone, Copy, Default)]
pub(super) struct CellStyleCtx {
    /// An item row on the banded (shaded) beat.
    pub banded: bool,
    /// A parent item row that follows body rows: a new group starts here.
    pub group_start: bool,
    pub first_col: bool,
    pub last_col: bool,
    /// The last header row, ruled off from the body.
    pub last_header: bool,
    /// The name cell of a report filter row (the value cell otherwise).
    pub filter_name: bool,
}

pub(super) fn cell_style(lk: &Look, rk: RowKind, cell: &OutCell, ctx: CellStyleCtx) -> Style {
    let mut s = Style::default();
    let rule = |style: BorderStyle, color: Color| BorderLine { style, color };
    match rk {
        RowKind::Header => {
            s.font.bold = true;
            s.fill = Fill::solid(lk.header_fill);
            s.font.color = lk.header_font;
            s.borders.bottom = if ctx.last_header { rule(BorderStyle::Medium, lk.line) } else { rule(BorderStyle::Hair, lk.soft_line) };
        }
        RowKind::Filter => {
            if ctx.filter_name {
                s.font.bold = true;
                s.fill = Fill::solid(lk.header_fill);
                s.font.color = lk.header_font;
            } else {
                s.fill = Fill::solid(lk.filter_fill);
            }
            s.borders.top = rule(BorderStyle::Thin, lk.line);
            s.borders.bottom = rule(BorderStyle::Thin, lk.line);
            s.borders.left = rule(BorderStyle::Thin, lk.line);
            s.borders.right = rule(BorderStyle::Thin, lk.line);
        }
        RowKind::Item(parent) => {
            s.font.bold = parent;
            if parent {
                s.fill = Fill::solid(lk.parent_fill);
                if ctx.group_start {
                    s.borders.top = rule(BorderStyle::Thin, lk.soft_line);
                }
            } else if ctx.banded {
                s.fill = Fill::solid(lk.band_fill);
            }
            s.borders.bottom = rule(BorderStyle::Hair, lk.soft_line);
        }
        RowKind::Subtotal => {
            s.font.bold = true;
            s.fill = Fill::solid(lk.subtotal_fill);
            s.borders.top = rule(BorderStyle::Thin, lk.line);
            s.borders.bottom = rule(BorderStyle::Thin, lk.soft_line);
        }
        RowKind::Grand => {
            s.font.bold = true;
            s.fill = Fill::solid(lk.grand_fill);
            s.font.color = lk.grand_font;
            s.borders.top = rule(BorderStyle::Medium, lk.line);
            s.borders.bottom = rule(BorderStyle::Double, lk.line);
        }
        RowKind::Placeholder => {
            s.font.italic = true;
            s.font.color = Color::Theme(1, 500);
        }
        RowKind::Blank => {}
    }
    // The report's side frame.
    if matches!(rk, RowKind::Header | RowKind::Item(_) | RowKind::Subtotal | RowKind::Grand) {
        if ctx.first_col {
            s.borders.left = rule(BorderStyle::Thin, lk.soft_line);
        }
        if ctx.last_col {
            s.borders.right = rule(BorderStyle::Thin, lk.soft_line);
        }
    }
    s.align.h = match cell.kind {
        CellKind::ColLabel => HAlign::Center,
        CellKind::Data | CellKind::Subtotal | CellKind::GrandTotal if cell.value.is_number() => HAlign::Right,
        CellKind::Empty => HAlign::General,
        _ => HAlign::Left,
    };
    s.align.indent = cell.indent.min(15);
    if let Some(f) = &cell.num_fmt {
        s.num_fmt = NumFmt::new(f);
    } else if matches!(cell.kind, CellKind::Data | CellKind::Subtotal | CellKind::GrandTotal) && cell.value.is_number() {
        // No format from the value field: group thousands (rendered with the
        // workbook region's separators, e.g. 2.000.000 under id-ID) instead
        // of a bare run of digits. Display only; the value is untouched.
        let integer = cell.value.as_f64().is_some_and(|n| n.fract() == 0.0);
        s.num_fmt = NumFmt::new(if integer { "#,##0" } else { "#,##0.##" });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_band_items_and_rule_totals_without_touching_values() {
        let lk = look("PivotStyleLight16");
        let cell = |kind: CellKind, value: Value| OutCell { value, kind, indent: 0, num_fmt: None };
        let header_ctx = CellStyleCtx { last_header: true, ..Default::default() };
        let header = cell_style(&lk, RowKind::Header, &cell(CellKind::Header, Value::text("Row Labels")), header_ctx);
        assert!(header.font.bold);
        assert_eq!(header.fill.fg, Color::Theme(4, 250), "a firm accent header, not the old pale tint");
        assert_eq!(header.borders.bottom.style, BorderStyle::Medium);

        let plain = cell_style(&lk, RowKind::Item(false), &cell(CellKind::Data, Value::number(3.0)), CellStyleCtx::default());
        let band_ctx = CellStyleCtx { banded: true, ..Default::default() };
        let banded = cell_style(&lk, RowKind::Item(false), &cell(CellKind::Data, Value::number(3.0)), band_ctx);
        assert_eq!(plain.fill, Fill::default(), "unbanded item rows stay plain");
        assert_ne!(banded.fill, plain.fill, "banded item rows are shaded");
        assert_eq!(plain.align.h, HAlign::Right, "data numbers sit right");
        assert_eq!(plain.borders.bottom.style, BorderStyle::Hair);

        let grand = cell_style(&lk, RowKind::Grand, &cell(CellKind::GrandTotal, Value::text("Grand Total")), CellStyleCtx::default());
        assert!(grand.font.bold && grand.fill != Fill::default());
        assert_eq!((grand.borders.top.style, grand.borders.bottom.style), (BorderStyle::Medium, BorderStyle::Double));
        assert_eq!(grand.align.h, HAlign::Left, "the grand total label stays left");

        let name_ctx = CellStyleCtx { filter_name: true, ..Default::default() };
        let name = cell_style(&lk, RowKind::Filter, &cell(CellKind::Filter, Value::text("Region")), name_ctx);
        let value = cell_style(&lk, RowKind::Filter, &cell(CellKind::Filter, Value::text("(All)")), CellStyleCtx::default());
        assert!(name.font.bold && name.fill.fg == header.fill.fg, "the filter name reads as a header");
        assert_ne!(value.fill, name.fill);
        assert_eq!(value.borders.right.style, BorderStyle::Thin, "the filter value is boxed for its dropdown");

        // A style naming nothing known takes the house green; a named family keeps its accent.
        assert_eq!(look("").header_fill, Color::rgb(0x21, 0x73, 0x46));
        assert_eq!(look("PivotStyleMedium9").header_fill, Color::Theme(4, 0));
        assert_eq!(look("PivotStyleDark9").header_font, Color::Theme(0, 0));
    }

    #[test]
    fn captions_cut_a_long_parent_label() {
        assert_eq!(caption("East", "Total"), "East Total");
        let long = "é".repeat(100_000);
        let c = caption(&long, "Sum of Sales");
        assert_eq!(c.chars().count(), MAX_CAPTION_LABEL_CHARS + " Sum of Sales".len());
        assert!(c.ends_with(" Sum of Sales"));
    }
}
