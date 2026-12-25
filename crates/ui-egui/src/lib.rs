//! GridCraft's egui frontend: an Excel-style window (title bar with Quick Access Toolbar,
//! ribbon, formula bar, grid, sheet tabs, status bar) over `gridcraft-engine`.
//!
//! The UI is thin: it reads engine state and acts through [`SheetApp::run`] (engine commands by
//! id). Everything it can do is also reachable over the control channel ([`control`]).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

/// kjsheet's own identity for the one craft-update entry point the desktop shell still
/// calls (`self_update::finish`, the local swap helper a previous install may have spawned),
/// with its 128 px icon and the logo's green as accent colour. It deliberately does NOT spread
/// the GridCraft suite entry: no repo, no ArtCraft developer, nothing that could point a check
/// or a download at upstream. Updating is simply the Download the Latest
/// Version button opening Ilham's download folder in the browser.
#[cfg(not(target_arch = "wasm32"))]
pub const UPDATE_APP: craft_update::app::App = craft_update::app::App {
    id: "kjsheet",
    name: "kjsheet",
    tagline: "Spreadsheet lokal untuk remedial dan operasional",
    repo: "",
    former_ids: &[],
    former_names: &[],
    icon_png: Some(include_bytes!("../../../assets/app-icon/kjsheet-128.png")),
    accent: Some([0x12, 0x80, 0x3c]),
    developer: "Ilham",
    bundle_id_override: Some("app.kjsheet"),
};

#[cfg(not(target_arch = "wasm32"))]
pub mod agents;
pub mod backstage;
mod border_preview;
mod capture;
mod cell_pictures;
pub mod channel;
mod chartcache;
pub mod chartview;
pub mod code_editor;
mod combo_menu;
pub mod control;
pub mod control_ui;
mod craft_fonts_policy;
pub mod credits;
pub mod dialogs;
pub mod dnd;
#[cfg(not(target_arch = "wasm32"))]
pub mod doc_windows;
pub mod editor;
pub mod equation;
mod floating_pictures;
pub mod fonts;
pub mod form_controls;
pub mod formula_bar;
mod formula_locale;
pub mod frame;
pub mod framework;
pub mod function_library;
pub mod grid;
pub mod i18n;
pub mod icons;
pub mod inspector;
pub mod keymap;
pub mod keytips;
pub mod loading;
pub mod macro_editor;
pub mod macro_ui;
mod namevolatile;
pub mod objects;
pub mod outline;
pub mod panes;
pub mod paper_view;
pub mod pivot_pane;
pub mod printing;
pub mod quick_analysis;
pub mod ribbon;
pub mod selection_glide;
mod sparkcache;
pub mod tabs;
pub mod text_box;
mod text_direction;
pub mod theme;
#[cfg(not(target_arch = "wasm32"))]
mod updates_ui;
#[cfg(not(target_arch = "wasm32"))]
mod viewports;
pub mod widgets;
mod window_ui;
pub mod wordart;

pub use window_ui::WindowUi;

use std::collections::HashMap;

use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::{Session, UiRequest};
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

pub use control::{ControlRequest, ControlResponse};

mod app;
mod clock;
mod services;
mod state;

pub use clock::{monotonic_ms, now_ms};
pub use services::{Chrome, Inbox, PictureCopy, Services};
pub use state::{NoticeKind, OpenWindow, SaveAnswer, SaveLossAnswer, SheetView};
pub mod desktop_theme;

fn parse_resize_direction(value: &str) -> Option<egui::ResizeDirection> {
    match value {
        "north" => Some(egui::ResizeDirection::North),
        "south" => Some(egui::ResizeDirection::South),
        "east" => Some(egui::ResizeDirection::East),
        "west" => Some(egui::ResizeDirection::West),
        "northeast" => Some(egui::ResizeDirection::NorthEast),
        "northwest" => Some(egui::ResizeDirection::NorthWest),
        "southeast" => Some(egui::ResizeDirection::SouthEast),
        "southwest" => Some(egui::ResizeDirection::SouthWest),
        _ => None,
    }
}

/// A signature the user explicitly chose to keep for reuse (the Signature tab's
/// library, managed from Manage Signatures). Stored only in the local `ui.json`
/// preferences, never sent anywhere, and removable from the manager. Strokes are
/// `[x, y]` points on the 480×180 canvas; a signature made from an image file
/// carries the PNG itself in `image_png_base64` instead of strokes. Preferences
/// written before the library existed (one `savedSignature`, no fields below the
/// first five) read back with the new fields at their defaults.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SavedSignature {
    pub strokes: Vec<Vec<[f32; 2]>>,
    /// The name printed under the signature (or typed as the signature itself);
    /// not the library label.
    pub name: String,
    pub print_name: bool,
    pub color: String,
    pub thickness: f32,
    /// Stable library identity, assigned when the signature enters the library.
    pub id: String,
    /// The display name in the library, distinct from the printed `name`.
    pub label: String,
    /// Unix seconds when the signature was added; 0 when unknown (migrated).
    pub created_at: i64,
    /// The one the Signature tab inserts first.
    pub is_default: bool,
    /// A signature made from an image: the PNG, base64. `None` for drawn/typed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_png_base64: Option<String>,
}

/// Persisted UI preferences.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UiState {
    /// The manual preference, retained when following the system appearance.
    pub dark: bool,
    pub system_theme: bool,
    pub ribbon_tab: String,
    pub ribbon_collapsed: bool,
    pub formula_bar_expanded: bool,
    /// Lines the expanded formula bar shows: the height its bottom edge was last dragged to.
    /// Expanding it again (the chevron, Ctrl+Shift+U) returns to that height.
    pub formula_bar_lines: usize,
    pub status_bar: bool,
    /// The right-hand Inspector panel: closed by default, remembered once opened.
    #[serde(default)]
    pub inspector_open: bool,
    /// Motion in the UI: the selection outline glides to a new selection (View ▸ Animations).
    pub animations: bool,
    /// Enable AutoComplete for cell values (File ▸ Options ▸ Editing): typed text is completed
    /// from the one matching entry in the same column.
    pub autocomplete: bool,
    /// Double-click edits the cell instead of selecting its formula precedents.
    pub edit_directly_in_cells: bool,
    /// Paste copied cells as a picture on Ctrl+V (File ▸ Options ▸ Editing), on by default:
    /// Ctrl+Shift+V still pastes values/text only, Paste Special still pastes formulas and
    /// formatting, and a cut still moves the real cells. Off restores the standard full paste.
    /// No `#[serde(default)]` here: the container default fills a missing field from
    /// [`UiState::default`], so preferences written before this existed read as on.
    pub paste_as_picture: bool,
    /// Tint the active cell's whole row (File ▸ Options ▸ General), on every sheet and workbook, so
    /// the eye keeps its place across a wide table. A preference: nothing goes into the file.
    pub highlight_active_row: bool,
    /// AutoSave (the title-bar switch): save saved-to-file .xlsx workbooks shortly after every
    /// change. A preference like the rest of this struct — it stays on across restarts (#1901).
    pub autosave: bool,
    pub recent: Vec<String>,
    /// Recent workbooks the user pinned (Beranda > Terakhir Dibuka > Disematkan);
    /// paths, a subset of `recent` in practice.
    #[serde(default)]
    pub pinned: Vec<String>,
    /// One-shot keytip request for a ribbon control: set when a keytip action resolves to
    /// [`keytips::Action::Control`], consumed (and cleared) by the control's render site.
    #[serde(skip)]
    pub keytip_invoke: Option<&'static str>,
    /// A keytip control request for the next frame: its tab was switched to this frame, so its
    /// control is drawn only then.
    #[serde(skip)]
    pub keytip_invoke_next: Option<&'static str>,
    /// Interface language. English by default (so tests and headless renders never depend on the
    /// host's locale); the desktop app starts from [`i18n::Language::system`] when `ui.json` has
    /// no usable language (see [`i18n::saved_language`]). An unknown saved value reads as English
    /// rather than failing the whole `UiState`.
    #[serde(deserialize_with = "i18n::lenient")]
    pub language: i18n::Language,
    /// Interface size in percent on top of the desktop's scale (100 = Auto), applied as egui's
    /// zoom factor so the ribbon, menus, dialogs and grid grow together. Kept within
    /// [`INTERFACE_SCALE_MIN`]..=[`INTERFACE_SCALE_MAX`]; a malformed saved value reads as 100.
    #[serde(deserialize_with = "lenient_interface_scale")]
    pub interface_scale: u16,
    /// AI Assistant: hidden by default (no ribbon tab, no panel). Only Settings exposes it,
    /// and it uses the user's own API key — kjsheet has no built-in AI account.
    #[serde(default)]
    pub ai_enabled: bool,
    #[serde(default)]
    pub ai_provider: String,
    #[serde(default)]
    pub ai_model: String,
    /// Draft API key typed in Settings. Never persisted (`serde(skip)`), never logged,
    /// never written to a workbook; production storage is the OS keychain (not yet wired).
    #[serde(skip)]
    pub ai_api_key_draft: String,
    /// Help ▸ Check for Updates: where the Download the Latest Version button
    /// goes (Settings ▸ Updates). Defaults to the project's GitHub Releases page;
    /// the user can point it elsewhere in Settings.
    #[serde(default = "default_update_download_url", alias = "update_manifest_url")]
    pub update_download_url: String,
    /// The signature kept for reuse, when the user ticked "Save for reuse" in the
    /// Signature dialog. Local preferences only; `None` until they choose to keep one.
    /// Pre-library preferences (≤0.25.0) hold the single kept signature here;
    /// [`UiState::ensure_signature_library`] moves it into `signatures` at startup
    /// and clears this, so new preferences carry only the library.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_signature: Option<SavedSignature>,
    /// The signature library (0.26.0): every signature kept for reuse, in the
    /// order they were added, one of them `is_default`. Local preferences only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub signatures: Vec<SavedSignature>,
}

/// The built-in update download link: the project's GitHub Releases page,
/// where each release's installer is published.
pub const DEFAULT_UPDATE_DOWNLOAD_URL: &str = "https://github.com/ilhamzaralheranda-jpg/kjsheet/releases";

fn default_update_download_url() -> String {
    DEFAULT_UPDATE_DOWNLOAD_URL.to_string()
}

pub const INTERFACE_SCALE_MIN: u16 = 75;
pub const INTERFACE_SCALE_MAX: u16 = 200;

/// A requested interface size, rounded and clamped to the supported range; `None` when it isn't
/// a finite number.
pub fn clamp_interface_scale(percent: f64) -> Option<u16> {
    percent.is_finite().then(|| percent.round().clamp(INTERFACE_SCALE_MIN as f64, INTERFACE_SCALE_MAX as f64) as u16)
}

fn lenient_interface_scale<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
    let v = Json::deserialize(d)?;
    Ok(v.as_f64().and_then(clamp_interface_scale).unwrap_or(100))
}

impl Default for UiState {
    fn default() -> Self {
        UiState {
            dark: false,
            system_theme: false,
            ribbon_tab: "Home".into(),
            ribbon_collapsed: false,
            formula_bar_expanded: false,
            formula_bar_lines: formula_bar::MAX_LINES,
            status_bar: true,
            inspector_open: false,
            animations: true,
            autocomplete: true,
            edit_directly_in_cells: true,
            paste_as_picture: true,
            highlight_active_row: false,
            autosave: false,
            recent: vec![],
            pinned: vec![],
            keytip_invoke: None,
            keytip_invoke_next: None,
            language: i18n::Language::En,
            interface_scale: 100,
            ai_enabled: false,
            ai_provider: String::new(),
            ai_model: String::new(),
            ai_api_key_draft: String::new(),
            update_download_url: default_update_download_url(),
            saved_signature: None,
            signatures: Vec::new(),
        }
    }
}

impl UiState {
    /// The state saved by an earlier run, as the app starts with it. The ribbon tab is written to
    /// the preferences but not restored: Excel opens on Home every launch, so a contextual tab
    /// (Table Design) cannot come back with nothing selected to justify it.
    pub fn at_startup(mut self) -> Self {
        self.ribbon_tab = "Home".into();
        if self.update_download_url.trim().is_empty() {
            self.update_download_url = default_update_download_url();
        }
        self.ensure_signature_library();
        self
    }

    /// Moves a pre-library single kept signature into the library, once: when
    /// `signatures` is empty and `saved_signature` holds one, it becomes the
    /// library's only (default) entry, labelled as the user's own data
    /// ("Tanda Tangan Saya" — a stored label, shown as-is in every language),
    /// and `saved_signature` is cleared so it is not written back. Idempotent;
    /// also called defensively by the manager and the insert helper, in case a
    /// state reached them without `at_startup`.
    pub fn ensure_signature_library(&mut self) {
        if !self.signatures.is_empty() {
            return;
        }
        let Some(mut sig) = self.saved_signature.take() else { return };
        if sig.id.is_empty() {
            sig.id = self.fresh_signature_id();
        }
        if sig.label.trim().is_empty() {
            sig.label = "Tanda Tangan Saya".into();
        }
        sig.is_default = true;
        self.signatures.push(sig);
    }

    /// A library id no current entry uses: wall-clock milliseconds plus a
    /// process counter, so two adds in the same millisecond still differ.
    fn fresh_signature_id(&self) -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        loop {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let id = format!("sig-{:x}-{:x}", now_ms() as u64, n);
            if self.signatures.iter().all(|s| s.id != id) {
                return id;
            }
        }
    }

    /// The signature inserted first: the one marked default, else the first kept.
    pub fn default_signature(&self) -> Option<&SavedSignature> {
        self.signatures.iter().find(|s| s.is_default).or_else(|| self.signatures.first())
    }

    /// Adds a signature to the library and returns its id. A missing or taken id
    /// is replaced, a missing `created_at` becomes now, an empty label falls
    /// back to the printed name (then "Tanda Tangan Saya"). The first signature
    /// kept becomes the default; an incoming `is_default` takes the role over.
    pub fn add_signature(&mut self, mut sig: SavedSignature) -> String {
        self.ensure_signature_library();
        if sig.id.is_empty() || self.signatures.iter().any(|s| s.id == sig.id) {
            sig.id = self.fresh_signature_id();
        }
        if sig.created_at == 0 {
            sig.created_at = (now_ms() / 1000.0) as i64;
        }
        if sig.label.trim().is_empty() {
            sig.label = if sig.name.trim().is_empty() { "Tanda Tangan Saya".into() } else { sig.name.trim().into() };
        }
        if self.signatures.is_empty() || sig.is_default {
            for other in &mut self.signatures {
                other.is_default = false;
            }
            sig.is_default = true;
        }
        let id = sig.id.clone();
        self.signatures.push(sig);
        id
    }

    /// Removes a signature from the library (and so from the saved preferences).
    /// When the default goes and others remain, the first of them becomes default.
    pub fn remove_signature(&mut self, id: &str) -> bool {
        self.ensure_signature_library();
        let Some(pos) = self.signatures.iter().position(|s| s.id == id) else { return false };
        let was_default = self.signatures.remove(pos).is_default;
        if was_default
            && !self.signatures.is_empty()
            && !self.signatures.iter().any(|s| s.is_default)
            && let Some(first) = self.signatures.first_mut()
        {
            first.is_default = true;
        }
        true
    }

    /// Renames a signature's library label. A blank label changes nothing.
    pub fn rename_signature(&mut self, id: &str, label: &str) -> bool {
        self.ensure_signature_library();
        let label = label.trim();
        if label.is_empty() {
            return false;
        }
        match self.signatures.iter_mut().find(|s| s.id == id) {
            Some(sig) => {
                sig.label = label.into();
                true
            }
            None => false,
        }
    }

    /// Copies a signature right after the original, labelled "… (salinan)" (the
    /// stored label, as the migrated one is Indonesian data), never as default,
    /// stamped now. Returns the copy's id.
    pub fn duplicate_signature(&mut self, id: &str) -> Option<String> {
        self.ensure_signature_library();
        let pos = self.signatures.iter().position(|s| s.id == id)?;
        let mut copy = self.signatures[pos].clone();
        copy.id = self.fresh_signature_id();
        let base = if copy.label.trim().is_empty() { "Tanda Tangan Saya" } else { copy.label.trim() };
        copy.label = format!("{base} (salinan)");
        copy.is_default = false;
        copy.created_at = (now_ms() / 1000.0) as i64;
        let new_id = copy.id.clone();
        self.signatures.insert(pos + 1, copy);
        Some(new_id)
    }

    /// Makes one signature the default, clearing the mark from the rest.
    pub fn set_default_signature(&mut self, id: &str) -> bool {
        self.ensure_signature_library();
        if !self.signatures.iter().any(|s| s.id == id) {
            return false;
        }
        for sig in &mut self.signatures {
            sig.is_default = sig.id == id;
        }
        true
    }

    pub fn theme_preference(&self) -> egui::ThemePreference {
        if self.system_theme {
            egui::ThemePreference::System
        } else if self.dark {
            egui::ThemePreference::Dark
        } else {
            egui::ThemePreference::Light
        }
    }

    /// The zoom factor for the interface size preference.
    pub fn zoom_factor(&self) -> f32 {
        clamp_interface_scale(self.interface_scale as f64).unwrap_or(100) as f32 / 100.0
    }

    pub fn theme_mode(&self) -> &'static str {
        if self.system_theme {
            "system"
        } else if self.dark {
            "dark"
        } else {
            "light"
        }
    }
}

/// Inserts a library signature at the active cell, as a floating picture that is
/// selected at once so its move/resize handles show where it landed — the same
/// landing the Signature dialog gives. An image signature goes through
/// `insert.picture` with its stored PNG; a drawn one through `insert.signature`
/// with its strokes; a typed one with just its name. Failures alert like any
/// other command's. Callers pass a clone, not a borrow out of `app.ui`.
pub(crate) fn insert_library_signature(app: &mut SheetApp, sig: &SavedSignature) {
    app.ui.ensure_signature_library();
    let color = if sig.color.trim().is_empty() { "#1F3864" } else { sig.color.trim() };
    let thickness = if sig.thickness > 0.0 { sig.thickness } else { 3.0 };
    let (command, params) = if let Some(png) = sig.image_png_base64.as_deref().filter(|p| !p.trim().is_empty()) {
        let alt = if !sig.label.trim().is_empty() {
            sig.label.trim().to_string()
        } else if !sig.name.trim().is_empty() {
            format!("Signature of {}", sig.name.trim())
        } else {
            "Signature".into()
        };
        ("insert.picture", json!({"base64": png, "mime": "image/png", "alt": alt}))
    } else if sig.strokes.iter().any(|s| !s.is_empty()) {
        (
            "insert.signature",
            json!({"strokes": sig.strokes, "name": sig.name, "printName": sig.print_name, "color": color, "thickness": thickness}),
        )
    } else {
        ("insert.signature", json!({"name": sig.name, "printName": sig.print_name, "color": color, "thickness": thickness}))
    };
    match app.run(command, params) {
        Ok(r) => {
            if let Some(id) = r.get("image").and_then(Json::as_u64).and_then(|id| u32::try_from(id).ok()) {
                app.selected_object = Some(gridcraft_engine::model::ObjRef::new(gridcraft_engine::model::ObjKind::Image, id));
            }
        }
        Err(e) => app.alert(e),
    }
}

/// A dismissible bar under the ribbon, in the spirit of Excel's message bar. Used to tell the
/// user what an opened file carried that GridCraft handled differently (e.g. preserved macros).
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub text: String,
    pub kind: NoticeKind,
    /// Optional button: `(label, dialog name)` — opens that dialog when clicked.
    pub action: Option<(String, String)>,
    /// The full list behind a summary notice (e.g. every open-file compatibility
    /// warning), shown in the bar when the reader asks for details. Empty when
    /// `text` already says everything.
    pub details: Vec<String>,
    /// Whether the details list is unfolded in the bar.
    pub details_open: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Perf {
    pub frame_ms: f64,
    pub grid_ms: f64,
    pub fps: f64,
    last: f64,
}

/// The folders an agent's requests may use (`gridcraft_engine::file_access`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type AgentRoots = std::sync::Arc<gridcraft_engine::file_access::AutomationRoots>;
/// Each open workbook by document uid, to tell later which ones changed.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type WorkbookSnapshot = Vec<(u64, std::sync::Arc<gridcraft_engine::model::Workbook>)>;

pub struct SheetApp {
    pub session: Session,
    pub ui: UiState,
    /// The window chrome to draw (see [`Chrome`]).
    pub chrome: Chrome,
    /// Scroll position per (window id, sheet uid): each sheet keeps its own when sheets are
    /// inserted, deleted or moved.
    pub views: HashMap<(u64, u64), SheetView>,
    pub editor: Option<editor::EditState>,
    pub text_box_editor: Option<text_box::EditState>,
    pub dialog: Option<dialogs::Dialog>,
    /// The File tab's Backstage view, when open (UI-only; replaces the ribbon, grid and tabs).
    pub backstage: Option<backstage::Backstage>,
    pub message: Option<(String, String)>,
    pub toast: Option<(String, f64)>,
    /// Dismissible info bar under the ribbon (open-time notices).
    pub notice: Option<Notice>,
    pub services: Services,
    pub printing: printing::State,
    print_feedback_seen: Option<printing::Feedback>,
    /// Synthetic input from agents, one batch per step (drags need several steps).
    pub synthetic: std::collections::VecDeque<Vec<egui::Event>>,
    /// The current wheel touch has seen Ctrl/Cmd (see `grid::end_stuck_ctrl_wheel`).
    ctrl_wheel: bool,
    /// The front synthetic batch was injected into `RawInput` but no `ui` pass has applied it
    /// yet. eframe retains that unconsumed input across hidden logic-only ticks; the flag makes
    /// the hook offer it once and asks for a hidden paint until a UI pass applies it.
    pub(crate) synthetic_pending: bool,
    /// `cumulative_pass_nr` when the front batch was last injected. A completed egui pass that
    /// did not apply it (the font gate's early return) consumed the events with `begin_pass`
    /// without reaching input handling, so the hook must offer the same step again.
    pub(crate) synthetic_injected_at_pass: Option<u64>,
    /// A pass since the last `before_input` applied control-channel input. The framework queues the links the
    /// passes click as requests that run at the next `before_input`, so this carries the input's origin to it.
    pub(crate) links_from_synthetic: bool,
    pub control_rx: Option<std::sync::mpsc::Receiver<ControlRequest>>,
    /// Agents in this window through the ArtCraft Launcher's switch; `None` without a settings
    /// folder, in a nightly and in tests.
    #[cfg(not(target_arch = "wasm32"))]
    pub agents: Option<agents::Agents>,
    /// The agent folders while input an agent queued (`ui.key`, `ui.click`, …) is still being
    /// applied: the app's passes run confined to them until that input is gone
    /// (`control::poll_agents`).
    #[cfg(not(target_arch = "wasm32"))]
    pub agent_input: Option<std::sync::Arc<gridcraft_engine::file_access::AutomationRoots>>,
    /// Workbooks an agent changed since they were last saved, with that agent's folders: AutoSave
    /// writes them only inside those folders (`autosave`).
    #[cfg(not(target_arch = "wasm32"))]
    pub agent_changed: std::collections::HashMap<u64, std::sync::Arc<gridcraft_engine::file_access::AutomationRoots>>,
    /// Each workbook as it was when the agent's queued input last started a frame, to see what
    /// that input changed.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) agent_seen: WorkbookSnapshot,
    /// A cell draft an agent's input opened or typed into, with that agent's folders and the
    /// workbooks as they were then: whoever commits it later, the change is the agent's for AutoSave.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) agent_draft: Option<(AgentRoots, WorkbookSnapshot)>,
    /// The cell draft's text when the agent's queued input last started a frame (`None`: no draft),
    /// so only a draft that input opens or changes becomes the agent's.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) agent_seen_draft: Option<String>,
    pub grid: grid::GridState,
    /// Loading overlay / busy indicator state (0.21.1).
    pub loading: loading::Loading,
    /// The post-open dependency-graph build running in the background
    /// (0.23.0); the status bar shows "Menghitung…" while the active
    /// document's `calc_pending` holds.
    pub calc_bg: loading::CalcBackground,
    /// AutoSave's background serialisation and last-change times (0.27.0), so saving a
    /// large workbook never blocks the frame after Enter.
    pub autosave_bg: loading::AutosaveBackground,
    pub(crate) tab_strip_ratio_request: Option<tabs::TabStripRatioRequest>,
    pub perf: Perf,
    pub fonts_ready: bool,
    fonts_set: bool,
    /// Test harness set: rebuilds use the deterministic pinned font set instead of the host scan.
    prepared_fonts: bool,
    /// Workbook fonts bound into the current font set; a change rebinds (installed fonts only).
    fonts_bound: Vec<String>,
    /// The open workbooks' (uid, revision), folded, that `fonts_bound` was computed for, so the
    /// style tables are walked only when a workbook changes.
    fonts_seen: (u64, u64),
    /// Set while a font-set change is pending activation: skip this frame's paint, like the
    /// startup `fonts_ready` gate (egui applies new definitions at the next pass).
    fonts_rebind: bool,
    /// Han face order the installed fonts were built with; a language switch rebuilds the fonts
    /// only when it changes this (see `theme::HanOrder`).
    fonts_han: Option<theme::HanOrder>,
    effective_dark: bool,
    /// The desktop's light/dark choice, watched while the app runs (Linux has no winit answer).
    desktop_theme: desktop_theme::DesktopTheme,
    /// The last answer [`desktop_theme`] gave, so a frame that asks costs nothing.
    desktop_dark: Option<bool>,
    pub name_box: Option<String>,
    /// Transient ribbon keyboard navigation; never saved with UI preferences.
    pub keytips: keytips::KeyTips,
    pub(crate) shots: control::Shots,
    /// Monotonic epoch of [`control::CaptureGeometry`]: any resize/DPI/zoom/surface change bumps
    /// it, including a change back to an earlier value, so a capture taken in another layout is
    /// never saved against the current geometry.
    pub(crate) capture_epoch: u64,
    /// The geometry `capture_epoch` describes; `None` before the first frame.
    pub(crate) capture_geometry: Option<control::CaptureGeometry>,
    /// The recorded geometry came from a native `RawInput` frame (see `raw_input_hook`). When
    /// false (a bare test/embedder that never runs the hook) capture code falls back to egui's
    /// current input instead of reusing a stale recorded value.
    pub(crate) capture_geometry_from_raw: bool,
    /// The floating object selected on the sheet (chart, picture, shape, equation or slicer).
    pub selected_object: Option<gridcraft_engine::model::ObjRef>,
    /// Rendered charts kept between frames ([`chartcache`]).
    pub(crate) chart_cache: std::sync::Mutex<chartcache::ChartCache>,
    /// Laid-out sparklines kept between frames ([`sparkcache`]).
    pub(crate) spark_cache: std::sync::Mutex<sparkcache::SparkCache>,
    /// Whether the active workbook has a volatile defined name, shared by charts and sparklines
    /// ([`namevolatile`]).
    pub(crate) name_volatility: std::sync::Mutex<namevolatile::NameVolatility>,
    /// The system clipboard's text when GridCraft last copied without publishing to it (a
    /// control-channel or MCP `edit.copy`/`edit.cut`). While the system clipboard still holds this
    /// text, GridCraft's copy is the newer one and Paste uses it.
    clipboard_text_at_copy: Option<String>,
    /// The system clipboard's text right after GridCraft's last cut (the published text, or the
    /// text noted for an unpublished cut); `None` after a copy, or once the clipboard is seen
    /// holding other text. Once the cut has been pasted, Paste leaves this text alone.
    cut_text: Option<String>,
    /// Save losses the user said yes to, per document uid: saving asks again only about others.
    accepted_losses: std::collections::HashMap<u64, gridcraft_engine::cmd::file::SaveLosses>,
    /// The losses AutoSave last held back for, per document uid, so it says so once.
    held_losses: std::collections::HashMap<u64, gridcraft_engine::cmd::file::SaveLosses>,
    /// What follows the save being run, until a question holds that save back and takes it along.
    after_save: Option<state::AfterSave>,
    /// A run of Tabs: (doc uid, sheet, column it started in, cell the last Tab landed on).
    /// Enter on that cell goes to the next row in the starting column, as in Excel (#911).
    tab_run: Option<(u64, usize, u32, CellRef)>,
    /// Automate › Macros: relative recording, recent macros, a macro's question.
    pub macros: macro_ui::MacroUi,
    pub started: f64,
    /// Every unsaved workbook has been answered for quitting (or `app.quit` asked): the next
    /// window close goes through.
    pub allow_close: bool,
    /// Windows/Linux/BSD: the window has no system frame; the title bar draws minimize, maximize and
    /// close, and the window resizes from its edges (`ribbon::window_frame`).
    pub window_controls: bool,
    viewport_commands: Vec<egui::ViewportCommand>,
    /// A quit question is waiting in the active window: [`doc_windows`] brings its native window
    /// to the front, also when the app is hidden or the window minimized (a Dock quit).
    pub bring_forward: bool,
    /// The title bar's Ganti Jendela button opens its list on the next frame it draws
    /// (asked for by a key tip, the command search or a menu).
    pub(crate) open_switch_windows: bool,
    /// The window whose interface state the per-window fields above hold (see [`WindowUi`]).
    ui_window: Option<u64>,
    /// The other windows' interface state, by window id.
    parked: HashMap<u64, WindowUi>,
    /// Each window is a native window of its own ([`doc_windows`] on the desktop): a window's
    /// close button closes that window, and quitting is asked for separately. Without it (web,
    /// tests, embedding hosts) one window shows the active workbook window, and its close button
    /// quits.
    pub native_windows: bool,
    /// View › Arrange All's layout and windows, waiting for the native windows to move.
    pub arrange_windows: Option<(String, Vec<u64>)>,
    /// The update check, the startup prompt and a running self-update (desktop only).
    #[cfg(not(target_arch = "wasm32"))]
    updates_rt: updates_ui::Runtime,
    /// The framework dialogs GridCraft keeps as values (the update dialogs), run once per frame
    /// after GridCraft's own UI in the root window's pass.
    pub framework_dialogs: craft_ui::dialog::DialogHost,
    /// Who GridCraft is to the framework's dialogs.
    framework_host: std::sync::Arc<craft_host::Host>,
}

/// Strips the engine's error prefixes for message boxes.
pub fn clean_error(e: &str) -> String {
    if let Some(rest) = e.split_once("`: ").map(|(_, r)| r) {
        return rest.to_string();
    }
    e.to_string()
}

pub fn cell(r: u32, c: u32) -> CellRef {
    CellRef::new(r, c)
}

#[cfg(test)]
mod paste_as_picture_pref_tests {
    use super::UiState;

    #[test]
    fn paste_as_picture_defaults_on_and_survives_a_round_trip() {
        assert!(UiState::default().paste_as_picture);
        // Preferences written before the switch existed have no field: on.
        assert!(serde_json::from_str::<UiState>("{}").unwrap().paste_as_picture);
        let off = UiState { paste_as_picture: false, ..UiState::default() };
        let saved = serde_json::to_string(&off).unwrap();
        assert!(saved.contains("\"pasteAsPicture\":false"), "{saved}");
        assert!(!serde_json::from_str::<UiState>(&saved).unwrap().paste_as_picture);
    }
}

#[cfg(test)]
mod viewport_command_tests {
    use super::parse_resize_direction;

    #[test]
    fn resize_direction_parser_accepts_all_edges_and_rejects_unknown_values() {
        for name in ["north", "south", "east", "west", "northeast", "northwest", "southeast", "southwest"] {
            assert!(parse_resize_direction(name).is_some(), "{name}");
        }
        assert!(parse_resize_direction("middle").is_none());
    }

    #[test]
    fn window_commands_queue_viewport_commands_without_a_workbook() {
        use egui::ViewportCommand;
        let mut a = crate::SheetApp::new(gridcraft_engine::Session::new(), crate::Services::default());
        for (id, params, expected) in [
            ("ui.window.minimize", serde_json::json!({}), ViewportCommand::Minimized(true)),
            ("ui.window.maximize", serde_json::json!({"on": true}), ViewportCommand::Maximized(true)),
            ("ui.window.close", serde_json::json!({}), ViewportCommand::Close),
            ("ui.window.beginResize", serde_json::json!({"direction": "east"}), ViewportCommand::BeginResize(egui::ResizeDirection::East)),
        ] {
            assert!(a.run(id, params).is_ok(), "{id} should route without a workbook");
            assert!(a.viewport_commands.contains(&expected), "{id} queues {expected:?}");
        }
        assert!(a.run("ui.window.beginResize", serde_json::json!({"direction": "diagonal"})).is_err());
    }
}

#[cfg(test)]
mod signature_library_tests {
    use super::{SavedSignature, UiState, insert_library_signature};

    fn drawn(label: &str) -> SavedSignature {
        SavedSignature {
            strokes: vec![vec![[40.0, 120.0], [140.0, 40.0], [240.0, 120.0], [340.0, 60.0]]],
            name: "Contoh Fiktif".into(),
            print_name: true,
            color: "#1F3864".into(),
            thickness: 3.0,
            label: label.into(),
            ..SavedSignature::default()
        }
    }

    #[test]
    fn signature_migration_moves_the_single_kept_signature_into_the_library() {
        // Preferences as 0.24.0/0.25.0 wrote them: one savedSignature, no library.
        let old = r##"{"savedSignature":{"strokes":[[[40.0,120.0],[140.0,40.0]]],
            "name":"Contoh Fiktif","printName":true,"color":"#1F3864","thickness":3.0}}"##;
        let ui: UiState = serde_json::from_str(old).unwrap();
        assert!(ui.signatures.is_empty(), "old preferences have no library field");
        let mut ui = ui.at_startup();
        assert_eq!(ui.signatures.len(), 1);
        let sig = &ui.signatures[0];
        assert_eq!(sig.label, "Tanda Tangan Saya");
        assert!(sig.is_default);
        assert!(!sig.id.is_empty(), "the migrated entry gets a stable id");
        assert_eq!(sig.name, "Contoh Fiktif");
        assert!(ui.saved_signature.is_none(), "the old field is cleared, not written back");
        // Idempotent, and the written form carries only the library.
        ui.ensure_signature_library();
        assert_eq!(ui.signatures.len(), 1);
        let written = serde_json::to_string(&ui).unwrap();
        assert!(!written.contains("savedSignature"), "{written}");
        let reread: UiState = serde_json::from_str(&written).unwrap();
        assert_eq!(reread.signatures, ui.signatures);
        // No signature at all stays empty, and empty writes no field.
        let blank = UiState::default().at_startup();
        assert!(blank.signatures.is_empty() && blank.default_signature().is_none());
        assert!(!serde_json::to_string(&blank).unwrap().contains("\"signatures\""));
    }

    #[test]
    fn signature_library_add_rename_default_duplicate_remove() {
        let mut ui = UiState::default();
        let first = ui.add_signature(drawn("Utama"));
        assert!(!first.is_empty());
        assert!(ui.signatures[0].is_default, "the first kept becomes default");
        assert!(ui.signatures[0].created_at > 0, "created_at is stamped");
        let second = ui.add_signature(drawn("Cadangan"));
        assert_ne!(first, second);
        assert!(!ui.signatures[1].is_default);
        assert_eq!(ui.default_signature().map(|s| s.id.as_str()), Some(first.as_str()));

        assert!(ui.rename_signature(&second, "  Untuk Surat  "));
        assert_eq!(ui.signatures[1].label, "Untuk Surat");
        assert!(!ui.rename_signature(&second, "   "), "a blank label changes nothing");
        assert!(!ui.rename_signature("tidak-ada", "X"));

        assert!(ui.set_default_signature(&second));
        assert_eq!(ui.default_signature().map(|s| s.id.as_str()), Some(second.as_str()));
        assert!(!ui.signatures[0].is_default);
        assert!(!ui.set_default_signature("tidak-ada"));

        let copy = ui.duplicate_signature(&second).unwrap();
        assert_eq!(ui.signatures.len(), 3);
        assert_eq!(ui.signatures[2].id, copy, "the copy sits after its original");
        assert_eq!(ui.signatures[2].label, "Untuk Surat (salinan)");
        assert!(!ui.signatures[2].is_default);
        assert!(ui.duplicate_signature("tidak-ada").is_none());

        // Removing the default promotes the first remaining signature.
        assert!(ui.remove_signature(&second));
        assert_eq!(ui.signatures.len(), 2);
        assert_eq!(ui.default_signature().map(|s| s.id.as_str()), Some(first.as_str()));
        assert!(ui.signatures[0].is_default);
        assert!(!ui.remove_signature(&second), "already gone");
        assert!(ui.remove_signature(&first));
        assert!(ui.remove_signature(&copy));
        assert!(ui.signatures.is_empty() && ui.default_signature().is_none());
    }

    fn app_with_workbook() -> crate::SheetApp {
        let mut session = gridcraft_engine::Session::new();
        session.new_workbook();
        crate::SheetApp::new(session, crate::Services::default())
    }

    fn image_count(app: &crate::SheetApp) -> usize {
        app.session.active().unwrap().wb.active().unwrap().images.len()
    }

    #[test]
    fn signature_library_insert_drawn_and_typed_place_a_selected_picture() {
        let mut app = app_with_workbook();
        insert_library_signature(&mut app, &drawn("Utama"));
        assert_eq!(image_count(&app), 1);
        assert!(app.selected_object.is_some(), "the inserted signature is selected");
        app.run("edit.undo", serde_json::json!({})).unwrap();
        assert_eq!(image_count(&app), 0, "undo removes it");

        let typed = SavedSignature { name: "Contoh Fiktif".into(), label: "Ketik".into(), ..SavedSignature::default() };
        insert_library_signature(&mut app, &typed);
        assert_eq!(image_count(&app), 1);
        assert_eq!(app.session.active().unwrap().wb.active().unwrap().images[0].mime, "image/png");
    }

    #[test]
    fn signature_library_insert_image_places_the_png_and_undoes() {
        // A 1×1 transparent PNG, as a signature made from an image file is kept.
        const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8Xw8AAwMCAO+ip1sAAAAASUVORK5CYII=";
        let mut app = app_with_workbook();
        let sig = SavedSignature { label: "Dari Gambar".into(), image_png_base64: Some(PNG_1X1.into()), ..SavedSignature::default() };
        let id = app.ui.add_signature(sig);
        let stored = app.ui.signatures.iter().find(|s| s.id == id).unwrap().clone();
        insert_library_signature(&mut app, &stored);
        assert_eq!(image_count(&app), 1);
        let img = &app.session.active().unwrap().wb.active().unwrap().images[0];
        assert_eq!(img.mime, "image/png");
        assert_eq!(img.alt, "Dari Gambar");
        assert!(app.selected_object.is_some());
        app.run("edit.undo", serde_json::json!({})).unwrap();
        assert_eq!(image_count(&app), 0, "undo removes the image signature");
    }
}

#[cfg(test)]
mod removed_login_prefs_tests {
    use super::UiState;

    #[test]
    fn old_preferences_with_a_local_profile_read_and_rewrite_without_it() {
        // ui.json as 0.24.0–0.26.0 wrote it when the user had signed in with a
        // local profile. The Sign in menu was removed at the user's direction
        // (0.27.0): the profile field is ignored on read and gone on rewrite,
        // while Recent + pins, language/theme, the signature library and the
        // update URL survive untouched.
        let old = r##"{"dark":true,"recent":["/tmp/contoh.xlsx","/tmp/lain.xlsx"],
            "pinned":["/tmp/contoh.xlsx"],"language":"id",
            "updateDownloadUrl":"https://example.invalid/unduhan",
            "localProfile":{"displayName":"Pengguna Contoh","email":"contoh@example.invalid"},
            "signatures":[{"strokes":[[[40.0,120.0],[140.0,40.0]]],"name":"Contoh Fiktif",
            "printName":true,"color":"#1F3864","thickness":3.0,"id":"ttd-1",
            "label":"Tanda Tangan Saya","createdAt":1767225600,"isDefault":true}]}"##;
        let ui: UiState = serde_json::from_str(old).unwrap();
        let ui = ui.at_startup();
        assert!(ui.dark, "theme survives");
        assert_eq!(ui.recent, ["/tmp/contoh.xlsx", "/tmp/lain.xlsx"]);
        assert_eq!(ui.pinned, ["/tmp/contoh.xlsx"]);
        assert_eq!(ui.language, crate::i18n::Language::Id);
        assert_eq!(ui.update_download_url, "https://example.invalid/unduhan");
        assert_eq!(ui.signatures.len(), 1, "the signature library is not login data");
        assert_eq!(ui.signatures[0].label, "Tanda Tangan Saya");
        let written = serde_json::to_string(&ui).unwrap();
        assert!(!written.contains("localProfile"), "profile field dropped on rewrite: {written}");
        assert!(!written.contains("Pengguna Contoh"), "profile name dropped on rewrite: {written}");
        assert!(!written.contains("contoh@example.invalid"), "profile email dropped on rewrite: {written}");
        // And the rewritten form reads back with everything else intact.
        let back: UiState = serde_json::from_str(&written).unwrap();
        assert_eq!(back.recent, ui.recent);
        assert_eq!(back.pinned, ui.pinned);
        assert_eq!(back.signatures, ui.signatures);
        assert_eq!(back.update_download_url, ui.update_download_url);
    }
}
