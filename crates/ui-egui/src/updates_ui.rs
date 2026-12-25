//! The former upstream (craft-update / ArtCraft suite) update flow, neutralised.
//!
//! kjsheet must never check ArtCraft, GridCraft or GitHub for updates, so
//! this module no longer constructs an updater, fetches anything, or shows the
//! suite's dialogs. It stays only so the app shell's per-frame calls
//! (`tick`/`show`) and the `updates_rt` field keep compiling unchanged; every
//! entry point is inert. The real check is kjsheet's own manifest dialog
//! (`crate::update_check`, Help ▸ Check for Updates), against a manifest URL
//! the user configures — empty by default, with an honest explanation.

use crate::SheetApp;

/// Inert placeholder for the removed updater runtime.
#[derive(Default)]
pub(crate) struct Runtime {}

/// Formerly drove the updater each frame: now does nothing, on purpose.
pub(crate) fn tick(_app: &mut SheetApp, _ctx: &egui::Context) {}

/// Formerly showed the suite's update prompt/result dialogs: now nothing.
pub(crate) fn show(_app: &mut SheetApp, _ctx: &egui::Context) {}

