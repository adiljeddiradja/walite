mod memory;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::NewWindowResponse,
    AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

const WHATSAPP_URL: &str = "https://web.whatsapp.com";
// Modern Edge/Chrome Windows UA so WhatsApp Web doesn't show "unsupported browser"
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36 Edg/136.0.0.0";
const BROWSER_ARGS: &str =
    "--js-flags=--max-old-space-size=192 --disable-gpu-shader-disk-cache --disable-background-networking --disable-default-apps";
const CUSTOM_CSS: &str = include_str!("assets/custom.css");
const INJECT_JS: &str = include_str!("assets/inject.js");

fn build_init_script() -> String {
    let css_json = serde_json::to_string(CUSTOM_CSS).expect("valid CSS string");
    format!("window.__WALITE_CSS__ = {css_json};\n{INJECT_JS}")
}

fn window_state_flags() -> StateFlags {
    // Exclude VISIBLE so quitting while hidden in tray doesn't launch invisible next time
    StateFlags::all() - StateFlags::VISIBLE
}

#[derive(Debug, PartialEq, Eq)]
enum UrlAction {
    AllowInternal,
    OpenExternal,
    Deny,
}

fn classify_url(url: &Url) -> UrlAction {
    match url.scheme() {
        "https" | "http" => {
            if url.host_str().is_some_and(|host| {
                host == "whatsapp.com"
                    || host.ends_with(".whatsapp.com")
                    || host == "whatsapp.net"
                    || host.ends_with(".whatsapp.net")
            }) {
                UrlAction::AllowInternal
            } else {
                UrlAction::OpenExternal
            }
        }
        // Safe internal WebView schemes required by WhatsApp Web for media/blank frames
        "blob" | "data" => UrlAction::AllowInternal,
        "about" if url.as_str() == "about:blank" => UrlAction::AllowInternal,
        // Silently block file://, javascript:, ms-msdt:, cmd:, and all other URI schemes
        _ => UrlAction::Deny,
    }
}

fn show_and_focus(window: &WebviewWindow) {
    memory::on_window_shown();
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
}

fn hide_to_tray(window: &WebviewWindow) {
    let _ = window.hide();
    memory::on_window_hidden();
}

fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        let minimized = window.is_minimized().unwrap_or(false);
        if visible && !minimized {
            hide_to_tray(&window);
        } else {
            show_and_focus(&window);
        }
    }
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let toggle_item = MenuItem::with_id(app, "toggle", "Show / Hide", true, None::<&str>)?;
    let reload_item = MenuItem::with_id(app, "reload", "Reload", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle_item, &reload_item, &quit_item])?;

    let mut tray = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("WaLite")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => toggle_main_window(app),
            "reload" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.reload();
                }
            }
            "quit" => {
                let _ = app.save_window_state(window_state_flags());
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }

    tray.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let toggle_shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyW);

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                show_and_focus(&window);
            }
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(window_state_flags())
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if shortcut == &toggle_shortcut && event.state() == ShortcutState::Pressed {
                        toggle_main_window(app);
                    }
                })
                .build(),
        )
        .setup(move |app| {
            let data_dir = app.path().app_local_data_dir()?.join("webview");
            std::fs::create_dir_all(&data_dir)?;

            let url = Url::parse(WHATSAPP_URL)?;
            let nav_handle = app.handle().clone();
            let new_win_handle = app.handle().clone();

            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("WaLite")
                .inner_size(1200.0, 800.0)
                .min_inner_size(800.0, 600.0)
                .user_agent(USER_AGENT)
                .additional_browser_args(BROWSER_ARGS)
                .devtools(cfg!(debug_assertions))
                .data_directory(data_dir)
                .initialization_script(&build_init_script())
                .on_navigation(move |target| match classify_url(target) {
                    UrlAction::AllowInternal => true,
                    UrlAction::OpenExternal => {
                        let _ = nav_handle.opener().open_url(target.as_str(), None::<&str>);
                        false
                    }
                    UrlAction::Deny => false,
                })
                .on_new_window(move |target, _features| match classify_url(&target) {
                    UrlAction::AllowInternal => NewWindowResponse::Allow,
                    UrlAction::OpenExternal => {
                        let _ = new_win_handle
                            .opener()
                            .open_url(target.as_str(), None::<&str>);
                        NewWindowResponse::Deny
                    }
                    UrlAction::Deny => NewWindowResponse::Deny,
                })
                .build()?;

            let close_window = window.clone();
            let close_app = app.handle().clone();
            window.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = close_app.save_window_state(window_state_flags());
                    hide_to_tray(&close_window);
                }
            });

            setup_tray(app)?;

            if let Err(err) = app.global_shortcut().register(toggle_shortcut) {
                eprintln!("Failed to register global shortcut Ctrl+Shift+W: {err}");
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running WaLite");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_classification_allows_whatsapp_and_blocks_dangerous_schemes() {
        assert_eq!(
            classify_url(&Url::parse("https://web.whatsapp.com").unwrap()),
            UrlAction::AllowInternal
        );
        assert_eq!(
            classify_url(&Url::parse("https://whatsapp.com/download").unwrap()),
            UrlAction::AllowInternal
        );
        assert_eq!(
            classify_url(&Url::parse("https://media.whatsapp.net/file").unwrap()),
            UrlAction::AllowInternal
        );
        assert_eq!(
            classify_url(&Url::parse("about:blank").unwrap()),
            UrlAction::AllowInternal
        );
        assert_eq!(
            classify_url(&Url::parse("blob:https://web.whatsapp.com/1234").unwrap()),
            UrlAction::AllowInternal
        );

        assert_eq!(
            classify_url(&Url::parse("https://youtube.com/watch?v=1").unwrap()),
            UrlAction::OpenExternal
        );
        assert_eq!(
            classify_url(&Url::parse("http://example.com").unwrap()),
            UrlAction::OpenExternal
        );
        assert_eq!(
            classify_url(&Url::parse("https://evil-whatsapp.com").unwrap()),
            UrlAction::OpenExternal
        );

        // Dangerous / non-HTTP(S) schemes must be silently denied
        assert_eq!(
            classify_url(&Url::parse("file:///C:/Windows/System32/cmd.exe").unwrap()),
            UrlAction::Deny
        );
        assert_eq!(
            classify_url(&Url::parse("javascript:alert(1)").unwrap()),
            UrlAction::Deny
        );
        assert_eq!(
            classify_url(&Url::parse("ms-msdt:/id%20PCWDiagnostic").unwrap()),
            UrlAction::Deny
        );
        assert_eq!(
            classify_url(&Url::parse("cmd://run").unwrap()),
            UrlAction::Deny
        );
    }

    #[test]
    fn init_script_bundles_css_and_js() {
        let script = build_init_script();
        assert!(script.contains("window.__WALITE_CSS__ = "));
        assert!(script.contains("walite-privacy-on"));
        assert!(script.contains("walite-lock-overlay"));
        assert!(script.contains("crypto.subtle.digest"));
        assert!(script.contains("MutationObserver"));
    }
}
