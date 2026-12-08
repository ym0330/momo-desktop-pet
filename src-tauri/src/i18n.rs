//! Tray menu text. English is the default; Chinese is used when the system language
//! is Chinese, and the user can switch from the tray (the choice is remembered).

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, Runtime};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Lang {
    En,
    ZhCn,
}

pub struct Text {
    pub toggle: &'static str,
    pub size: &'static str,
    pub small: &'static str,
    pub medium: &'static str,
    pub large: &'static str,
    pub click_through: &'static str,
    pub autostart: &'static str,
    pub language: &'static str,
    pub quit: &'static str,
}

impl Lang {
    pub fn text(self) -> Text {
        match self {
            Lang::En => Text {
                toggle: "Show / Hide Momo",
                size: "Size",
                small: "Small",
                medium: "Medium",
                large: "Large",
                click_through: "Click-through (never block clicks)",
                autostart: "Start with Windows",
                language: "Language / 语言",
                quit: "Quit",
            },
            Lang::ZhCn => Text {
                toggle: "显示 / 隐藏桃桃",
                size: "大小",
                small: "小",
                medium: "中",
                large: "大",
                click_through: "滑鼠穿透（不挡点击）",
                autostart: "开机自动启动",
                language: "Language / 语言",
                quit: "退出",
            },
        }
    }

    fn from_system() -> Lang {
        match sys_locale::get_locale() {
            Some(locale) if locale.to_lowercase().starts_with("zh") => Lang::ZhCn,
            _ => Lang::En,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Settings {
    lang: Lang,
}

fn settings_path<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|dir| dir.join("settings.json"))
}

/// Saved choice, or the system language the first time.
pub fn load<R: Runtime>(app: &AppHandle<R>) -> Lang {
    settings_path(app)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|json| serde_json::from_str::<Settings>(&json).ok())
        .map(|settings| settings.lang)
        .unwrap_or_else(Lang::from_system)
}

pub fn save<R: Runtime>(app: &AppHandle<R>, lang: Lang) {
    if let Some(path) = settings_path(app) {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(&Settings { lang }) {
            let _ = fs::write(path, json);
        }
    }
}
