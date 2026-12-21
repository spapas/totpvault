use super::*;

impl TotpApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        path: String,
        lang: String,
        theme_mode: ThemeMode,
    ) -> Self {
        install_fonts(&cc.egui_ctx);
        let dark = theme_mode.resolve();
        apply_theme(&cc.egui_ctx, dark, false);
        let mut app = Self {
            path,
            lang,
            theme_mode,
            dark,
            screen: Screen::Login,
            login: LoginState::default(),
            session: None,
            accounts: vec![],
            visible: vec![],
            selected: None,
            search: String::new(),
            status: String::new(),
            idle_minutes: 5,
            hide_codes: false,
            lock_on_focus: false,
            copy_on_select: false,
            compact: false,
            high_contrast: false,
            font_scale: 1.0,
            pinned: HashSet::new(),
            clipboard: String::new(),
            clipboard_until: None,
            last_activity: Instant::now(),
            last_wall: now_unix(),
            dialog: Dialog::None,
            bg_rx: None,
            qr_reading: false,
            qr_tex_uri: String::new(),
            qr_tex: None,
            tray_enabled: false,
            tray: None,
            window_visible: true,
            allow_close: false,
            toast: None,
            copied_flash: None,
        };
        app.refresh_login_mode();
        app
    }

    pub(super) fn t(&self, key: &str, args: &[i18n::Arg]) -> String {
        i18n::get(&self.lang, key, args)
    }
    pub(super) fn tn(&self, n: i64, one: &str, other: &str, args: &[i18n::Arg]) -> String {
        i18n::count(&self.lang, n, one, other, args)
    }
    pub(super) fn err_text(&self, msg: &str) -> String {
        i18n::err_text(&self.lang, &msg.to_string())
    }

    pub(super) fn touch(&mut self) {
        self.last_activity = Instant::now();
        self.last_wall = now_unix();
    }

    pub(super) fn show_err(&mut self, msg: String) {
        self.dialog = Dialog::Error(self.err_text(&msg));
    }

    pub(super) fn idle_str(&self) -> String {
        format!("{}m0s", self.idle_minutes)
    }

    pub(super) fn refresh_login_mode(&mut self) {
        self.login = LoginState::default();
        match std::fs::metadata(&self.path) {
            Err(_) => self.login.create = true,
            Ok(md) => {
                if md.is_dir() {
                    self.login.blocked = Some(self.t("login.is_dir", &[]));
                } else {
                    self.login.create = false;
                }
            }
        }
    }

    pub(super) fn lock(&mut self) {
        // Wipe secrets best-effort, close dialogs, drop the session.
        if let Dialog::Account(_) = &mut self.dialog {
            // secret field dropped with the dialog.
        }
        self.dialog = Dialog::None;
        self.session = None;
        self.accounts.clear();
        self.visible.clear();
        self.selected = None;
        self.search.clear();
        self.pinned.clear();
        self.bg_rx = None;
        self.qr_reading = false;
        self.qr_tex = None;
        self.qr_tex_uri.clear();
        self.toast = None;
        self.copied_flash = None;
        self.clear_clipboard();
        self.screen = Screen::Login;
        self.refresh_login_mode();
    }

    pub(super) fn clear_clipboard(&mut self) {
        if !self.clipboard.is_empty()
            && let Ok(mut cb) = arboard::Clipboard::new()
            && matches!(cb.get_text(), Ok(t) if t == self.clipboard)
        {
            let _ = cb.set_text("");
        }
        self.clipboard.clear();
        self.clipboard_until = None;
    }

    pub(super) fn apply_filter(&mut self) {
        self.selected = None;
        self.reorder_visible();
        let idle = self.idle_str();
        if self.search.trim().is_empty() {
            let n = self.accounts.len() as i64;
            self.status = self.tn(
                n,
                "status.accounts_one",
                "status.accounts_other",
                &[n.into(), self.path.clone().into(), idle.into()],
            );
        } else {
            let v = self.visible.len() as i64;
            let n = self.accounts.len() as i64;
            self.status = self.tn(
                v,
                "status.filtered_one",
                "status.filtered_other",
                &[v.into(), n.into(), self.path.clone().into(), idle.into()],
            );
        }
    }

    /// Rebuild `visible` from the current filter without dropping selection
    /// (used after pin toggles). Status text is left untouched.
    pub(super) fn reorder_visible(&mut self) {
        let base = filter(&self.accounts, &self.search);
        self.visible = order_pinned(&self.accounts, &base, &self.pinned);
    }

    pub(super) fn save(&mut self, accounts: Vec<totp::Account>) -> bool {
        // Best-effort auto-`.bak` of the previous ciphertext before every
        // overwrite (same bytes, same password). Never blocks the save.
        let bak_src = self.path.clone();
        if std::path::Path::new(&bak_src).exists() {
            let _ = backup_vault_file(&bak_src, &backup_dest_default(&bak_src));
        }
        let Some(sess) = self.session.as_mut() else {
            return false;
        };
        if let Some(msg) = duplicate_error(&self.lang, &accounts) {
            // Already translated by duplicate_error via i18n::get.
            self.dialog = Dialog::Error(msg);
            return false;
        }
        if let Err(e) = sess.save(accounts) {
            self.show_err(e.to_string());
            return false;
        }
        self.accounts = self
            .session
            .as_ref()
            .map(|s| s.accounts())
            .unwrap_or_default();
        self.apply_filter();
        true
    }

    pub(super) fn copy_code(&mut self) {
        let idx = match self.selected {
            Some(i) if self.session.is_some() => i,
            _ => return,
        };
        self.copy_code_at(idx);
    }

    pub(super) fn toast(&mut self, msg: String) {
        self.toast = Some((msg, Instant::now()));
    }

    pub(super) fn copy_code_at(&mut self, idx: usize) {
        self.touch();
        if self.session.is_none() || idx >= self.accounts.len() {
            return;
        }
        match totp::code(&self.accounts[idx], now_unix()) {
            Ok((c, _)) => {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.set_text(c.clone());
                }
                self.clipboard = c;
                self.clipboard_until = Some(Instant::now() + Duration::from_secs(15));
                self.status = self.t("status.copied", &[]);
                self.toast(self.status.clone());
                self.copied_flash = Some((idx, Instant::now()));
                self.selected = Some(idx);
            }
            Err(e) => self.show_err(e.0),
        }
    }

    pub(super) fn submit_login(&mut self) {
        if self.login.busy || self.login.blocked.is_some() {
            return;
        }
        let pw = std::mem::take(&mut self.login.password);
        let confirm = std::mem::take(&mut self.login.confirm);
        if self.login.create {
            if pw != confirm {
                self.login.message = self.t("login.mismatch", &[]);
                return;
            }
            if let Err(e) = vault::check_password(&pw) {
                self.login.message = self.err_text(&e.to_string());
                return;
            }
        }
        self.login.busy = true;
        self.login.message = self.t("login.deriving", &[]);
        let (tx, rx) = channel();
        self.bg_rx = Some(rx);
        let path = self.path.clone();
        let create = self.login.create;
        std::thread::spawn(move || {
            let r = if create {
                vault::Session::create(std::path::Path::new(&path), &pw)
            } else {
                vault::Session::unlock(std::path::Path::new(&path), &pw)
            };
            let _ = tx.send(Bg::Kdf(r.map_err(|e| e.to_string())));
        });
    }

    pub(super) fn poll_bg(&mut self) {
        let mut results = Vec::new();
        if let Some(rx) = &self.bg_rx {
            while let Ok(r) = rx.try_recv() {
                results.push(r);
            }
        }
        for r in results {
            match r {
                Bg::Kdf(Ok(sess)) => {
                    if self.screen != Screen::Login {
                        continue;
                    }
                    self.session = Some(sess);
                    self.accounts = self
                        .session
                        .as_ref()
                        .map(|s| s.accounts())
                        .unwrap_or_default();
                    self.login.busy = false;
                    self.login.message.clear();
                    self.touch();
                    self.screen = Screen::Main;
                    self.apply_filter();
                }
                Bg::Kdf(Err(e)) => {
                    if self.screen == Screen::Login {
                        self.login.busy = false;
                        self.login.focused = false; // refocus the password field
                        self.login.message = self.err_text(&e);
                    }
                }
                Bg::Qr(Ok(a)) => {
                    self.qr_reading = false;
                    if self.session.is_none() {
                        continue;
                    }
                    self.touch();
                    let mut accs = self
                        .session
                        .as_ref()
                        .map(|s| s.accounts())
                        .unwrap_or_default();
                    accs.push(a);
                    self.save(accs);
                }
                Bg::Qr(Err(e)) => {
                    self.qr_reading = false;
                    if self.session.is_none() {
                        continue;
                    }
                    if e == "no-image" {
                        self.show_err(self.t("qr.no_image", &[]));
                    } else if let Some(inner) = e.strip_prefix("invalid:") {
                        let msg = self.t("qr.invalid", &[self.err_text(inner).into()]);
                        self.dialog = Dialog::Error(msg);
                    } else {
                        self.show_err(e);
                    }
                }
            }
        }
    }

    pub(super) fn paste_qr(&mut self) {
        self.touch();
        if self.session.is_none() {
            return;
        }
        self.status = self.t("status.qr_reading", &[]);
        self.qr_reading = true;
        let (tx, rx) = channel();
        self.bg_rx = Some(rx);
        std::thread::spawn(move || {
            let out: Result<totp::Account, String> = (|| {
                let mut cb =
                    arboard::Clipboard::new().map_err(|e| format!("clipboard unavailable: {e}"))?;
                let img = cb.get_image().map_err(|_| "no-image".to_string())?;
                let rgba = image::RgbaImage::from_raw(
                    img.width as u32,
                    img.height as u32,
                    img.bytes.into_owned(),
                )
                .ok_or_else(|| "clipboard does not hold a readable PNG/JPEG image".to_string())?;
                let mut png = Vec::new();
                let mut cur = std::io::Cursor::new(&mut png);
                image::DynamicImage::ImageRgba8(rgba)
                    .write_to(&mut cur, image::ImageFormat::Png)
                    .map_err(|_| "clipboard does not hold a readable PNG/JPEG image".to_string())?;
                let text = totpvault_qrimg::decode_bytes(&png).map_err(|e| e.to_string())?;
                totp::parse_uri(&text).map_err(|e| format!("invalid:{}", e.0))
            })();
            let _ = tx.send(Bg::Qr(out));
        });
    }

    pub(super) fn ensure_tray(&mut self) -> Result<(), String> {
        let (rgba, w, h) = tray_icon_rgba();
        let icon = tray_icon::Icon::from_rgba(rgba, w, h).map_err(|e| format!("tray icon: {e}"))?;
        let menu = tray_icon::menu::Menu::new();
        let show = tray_icon::menu::MenuItem::new(self.t("tray.show", &[]), true, None);
        let lock = tray_icon::menu::MenuItem::new(self.t("btn.lock", &[]), true, None);
        let quit = tray_icon::menu::MenuItem::new(self.t("btn.quit", &[]), true, None);
        menu.append_items(&[&show, &lock, &quit])
            .map_err(|e| format!("tray menu: {e}"))?;
        let handle = tray_icon::TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("TOTP Vault")
            .with_icon(icon)
            .build()
            .map_err(|e| format!("system tray unavailable: {e}"))?;
        self.tray = Some(TrayState {
            _icon: handle,
            show,
            lock,
            quit,
        });
        Ok(())
    }

    pub(super) fn refresh_tray_texts(&self) {
        if let Some(t) = &self.tray {
            t.show.set_text(self.t("tray.show", &[]));
            t.lock.set_text(self.t("btn.lock", &[]));
            t.quit.set_text(self.t("btn.quit", &[]));
        }
    }

    pub(super) fn toggle_window(&mut self, ui: &mut egui::Ui) {
        self.touch();
        self.window_visible = !self.window_visible;
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Visible(self.window_visible));
        if self.window_visible {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    /// Tray icon lifecycle + menu/click events, polled every repaint (500ms).
    /// Runs on the UI thread, like everything else in `TotpApp`.
    pub(super) fn poll_tray(&mut self, ui: &mut egui::Ui) {
        // Close-to-tray: hide instead of quitting, when enabled.
        if should_hide_on_close(
            self.tray_enabled,
            ui.ctx().input(|i| i.viewport().close_requested()),
            self.allow_close,
        ) {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.window_visible = false;
            return;
        }
        if !self.tray_enabled {
            return;
        }
        if self.tray.is_none()
            && let Err(e) = self.ensure_tray()
        {
            // No tray on this desktop (e.g. GNOME without the AppIndicator
            // extension, headless/CI): fall back to plain window mode, once.
            self.tray_enabled = false;
            self.status = self.t("tray.unavailable", &[]);
            self.show_err(e);
            return;
        }
        while let Ok(ev) = tray_icon::TrayIconEvent::receiver().try_recv() {
            // Single toggle per click: press (Down) and release (Up) arrive
            // as separate events on some backends; KSNI sends Up only.
            if matches!(
                ev,
                tray_icon::TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    button_state: tray_icon::MouseButtonState::Up,
                    ..
                }
            ) {
                self.toggle_window(ui);
            }
        }
        while let Ok(ev) = tray_icon::menu::MenuEvent::receiver().try_recv() {
            let (show_id, lock_id, quit_id) = match &self.tray {
                Some(t) => (t.show.id(), t.lock.id(), t.quit.id()),
                None => continue,
            };
            if ev.id == show_id {
                self.toggle_window(ui);
            } else if ev.id == lock_id {
                self.touch();
                self.lock();
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Visible(true));
                self.window_visible = true;
            } else if ev.id == quit_id {
                self.allow_close = true;
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    pub(super) fn tick(&mut self) {
        self.poll_bg();
        let now = Instant::now();
        if let Some(until) = self.clipboard_until
            && now >= until
        {
            self.clear_clipboard();
        }
        if self.session.is_some() {
            // Offline clock-jump guard: a backwards jump means TOTP codes are
            // likely wrong. Warn once and re-baseline; never touch() here so
            // the idle timer keeps working (see touch() discipline).
            let now_w = now_unix();
            if clock_went_backwards(self.last_wall, now_w) {
                self.last_wall = now_w;
                self.status = self.t("status.clock_warn", &[]);
            }
            let idle = Duration::from_secs(self.idle_minutes * 60);
            let wall_elapsed = now_unix() - self.last_wall;
            if now.duration_since(self.last_activity) >= idle
                || (self.last_wall != 0 && wall_elapsed >= idle.as_secs() as i64)
            {
                self.lock();
            }
        }
    }
}
