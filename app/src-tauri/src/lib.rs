//! Tauri backend of Prism: commands, background poller, config and audit log.

mod commands;
mod config;
mod demo;
mod events;
mod exec;
mod install;
mod menu;
mod overrides;
mod refresh;
mod scope;
mod settings;
mod source;
mod state;
mod updates;

use state::AppState;
use tauri::Manager;

/// Builds and runs the Tauri application.
pub fn run() {
    // The process may be the swap helper of an update: it has no window and must run first.
    if let Some(exit_code) =
        tauri_plugin_self_update::helper::run_if_requested(&updates::identity())
    {
        std::process::exit(exit_code);
    }
    let context = tauri::generate_context!();
    // Before the first window exists.
    tauri_plugin_self_install::set_app_id(&context.config().identifier);
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(updates::plugin())
        .plugin(install::plugin())
        .setup(|app| {
            let state = if demo::enabled() {
                demo::setup_window(app)?;
                let demo = source::Source::Demo(demo::DemoSource::new());
                AppState::with_source(demo::config_dir()?, demo)?
            } else {
                AppState::load(app.path().app_config_dir()?)?
            };
            app.manage(state);
            menu::install(app)?;
            refresh::start_poller(app.handle().clone());
            Ok(())
        })
        .on_menu_event(menu::on_event)
        .invoke_handler(tauri::generate_handler![
            commands::get_inbox,
            commands::refresh,
            commands::act,
            commands::failed_jobs,
            commands::get_rules,
            commands::save_rules,
            commands::get_settings,
            commands::save_settings,
            commands::scope_preview,
            commands::planned_actions,
            commands::apply_planned,
            commands::audit_log,
            commands::open_url,
            commands::app_info,
            commands::demo_view,
        ])
        .run(context)
        .unwrap_or_else(|error| panic!("error while running Prism: {error}"));
}
