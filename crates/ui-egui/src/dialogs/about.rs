use super::{Dialog, SheetApp, json, theme};

/// Help ▸ About kjsheet: the app, its contributors and its licence. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
pub(super) fn about(app: &mut SheetApp, ui: &mut egui::Ui, d: &mut Dialog) {
    let lang = crate::i18n::current(ui.ctx());
    ui.horizontal(|ui| {
        for tab in ["About", "Contributors", "License"] {
            if ui.selectable_label(d.tab == tab, lang.tr(tab)).clicked() {
                d.tab = tab.to_string();
            }
        }
    });
    ui.separator();
    match d.tab.as_str() {
        "Contributors" => crate::credits::contributors_ui(ui, lang),
        "License" => {
            ui.label(lang.tr(
                "kjsheet is built on open-source components licensed under MIT OR Apache-2.0. \
                 The full licence texts and attribution ship with the app: LICENSE-MIT, \
                 LICENSE-APACHE, NOTICE and ATTRIBUTION.md. Interface design tokens follow \
                 Meta's Astryx design system (MIT); see ATTRIBUTION.md.",
            ));
            ui.add_space(4.0);
            ui.label(lang.tr("The kjsheet logo is original artwork of this project."));
        }
        _ => {
            ui.horizontal(|ui| {
                // kjsheet mark: the green open-workbook logo, as on the app icon and title bar.
                let (logo, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
                crate::theme::logo(ui.painter(), logo);
                ui.vertical(|ui| {
                    ui.heading(crate::channel::name());
                    ui.label(lang.tr_fill("Version {version}", &[("version", crate::channel::version())]));
                    if let Some(commit) = crate::channel::commit() {
                        ui.label(egui::RichText::new(lang.tr_fill("Built from {commit}", &[("commit", commit)])).small());
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(lang.tr(
                "A local, Rust-based spreadsheet for remedial and operations work — no account, no ads.",
            ));
            ui.label(lang.tr("Your data stays on this computer; nothing is sent anywhere unless you ask for it."));
            ui.add_space(10.0);
            let t = theme::Tokens::get(ui.ctx());
            if ui.add(t.secondary_button(lang.tr("Check for Updates"))).clicked() {
                // Opens over About; closing it returns here (the back stack).
                app.open_dialog("updateCheck", json!({}));
            }
        }
    }
}
