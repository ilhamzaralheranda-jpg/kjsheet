use super::{Json, SheetApp, json};
use crate::PictureCopy;

/// Where a paste's content comes from: this app's own copy, its own cut, or whatever another
/// app put on the system clipboard since.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PasteSource {
    Copy,
    Cut,
    External,
}

/// What a paste does with that source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PasteAction {
    /// `edit.pasteSpecial` `what: "picture"`: a floating picture snapshot of the copied cells.
    Picture,
    /// `edit.pasteSpecial` `what: "values"`: values/text only, no formulas or formatting.
    Values,
    /// `edit.paste`: the full paste (formulas and formatting), or a cut's real move.
    Full,
    /// The system clipboard's text, pasted as text.
    ExternalText,
}

/// The paste mapping (Ilham, 24 Dec 2026): Ctrl+V pastes copied cells as a picture while the
/// picture switch is on, Ctrl+Shift+V (`values_only`) pastes values/text only, a cut always
/// moves the real cells so its source is never doubled, and text from another app pastes as
/// text either way. With the switch off Ctrl+V is the standard full paste again.
pub(crate) fn paste_action(source: PasteSource, values_only: bool, picture_mode: bool) -> PasteAction {
    match (source, values_only) {
        (PasteSource::Copy, true) => PasteAction::Values,
        (PasteSource::Copy, false) if picture_mode => PasteAction::Picture,
        (PasteSource::Copy | PasteSource::Cut, _) => PasteAction::Full,
        (PasteSource::External, _) => PasteAction::ExternalText,
    }
}

/// Whether a key press is Ctrl+Shift+V (Cmd+Shift+V on a Mac): values/text only in the
/// grid, plain text in a text field. The letter goes by position as well as by the key the
/// layout reports, as the other letter shortcuts do.
pub(crate) fn is_values_paste_key(key: egui::Key, physical: Option<egui::Key>, m: egui::Modifiers) -> bool {
    (key == egui::Key::V || physical == Some(egui::Key::V))
        && m.shift
        && !m.alt
        && (m.command || m.ctrl)
        // Ctrl+Cmd+Shift+V on a Mac is not it (Ctrl+Cmd+V is Paste Special there); on
        // Windows/Linux Ctrl itself reports as both ctrl and command, with no mac_cmd.
        && !(m.mac_cmd && m.ctrl)
}

impl SheetApp {
    /// Ctrl+Shift+V while a text field has focus (the in-cell editor above all): egui's
    /// host layer only turns plain Ctrl+V into `Event::Paste`, so turn this key into a
    /// paste of the clipboard's plain text ourselves. Editing a cell therefore always
    /// pastes text, never a picture or a block of cells. In the grid the same key is the
    /// values-only paste and is left alone here.
    pub(super) fn plain_paste_in_text_field(&mut self, ctx: &egui::Context) {
        if !ctx.text_edit_focused() {
            return;
        }
        let pressed = ctx.input(|i| {
            i.events.iter().any(|e| {
                matches!(e, egui::Event::Key { key, physical_key, pressed: true, modifiers, .. }
                    if is_values_paste_key(*key, *physical_key, *modifiers))
            })
        });
        if !pressed {
            return;
        }
        // The system clipboard's text; without a host reader (web) the app's own copy's
        // text is what a plain paste can offer.
        let text = self.system_clipboard_text().or_else(|| self.session.clipboard.as_ref().map(|c| c.text.clone()));
        ctx.input_mut(|i| {
            i.events.retain(|e| {
                !matches!(e, egui::Event::Key { key, physical_key, modifiers, .. }
                    if is_values_paste_key(*key, *physical_key, *modifiers))
            });
            if let Some(text) = text {
                i.events.push(egui::Event::Paste(text));
            }
        });
    }

    /// Copy or cut the selected cells to the system clipboard. Engine-only commands keep
    /// their existing internal clipboard behavior and do not write to the host clipboard.
    pub fn copy_to_clipboard(&mut self, ctx: &egui::Context, command: &str) {
        let markdown = command == "edit.copyMarkdown";
        // Only ask the engine for HTML when the host can publish it and the command needs it.
        let rich_host = self.services.copy_html.is_some() || self.services.copy_picture.is_some();
        let result = match self.run_command(command, json!({"html": !markdown && rich_host})) {
            Ok(result) => result,
            Err(e) => return self.alert(e),
        };
        let Some(text) = result.get("text").and_then(Json::as_str) else { return };
        // The system clipboard gets this copy, so its text decides what Paste pastes.
        self.clipboard_text_at_copy = None;
        self.cut_text = (command == "edit.cut").then(|| text.replace("\r\n", "\n"));
        if markdown {
            // Plain Markdown replaces the prior host copy, including a pending GridCraft cut.
            self.session.clipboard = None;
            self.toast = Some(("Copied as Markdown".into(), crate::now_ms()));
        }
        // A host that publishes several formats at once gets the PNG snapshot with the text
        // and HTML. Its failure only loses the picture flavour: the copy still publishes
        // HTML + text below, so pasting into a text editor never breaks for a picture.
        if !markdown
            && let Some(png) = result.get("picturePngBase64").and_then(Json::as_str).filter(|p| !p.is_empty())
            && let Some(copy_picture) = &mut self.services.copy_picture
        {
            let copy = PictureCopy {
                text,
                html: result.get("html").and_then(Json::as_str),
                png_base64: png,
                width: result.get("pictureWidth").and_then(Json::as_u64).unwrap_or(0),
                height: result.get("pictureHeight").and_then(Json::as_u64).unwrap_or(0),
            };
            match copy_picture(&copy) {
                Ok(()) => return,
                Err(error) => log::warn!("Picture clipboard unavailable; copying HTML and text: {error}"),
            }
        }
        if let Some(html) = result.get("html").and_then(Json::as_str)
            && let Some(copy_html) = &mut self.services.copy_html
        {
            match copy_html(html, text) {
                Ok(()) => return,
                Err(error) => log::warn!("HTML clipboard unavailable; copying plain text: {error}"),
            }
        }
        ctx.copy_text(text.to_string());
    }

    /// Whose paste this is, given the system clipboard's text (`None` when it holds no text
    /// or the host can't read it — callers that can see a clipboard picture check that first,
    /// so a picture copied elsewhere still wins over an older cell copy).
    ///
    /// The copy is this app's while the system clipboard still holds the text it published,
    /// or — for a copy that never published (control channel, MCP) — while it still holds
    /// what it held at copy time. Different text means another app copied since: external,
    /// and never turned into a picture of the older copy.
    fn clipboard_source(&self, system_text: Option<&str>) -> PasteSource {
        let Some(clip) = &self.session.clipboard else { return PasteSource::External };
        let internal = match system_text {
            Some(text) => {
                Self::same_clipboard_text(Some(text), Some(&clip.text))
                    || Self::same_clipboard_text(Some(text), self.clipboard_text_at_copy.as_deref())
            }
            None => true,
        };
        if !internal {
            PasteSource::External
        } else if clip.cut {
            PasteSource::Cut
        } else {
            PasteSource::Copy
        }
    }

    /// Cmd/Ctrl+V in the grid: the system clipboard's text arrived with the key. This app's
    /// own copy pastes as a picture (or in full with the picture switch off), its cut moves,
    /// and another app's text pastes as text, with the clipboard's HTML flavour when the
    /// host can read it.
    pub fn paste_external(&mut self, text: String) {
        match paste_action(self.clipboard_source(Some(&text)), false, self.ui.paste_as_picture) {
            PasteAction::Picture => {
                self.paste_picture_special();
            }
            PasteAction::Full => self.run_or_alert("edit.paste", json!({})),
            _ => self.paste_system_text(text, true),
        }
    }

    /// Ctrl+Shift+V in the grid (and the Paste Values Only menu items): values/text only.
    /// This app's copy pastes its values, its cut still moves the real cells, and another
    /// app's text pastes as plain text (no HTML flavour, so no formatting rides along).
    /// A picture on the system clipboard is not pasted: there is no text to take.
    pub fn paste_values_only(&mut self) {
        let text = self.system_clipboard_text();
        // No text but a picture copied elsewhere: that copy is newer than any cell copy
        // here, and values-only has nothing to take from it.
        if text.is_none()
            && self.session.clipboard.is_some()
            && self.services.paste_image.as_mut().and_then(|read| read()).is_some()
        {
            return self.toast_key("Nothing to paste.");
        }
        match paste_action(self.clipboard_source(text.as_deref()), true, self.ui.paste_as_picture) {
            PasteAction::Values => self.run_or_alert("edit.pasteSpecial", json!({"what": "values"})),
            PasteAction::Full => self.run_or_alert("edit.paste", json!({})),
            _ => match text {
                Some(text) => self.paste_system_text(text, false),
                None => self.toast_key("Nothing to paste."),
            },
        }
    }

    /// Paste the copied cells as a floating picture (`edit.pasteSpecial` `what: "picture"`),
    /// from Ctrl+V, the ribbon and context menus, or Paste Special. A snapshot the engine
    /// had to shrink, and a protected sheet refusing it, are said in a toast rather than a
    /// message box; a refusal leaves the copy (and its marching ants) untouched. Whether
    /// the paste was handled (pasted, or refused with the toast) — `false` only when an
    /// error message box is showing instead.
    pub fn paste_picture_special(&mut self) -> bool {
        match self.run("edit.pasteSpecial", json!({"what": "picture"})) {
            Ok(result) => {
                if let Some(id) = result.get("image").and_then(Json::as_u64).and_then(|id| u32::try_from(id).ok()) {
                    self.selected_object = Some(gridcraft_engine::model::ObjRef::new(gridcraft_engine::model::ObjKind::Image, id));
                }
                if result.get("scaled").and_then(Json::as_bool) == Some(true) {
                    self.toast_key("The picture was scaled down to fit the sheet.");
                }
                true
            }
            Err(e) if e.contains("protected") || e.contains("needs its password") => {
                self.toast_key("The sheet is protected, so the picture was not pasted.");
                true
            }
            Err(e) if e.contains("can't be pasted as a picture") => {
                self.toast_key("Cut cells can't be pasted as a picture: use Paste to move them, or copy them first to paste a picture.");
                true
            }
            Err(e) if e.contains("clipboard is empty") => {
                self.toast_key("Nothing to paste.");
                true
            }
            Err(e) => {
                self.alert(e);
                false
            }
        }
    }

    /// A short non-modal message, keyed in English like every interface string (the toast
    /// renders it in the interface language).
    fn toast_key(&mut self, english: &str) {
        self.toast = Some((english.to_string(), crate::now_ms()));
    }

    /// Paste another app's text, with its HTML flavour when `rich` and the host can read it.
    ///
    /// Excel pastes a cut once: after this app's cut has been pasted, the system clipboard text
    /// that came with it is not pasted again over the moved block; the app's own (empty)
    /// clipboard is pasted instead, which reports "Nothing to paste.". Other text means the
    /// clipboard has moved on, so the cut's text is forgotten and pastes normally later.
    fn paste_system_text(&mut self, text: String, rich: bool) {
        if Self::same_clipboard_text(Some(&text), self.cut_text.as_deref()) {
            if self.session.clipboard.is_none() {
                return self.run_or_alert("edit.paste", json!({}));
            }
        } else {
            self.cut_text = None;
        }
        let html = if rich { self.services.paste_html.as_mut().and_then(|read| read()) } else { None };
        let params = match html {
            Some(html) => json!({"text": text, "html": html}),
            None => json!({"text": text}),
        };
        self.run_or_alert("edit.paste", params);
    }

    /// Ribbon, menu and keytip Paste: the same paste as Cmd/Ctrl+V. With no text on the
    /// system clipboard but a picture, the picture is pasted. With neither, no host
    /// clipboard (web), or the text that was there when this app last copied without
    /// publishing, the app's own clipboard is pasted — as a picture while the switch is on.
    pub fn paste_from_clipboard(&mut self) {
        match self.system_clipboard_text() {
            Some(text) => self.paste_external(text),
            None => match self.services.paste_image.as_mut().and_then(|read| read()) {
                Some(image) => self.paste_picture(image),
                None => match paste_action(self.clipboard_source(None), false, self.ui.paste_as_picture) {
                    PasteAction::Picture => {
                        self.paste_picture_special();
                    }
                    _ => self.run_or_alert("edit.paste", json!({})),
                },
            },
        }
    }

    /// `data.fromClipboard {delimiter?, at?}`: the text on the system clipboard, imported as
    /// `data.fromTextCsv` imports text: into a new sheet as a table, or at the cell `at`. Without
    /// a `delimiter` the engine picks comma, semicolon or tab by the text.
    pub(super) fn import_clipboard_text(&mut self, p: &Json) -> Result<Json, String> {
        let text = self.clipboard_text_to_import()?;
        self.run_command("data.fromTextCsv", json!({"text": text, "delimiter": p.get("delimiter"), "at": p.get("at")}))
    }

    /// The text From Clipboard imports, or why there is none.
    pub(crate) fn clipboard_text_to_import(&mut self) -> Result<String, String> {
        if self.services.paste_text.is_none() {
            return Err("kjsheet can't read the clipboard here. Paste the text into a cell, then use Text to Columns.".into());
        }
        self.system_clipboard_text().filter(|t| !t.trim().is_empty()).ok_or_else(|| "There's no text on the clipboard to import.".into())
    }

    /// Starting a cell edit ends the copied range's marching ants. A pending cut is cancelled
    /// outright, so its source stays put and its system-clipboard text pastes later as an
    /// ordinary copy; a copy's payload stays, so repeat Paste still works with no outline left.
    pub(super) fn end_copy_marquee_for_edit(&mut self) {
        if self.session.clipboard.as_ref().is_some_and(|c| c.cut) {
            self.session.clipboard = None;
            self.cut_text = None;
        } else {
            self.session.end_copy_marquee();
        }
    }

    /// Paste a picture from the system clipboard (a screenshot, an image copied in a browser) as
    /// a floating picture whose top-left corner is the active cell, as Excel does.
    pub fn paste_picture(&mut self, image: image::RgbaImage) {
        match encode_png(&image) {
            Ok(png) => match self.run("insert.picture", json!({"base64": gridcraft_engine::io::base64_encode(&png), "mime": "image/png"})) {
                // A picture paste is still a paste: no ants left on an earlier copy.
                Ok(_) => self.session.end_copy_marquee(),
                Err(e) => self.alert(e),
            },
            Err(e) => self.alert(e),
        }
    }

    /// Cmd/Ctrl+V with a picture and no text on the clipboard (egui's `Event::PasteImage`).
    pub fn paste_color_image(&mut self, image: &egui::ColorImage) {
        let [w, h] = image.size;
        // A side too large for u32 is too large to paste; check before copying the pixels.
        let (w, h) = (u32::try_from(w).unwrap_or(u32::MAX), u32::try_from(h).unwrap_or(u32::MAX));
        if let Err(e) = check_picture_size(w, h) {
            return self.alert(e);
        }
        let rgba = image.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
        match image::RgbaImage::from_raw(w, h, rgba) {
            Some(image) => self.paste_picture(image),
            None => self.alert("The picture on the clipboard can't be read.".into()),
        }
    }

    /// The system clipboard's plain text, with the line endings of egui's `Event::Paste` text.
    /// `None` when it holds no text or the host can't read it.
    pub(super) fn system_clipboard_text(&mut self) -> Option<String> {
        self.services.paste_text.as_mut().and_then(|read| read()).filter(|t| !t.is_empty()).map(|t| t.replace("\r\n", "\n"))
    }

    /// Whether two clipboard texts are the same copy: trailing line breaks don't count, as in the
    /// engine's `edit.paste`, and CRLF matches LF (egui's `Event::Paste` text may keep the host's).
    fn same_clipboard_text(a: Option<&str>, b: Option<&str>) -> bool {
        fn chars(t: &str) -> impl Iterator<Item = char> + '_ {
            t.trim_end_matches(['\r', '\n']).chars().filter(|c| *c != '\r')
        }
        match (a, b) {
            (Some(a), Some(b)) => chars(a).eq(chars(b)),
            _ => false,
        }
    }
}

/// Largest clipboard picture pasted, per side and in total (an 8K screenshot fits).
const MAX_PICTURE_SIDE: u32 = 16_384;
const MAX_PICTURE_PIXELS: u64 = 64 * 1024 * 1024;

/// Refuse empty clipboard pictures and sizes that would exhaust memory.
fn check_picture_size(w: u32, h: u32) -> Result<(), String> {
    if w == 0 || h == 0 {
        return Err("The picture on the clipboard is empty.".into());
    }
    if w > MAX_PICTURE_SIDE || h > MAX_PICTURE_SIDE || u64::from(w) * u64::from(h) > MAX_PICTURE_PIXELS {
        return Err("The picture on the clipboard is too large to paste.".into());
    }
    Ok(())
}

/// PNG bytes of a clipboard picture, refusing sizes that would exhaust memory.
fn encode_png(image: &image::RgbaImage) -> Result<Vec<u8>, String> {
    let (w, h) = image.dimensions();
    check_picture_size(w, h)?;
    let mut png = Vec::new();
    image
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .map_err(|e| format!("The picture on the clipboard can't be pasted: {e}"))?;
    Ok(png)
}

#[cfg(test)]
mod paste_mapping_tests {
    use super::{PasteAction, PasteSource, is_values_paste_key, paste_action};

    #[test]
    fn ctrl_v_and_ctrl_shift_v_map_by_source_and_switch() {
        use PasteAction::{ExternalText, Full, Picture, Values};
        use PasteSource::{Copy, Cut, External};
        // Copy: picture by default, values on Shift, full paste with the switch off.
        assert_eq!(paste_action(Copy, false, true), Picture);
        assert_eq!(paste_action(Copy, true, true), Values);
        assert_eq!(paste_action(Copy, false, false), Full);
        assert_eq!(paste_action(Copy, true, false), Values, "values-only works with the switch off too");
        // Cut always moves the real cells, so the source is never doubled.
        assert_eq!(paste_action(Cut, false, true), Full);
        assert_eq!(paste_action(Cut, true, true), Full);
        assert_eq!(paste_action(Cut, true, false), Full);
        // Another app's text is text either way, never a picture of an older copy.
        assert_eq!(paste_action(External, false, true), ExternalText);
        assert_eq!(paste_action(External, true, true), ExternalText);
    }

    #[test]
    fn only_ctrl_or_cmd_shift_v_is_the_values_paste_key() {
        use egui::{Key, Modifiers};
        let ctrl_shift = Modifiers { ctrl: true, command: true, shift: true, ..Default::default() };
        // On Windows/Linux egui reports Ctrl as both ctrl and command; that is the key.
        assert!(is_values_paste_key(Key::V, None, ctrl_shift));
        let cmd_shift = Modifiers { command: true, mac_cmd: true, shift: true, ..Default::default() };
        assert!(is_values_paste_key(Key::V, None, cmd_shift), "Cmd+Shift+V on a Mac");
        let ctrl_only = Modifiers { ctrl: true, command: true, ..Default::default() };
        assert!(!is_values_paste_key(Key::V, None, ctrl_only), "plain Ctrl+V is the picture/full paste");
        let ctrl_alt_shift = Modifiers { alt: true, ..ctrl_shift };
        assert!(!is_values_paste_key(Key::V, None, ctrl_alt_shift), "Ctrl+Alt+Shift+V is not it");
        assert!(!is_values_paste_key(Key::B, None, ctrl_shift));
        assert!(is_values_paste_key(Key::B, Some(Key::V), ctrl_shift), "the V position counts on other layouts");
    }
}
