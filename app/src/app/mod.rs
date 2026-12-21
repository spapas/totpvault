//! egui controller: login -> main list -> dialogs. Single UI thread; KDF and
//! QR-clipboard work run on background threads and report back via channel.
//!
//! Session discipline mirrors `archived/go/internal/ui`: all writes go through
//! `save()`; dialogs abort when the session was locked meanwhile; edit/delete
//! verify the account index still holds the same account; only explicit
//! actions (typing, selection, buttons) reset the idle timer.

pub(crate) use std::collections::HashSet;
pub(crate) use std::sync::mpsc::{Receiver, channel};
pub(crate) use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub(crate) use eframe::egui;

pub(crate) use totpvault_i18n as i18n;
pub(crate) use totpvault_totp as totp;
pub(crate) use totpvault_vault as vault;

mod core;
mod dialog;
mod logic;
mod login;
mod main_view;
mod theme;
mod views;

pub(crate) use logic::*;
pub(crate) use theme::*;

#[cfg(test)]
mod tests;

enum Bg {
    Kdf(Result<vault::Session, String>),
    Qr(Result<totp::Account, String>),
}

/// System-tray handles. The icon must stay alive while shown; menu items are
/// kept for id matching and label refresh on language change.
struct TrayState {
    _icon: tray_icon::TrayIcon,
    show: tray_icon::menu::MenuItem,
    lock: tray_icon::menu::MenuItem,
    quit: tray_icon::menu::MenuItem,
}

#[derive(PartialEq, Eq)]
enum Screen {
    Login,
    Main,
}

#[derive(Default)]
struct LoginState {
    create: bool,
    blocked: Option<String>,
    password: String,
    confirm: String,
    message: String,
    busy: bool,
    focused: bool,
    show_pw: bool,
}

#[derive(Default)]
struct AccountForm {
    is_edit: bool,
    index: usize,
    orig: Option<totp::Account>,
    name: String,
    issuer: String,
    secret: String,
    digits: String,
    period: String,
    algorithm: String,
    show_secret: bool,
}

#[derive(Default)]
struct SettingsForm {
    idle: String,
    hide: bool,
    lock_focus: bool,
    copy_select: bool,
    compact: bool,
    contrast: bool,
    tray: bool,
    font_idx: usize,
    lang_idx: usize,
    theme_idx: usize,
    new_pw: String,
    repeat_pw: String,
}

enum Dialog {
    None,
    Account(AccountForm),
    Import(String),
    ExportConfirm { uri: String },
    ExportQr { uri: String },
    Backup(String),
    DeleteConfirm { index: usize, label: String },
    Settings(SettingsForm),
    About,
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn from_str(s: &str) -> Self {
        match s {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }
    fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
    fn index(self) -> usize {
        match self {
            Self::System => 0,
            Self::Light => 1,
            Self::Dark => 2,
        }
    }
    fn resolve(self) -> bool {
        match self {
            Self::System => system_dark_mode(),
            Self::Light => false,
            Self::Dark => true,
        }
    }
}

pub struct TotpApp {
    path: String,
    lang: String,
    theme_mode: ThemeMode,
    dark: bool,
    screen: Screen,
    login: LoginState,
    session: Option<vault::Session>,
    accounts: Vec<totp::Account>,
    visible: Vec<usize>,
    selected: Option<usize>,
    search: String,
    status: String,
    idle_minutes: u64,
    hide_codes: bool,
    lock_on_focus: bool,
    copy_on_select: bool,
    compact: bool,
    high_contrast: bool,
    font_scale: f32,
    pinned: HashSet<String>,
    clipboard: String,
    clipboard_until: Option<Instant>,
    last_activity: Instant,
    last_wall: i64,
    dialog: Dialog,
    bg_rx: Option<Receiver<Bg>>,
    qr_reading: bool,
    qr_tex_uri: String,
    qr_tex: Option<egui::TextureHandle>,
    tray_enabled: bool,
    tray: Option<TrayState>,
    window_visible: bool,
    allow_close: bool,
    toast: Option<(String, Instant)>,
    copied_flash: Option<(usize, Instant)>,
}
