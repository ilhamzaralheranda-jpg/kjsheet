use super::{Icon, SheetApp, Ui, big_button, json};

/// Help: About kjsheet, Check for Updates (installed version plus a
/// Download the Latest Version button opening the download folder), Settings (incl. the
/// hidden-by-default AI Assistant), command search and shortcuts.
pub(super) fn help(app: &mut SheetApp, ui: &mut Ui) {
    if big_button(ui, Icon::Script, "About\nkjsheet", "Version and credits", false).clicked() {
        app.open_dialog("about", json!({}));
    }
    if big_button(ui, Icon::Script, "Check for\nUpdates", "Check whether a newer kjsheet is available", false).clicked() {
        app.open_dialog("updateCheck", json!({}));
    }
    if big_button(ui, Icon::Script, "Settings", "Options, including AI Assistant (off by default)", false).clicked() {
        app.open_backstage(crate::backstage::Page::Options);
    }
    if big_button(ui, Icon::Script, "Command\nSearch", "Search and run any command", false).clicked() {
        app.open_dialog("commandSearch", json!({}));
    }
    if big_button(ui, Icon::Script, "Keyboard\nShortcuts", "Excel-style shortcuts: Ctrl+C/V, Ctrl+S, Ctrl+Z, F2, Alt+= …", false).clicked() {
        app.open_dialog("commandSearch", json!({}));
    }
}
