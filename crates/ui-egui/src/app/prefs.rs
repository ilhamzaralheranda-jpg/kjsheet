use super::{SheetApp, desktop_theme};

impl SheetApp {
    /// Runs a command and shows its error in a message box (for menu/ribbon clicks).
    /// Follow the desktop's light/dark choice while the app runs (Linux; the desktop app calls
    /// this once — tests and embedders don't start the watcher thread).
    pub fn watch_desktop_theme(&mut self) {
        self.desktop_theme = desktop_theme::DesktopTheme::start();
    }

    /// Follows the desktop/system theme preference and records the effective theme.
    pub(super) fn sync_theme_preference(&mut self, ctx: &egui::Context) {
        let preference = match (
            self.ui.system_theme,
            ctx.system_theme().or_else(|| self.desktop_dark.map(|d| if d { egui::Theme::Dark } else { egui::Theme::Light })),
        ) {
            (true, Some(egui::Theme::Dark)) => egui::ThemePreference::Dark,
            (true, Some(egui::Theme::Light)) => egui::ThemePreference::Light,
            _ => self.ui.theme_preference(),
        };
        if ctx.options(|o| o.theme_preference) != preference {
            ctx.set_theme(preference);
            ctx.request_repaint();
        }
        self.effective_dark = ctx.theme() == egui::Theme::Dark;
    }

    /// Startup update check: deliberately a no-op. Nothing is fetched at
    /// launch and kjsheet never contacts ArtCraft/GridCraft/GitHub;
    /// updating is the user's explicit action in Help ▸ Check for Updates,
    /// which opens the download link in the browser.
    pub fn start_update_check(&mut self) {}

    /// Help ▸ Check for Updates (`app.checkForUpdates` / `help.checkForUpdates`):
    /// opens the simple dialog with the installed version and the Download
    /// the Latest Version button (Ilham's private Drive folder by default).
    pub fn check_for_updates(&mut self) {
        self.open_dialog("updateCheck", serde_json::json!({}));
    }

    /// A ready self-update installing on exit: deliberately a no-op.
    /// kjsheet never downloads or replaces itself; a newer version is
    /// offered as a browser download from the Check for Updates dialog.
    pub fn start_pending_update(&mut self) {}
}
