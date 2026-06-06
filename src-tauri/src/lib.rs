mod sidecar;

use sidecar::SidecarManager;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Listener, Manager, WebviewUrl, WebviewWindowBuilder,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            setup_tray(app)?;
            setup_splash_and_sidecar(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&quit_i])?;

    let icon = app.default_window_icon().unwrap().clone();

    TrayIconBuilder::new()
        .icon(icon)
        .tooltip("NihongOCR")
        .menu(&menu)
        .on_menu_event(|app, event| {
            if event.id().as_ref() == "quit" {
                app.exit(0);
            }
        })
        .build(app)?;

    Ok(())
}

fn setup_splash_and_sidecar(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let app_handle = app.handle().clone();

    // Create splash screen window
    WebviewWindowBuilder::new(&app_handle, "splash", WebviewUrl::App("splash.html".into()))
        .title("NihongOCR")
        .inner_size(400.0, 200.0)
        .center()
        .decorations(false)
        .always_on_top(true)
        .resizable(false)
        .visible(true)
        .build()?;

    // Listen for sidecar messages
    let app_handle_for_listen = app_handle.clone();
    app_handle.listen("sidecar-message", move |event| {
        if let Ok(payload) = serde_json::from_str::<serde_json::Value>(event.payload()) {
            if let Some(status) = payload.get("status").and_then(|s| s.as_str()) {
                match status {
                    "ready" => {
                        log::info!("Sidecar ready — closing splash screen");
                        if let Some(window) = app_handle_for_listen.get_webview_window("splash") {
                            let _ = window.close();
                        }
                    }
                    "disconnected" => {
                        log::warn!("Sidecar disconnected — attempting restart");
                        // TODO: auto-restart logic for Slice 6
                    }
                    _ => {}
                }
            }
        }
    });

    // Spawn sidecar in background
    let app_handle_for_spawn = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        match SidecarManager::spawn(&app_handle_for_spawn).await {
            Ok(manager) => {
                app_handle_for_spawn.manage(manager);
                log::info!("Sidecar manager spawned successfully");
            }
            Err(e) => {
                log::error!("Failed to spawn sidecar: {}", e);
            }
        }
    });

    Ok(())
}
