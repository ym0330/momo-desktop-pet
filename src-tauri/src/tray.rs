//! System tray menu: show/hide, size, click-through, autostart, language, quit.

use crate::i18n::{self, Lang};
use std::sync::Mutex;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, Runtime};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

const TRAY_ID: &str = "momo-tray";
const SIZES: [(&str, f64); 3] = [("size-small", 170.0), ("size-medium", 240.0), ("size-large", 320.0)];

/// Menu state that has to survive rebuilding the menu (e.g. after a language change).
struct TrayState {
    lang: Lang,
    click_through: bool,
}

pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let lang = i18n::load(app);
    app.manage(Mutex::new(TrayState { lang, click_through: false }));

    let menu = build_menu(app, lang, false)?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(app.default_window_icon().cloned().expect("app icon missing"))
        .tooltip("Momo")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu(app, event.id.as_ref()))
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

fn build_menu<R: Runtime>(app: &AppHandle<R>, lang: Lang, click_through: bool) -> tauri::Result<Menu<R>> {
    let t = lang.text();

    let toggle = MenuItem::with_id(app, "toggle", t.toggle, true, None::<&str>)?;
    let small = MenuItem::with_id(app, "size-small", t.small, true, None::<&str>)?;
    let medium = MenuItem::with_id(app, "size-medium", t.medium, true, None::<&str>)?;
    let large = MenuItem::with_id(app, "size-large", t.large, true, None::<&str>)?;
    let size_menu = Submenu::with_items(app, t.size, true, &[&small, &medium, &large])?;

    let through = CheckMenuItem::with_id(app, "click-through", t.click_through, true, click_through, None::<&str>)?;
    let autostart_on = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart = CheckMenuItem::with_id(app, "autostart", t.autostart, true, autostart_on, None::<&str>)?;

    let english = CheckMenuItem::with_id(app, "lang-en", "English", true, lang == Lang::En, None::<&str>)?;
    let chinese = CheckMenuItem::with_id(app, "lang-zh-cn", "简体中文", true, lang == Lang::ZhCn, None::<&str>)?;
    let lang_menu = Submenu::with_items(app, t.language, true, &[&english, &chinese])?;

    let quit = MenuItem::with_id(app, "quit", t.quit, true, None::<&str>)?;

    Menu::with_items(
        app,
        &[
            &toggle,
            &size_menu,
            &through,
            &autostart,
            &lang_menu,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )
}

fn handle_menu<R: Runtime>(app: &AppHandle<R>, id: &str) {
    match id {
        "toggle" => toggle_window(app),
        "click-through" => {
            let on = {
                let state = app.state::<Mutex<TrayState>>();
                let mut state = state.lock().unwrap();
                state.click_through = !state.click_through;
                state.click_through
            };
            let _ = app.emit_to("main", "click-through", on);
        }
        "autostart" => {
            let launcher = app.autolaunch();
            let result = if launcher.is_enabled().unwrap_or(false) {
                launcher.disable()
            } else {
                launcher.enable()
            };
            if let Err(error) = result {
                eprintln!("[momo] autostart change failed: {error}");
            }
            rebuild_menu(app);
        }
        "lang-en" | "lang-zh-cn" => {
            let lang = if id == "lang-en" { Lang::En } else { Lang::ZhCn };
            app.state::<Mutex<TrayState>>().lock().unwrap().lang = lang;
            i18n::save(app, lang);
            rebuild_menu(app);
        }
        "quit" => {
            let _ = app.save_window_state(StateFlags::POSITION | StateFlags::SIZE);
            app.exit(0);
        }
        _ => {
            if let Some((_, px)) = SIZES.iter().find(|(size_id, _)| *size_id == id) {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.set_size(LogicalSize::new(*px, *px));
                }
            }
        }
    }
}

/// Rebuild so labels and check marks always match the real state.
fn rebuild_menu<R: Runtime>(app: &AppHandle<R>) {
    let (lang, click_through) = {
        let state = app.state::<Mutex<TrayState>>();
        let state = state.lock().unwrap();
        (state.lang, state.click_through)
    };
    if let (Some(tray), Ok(menu)) = (app.tray_by_id(TRAY_ID), build_menu(app, lang, click_through)) {
        let _ = tray.set_menu(Some(menu));
    }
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
