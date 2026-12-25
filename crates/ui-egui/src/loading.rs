//! Loading and busy indicators (0.21.1, reworked 0.23.0).
//!
//! Opening a large workbook used to run synchronously on the UI thread: the
//! window showed "Not Responding" and then the workbook appeared. Now the
//! heavy half (read, parse, first calculation) runs on a background thread
//! through `gridcraft_engine::cmd::file::prepare_open` and stage updates
//! arrive over a channel. Small files still open synchronously.
//!
//! The overlay itself must never make opening feel slower (Ilham, 0.22.0:
//! "loadingnya dipercepat, jika tidak ada gunanya tidak perlu digunakan").
//! So it appears only when the background open is genuinely taking long —
//! after [`OVERLAY_DELAY_MS`] with work still outstanding — and vanishes the
//! instant the workbook is ready: no minimum display time, no pulse
//! animation, no continuous repaint while it is up (stage changes wake the
//! window), and nothing at all for a file that finishes inside the delay.
//! Until the overlay is due the window stays fully usable. The progress bar
//! shows the real stage (`OpenStage`), nothing invented.
//!
//! The same family shows a brief busy pill for heavy commands on a large
//! workbook: the command is queued, one frame paints the pill, then it runs,
//! so the window never looks frozen without explanation. That one painted
//! frame is the whole overhead; there is no sleep anywhere on either path.
//!
//! After a cached-values open the dependency graph may still be building
//! (`DocState::calc_pending`): [`CalcBackground`] builds it on a thread so
//! the first edit does not pay for it, and the status bar shows
//! "Menghitung…" until it lands (see `tabs::status_bar`).

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use gridcraft_engine::calc::Calc;
use gridcraft_engine::cmd::file::{OpenParams, OpenStage, PreparedOpen};
use gridcraft_engine::model::Workbook;

use crate::theme::Tokens;

/// Files larger than this open on the background thread.
pub const ASYNC_OPEN_BYTES: u64 = 1_000_000;

/// How long a background open may run before the overlay earns its place.
/// Below this the workbook simply appears; above it the user is told why
/// they are waiting. 400 ms is past the point where a wait reads as a hang
/// and short enough that a multi-second open is explained early.
pub const OVERLAY_DELAY_MS: f64 = 400.0;

/// Whether the overlay is due: the open started at `started_ms` (monotonic)
/// and is still running at `now_ms`.
pub fn overlay_due(started_ms: f64, now_ms: f64) -> bool {
    now_ms - started_ms >= OVERLAY_DELAY_MS
}

pub enum LoadMsg {
    Stage(OpenStage),
    Done(Result<PreparedOpen, String>),
}

/// One queued open: its parameters, the name to show, and the path to record
/// in Recent once it lands.
pub struct QueuedOpen {
    pub params: OpenParams,
    pub display_name: String,
    pub recent_path: Option<String>,
    /// For the password dialog when the file turns out to need one.
    pub password_dialog: serde_json::Value,
}

struct Current {
    display_name: String,
    recent_path: Option<String>,
    password_dialog: serde_json::Value,
    stage: OpenStage,
    /// Monotonic start of the background work; the overlay is due
    /// [`OVERLAY_DELAY_MS`] after this, not before.
    started_ms: f64,
    rx: Receiver<LoadMsg>,
    /// A static overlay for screenshots: never completes.
    _keep_alive: Option<Sender<LoadMsg>>,
}

#[derive(Default)]
pub struct Loading {
    queue: VecDeque<QueuedOpen>,
    current: Option<Current>,
    /// A heavy command queued behind one painted busy frame.
    pub busy: Option<(String, serde_json::Value)>,
    pub busy_frames: u32,
    /// Forces the status bar's "Menghitung…" indicator (snapshot example /
    /// screenshots); the real signal is `DocState::calc_pending`.
    pub calc_pending_forced: bool,
}

impl Loading {
    pub fn is_loading(&self) -> bool {
        self.current.is_some()
    }

    /// Whether the overlay is on screen right now (past the delay).
    pub fn overlay_visible(&self) -> bool {
        self.current.as_ref().is_some_and(|c| overlay_due(c.started_ms, crate::monotonic_ms()))
    }

    pub fn queue(&mut self, open: QueuedOpen) {
        self.queue.push_back(open);
    }

    /// A static loading overlay past the delay, as a slow open shows it
    /// (snapshot example / screenshots).
    pub fn show_static(&mut self, display_name: &str, stage: OpenStage) {
        self.show_static_at(display_name, stage, crate::monotonic_ms() - OVERLAY_DELAY_MS - 1.0);
    }

    /// A static open still inside the delay: no overlay, the workbook behind
    /// stays usable (snapshot example / screenshots).
    pub fn show_static_pending(&mut self, display_name: &str, stage: OpenStage) {
        self.show_static_at(display_name, stage, crate::monotonic_ms());
    }

    fn show_static_at(&mut self, display_name: &str, stage: OpenStage, started_ms: f64) {
        let (tx, rx) = channel();
        self.current = Some(Current {
            display_name: display_name.to_string(),
            recent_path: None,
            password_dialog: serde_json::json!({}),
            stage,
            started_ms,
            rx,
            _keep_alive: Some(tx),
        });
    }

    /// Starts the next queued open when idle; returns stage/completion events
    /// for the app to act on. `wake` is called from the worker thread so the
    /// window repaints when a stage changes or the workbook is ready.
    pub fn poll(&mut self, wake: impl Fn() + Send + Clone + 'static) -> Option<LoadEvent> {
        if self.current.is_none()
            && let Some(next) = self.queue.pop_front()
        {
            let (tx, rx) = channel::<LoadMsg>();
            let params = next.params.clone();
            #[cfg(not(target_arch = "wasm32"))]
            {
                let tx2 = tx.clone();
                let wake2 = wake.clone();
                std::thread::spawn(move || {
                    let result = gridcraft_engine::cmd::file::prepare_open(&params, |stage| {
                        let _ = tx2.send(LoadMsg::Stage(stage));
                        wake2();
                    })
                    .map_err(|e| e.to_string());
                    let _ = tx2.send(LoadMsg::Done(result));
                    wake2();
                });
            }
            #[cfg(target_arch = "wasm32")]
            {
                // No threads on the web build: prepare inline (the overlay
                // still shows for the frame before this runs).
                let result = gridcraft_engine::cmd::file::prepare_open(&params, |stage| {
                    let _ = tx.send(LoadMsg::Stage(stage));
                })
                .map_err(|e| e.to_string());
                let _ = tx.send(LoadMsg::Done(result));
            }
            self.current = Some(Current {
                display_name: next.display_name,
                recent_path: next.recent_path,
                password_dialog: next.password_dialog,
                stage: OpenStage::Reading,
                started_ms: crate::monotonic_ms(),
                rx,
                _keep_alive: None,
            });
        }
        let current = self.current.as_mut()?;
        loop {
            match current.rx.try_recv() {
                Ok(LoadMsg::Stage(stage)) => current.stage = stage,
                Ok(LoadMsg::Done(result)) => {
                    let done = self.current.take().expect("current");
                    return Some(LoadEvent { result, recent_path: done.recent_path, password_dialog: done.password_dialog });
                }
                Err(_) => return None,
            }
        }
    }

    /// Draws the loading overlay / busy pill over the whole window. The
    /// overlay draws nothing until the open outlasts [`OVERLAY_DELAY_MS`];
    /// until then it only schedules the one repaint that would show it, so a
    /// fast open costs no frames and shows no flash.
    pub fn draw(&mut self, ctx: &egui::Context) {
        let lang = crate::i18n::current(ctx);
        let t = Tokens::get(ctx);
        if let Some(current) = &self.current {
            let now = crate::monotonic_ms();
            if !overlay_due(current.started_ms, now) {
                let remaining = (current.started_ms + OVERLAY_DELAY_MS - now).max(1.0);
                ctx.request_repaint_after(std::time::Duration::from_millis(remaining as u64));
                return;
            }
            let stage_text = match current.stage {
                OpenStage::Reading => lang.tr("Reading file…"),
                OpenStage::Calculating => lang.tr("Calculating formulas…"),
                OpenStage::Preparing => lang.tr("Preparing view…"),
            };
            let fraction = match current.stage {
                OpenStage::Reading => 0.25,
                OpenStage::Calculating => 0.65,
                OpenStage::Preparing => 0.9,
            };
            let screen = ctx.content_rect();
            egui::Area::new(egui::Id::unique("ilhamzar_loading"))
                .fixed_pos(screen.min)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    // Dim the workbook underneath and block its input.
                    let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
                    ui.painter().rect_filled(rect, 0.0, egui::Color32::from_black_alpha(if t.dark { 140 } else { 90 }));
                    let card = egui::Rect::from_center_size(rect.center(), egui::vec2(380.0, 230.0));
                    ui.painter().rect_filled(card, 16.0, t.menu_bg);
                    ui.painter().rect_stroke(card, 16.0, egui::Stroke::new(1.0, t.separator), egui::StrokeKind::Inside);
                    let logo = egui::Rect::from_center_size(egui::pos2(card.center().x, card.top() + 58.0), egui::vec2(64.0, 64.0));
                    crate::theme::logo(ui.painter(), logo);
                    let title = lang.tr_fill("Opening {name}", &[("name", &current.display_name)]);
                    ui.painter().text(
                        egui::pos2(card.center().x, card.top() + 112.0),
                        egui::Align2::CENTER_CENTER,
                        title,
                        crate::theme::ui_bold(15.0),
                        t.text,
                    );
                    ui.painter().text(
                        egui::pos2(card.center().x, card.top() + 140.0),
                        egui::Align2::CENTER_CENTER,
                        stage_text,
                        crate::theme::ui_font(13.0),
                        t.text_dim,
                    );
                    // Progress track + kunyit fill at the real stage
                    // fraction. No pulse and no repaint loop: the bar moves
                    // when the stage does, and the worker wakes the window
                    // then (and again when the workbook is ready, which is
                    // when this overlay disappears — immediately).
                    let track = egui::Rect::from_center_size(egui::pos2(card.center().x, card.top() + 176.0), egui::vec2(300.0, 6.0));
                    ui.painter().rect_filled(track, 3.0, t.hover);
                    let fill = egui::Rect::from_min_size(track.min, egui::vec2(track.width() * fraction, track.height()));
                    ui.painter().rect_filled(fill, 3.0, t.brand);
                });
        } else if self.busy.is_some() {
            self.busy_frames += 1;
            let screen = ctx.content_rect();
            egui::Area::new(egui::Id::unique("ilhamzar_busy"))
                .fixed_pos(egui::pos2(screen.center().x - 90.0, screen.bottom() - 64.0))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    t.popup_frame(ui.style()).inner_margin(egui::Margin::symmetric(16, 10)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().color(t.accent_ink));
                            ui.label(egui::RichText::new(lang.tr("Working…")).color(t.text));
                        });
                    });
                });
            ctx.request_repaint();
        }
    }
}

pub struct LoadEvent {
    pub result: Result<PreparedOpen, String>,
    pub recent_path: Option<String>,
    pub password_dialog: serde_json::Value,
}

/// The dependency-graph build that follows a cached-values open, running on
/// a background thread (`DocState::background_calc` →
/// `Calc::ensure_built` → `DocState::install_background_calc`). One build at
/// a time, for the active document; a result for a document that is no
/// longer active is dropped and rebuilt when it comes forward again (the
/// engine has no install-by-uid entry point yet).
#[derive(Default)]
pub struct CalcBackground {
    rx: Option<Receiver<(u64, Arc<Workbook>, Calc)>>,
}

impl CalcBackground {
    pub fn is_building(&self) -> bool {
        self.rx.is_some()
    }

    /// Starts building `snapshot`'s graph for document `uid`; `wake` repaints
    /// the window when the built graph is ready to install.
    pub fn start(&mut self, uid: u64, snapshot: Arc<Workbook>, mut calc: Calc, wake: impl Fn() + Send + 'static) {
        let (tx, rx) = channel();
        self.rx = Some(rx);
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            calc.ensure_built(&snapshot);
            let _ = tx.send((uid, snapshot, calc));
            wake();
        });
        #[cfg(target_arch = "wasm32")]
        {
            // No threads on the web build: leave calculation pending; the
            // first edit builds what it needs (and the indicator says so).
            let _ = (uid, snapshot, &mut calc, wake);
            self.rx = None;
        }
    }

    /// The finished build, once: `(document uid, workbook snapshot, graph)`.
    pub fn take_finished(&mut self) -> Option<(u64, Arc<Workbook>, Calc)> {
        let rx = self.rx.as_ref()?;
        match rx.try_recv() {
            Ok(done) => {
                self.rx = None;
                Some(done)
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.rx = None;
                None
            }
        }
    }
}

/// AutoSave's serialisation, running on a background thread (0.27.0): encoding a large
/// workbook took about 1.5 s on the interface thread, in the very frame after Enter
/// closed the editor, so Enter felt slow whenever AutoSave was on. Only the bytes are
/// made here; the caller writes them, and only while the snapshot is still the workbook
/// showing, so an edit (or a manual Save) meanwhile discards them instead of being
/// overwritten by an older snapshot. One at a time: consecutive edits never queue up
/// serialisations behind each other. It also remembers when each document last changed,
/// so AutoSave waits for a quiet spell instead of competing with the next Enter.
#[derive(Default)]
pub struct AutosaveBackground {
    rx: Option<Receiver<Result<Vec<u8>, String>>>,
    uid: u64,
    snapshot: Option<Arc<Workbook>>,
    path: String,
    #[cfg(not(target_arch = "wasm32"))]
    roots: Option<Arc<gridcraft_engine::file_access::AutomationRoots>>,
    /// Document uid → (revision last seen, monotonic ms it was first seen at).
    seen: std::collections::HashMap<u64, (u64, f64)>,
}

impl AutosaveBackground {
    pub fn is_running(&self) -> bool {
        self.rx.is_some()
    }

    /// When document `uid` at `revision` was first seen, in monotonic ms: `now_ms` when
    /// it just changed, or `assumed_ms` for a document first observed already dirty
    /// (the caller passes its last-AutoSave time, so a workbook dirty since before
    /// AutoSave was switched on is not made to wait again; `0` means never saved, and
    /// the quiet spell runs from now).
    pub fn changed_at(&mut self, uid: u64, revision: u64, now_ms: f64, assumed_ms: f64) -> f64 {
        match self.seen.get(&uid) {
            Some(&(seen_revision, at)) if seen_revision == revision => at,
            Some(_) => {
                self.seen.insert(uid, (revision, now_ms));
                now_ms
            }
            None => {
                let at = if assumed_ms != 0.0 { assumed_ms } else { now_ms };
                self.seen.insert(uid, (revision, at));
                at
            }
        }
    }

    /// Starts serialising `snapshot` for `path`; `false` where there are no threads
    /// (the web build), and the caller saves synchronously as before.
    pub fn start(
        &mut self,
        uid: u64,
        snapshot: Arc<Workbook>,
        path: String,
        #[cfg(not(target_arch = "wasm32"))] roots: Option<Arc<gridcraft_engine::file_access::AutomationRoots>>,
        wake: impl Fn() + Send + 'static,
    ) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (tx, rx) = channel();
            self.rx = Some(rx);
            self.uid = uid;
            self.snapshot = Some(snapshot.clone());
            self.path = path.clone();
            self.roots = roots;
            std::thread::spawn(move || {
                let bytes = gridcraft_engine::io::save_bytes_rebased(&snapshot, &path).map_err(|e| e.to_string());
                let _ = tx.send(bytes);
                wake();
            });
            true
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (uid, snapshot, path, wake);
            false
        }
    }

    /// The finished serialisation, once: document uid, the snapshot it was made from,
    /// its path, the agent folders it must stay inside, and the bytes or why not.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn take_finished(
        &mut self,
    ) -> Option<(u64, Arc<Workbook>, String, Option<Arc<gridcraft_engine::file_access::AutomationRoots>>, Result<Vec<u8>, String>)> {
        let rx = self.rx.as_ref()?;
        match rx.try_recv() {
            Ok(done) => {
                self.rx = None;
                Some((self.uid, self.snapshot.take()?, std::mem::take(&mut self.path), self.roots.take(), done))
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.rx = None;
                self.snapshot = None;
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_waits_for_a_genuinely_slow_open() {
        // A file that finishes inside the delay never shows the overlay.
        assert!(!overlay_due(1_000.0, 1_000.0));
        assert!(!overlay_due(1_000.0, 1_000.0 + OVERLAY_DELAY_MS - 1.0));
        // Past the delay it shows, and stays due until the open completes
        // (completion removes it at once; there is no minimum display time).
        assert!(overlay_due(1_000.0, 1_000.0 + OVERLAY_DELAY_MS));
        assert!(overlay_due(1_000.0, 60_000.0));
    }

    #[test]
    fn autosave_quiet_spell_runs_from_the_last_change() {
        let mut bg = AutosaveBackground::default();
        // First seen already dirty, never saved: the quiet spell runs from now.
        assert_eq!(bg.changed_at(7, 3, 10_000.0, 0.0), 10_000.0);
        // The same revision keeps its time; a new revision restarts the spell, so
        // consecutive Enters never queue a serialisation behind the typing.
        assert_eq!(bg.changed_at(7, 3, 11_000.0, 0.0), 10_000.0);
        assert_eq!(bg.changed_at(7, 4, 11_500.0, 0.0), 11_500.0);
        // A document first seen dirty long after the last AutoSave is due at once.
        assert_eq!(bg.changed_at(8, 1, 20_000.0, 5_000.0), 5_000.0);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn autosave_serialises_on_a_background_thread() {
        let mut bg = AutosaveBackground::default();
        let snapshot = Arc::new(Workbook::new());
        assert!(bg.start(7, snapshot.clone(), "buku.xlsx".into(), None, || {}));
        assert!(bg.is_running());
        let mut finished = None;
        for _ in 0..500 {
            if let Some(done) = bg.take_finished() {
                finished = Some(done);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let (uid, snap, path, roots, bytes) = finished.expect("the serialisation finishes");
        assert_eq!(uid, 7);
        assert!(Arc::ptr_eq(&snap, &snapshot));
        assert_eq!(path, "buku.xlsx");
        assert!(roots.is_none());
        assert!(bytes.expect("bytes").starts_with(b"PK"), "an xlsx package");
        assert!(!bg.is_running());
    }

    #[test]
    fn static_pending_open_shows_no_overlay_and_static_slow_open_does() {
        let mut loading = Loading::default();
        loading.show_static_pending("cepat.xlsx", OpenStage::Reading);
        assert!(loading.is_loading());
        assert!(!loading.overlay_visible(), "inside the delay: no overlay");
        loading.show_static("lambat.xlsx", OpenStage::Calculating);
        assert!(loading.overlay_visible(), "past the delay: overlay up");
    }
}
