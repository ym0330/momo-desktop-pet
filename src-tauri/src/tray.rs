//! System tray menu: show/hide, size, click-through, autostart, quit.

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, Runtime};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

const SIZES: [(&str, &str, f64); 3] = [
    ("size-small", "小", 170.0),
    ("size-medium", "中", 240.0),
    ("size-large", "大", 320.0),
];

pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(app, "toggle", "显示 / 隐藏桃桃", true, None::<&str>)?;

    let size_items = SIZES
        .iter()
        .map(|(id, label, _)| MenuItem::with_id(app, *id, *label, true, None::<&str>))
        .collect::<tauri::Result<Vec<_>>>()?;
    let size_refs: Vec<&dyn tauri::menu::IsMenuItem<R>> =
        size_items.iter().map(|item| item as &dyn tauri::menu::IsMenuItem<R>).collect();
    let size_menu = Submenu::with_items(app, "大小", true, &size_refs)?;

    let click_through =
        CheckMenuItem::with_id(app, "click-through", "滑鼠穿透（不挡点击）", true, false, None::<&str>)?;

    let autostart_enabled = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart =
        CheckMenuItem::with_id(app, "autostart", "开机自动启动", true, autostart_enabled, None::<&str>)?;

    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &toggle,
            &size_menu,
            &click_through,
            &autostart,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;

    let click_through_item = click_through.clone();
    let autostart_item = autostart.clone();

    TrayIconBuilder::with_id("momo-tray")
        .icon(app.default_window_icon().cloned().expect("app icon missing"))
        .tooltip("桃桃 Momo")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "toggle" => toggle_window(app),
            "click-through" => {
                let on = click_through_item.is_checked().unwrap_or(false);
                let _ = app.emit_to("main", "click-through", on);
            }
            "autostart" => {
                let launcher = app.autolaunch();
                let result = if autostart_item.is_checked().unwrap_or(false) {
                    launcher.enable()
                } else {
                    launcher.disable()
                };
                if let Err(error) = result {
                    eprintln!("[momo] autostart change failed: {error}");
                    let _ = autostart_item.set_checked(launcher.is_enabled().unwrap_or(false));
                }
            }
            "quit" => {
                let _ = app.save_window_state(StateFlags::POSITION | StateFlags::SIZE);
                app.exit(0);
            }
            id => {
                if let Some((_, _, px)) = SIZES.iter().find(|(size_id, _, _)| *size_id == id) {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.set_size(LogicalSize::new(*px, *px));
                    }
                }
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

fn toggle_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.show();
        }
    }
}
