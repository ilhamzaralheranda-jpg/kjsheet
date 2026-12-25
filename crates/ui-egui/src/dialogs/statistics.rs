use super::{Dialog, Json, SheetApp, Stroke, theme, vec2};

/// Review ▸ Workbook Statistics: the `review.workbookStatistics` result as two
/// labelled cards (active sheet, then the whole workbook) instead of raw JSON.
/// Counts use Indonesian thousand separators (dots); every label goes through
/// the interface catalog, so the dialog follows the chosen language.
pub(super) fn statistics(app: &SheetApp, ui: &mut egui::Ui, d: &Dialog, open: &mut bool) {
    let lang = app.ui.language;
    let Some(result) = d.result.as_ref().filter(|r| r.get("sheet").is_some() || r.get("workbook").is_some()) else {
        ui.label(lang.tr("Workbook statistics are not available yet. Open a workbook, then try again."));
        close_row(ui, open);
        return;
    };
    let sheet = result.get("sheet");
    let workbook = result.get("workbook");

    if let Some(sheet) = sheet {
        let name = sheet.get("name").and_then(Json::as_str).unwrap_or_default();
        card(ui, lang.tr("Active sheet"), |ui| {
            row(ui, lang.tr("Sheet name"), name);
            row(ui, lang.tr("Cells with data"), &count(sheet, "cellsWithData"));
            row(ui, lang.tr("Formulas"), &count(sheet, "formulas"));
            row(ui, lang.tr("Tables"), &count(sheet, "tables"));
            row(ui, lang.tr("Charts"), &count(sheet, "charts"));
            row(ui, lang.tr("Comments"), &count(sheet, "comments"));
            let end = sheet.get("endOfSheet").and_then(Json::as_str).filter(|s| !s.is_empty());
            row(ui, lang.tr("End of sheet"), end.unwrap_or_else(|| lang.tr("No data yet")));
        });
    }
    if let Some(workbook) = workbook {
        ui.add_space(10.0);
        card(ui, lang.tr("Workbook"), |ui| {
            row(ui, lang.tr("Number of sheets"), &count(workbook, "sheets"));
            row(ui, lang.tr("Cells with data"), &count(workbook, "cellsWithData"));
            // Workbook formula/comment totals are additive engine fields; an
            // older result without them simply omits those rows.
            if workbook.get("formulas").is_some() {
                row(ui, lang.tr("Formulas"), &count(workbook, "formulas"));
            }
            row(ui, lang.tr("Tables"), &count(workbook, "tables"));
            row(ui, lang.tr("Charts"), &count(workbook, "charts"));
            if workbook.get("comments").is_some() {
                row(ui, lang.tr("Comments"), &count(workbook, "comments"));
            }
            row(ui, lang.tr("Defined names"), &count(workbook, "names"));
        });
    }
    close_row(ui, open);
}

/// One titled card: a bordered frame with a bold heading and label/value rows.
fn card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    let t = theme::Tokens::get(ui.ctx());
    egui::Frame::new()
        .fill(t.accent_soft)
        .stroke(Stroke::new(1.0, t.separator))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(title).strong().color(t.text));
            ui.add_space(6.0);
            egui::Grid::new(("statistics_card", title)).num_columns(2).spacing(vec2(24.0, 5.0)).show(ui, body);
        });
}

/// One label/value row inside a card's grid; the value is right-aligned by
/// giving the label column the slack through a fixed minimum width.
fn row(ui: &mut egui::Ui, label: &str, value: &str) {
    let t = theme::Tokens::get(ui.ctx());
    ui.horizontal(|ui| {
        ui.set_min_width(230.0);
        ui.label(egui::RichText::new(label).color(t.text_dim));
    });
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.set_min_width(110.0);
        ui.label(egui::RichText::new(value).strong().color(t.text));
    });
    ui.end_row();
}

fn close_row(ui: &mut egui::Ui, open: &mut bool) {
    let lang = crate::i18n::current(ui.ctx());
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let t = crate::theme::Tokens::get(ui.ctx());
            if ui.add(t.secondary_button(lang.tr("Close"))).clicked() {
                *open = false;
            }
        });
    });
}

/// A count field of a statistics object, formatted with dot thousand
/// separators; a missing or non-numeric field reads as zero.
fn count(object: &Json, key: &str) -> String {
    format_thousands(object.get(key).and_then(Json::as_u64).unwrap_or(0))
}

/// `1049919` → `1.049.919` (Indonesian grouping), `0` → `0`.
fn format_thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::format_thousands;

    #[test]
    fn counts_group_by_thousands_with_dots() {
        assert_eq!(format_thousands(0), "0");
        assert_eq!(format_thousands(37), "37");
        assert_eq!(format_thousands(999), "999");
        assert_eq!(format_thousands(1_000), "1.000");
        assert_eq!(format_thousands(1_049_919), "1.049.919");
        assert_eq!(format_thousands(14_271_240_119), "14.271.240.119");
    }
}
