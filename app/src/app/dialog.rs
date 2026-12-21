use super::*;

impl TotpApp {
    pub(super) fn show_dialog(&mut self, ui: &mut egui::Ui) {
        match std::mem::replace(&mut self.dialog, Dialog::None) {
            Dialog::None => {}
            Dialog::Account(mut f) => {
                let mut open = true;
                let mut save = false;
                let mut cancel = false;
                egui::Window::new(self.t(if f.is_edit { "acct.edit" } else { "acct.add" }, &[]))
                    .open(&mut open)
                    .show(&*ui, |ui| {
                        egui::Grid::new("acct-grid")
                            .num_columns(2)
                            .spacing([8.0, 8.0])
                            .show(ui, |ui| {
                                ui.label(self.t("acct.f_account", &[]));
                                ui.text_edit_singleline(&mut f.name);
                                ui.end_row();
                                ui.label(self.t("acct.f_issuer", &[]));
                                ui.text_edit_singleline(&mut f.issuer);
                                ui.end_row();
                                ui.label(self.t("acct.f_secret", &[]));
                                ui.horizontal(|ui| {
                                    let r = ui.add(
                                        egui::TextEdit::singleline(&mut f.secret)
                                            .password(!f.show_secret),
                                    );
                                    let tip = if f.show_secret {
                                        self.t("acct.hide_secret", &[])
                                    } else {
                                        self.t("acct.show_secret", &[])
                                    };
                                    let accent = if self.dark { ACCENT_DARK } else { ACCENT_LIGHT };
                                    if eye_toggle(ui, r.rect.height(), f.show_secret, &tip, accent)
                                    {
                                        f.show_secret = !f.show_secret;
                                    }
                                });
                                ui.end_row();
                                ui.label(self.t("acct.f_digits", &[]));
                                egui::ComboBox::from_id_salt("digits")
                                    .selected_text(&f.digits)
                                    .show_ui(ui, |ui| {
                                        for d in ["6", "8"] {
                                            ui.selectable_value(&mut f.digits, d.to_string(), d);
                                        }
                                    });
                                ui.end_row();
                                ui.label(self.t("acct.f_period", &[]));
                                ui.horizontal(|ui| {
                                    egui::ComboBox::from_id_salt("period")
                                        .selected_text(&f.period)
                                        .show_ui(ui, |ui| {
                                            for p in ["15", "30", "60"] {
                                                ui.selectable_value(
                                                    &mut f.period,
                                                    p.to_string(),
                                                    p,
                                                );
                                            }
                                        });
                                    ui.text_edit_singleline(&mut f.period);
                                });
                                ui.end_row();
                                ui.label(self.t("acct.f_algo", &[]));
                                egui::ComboBox::from_id_salt("algo")
                                    .selected_text(&f.algorithm)
                                    .show_ui(ui, |ui| {
                                        for al in ["SHA1", "SHA256", "SHA512"] {
                                            ui.selectable_value(
                                                &mut f.algorithm,
                                                al.to_string(),
                                                al,
                                            );
                                        }
                                    });
                                ui.end_row();
                            });
                        // Live preview + inline validation before Save.
                        let now = now_unix();
                        if let Some(code) = preview_code(
                            &f.name,
                            &f.issuer,
                            &f.secret,
                            &f.digits,
                            &f.period,
                            &f.algorithm,
                            now,
                        ) {
                            ui.label(format!("{}: {code}", self.t("acct.preview", &[])));
                        } else {
                            ui.weak(self.t("acct.live_invalid", &[]));
                        }
                        ui.horizontal(|ui| {
                            if ui.button(self.t("btn.save", &[])).clicked() {
                                save = true;
                            }
                            if ui.button(self.t("btn.cancel", &[])).clicked() {
                                cancel = true;
                            }
                        });
                    });
                if !open || cancel {
                    // dropped: secret cleared with the form.
                } else if save {
                    self.touch();
                    if self.session.is_none() {
                        // locked meanwhile: abort.
                    } else {
                        match f.period.trim().parse::<i64>() {
                            Ok(p) if p >= 1 => {
                                let n: u32 = f.digits.parse().unwrap_or(6);
                                match totp::normalize(totp::Account {
                                    name: f.name.clone(),
                                    issuer: f.issuer.clone(),
                                    secret: f.secret.clone(),
                                    digits: n,
                                    period: p,
                                    algorithm: f.algorithm.clone(),
                                }) {
                                    Ok(a) => {
                                        let mut accs = self
                                            .session
                                            .as_ref()
                                            .map(|s| s.accounts())
                                            .unwrap_or_default();
                                        if !f.is_edit {
                                            accs.push(a);
                                        } else if f.index >= accs.len()
                                            || Some(&accs[f.index]) != f.orig.as_ref()
                                        {
                                            self.show_err(self.t("acct.err_changed", &[]));
                                        } else {
                                            accs[f.index] = a;
                                        }
                                        if !matches!(self.dialog, Dialog::Error(_)) {
                                            self.save(accs);
                                        }
                                    }
                                    Err(e) => self.show_err(e.0),
                                }
                            }
                            _ => self.show_err(self.t("acct.err_period", &[])),
                        }
                    }
                } else {
                    self.dialog = Dialog::Account(f);
                }
            }
            Dialog::Import(mut uri) => {
                let mut open = true;
                let mut cancelled = false;
                let mut go = false;
                egui::Window::new(self.t("import.title", &[]))
                    .open(&mut open)
                    .show(&*ui, |ui| {
                        ui.label(self.t("import.f_uri", &[]));
                        ui.add(
                            egui::TextEdit::multiline(&mut uri)
                                .hint_text(self.t("import.ph", &[]))
                                .desired_rows(3)
                                .desired_width(380.0),
                        );
                        // Live parse preview: name/issuer when the URI is valid.
                        match totp::parse_uri(&uri) {
                            Ok(a) => {
                                let mut label = a.name.clone();
                                if !a.issuer.is_empty() {
                                    label = format!("{label} ({})", a.issuer);
                                }
                                ui.label(format!("{}: {label}", self.t("acct.preview", &[])));
                            }
                            Err(_) => {
                                ui.weak(self.t("acct.live_invalid", &[]));
                            }
                        }
                        ui.horizontal(|ui| {
                            if ui.button(self.t("btn.import", &[])).clicked() {
                                go = true;
                            }
                            if ui.button(self.t("btn.cancel", &[])).clicked() {
                                cancelled = true;
                            }
                        });
                    });
                if go {
                    self.touch();
                    if self.session.is_some() {
                        match totp::parse_uri(&uri) {
                            Ok(a) => {
                                let mut accs = self
                                    .session
                                    .as_ref()
                                    .map(|s| s.accounts())
                                    .unwrap_or_default();
                                accs.push(a);
                                self.save(accs);
                            }
                            Err(e) => self.show_err(e.0),
                        }
                    }
                } else if open && !cancelled {
                    self.dialog = Dialog::Import(uri);
                }
            }
            Dialog::ExportConfirm { uri } => {
                let mut open = true;
                let mut cancelled = false;
                let mut go = false;
                let mut show_qr = false;
                egui::Window::new(self.t("export.title", &[]))
                    .open(&mut open)
                    .show(&*ui, |ui| {
                        ui.label(self.t("export.msg", &[]));
                        ui.horizontal(|ui| {
                            if ui.button(self.t("btn.copy", &[])).clicked() {
                                go = true;
                            }
                            if ui.button(self.t("export.show_qr", &[])).clicked() {
                                show_qr = true;
                            }
                            if ui.button(self.t("btn.cancel", &[])).clicked() {
                                cancelled = true;
                            }
                        });
                    });
                if show_qr {
                    self.touch();
                    if self.session.is_some() {
                        self.qr_tex = None;
                        self.qr_tex_uri.clear();
                        self.dialog = Dialog::ExportQr { uri };
                    }
                } else if go {
                    self.touch();
                    if self.session.is_some() {
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            let _ = cb.set_text(uri.clone());
                        }
                        self.clipboard = uri;
                        self.clipboard_until = Some(Instant::now() + Duration::from_secs(15));
                        self.status = self.t("status.uri_copied", &[]);
                        self.toast(self.status.clone());
                    }
                } else if open && !cancelled {
                    self.dialog = Dialog::ExportConfirm { uri };
                }
            }
            Dialog::ExportQr { uri } => {
                let mut open = true;
                let mut cancelled = false;
                let mut copy = false;
                let (tex, err) = if self.qr_tex_uri == uri
                    && let Some(h) = self.qr_tex.clone()
                {
                    (Some(h), None)
                } else {
                    match qr_color_image(&uri) {
                        Ok(img) => {
                            let h = ui.ctx().load_texture(
                                "export-qr",
                                img,
                                egui::TextureOptions::NEAREST,
                            );
                            self.qr_tex = Some(h.clone());
                            self.qr_tex_uri = uri.clone();
                            (Some(h), None)
                        }
                        Err(e) => (None, Some(e)),
                    }
                };
                if let Some(e) = err {
                    self.show_err(e);
                } else {
                    egui::Window::new(self.t("export.qr_title", &[]))
                        .open(&mut open)
                        .show(&*ui, |ui| {
                            if let Some(h) = &tex {
                                ui.image(h);
                            }
                            ui.label(self.t("export.qr_hint", &[]));
                            ui.horizontal(|ui| {
                                if ui.button(self.t("btn.copy", &[])).clicked() {
                                    copy = true;
                                }
                                if ui.button(self.t("btn.close", &[])).clicked() {
                                    cancelled = true;
                                }
                            });
                        });
                    if copy {
                        self.touch();
                        if self.session.is_some() {
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                let _ = cb.set_text(uri.clone());
                            }
                            self.clipboard = uri;
                            self.clipboard_until = Some(Instant::now() + Duration::from_secs(15));
                            self.status = self.t("status.uri_copied", &[]);
                            self.toast(self.status.clone());
                        }
                    } else if open && !cancelled {
                        self.dialog = Dialog::ExportQr { uri };
                    }
                }
            }
            Dialog::Backup(mut dest) => {
                let mut open = true;
                let mut cancelled = false;
                let mut go = false;
                egui::Window::new(self.t("backup.title", &[]))
                    .open(&mut open)
                    .show(&*ui, |ui| {
                        ui.label(self.t("backup.msg", &[]));
                        ui.horizontal(|ui| {
                            ui.label(self.t("backup.dest", &[]));
                            ui.text_edit_singleline(&mut dest);
                        });
                        ui.horizontal(|ui| {
                            if ui.button(self.t("btn.backup", &[])).clicked() {
                                go = true;
                            }
                            if ui.button(self.t("btn.cancel", &[])).clicked() {
                                cancelled = true;
                            }
                        });
                    });
                if go {
                    self.touch();
                    match backup_vault_file(&self.path, &dest) {
                        Ok(_) => {
                            self.status = self.t("status.backup_ok", &[dest.clone().into()]);
                            self.toast(self.status.clone());
                        }
                        Err(e) => self.show_err(e.to_string()),
                    }
                } else if open && !cancelled {
                    self.dialog = Dialog::Backup(dest);
                }
            }
            Dialog::DeleteConfirm { index, label } => {
                let mut open = true;
                let mut cancelled = false;
                let mut go = false;
                egui::Window::new(self.t("delete.title", &[]))
                    .open(&mut open)
                    .show(&*ui, |ui| {
                        ui.label(self.t("delete.msg", &[label.clone().into()]));
                        ui.horizontal(|ui| {
                            if ui.button(self.t("btn.delete", &[])).clicked() {
                                go = true;
                            }
                            if ui.button(self.t("btn.cancel", &[])).clicked() {
                                cancelled = true;
                            }
                        });
                    });
                if go {
                    self.touch();
                    if self.session.is_some() {
                        let accs = self
                            .session
                            .as_ref()
                            .map(|s| s.accounts())
                            .unwrap_or_default();
                        let orig = self.accounts.get(index).cloned();
                        match orig {
                            Some(o) if accs.get(index) == Some(&o) => {
                                let mut accs = accs;
                                accs.remove(index);
                                self.selected = None;
                                self.save(accs);
                            }
                            _ => self.show_err(self.t("acct.err_changed", &[])),
                        }
                    }
                } else if open && !cancelled {
                    self.dialog = Dialog::DeleteConfirm { index, label };
                }
            }
            Dialog::Settings(mut f) => {
                let mut open = true;
                let mut cancelled = false;
                let mut go = false;
                egui::Window::new(self.t("settings.title", &[]))
                    .open(&mut open)
                    .show(&*ui, |ui| {
                        egui::ScrollArea::vertical().show(&mut *ui, |ui| {
                            egui::CollapsingHeader::new(self.t("settings.security", &[]))
                                .default_open(true)
                                .show(&mut *ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(self.t("settings.idle", &[]));
                                        egui::ComboBox::from_id_salt("idle")
                                            .selected_text(&f.idle)
                                            .show_ui(ui, |ui| {
                                                for m in ["1", "2", "5", "10", "15"] {
                                                    ui.selectable_value(
                                                        &mut f.idle,
                                                        m.to_string(),
                                                        m,
                                                    );
                                                }
                                            });
                                    });
                                    ui.checkbox(
                                        &mut f.lock_focus,
                                        self.t("settings.lock_focus", &[]),
                                    );
                                    ui.horizontal(|ui| {
                                        ui.label(self.t("settings.new_pw", &[]));
                                        ui.add(
                                            egui::TextEdit::singleline(&mut f.new_pw)
                                                .password(true),
                                        );
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(self.t("settings.repeat_pw", &[]));
                                        ui.add(
                                            egui::TextEdit::singleline(&mut f.repeat_pw)
                                                .password(true),
                                        );
                                    });
                                    if !f.new_pw.is_empty() {
                                        let s = password_strength(&f.new_pw);
                                        ui.label(self.t("pw.strength", &[i64::from(s).into()]));
                                    }
                                });
                            egui::CollapsingHeader::new(self.t("settings.appearance", &[]))
                                .default_open(true)
                                .show(&mut *ui, |ui| {
                                    ui.checkbox(&mut f.hide, self.t("settings.hide", &[]));
                                    ui.checkbox(&mut f.compact, self.t("settings.compact", &[]));
                                    ui.checkbox(&mut f.contrast, self.t("settings.contrast", &[]));
                                    let font_labels = ["90%", "100%", "115%", "130%"];
                                    let font_cur = font_labels
                                        .get(f.font_idx)
                                        .cloned()
                                        .unwrap_or("100%")
                                        .to_string();
                                    ui.horizontal(|ui| {
                                        ui.label(self.t("settings.font", &[]));
                                        egui::ComboBox::from_id_salt("font")
                                            .selected_text(font_cur)
                                            .show_ui(ui, |ui| {
                                                for (i, nm) in font_labels.iter().enumerate() {
                                                    ui.selectable_value(
                                                        &mut f.font_idx,
                                                        i,
                                                        nm.to_string(),
                                                    );
                                                }
                                            });
                                    });
                                    let theme_names = [
                                        self.t("theme.system", &[]),
                                        self.t("theme.light", &[]),
                                        self.t("theme.dark", &[]),
                                    ];
                                    let theme_cur =
                                        theme_names.get(f.theme_idx).cloned().unwrap_or_default();
                                    ui.horizontal(|ui| {
                                        ui.label(self.t("settings.theme", &[]));
                                        egui::ComboBox::from_id_salt("theme")
                                            .selected_text(theme_cur)
                                            .show_ui(ui, |ui| {
                                                for (i, nm) in theme_names.iter().enumerate() {
                                                    ui.selectable_value(&mut f.theme_idx, i, nm);
                                                }
                                            });
                                    });
                                });
                            egui::CollapsingHeader::new(self.t("settings.behavior", &[]))
                                .default_open(true)
                                .show(&mut *ui, |ui| {
                                    ui.checkbox(
                                        &mut f.copy_select,
                                        self.t("settings.copy_select", &[]),
                                    );
                                    ui.checkbox(&mut f.tray, self.t("settings.tray", &[]));
                                    let tags = i18n::supported();
                                    let names: Vec<String> = tags
                                        .iter()
                                        .map(|t| i18n::native_name(t).to_string())
                                        .collect();
                                    let cur = names.get(f.lang_idx).cloned().unwrap_or_default();
                                    ui.horizontal(|ui| {
                                        ui.label(self.t("settings.lang", &[]));
                                        egui::ComboBox::from_id_salt("lang")
                                            .selected_text(cur)
                                            .show_ui(ui, |ui| {
                                                for (i, nm) in names.iter().enumerate() {
                                                    ui.selectable_value(&mut f.lang_idx, i, nm);
                                                }
                                            });
                                    });
                                });
                            ui.horizontal(|ui| {
                                if ui.button(self.t("btn.save", &[])).clicked() {
                                    go = true;
                                }
                                if ui.button(self.t("btn.cancel", &[])).clicked() {
                                    cancelled = true;
                                }
                            });
                        });
                    });
                if go {
                    self.touch();
                    if self.session.is_none() {
                        // locked meanwhile: abort.
                    } else {
                        if (!f.new_pw.is_empty() || !f.repeat_pw.is_empty())
                            && f.new_pw != f.repeat_pw
                        {
                            self.show_err(self.t("settings.err_mismatch", &[]));
                            self.dialog = Dialog::Settings(f);
                            return;
                        }
                        if (!f.new_pw.is_empty() || !f.repeat_pw.is_empty())
                            && let Some(sess) = self.session.as_mut()
                            && let Err(e) = sess.change_password(&f.new_pw)
                        {
                            let msg = self.err_text(&e.to_string());
                            self.dialog = Dialog::Error(msg);
                            return;
                        }
                        match f.idle.parse::<u64>() {
                            Ok(n) if n > 0 => self.idle_minutes = n,
                            _ => {
                                self.show_err(self.t("settings.err_idle", &[]));
                                self.dialog = Dialog::Settings(f);
                                return;
                            }
                        }
                        self.hide_codes = f.hide;
                        self.lock_on_focus = f.lock_focus;
                        self.copy_on_select = f.copy_select;
                        self.compact = f.compact;
                        self.font_scale = font_scale_from_idx(f.font_idx);
                        let tags = i18n::supported();
                        if let Some(tag) = tags.get(f.lang_idx)
                            && *tag != self.lang
                        {
                            self.lang = tag.to_string();
                            crate::prefs::save_language(tag);
                        }
                        let new_theme = match f.theme_idx {
                            1 => ThemeMode::Light,
                            2 => ThemeMode::Dark,
                            _ => ThemeMode::System,
                        };
                        if new_theme != self.theme_mode {
                            self.theme_mode = new_theme;
                            crate::prefs::save_theme(new_theme.as_str());
                            self.dark = new_theme.resolve();
                            apply_theme(ui.ctx(), self.dark, self.high_contrast);
                        }
                        if self.high_contrast != f.contrast {
                            self.high_contrast = f.contrast;
                            apply_theme(ui.ctx(), self.dark, self.high_contrast);
                        }
                        if f.tray != self.tray_enabled {
                            self.tray_enabled = f.tray;
                            if !f.tray {
                                self.tray = None; // icon removed
                            }
                        }
                        self.refresh_tray_texts();
                        self.apply_filter();
                    }
                } else if open && !cancelled {
                    self.dialog = Dialog::Settings(f);
                }
            }
            Dialog::About => {
                let mut open = true;
                let mut copy_path = false;
                egui::Window::new(self.t("about.title", &[]))
                    .open(&mut open)
                    .show(&*ui, |ui| {
                        ui.label(self.t("about.body", &[self.path.clone().into()]));
                        ui.horizontal(|ui| {
                            ui.weak(self.path.clone());
                            if ui.small_button(self.t("about.copy_path", &[])).clicked() {
                                copy_path = true;
                            }
                        });
                        ui.add_space(8.0);
                        ui.label(self.t("about.keys", &[]));
                        ui.label(self.t("about.keys2", &[]));
                    });
                if copy_path {
                    self.touch();
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(self.path.clone());
                    }
                    let msg = self.t("status.uri_copied", &[]);
                    self.status = msg.clone();
                    self.toast(msg);
                } else if open {
                    self.dialog = Dialog::About;
                }
            }
            Dialog::Error(msg) => {
                let mut open = true;
                let mut cancelled = false;
                egui::Window::new("!")
                    .open(&mut open)
                    .collapsible(false)
                    .show(&*ui, |ui| {
                        ui.label(&msg);
                        if ui.button(self.t("btn.close", &[])).clicked() {
                            cancelled = true;
                        }
                    });
                if open && !cancelled {
                    self.dialog = Dialog::Error(msg);
                }
            }
        }
    }
}
