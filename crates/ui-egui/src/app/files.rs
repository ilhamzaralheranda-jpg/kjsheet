use super::{Json, Notice, NoticeKind, OpenWindow, SaveRequest, SheetApp, clean_error, i18n, json};

/// Open-file compatibility warnings the reader produces, as templates: the
/// interface translates the ones it knows (values such as a sheet or part name
/// ride along) and shows the rest as written in the notice's details. The
/// summary above them is always in the interface language.
const OPEN_WARNING_TEMPLATES: &[&str] = &[
    "Excel 2010 conditional format extension \"{kind}\" was partly skipped (some data bar settings are not kept)",
    "Excel 2010 conditional format extension \"{kind}\" was partly skipped (only its solid fill is kept)",
    "Excel 2010 conditional format extension \"{kind}\" was skipped",
    "conditional format type \"{kind}\" is not supported",
    "conditional formats past {n} kept range cells were dropped",
    "macros (VBA project) were kept but not executed",
    "macros (VBA project) reference a missing part and were dropped",
    "macros (VBA project) could not be read and were dropped: {why}",
    "This workbook was password-protected. kjsheet saves it without the password.",
    "links to external workbooks were kept; they are not followed or refreshed",
    "links to external workbooks were dropped: {why}",
    "missing part {part}",
    "skipped {part}: {why}",
    "sheet \"{name}\" has no part; skipped",
    "sheet \"{name}\" could not be read: {why}",
    "the workbook has no worksheets; added an empty sheet",
    "no styles part",
    "Some Google Sheets formulas could not be restored and may keep returning saved fallback values when inputs change. Affected cells ({count} total): {examples}. Unsupported functions include {functions}.",
    "Some Google Sheets formulas could not be restored and may keep returning saved fallback values when inputs change. Affected cells ({count} total): {examples}.",
];

/// One open-file warning in the interface language, when it is a known shape.
fn translate_open_warning(lang: i18n::Language, message: &str) -> String {
    for template in OPEN_WARNING_TEMPLATES {
        if let Some(values) = i18n::unfill(template, message) {
            return lang.tr_fill(template, &values);
        }
    }
    lang.tr(message).to_string()
}

impl SheetApp {
    pub fn open_path(&mut self, path: &str) {
        // Already open? Switch to it, as file.open does.
        if let Some(i) = self.session.documents().iter().position(|d| d.path.as_deref() == Some(path)) {
            self.session.set_active(i);
            self.backstage = None;
            self.after_engine();
            return;
        }
        // A large workbook opens on a background thread behind the loading
        // overlay, so the window never shows Not Responding (0.21.1).
        let large = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0) > crate::loading::ASYNC_OPEN_BYTES;
        if large {
            self.settle_drafts().ok();
            let display_name = std::path::Path::new(path)
                .file_name()
                .and_then(std::ffi::OsStr::to_str)
                .unwrap_or(path)
                .to_string();
            self.loading.queue(crate::loading::QueuedOpen {
                params: gridcraft_engine::cmd::file::OpenParams {
                    path: Some(path.to_string()),
                    name: None,
                    bytes: None,
                    password: None,
                    modify_password: None,
                    read_only: false,
                    csv_as_text: false,
                    region: self.session.region(),
                },
                display_name,
                recent_path: Some(path.to_string()),
                password_dialog: json!({"path": path}),
            });
            return;
        }
        match self.run("file.open", json!({"path": path})) {
            Ok(r) => self.after_open(Some(path), &r),
            // A password-protected workbook: ask for the password; the dialog opens it.
            Err(e) if e.contains(gridcraft_engine::io::PASSWORD_REQUIRED) => self.open_dialog("openPassword", json!({"path": path})),
            Err(e) if e.contains(gridcraft_engine::io::MODIFY_PASSWORD_REQUIRED) => {
                self.open_dialog("openPassword", json!({"path": path, "modify": true}))
            }
            Err(e) => self.message = Some(("kjsheet".into(), clean_error(&e))),
        }
        self.after_engine();
    }

    /// Polls the background workbook loader; attaches a finished workbook and
    /// routes password/error outcomes like a synchronous open did.
    pub(super) fn poll_loading(&mut self, ctx: &egui::Context) {
        let ctx2 = ctx.clone();
        let Some(event) = self.loading.poll(move || ctx2.request_repaint()) else { return };
        match event.result {
            Ok(prepared) => match gridcraft_engine::cmd::file::attach_open(&mut self.session, prepared) {
                Ok(r) => self.after_open(event.recent_path.as_deref(), &r),
                Err(e) => self.message = Some(("kjsheet".into(), clean_error(&e.to_string()))),
            },
            Err(e) if e.contains(gridcraft_engine::io::PASSWORD_REQUIRED) => {
                self.backstage = None;
                self.open_dialog("openPassword", event.password_dialog);
            }
            Err(e) if e.contains(gridcraft_engine::io::MODIFY_PASSWORD_REQUIRED) => {
                self.backstage = None;
                let mut params = event.password_dialog;
                params["modify"] = json!(true);
                self.open_dialog("openPassword", params);
            }
            Err(e) => self.message = Some(("kjsheet".into(), clean_error(&e))),
        }
        self.after_engine();
    }

    /// Keeps calculation catching up after a cached-values open (0.23.0):
    /// installs a finished background graph build, and starts one for the
    /// active document while its `calc_pending` holds, so the first edit
    /// does not pay the graph build and the status bar's "Menghitung…"
    /// clears as soon as the graph lands. A due full recalculation is not
    /// started here — `background_calc` returns `None` for it and the next
    /// edit (or F9) runs it; the indicator stays up meanwhile, so stale
    /// values are never shown as final without a mark.
    pub(super) fn poll_calc_background(&mut self, ctx: &egui::Context) {
        if let Some((uid, snapshot, calc)) = self.calc_bg.take_finished()
            && self.session.active().is_some_and(|d| d.uid == uid)
            && let Some(d) = self.session.active_mut()
        {
            d.install_background_calc(&snapshot, calc);
        }
        if !self.calc_bg.is_building()
            && let Some((uid, snapshot, calc)) = self.session.active().and_then(|d| d.background_calc().map(|(wb, c)| (d.uid, wb, c)))
        {
            let ctx2 = ctx.clone();
            self.calc_bg.start(uid, snapshot, calc, move || ctx2.request_repaint());
        }
    }

    /// What follows a successful `file.open`: the workbook shows (not the Backstage), the Recent
    /// list (for a file on disk) and the open warnings notice. Shared by File › Open, the
    /// password dialog and the control channel.
    pub fn after_open(&mut self, path: Option<&str>, r: &Json) {
        self.backstage = None;
        if let Some(path) = path {
            self.ui.recent.retain(|p| p != path);
            self.ui.recent.insert(0, path.to_string());
            self.ui.recent.truncate(20);
        }
        self.show_open_warnings(r);
    }

    /// Turns the `warnings` a `file.open` result carries into one non-modal
    /// info-bar notice: a summary in the interface language, with every warning
    /// (translated where its shape is known, repeats folded) behind the bar's
    /// details toggle. Opening never blocks on these; only a file that cannot
    /// be opened at all raises a dialog.
    pub fn show_open_warnings(&mut self, r: &Json) {
        use gridcraft_engine::io::GOOGLE_SHEETS_ADVISORY_PREFIX as SHEETS_ADVISORY_PREFIX;
        // The opened workbook's window shows them, however it was opened (a script may have run
        // `file.open` on the session directly).
        self.follow_active_window();
        let Some(list) = r.get("warnings").and_then(Json::as_array) else {
            self.notice = None;
            return;
        };
        let mut msgs: Vec<&str> = Vec::new();
        for m in list.iter().filter_map(Json::as_str) {
            if !msgs.contains(&m) {
                msgs.push(m);
            }
        }
        if msgs.is_empty() {
            // A clean open clears any notice left over from the previous document.
            self.notice = None;
            return;
        }
        let lang = self.ui.language;
        let details: Vec<String> = msgs.iter().map(|m| translate_open_warning(lang, m)).collect();
        let vba: Vec<&str> = msgs
            .iter()
            .copied()
            .filter(|m| {
                // The Sheets advisory can include a worksheet or function name containing these words.
                !m.starts_with(SHEETS_ADVISORY_PREFIX) && (m.to_lowercase().contains("macro") || m.contains("VBA"))
            })
            .collect();
        if !vba.is_empty() {
            // The reader says "dropped" when the VBA project was missing or unreadable; never promise to keep it then.
            let dropped = vba.iter().any(|m| m.contains("dropped"));
            let text = if dropped {
                "This workbook's VBA macros could not be loaded and were dropped, so they will not be in the saved file. Keep the original file."
            } else {
                "This workbook contains VBA macros. kjsheet keeps them when you save as .xlsm, but does not run them."
            };
            self.notice = Some(Notice {
                text: lang.tr(text).to_string(),
                kind: NoticeKind::Warning,
                action: Some((lang.tr("What this means").to_string(), "macros".into())),
                details,
                details_open: false,
            });
        } else if msgs.len() == 1 {
            self.notice = Some(Notice { text: details[0].clone(), kind: NoticeKind::Info, action: None, details: Vec::new(), details_open: false });
        } else {
            let kind = if msgs.iter().any(|m| m.contains("dropped") || m.contains("skipped")) {
                NoticeKind::Warning
            } else {
                NoticeKind::Info
            };
            let text = lang.tr_fill(
                "The file is open. {n} compatibility items were handled differently from Excel.",
                &[("n", &msgs.len().to_string())],
            );
            self.notice = Some(Notice { text, kind, action: None, details, details_open: false });
        }
    }

    /// The open windows in order, for the Switch Windows lists.
    pub fn open_windows(&self) -> Vec<OpenWindow> {
        let active = self.session.active_window();
        self.session
            .windows()
            .iter()
            .filter_map(|w| {
                let d = self.session.documents().iter().find(|d| d.uid == w.doc_uid)?;
                let title = self.session.window_title(w.id)?;
                Some(OpenWindow { window: w.id, doc: d.uid, title, dirty: d.is_dirty(), active: active == Some(w.id) })
            })
            .collect()
    }

    /// Opens files that arrived asynchronously (web file picker, dropped files).
    pub(super) fn poll_async_opens(&mut self) {
        let arrived: Vec<(String, Vec<u8>)> = self
            .services
            .inbox
            .as_ref()
            .map(|i| std::mem::take(&mut *i.lock().unwrap_or_else(std::sync::PoisonError::into_inner)))
            .unwrap_or_default();
        for (name, bytes) in arrived {
            if bytes.len() as u64 > crate::loading::ASYNC_OPEN_BYTES {
                let b64 = gridcraft_engine::io::base64_encode(&bytes);
                self.loading.queue(crate::loading::QueuedOpen {
                    params: gridcraft_engine::cmd::file::OpenParams {
                        path: None,
                        name: Some(name.clone()),
                        bytes: Some(bytes),
                        password: None,
                        modify_password: None,
                        read_only: false,
                        csv_as_text: false,
                        region: self.session.region(),
                    },
                    display_name: name.clone(),
                    recent_path: None,
                    password_dialog: json!({"name": name, "base64": b64}),
                });
                continue;
            }
            let b64 = gridcraft_engine::io::base64_encode(&bytes);
            match self.run("file.open", json!({"name": &name, "base64": &b64})) {
                // A file picked from File › Open (web) arrives here: show it, not the Backstage.
                Ok(r) => {
                    self.backstage = None;
                    self.show_open_warnings(&r);
                }
                Err(e) if e.contains(gridcraft_engine::io::PASSWORD_REQUIRED) => {
                    self.backstage = None;
                    self.open_dialog("openPassword", json!({"name": name, "base64": b64}));
                }
                Err(e) if e.contains(gridcraft_engine::io::MODIFY_PASSWORD_REQUIRED) => {
                    self.backstage = None;
                    self.open_dialog("openPassword", json!({"name": name, "base64": b64, "modify": true}));
                }
                Err(e) => self.message = Some(("kjsheet".into(), clean_error(&e))),
            }
            self.after_engine();
        }
    }

    /// AutoSave: save workbooks that have a file shortly after they change. This decision lives in
    /// `logic` so a hidden or logic-only frame still saves; the monotonic timestamp check keeps a
    /// forced hidden UI pass from saving the same change twice.
    ///
    /// The serialisation runs on a background thread after a two-second quiet spell
    /// (0.27.0): encoding a large workbook on the interface thread landed in the frame
    /// right after Enter closed the editor, which is exactly where it was felt. The
    /// bytes are written here, and only while their snapshot is still the workbook
    /// showing at the same path, so an edit or a manual Save meanwhile discards them
    /// and the next quiet spell saves the newer workbook instead.
    pub(super) fn autosave(&mut self, ctx: &egui::Context) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((uid, snapshot, path, roots, bytes)) = self.autosave_bg.take_finished()
            && self.ui.autosave
            && let Ok(bytes) = bytes
            && self.session.active().is_some_and(|d| d.uid == uid && d.path.as_deref() == Some(path.as_str()) && !d.save_reserved(&path))
        {
            // Changes an agent made are saved only inside its folders (an agent's edit to a workbook
            // the person opened elsewhere waits for the person's own Save).
            let written = gridcraft_engine::file_access::confine(roots.as_ref(), || gridcraft_engine::io::write_file(&path, &bytes));
            if written.is_ok()
                && let Some(d) = self.session.active_mut()
            {
                d.mark_saved(&snapshot);
            }
        }
        let dirty_xlsx = self
            .session
            .active()
            .is_some_and(|d| d.is_dirty() && d.path.as_deref().is_some_and(|p| p.ends_with(".xlsx") && !d.save_reserved(p)));
        // A workbook saved since an agent changed it is the person's again.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let session = &self.session;
            self.agent_changed.retain(|uid, _| session.documents().iter().any(|d| d.uid == *uid && d.is_dirty()));
        }
        if !(self.ui.autosave && dirty_xlsx) {
            self.end_autosave_hold();
        }
        let now = crate::monotonic_ms();
        let changed_at = match self.session.active() {
            Some(d) if dirty_xlsx => self.autosave_bg.changed_at(d.uid, d.revision, now, self.grid.last_autosave),
            _ => now,
        };
        let quiet_ms = 2000.0 - (now - changed_at);
        let throttle_ms = 2000.0 - (now - self.grid.last_autosave);
        let autosave_due = self.ui.autosave
            && self.editor.is_none()
            && self.text_box_editor.is_none()
            && !self.autosave_bg.is_running()
            && quiet_ms <= 0.0
            && throttle_ms <= 0.0
            && dirty_xlsx;
        if autosave_due {
            self.grid.last_autosave = now;
            // AutoSave never drops something on its own: it waits for a Save, which asks.
            let losses = self.save_losses_to_ask(&SaveRequest::Command { id: "file.save".into(), params: json!({}) });
            if !losses.is_empty() {
                let uid = self.session.active().map(|d| d.uid).unwrap_or_default();
                if self.held_losses.get(&uid) != Some(&losses) {
                    let text = format!("AutoSave is on hold for this workbook. {}", losses.messages().join(" "));
                    self.notice = Some(Notice { text, kind: NoticeKind::Warning, action: Some(("Save…".into(), "saveLoss".into())), details: Vec::new(), details_open: false });
                    self.held_losses.insert(uid, losses);
                }
                return;
            }
            self.end_autosave_hold();
            self.store_view_state();
            let Some((uid, snapshot, path)) = self.session.active().and_then(|d| d.path.clone().map(|path| (d.uid, d.wb.clone(), path))) else {
                return;
            };
            let wake_ctx = ctx.clone();
            let wake = move || wake_ctx.request_repaint();
            #[cfg(not(target_arch = "wasm32"))]
            let started = {
                let roots = self.agent_changed.get(&uid).cloned();
                self.autosave_bg.start(uid, snapshot, path, roots, wake)
            };
            #[cfg(target_arch = "wasm32")]
            let started = self.autosave_bg.start(uid, snapshot, path, wake);
            if !started {
                // No threads on the web build: save synchronously, as before.
                let _ = self.session.run("file.save", json!({}));
            }
        } else if self.ui.autosave && (dirty_xlsx || self.autosave_bg.is_running()) {
            // Keep checking even when no input arrives while the window is hidden: when
            // the quiet spell ends, or soon while a serialisation is running.
            let wait_ms = if self.autosave_bg.is_running() || self.editor.is_some() || self.text_box_editor.is_some() {
                2000.0
            } else {
                quiet_ms.max(throttle_ms).clamp(50.0, 2000.0)
            };
            ctx.request_repaint_after(std::time::Duration::from_millis(wait_ms as u64));
        }
    }

    /// AutoSave's hold on the active workbook lasts while AutoSave is on and the workbook has
    /// changes whose loss wasn't agreed to. When it ends, so does its notice (another notice stays),
    /// and a later hold is said again.
    fn end_autosave_hold(&mut self) {
        let Some(uid) = self.session.active().map(|d| d.uid) else { return };
        if self.held_losses.remove(&uid).is_some()
            && self.notice.as_ref().is_some_and(|n| n.action.as_ref().is_some_and(|(_, dialog)| dialog == "saveLoss"))
        {
            self.notice = None;
        }
    }

    /// Flip AutoSave (title-bar switch / Options ▸ Save). Persisted with the other UI
    /// preferences, so it stays as the user left it across restarts (#1901).
    pub fn toggle_autosave(&mut self) {
        self.ui.autosave = !self.ui.autosave;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_sheets_warning_uses_the_regular_file_open_notice() {
        let mut session = gridcraft_engine::Session::new();
        session.new_workbook();
        let mut app = SheetApp::new(session, Default::default());
        let warning: &str = &format!(
            "{}could not be restored and may keep returning saved fallback values when inputs change. Affected cells (1 total): 'VBA macros'!A1.",
            gridcraft_engine::io::GOOGLE_SHEETS_ADVISORY_PREFIX
        );
        app.show_open_warnings(&json!({"warnings": [warning]}));
        let notice = app.notice.as_ref().unwrap();
        assert_eq!(notice.text, warning);
        assert_eq!(notice.kind, NoticeKind::Info);
        assert!(notice.action.is_none());

        let kept = "macros (VBA project) were kept but not executed";
        let dropped = "macros (VBA project) reference a missing part and were dropped";
        let other = "links to external workbooks are not supported";
        for (warnings, macro_text) in
            [(vec![warning, kept, other], "keeps them when you save as .xlsm"), (vec![dropped, warning], "could not be loaded and were dropped")]
        {
            app.show_open_warnings(&json!({"warnings": warnings}));
            let notice = app.notice.as_ref().unwrap();
            // One summary in the bar; every warning, the Sheets advisory
            // included, waits in the details instead of stacking in the text.
            assert!(notice.text.contains(macro_text), "missing macro summary in {:?}", notice.text);
            assert!(!notice.text.contains(warning), "advisory belongs in details: {:?}", notice.text);
            assert!(notice.details.iter().any(|d| d == warning), "missing Sheets advisory in {:?}", notice.details);
            assert_eq!(notice.kind, NoticeKind::Warning);
            assert_eq!(notice.action.as_ref().map(|(_, action)| action.as_str()), Some("macros"));
        }
    }

    /// Compatibility warnings collect into one non-modal Indonesian summary;
    /// known warnings are translated in the details, repeats fold into one.
    #[test]
    fn open_warnings_collect_into_one_indonesian_notice() {
        let mut session = gridcraft_engine::Session::new();
        session.new_workbook();
        let mut app = SheetApp::new(session, Default::default());
        app.ui.language = i18n::Language::Id;
        let bar = "Excel 2010 conditional format extension \"iconSet\" was skipped";
        app.show_open_warnings(&json!({"warnings": [bar, bar, "missing part xl/drawings/drawing1.xml"]}));
        let notice = app.notice.as_ref().unwrap();
        assert_eq!(notice.text, "File terbuka. 2 hal kompatibilitas ditangani berbeda dari Excel.");
        assert_eq!(notice.kind, NoticeKind::Warning);
        assert_eq!(
            notice.details,
            [
                "Ekstensi format bersyarat Excel 2010 \"iconSet\" dilewati",
                "Bagian xl/drawings/drawing1.xml hilang",
            ]
        );
        assert!(!notice.details_open);
        assert!(app.message.is_none(), "no modal message box for compatibility warnings");

        // A single known warning shows translated, with nothing behind a toggle.
        app.show_open_warnings(&json!({"warnings": [bar]}));
        let notice = app.notice.as_ref().unwrap();
        assert_eq!(notice.text, "Ekstensi format bersyarat Excel 2010 \"iconSet\" dilewati");
        assert!(notice.details.is_empty());

        // A clean open clears the notice.
        app.show_open_warnings(&json!({"warnings": []}));
        assert!(app.notice.is_none());
    }
}
