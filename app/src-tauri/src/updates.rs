//! Wires the self-update plugin into the app: its identity and the folder of a local test
//! release. The plugin keeps its state in the app data directory, apart from the config
//! directory with the rules and settings.

use std::path::PathBuf;

use tauri::Wry;
use tauri::plugin::TauriPlugin;
use tauri_plugin_self_update::{AppIdentity, Builder, GitHubRepo};

/// Environment variable naming a folder with a release to update from instead of GitHub; a
/// debug build then updates itself, so the whole update can be tried by hand. The library
/// ignores it in release builds unless its feature `dev-release-dir` is on.
const DEV_RELEASE_DIR_VAR: &str = "PRISM_DEV_RELEASE_DIR";

/// How the app is told apart by the updater: also needed before the app starts, by the swap
/// helper (see `run`).
pub(crate) fn identity() -> AppIdentity {
    AppIdentity::new("PRism", "prism").bundle_identifier("org.fuchss.prism")
}

/// The updater plugin, checking the releases of the `PRism` repository.
pub(crate) fn plugin() -> TauriPlugin<Wry> {
    Builder::new(identity(), GitHubRepo::new("dfuchss", "prism"))
        .dev_release_dir(std::env::var_os(DEV_RELEASE_DIR_VAR).map(PathBuf::from))
        .build()
}
