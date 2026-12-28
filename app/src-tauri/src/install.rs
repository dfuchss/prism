//! Wires the self-install plugin into the app: on request (About tab) it adds `PRism` to the app
//! menu or Start menu. Nothing is written on its own.

use tauri::Wry;
use tauri::plugin::TauriPlugin;
use tauri_plugin_self_install::Builder;

/// The installer plugin. `PRism` opens no links or files.
pub(crate) fn plugin() -> TauriPlugin<Wry> {
    Builder::new()
        // The Linux configuration has a lowercase product name, for the AppImage.
        .name("PRism")
        .comment("A desktop inbox for GitHub pull requests")
        .categories(["Development"])
        .icon(include_bytes!("../icons/32x32.png"))
        .icon(include_bytes!("../icons/64x64.png"))
        .icon(include_bytes!("../icons/128x128.png"))
        .icon(include_bytes!("../icons/128x128@2x.png"))
        .icon(include_bytes!("../icons/icon.png"))
        .build()
}
