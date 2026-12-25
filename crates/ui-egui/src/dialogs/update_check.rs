use super::{Dialog, SheetApp, theme};

/// Help ▸ Check for Updates, kept deliberately simple at Ilham's direction:
/// the installed version and one Download the Latest Version button that
/// opens the download link in the browser. The link defaults to Ilham's
/// project's GitHub Releases page and can be changed in Settings ▸ Updates.
/// There is no automatic version check and nothing contacts ArtCraft,
/// GridCraft or GitHub.
pub(super) fn update_check(app: &mut SheetApp, ui: &mut egui::Ui, _d: &mut Dialog, open: &mut bool) {
    let lang = app.ui.language;
    let t = theme::Tokens::get(ui.ctx());

    ui.label(lang.tr_fill("Installed version: {version}", &[("version", crate::channel::version())]));
    ui.add_space(8.0);
    ui.label(lang.tr(
        "Newer installers are uploaded to the kjsheet download folder. \
         Choose Download the Latest Version to open it in your browser, then \
         download and run the newest installer. The folder is private, so \
         sign in to your Google account if asked.",
    ));
    ui.add_space(12.0);

    let url = {
        let configured = app.ui.update_download_url.trim();
        if configured.starts_with("https://") || configured.starts_with("http://") {
            configured.to_string()
        } else {
            crate::DEFAULT_UPDATE_DOWNLOAD_URL.to_string()
        }
    };
    if ui.add(t.primary_button(lang.tr("Download the Latest Version"))).clicked() {
        // The host opens URLs (the desktop shell has no browser of its own);
        // on the web egui opens a new tab directly.
        if let Some(open_url) = &app.services.open_url {
            open_url(&url);
        } else {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url.as_str()));
        }
    }
    ui.add_space(4.0);
    ui.label(egui::RichText::new(&url).small().color(t.text_dim));

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(t.secondary_button(lang.tr("Close"))).clicked() {
                *open = false;
            }
        });
    });
}
