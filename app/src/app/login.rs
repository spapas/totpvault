use super::*;

impl TotpApp {
    pub(super) fn show_login(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(&mut *ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(36.0);
                lock_mark(ui, self.dark);
                ui.add_space(4.0);
                ui.heading(self.t("app.title", &[]));
                let title = if self.login.create {
                    self.t("login.create", &[])
                } else {
                    self.t("login.unlock", &[])
                };
                ui.label(egui::RichText::new(title.clone()).size(16.0).strong());
                ui.add_space(10.0);
                if let Some(blocked) = self.login.blocked.clone() {
                    ui.label(self.t("login.cannot_read", &[]));
                    ui.label(blocked);
                    ui.horizontal(|ui| {
                        if ui.button(self.t("btn.retry", &[])).clicked() {
                            self.touch();
                            self.refresh_login_mode();
                        }
                        if ui.button(self.t("btn.quit", &[])).clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    return;
                }
                let ph_hint = self.t("login.ph_master", &[]);
                if !self.login.focused {
                    // Focus the password field on arrival, like Go's Canvas().Focus.
                    self.login.focused = true;
                    ui.memory_mut(|m| {
                        m.request_focus(egui::Id::unique("login-password"));
                    });
                }
                let eye_tip = if self.login.show_pw {
                    self.t("acct.hide_secret", &[])
                } else {
                    self.t("acct.show_secret", &[])
                };
                // Centered row: fixed content width plus manual side padding
                // (a bare `horizontal` would stick to the left edge).
                let resp = ui
                    .horizontal_centered(|ui| {
                        const ROW_W: f32 = 286.0; // 250 field + 6 gap + 30 eye
                        let pad = ((ui.available_width() - ROW_W) / 2.0).max(0.0);
                        ui.add_space(pad);
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut self.login.password)
                                .id(egui::Id::unique("login-password"))
                                .password(!self.login.show_pw)
                                .hint_text(ph_hint)
                                .desired_width(250.0),
                        );
                        let accent = if self.dark { ACCENT_DARK } else { ACCENT_LIGHT };
                        if eye_toggle(ui, r.rect.height(), self.login.show_pw, &eye_tip, accent) {
                            self.touch();
                            self.login.show_pw = !self.login.show_pw;
                        }
                        r
                    })
                    .inner;
                ui.weak(display_vault_path(&self.path));
                if self.login.create {
                    let rp_hint = self.t("login.ph_repeat", &[]);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.login.confirm)
                            .password(!self.login.show_pw)
                            .hint_text(rp_hint)
                            .desired_width(300.0),
                    );
                    ui.label(self.t("login.hint1", &[]));
                    ui.label(self.t("login.hint2", &[]));
                    let s = password_strength(&self.login.password);
                    ui.label(self.t("pw.strength", &[i64::from(s).into()]));
                }
                if !self.login.password.is_empty() && caps_lock_on() {
                    ui.label(self.t("login.caps", &[]));
                }
                ui.add_enabled_ui(!self.login.busy, |ui| {
                    let accent = if self.dark { ACCENT_DARK } else { ACCENT_LIGHT };
                    let btn = egui::Button::new(
                        egui::RichText::new(title.clone())
                            .size(15.0)
                            .strong()
                            .color(egui::Color32::WHITE),
                    )
                    .fill(accent)
                    .min_size(egui::vec2(300.0, 0.0));
                    if ui.add(btn).clicked()
                        || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    {
                        self.touch();
                        self.submit_login();
                    }
                });
                if !self.login.message.is_empty() {
                    ui.label(&self.login.message);
                }
                ui.add_space(16.0);
                ui.weak(self.t("login.footer", &[]));
            });
        });
    }
}
