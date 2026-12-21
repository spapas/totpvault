use super::*;

impl TotpApp {
    pub(super) fn show_main(&mut self, ui: &mut egui::Ui) {
        let mut copy = false;
        let mut add = false;
        let mut edit = false;
        let mut delete = false;
        let mut export = false;
        let mut import = false;
        let mut paste_qr = false;
        let mut backup = false;
        let mut settings = false;
        let mut about = false;
        let mut lock = false;
        let mut copy_at: Option<usize> = None;
        let mut edit_at: Option<usize> = None;
        let mut delete_at: Option<usize> = None;
        let mut export_at: Option<usize> = None;
        let mut clear_search = false;

        egui::Panel::top("toolbar").show(&mut *ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(self.t("main.title", &[]));
            });
            // Search fills the width; `/` focuses it, Esc clears it.
            ui.horizontal(|ui| {
                let search_hint = self.t("main.search", &[]);
                let avail = ui.available_width();
                let edit_w = if self.search.is_empty() {
                    avail
                } else {
                    (avail - 70.0).max(60.0)
                };
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .id(egui::Id::unique("search-field"))
                        .hint_text(search_hint)
                        .desired_width(edit_w),
                );
                if resp.changed() {
                    self.touch();
                    self.apply_filter();
                }
                if !self.search.is_empty() && ui.small_button(self.t("main.clear", &[])).clicked() {
                    clear_search = true;
                }
            });
            // Buttons scroll horizontally so narrow windows keep working.
            egui::ScrollArea::horizontal().show(&mut *ui, |ui| {
                ui.horizontal(|ui| {
                    let sel = self.selected.is_some();
                    let accent = if self.dark { ACCENT_DARK } else { ACCENT_LIGHT };
                    if ui
                        .add_enabled(
                            true,
                            egui::Button::new(
                                egui::RichText::new(self.t("btn.add", &[]))
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(accent),
                        )
                        .clicked()
                    {
                        add = true;
                    }
                    if ui
                        .add_enabled(sel, egui::Button::new(self.t("btn.copy", &[])))
                        .clicked()
                    {
                        copy = true;
                    }
                    if ui
                        .add_enabled(sel, egui::Button::new(self.t("btn.edit", &[])))
                        .clicked()
                    {
                        edit = true;
                    }
                    if ui
                        .add_enabled(sel, egui::Button::new(self.t("btn.delete", &[])))
                        .clicked()
                    {
                        delete = true;
                    }
                    if ui
                        .add_enabled(sel, egui::Button::new(self.t("btn.export", &[])))
                        .clicked()
                    {
                        export = true;
                    }
                    ui.menu_button("β‹―", |ui| {
                        if ui.button(self.t("btn.import_uri", &[])).clicked() {
                            import = true;
                            ui.close();
                        }
                        let qr_label = if self.qr_reading {
                            format!("{} β€¦", self.t("btn.paste_qr", &[]))
                        } else {
                            self.t("btn.paste_qr", &[])
                        };
                        if ui
                            .add_enabled(!self.qr_reading, egui::Button::new(qr_label))
                            .clicked()
                        {
                            paste_qr = true;
                            ui.close();
                        }
                        if ui.button(self.t("btn.backup", &[])).clicked() {
                            backup = true;
                            ui.close();
                        }
                        if ui.button(self.t("btn.settings", &[])).clicked() {
                            settings = true;
                            ui.close();
                        }
                        if ui.button(self.t("btn.about", &[])).clicked() {
                            about = true;
                            ui.close();
                        }
                        if ui.button(self.t("btn.lock", &[])).clicked() {
                            lock = true;
                            ui.close();
                        }
                    });
                });
            });
        });
        // Status: base text plus live clipboard countdown.
        egui::Panel::bottom("status").show(&mut *ui, |ui| {
            let mut text = self.status.clone();
            if let Some(until) = self.clipboard_until {
                let secs = clipboard_secs_left(until, Instant::now());
                if secs > 0 {
                    text = format!(
                        "{text} β€Ά {}",
                        self.t("status.clears_in", &[(secs as i64).into()])
                    );
                }
            }
            ui.label(text);
        });
        egui::CentralPanel::default().show(&mut *ui, |ui| {
            // Empty vault: onboarding instead of a blank list.
            if self.accounts.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.heading(self.t("main.empty_title", &[]));
                    ui.label(self.t("main.empty_hint", &[]));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button(self.t("btn.add", &[])).clicked() {
                            add = true;
                        }
                        if ui.button(self.t("btn.import_uri", &[])).clicked() {
                            import = true;
                        }
                        if ui
                            .add_enabled(
                                !self.qr_reading,
                                egui::Button::new(self.t("btn.paste_qr", &[])),
                            )
                            .clicked()
                        {
                            paste_qr = true;
                        }
                    });
                });
            } else if self.visible.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(self.t("main.no_results", &[]));
                    ui.add_space(8.0);
                    if ui.button(self.t("main.clear", &[])).clicked() {
                        clear_search = true;
                    }
                });
            } else {
                egui::ScrollArea::vertical().show(&mut *ui, |ui| {
                    let now = now_unix();
                    let accent = if self.dark { ACCENT_DARK } else { ACCENT_LIGHT };
                    let pin_tip = self.t("pin.tip", &[]);
                    let copy_tip = self.t("card.copy_tip", &[]);
                    // The painted copy button sizes to its label so longer
                    // translations (e.g. "Ξ‘Ξ½Ο„ΞΉΞ³ΟΞ±Ο†Ξ®") are never clipped.
                    let copy_label = self.t("btn.copy", &[]);
                    let copy_font = egui::FontId::proportional(12.0);
                    let copy_w = (ui
                        .painter()
                        .layout_no_wrap(copy_label.clone(), copy_font.clone(), egui::Color32::WHITE)
                        .size()
                        .x
                        + 20.0)
                        .max(52.0);
                    let mut clicked: Option<usize> = None;
                    let mut double_clicked: Option<usize> = None;
                    let mut toggle_pin: Option<usize> = None;
                    for &ai in &self.visible.clone() {
                        let a = &self.accounts[ai];
                        let is_sel = self.selected == Some(ai);
                        let is_pin = self.pinned.contains(&pin_key(&a.name, &a.issuer));
                        let (code_txt, rem) = if self.hide_codes && !is_sel {
                            (
                                "β€Άβ€Άβ€Ά β€Άβ€Άβ€Ά".to_string(),
                                (a.period - now % a.period) as f32,
                            )
                        } else {
                            match totp::code(a, now) {
                                Ok((c, r)) => (spaced(&c), r as f32),
                                Err(_) => (self.t("main.code_error", &[]), 0.0),
                            }
                        };
                        let frac = (rem / a.period as f32).clamp(0.0, 1.0);
                        let pad = if self.compact { 4.0 } else { 10.0 };
                        let av = if self.compact { 28.0 } else { 40.0 };
                        let code_sz = if self.compact { 16.0 } else { 20.0 };
                        let mut frame = egui::Frame::group(ui.style())
                            .inner_margin(pad)
                            .corner_radius(10.0);
                        if is_sel {
                            let w = if self.high_contrast { 3.0 } else { 2.0 };
                            frame = frame.stroke(egui::Stroke::new(w, accent));
                        }
                        let mut pin_slot = None;
                        let mut copy_slot: Option<egui::Rect> = None;
                        let inner = frame.show(&mut *ui, |ui| {
                            ui.horizontal(|ui| {
                                avatar(ui, a, av);
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&a.name).size(15.0).strong());
                                    if a.issuer.is_empty() {
                                        ui.weak("β€”");
                                    } else {
                                        ui.weak(&a.issuer);
                                    }
                                    if is_sel && let Some(nc) = next_code_text(a, now) {
                                        ui.weak(self.t("main.next", &[nc.into()]));
                                    }
                                    if let Some((fi, at)) = self.copied_flash
                                        && fi == ai
                                        && at.elapsed() < Duration::from_secs(2)
                                    {
                                        ui.strong("β“");
                                    }
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let ring_sz = if self.compact { 40.0 } else { 52.0 };
                                        if self.compact {
                                            countdown_ring_sized(
                                                ui, frac, rem as i64, accent, ring_sz,
                                            );
                                        } else {
                                            countdown_ring(ui, frac, rem as i64, accent);
                                        }
                                        ui.add_space(6.0);
                                        // Slot only: the clickable star is painted
                                        // after the card interact below, on top.
                                        let (slot, _) = ui.allocate_exact_size(
                                            egui::vec2(28.0, 28.0),
                                            egui::Sense::hover(),
                                        );
                                        pin_slot = Some(slot);
                                        ui.add_space(4.0);
                                        // Per-card copy button: explicit target,
                                        // no selection round-trip needed.
                                        let (cslot, _) = ui.allocate_exact_size(
                                            egui::vec2(copy_w, 28.0),
                                            egui::Sense::hover(),
                                        );
                                        copy_slot = Some(cslot);
                                        ui.add_space(4.0);
                                        let code = if rem <= 5.0 {
                                            egui::RichText::new(&code_txt)
                                                .monospace()
                                                .size(code_sz)
                                                .strong()
                                                .color(DANGER)
                                        } else {
                                            egui::RichText::new(&code_txt)
                                                .monospace()
                                                .size(code_sz)
                                                .strong()
                                        };
                                        ui.label(code);
                                    },
                                );
                            });
                            // Thin progress bar under the row: at-a-glance
                            // time left without reading the ring number.
                            let bar_w = ui.available_width();
                            if bar_w > 10.0 {
                                let (rrect, _) = ui.allocate_exact_size(
                                    egui::vec2(bar_w, 3.0),
                                    egui::Sense::hover(),
                                );
                                let p = ui.painter_at(rrect);
                                let bg = egui::Color32::from_rgba_unmultiplied(
                                    accent.r(),
                                    accent.g(),
                                    accent.b(),
                                    40,
                                );
                                p.rect_filled(rrect, 1.5, bg);
                                if frac > 0.0 {
                                    let col = if rem <= 5.0 { DANGER } else { accent };
                                    let mut fill = rrect;
                                    fill.max.x = fill.min.x + fill.width() * frac;
                                    p.rect_filled(fill, 1.5, col);
                                }
                            }
                        });
                        // Frames don't sense clicks on their own: make the whole
                        // card interactive (click = select, double-click = copy).
                        let card_id = ui.make_persistent_id(("account-card", ai));
                        let resp = ui
                            .interact(inner.response.rect, card_id, egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        resp.context_menu(|ui| {
                            if ui.button(self.t("btn.copy", &[])).clicked() {
                                copy_at = Some(ai);
                                ui.close();
                            }
                            if ui.button(self.t("btn.edit", &[])).clicked() {
                                edit_at = Some(ai);
                                ui.close();
                            }
                            if ui.button(self.t("btn.export", &[])).clicked() {
                                export_at = Some(ai);
                                ui.close();
                            }
                            if ui.button(self.t("btn.delete", &[])).clicked() {
                                delete_at = Some(ai);
                                ui.close();
                            }
                            let pin_label = if is_pin {
                                self.t("pin.unpinned", &[a.name.clone().into()])
                            } else {
                                self.t("pin.pinned", &[a.name.clone().into()])
                            };
                            if ui.button(pin_label).clicked() {
                                toggle_pin = Some(ai);
                                ui.close();
                            }
                        });
                        if resp.double_clicked() {
                            double_clicked = Some(ai);
                        } else if resp.clicked() {
                            clicked = Some(ai);
                        }
                        // Per-card copy painted on top of its slot.
                        if let Some(slot) = copy_slot {
                            let copy_id = ui.make_persistent_id(("account-copy", ai));
                            let cresp = ui
                                .interact(slot, copy_id, egui::Sense::click())
                                .on_hover_text(&copy_tip)
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            let p = ui.painter_at(slot);
                            let col = if cresp.hovered() {
                                accent
                            } else {
                                ui.visuals().weak_text_color()
                            };
                            p.rect_stroke(
                                slot.shrink(2.0),
                                6.0,
                                egui::Stroke::new(1.5, col),
                                egui::StrokeKind::Inside,
                            );
                            p.text(
                                slot.center(),
                                egui::Align2::CENTER_CENTER,
                                copy_label.clone(),
                                copy_font.clone(),
                                col,
                            );
                            if cresp.clicked() {
                                copy_at = Some(ai);
                            }
                        }
                        // Painted last = on top: the star (and only the star)
                        // receives clicks on its rect; the card keeps the rest.
                        let pin_id = ui.make_persistent_id(("account-pin", ai));
                        if let Some(slot) = pin_slot
                            && star_button_at(ui, pin_id, slot, is_pin, accent, &pin_tip).clicked()
                        {
                            toggle_pin = Some(ai);
                        }
                        ui.add_space(4.0);
                    }
                    if let Some(ai) = double_clicked {
                        self.touch();
                        self.selected = Some(ai);
                        self.copy_code();
                    } else if let Some(ai) = clicked {
                        self.touch();
                        self.selected = Some(ai);
                        if self.copy_on_select {
                            self.copy_code();
                        }
                    }
                    if let Some(ai) = toggle_pin {
                        self.touch();
                        self.selected = Some(ai);
                        if let Some(a) = self.accounts.get(ai).cloned() {
                            let k = pin_key(&a.name, &a.issuer);
                            let now_pinned = if self.pinned.remove(&k) {
                                false
                            } else {
                                self.pinned.insert(k);
                                true
                            };
                            // Loud feedback: the status bar confirms the toggle,
                            // so a missed click is distinguishable from a no-op.
                            let msg = self.t(
                                if now_pinned {
                                    "pin.pinned"
                                } else {
                                    "pin.unpinned"
                                },
                                &[a.name.clone().into()],
                            );
                            self.status = msg.clone();
                            self.toast(msg);
                            self.reorder_visible();
                        }
                    }
                });
            }
        });

        if clear_search {
            self.touch();
            self.search.clear();
            self.apply_filter();
        }
        if let Some(ai) = copy_at {
            self.copy_code_at(ai);
        }
        if let Some(ai) = edit_at {
            self.touch();
            self.selected = Some(ai);
            edit = true;
        }
        if let Some(ai) = delete_at {
            self.touch();
            self.selected = Some(ai);
            delete = true;
        }
        if let Some(ai) = export_at {
            self.touch();
            self.selected = Some(ai);
            export = true;
        }

        if copy {
            self.copy_code();
        }
        if add {
            self.touch();
            self.dialog = Dialog::Account(AccountForm {
                digits: "6".into(),
                period: "30".into(),
                algorithm: "SHA1".into(),
                ..Default::default()
            });
        }
        if edit {
            self.touch();
            if let Some(i) = self.selected
                && let Some(a) = self.accounts.get(i).cloned()
            {
                self.dialog = Dialog::Account(AccountForm {
                    is_edit: true,
                    index: i,
                    orig: Some(a.clone()),
                    name: a.name,
                    issuer: a.issuer,
                    secret: a.secret,
                    digits: a.digits.to_string(),
                    period: a.period.to_string(),
                    algorithm: a.algorithm,
                    show_secret: false,
                });
            }
        }
        if delete {
            self.touch();
            if let Some(i) = self.selected
                && let Some(a) = self.accounts.get(i)
            {
                let mut label = a.name.clone();
                if !a.issuer.is_empty() {
                    label = format!("{label} ({})", a.issuer);
                }
                self.dialog = Dialog::DeleteConfirm { index: i, label };
            }
        }
        if export {
            self.touch();
            if let Some(i) = self.selected
                && let Some(a) = self.accounts.get(i)
            {
                match totp::provisioning_uri(a) {
                    Ok(uri) => self.dialog = Dialog::ExportConfirm { uri },
                    Err(e) => self.show_err(e.0),
                }
            }
        }
        if import {
            self.touch();
            self.dialog = Dialog::Import(String::new());
        }
        if paste_qr {
            self.paste_qr();
        }
        if backup {
            self.touch();
            self.dialog = Dialog::Backup(backup_dest_default(&self.path));
        }
        if settings {
            self.touch();
            self.dialog = Dialog::Settings(SettingsForm {
                idle: self.idle_minutes.to_string(),
                hide: self.hide_codes,
                lock_focus: self.lock_on_focus,
                copy_select: self.copy_on_select,
                compact: self.compact,
                contrast: self.high_contrast,
                tray: self.tray_enabled,
                font_idx: font_idx_from_scale(self.font_scale),
                lang_idx: i18n::index_of(&self.lang),
                theme_idx: self.theme_mode.index(),
                ..Default::default()
            });
        }
        if about {
            self.touch();
            self.dialog = Dialog::About;
        }
        if lock {
            self.lock();
        }
        // Toast overlay (Copy/Pin/Backup confirmations): a floating area so
        // it never pushes the list down/up when it appears or expires.
        if let Some((msg, at)) = &self.toast
            && at.elapsed() < Duration::from_millis(2500)
        {
            egui::Area::new(egui::Id::unique("toast-overlay"))
                .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -16.0))
                .order(egui::Order::Foreground)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.label(egui::RichText::new(msg).strong());
                    });
                });
        }
    }
}
