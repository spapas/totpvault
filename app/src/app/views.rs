use super::*;

impl eframe::App for TotpApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.tick();
        ui.ctx().request_repaint_after(Duration::from_millis(500));
        ui.ctx().set_pixels_per_point(self.font_scale);

        if self.screen == Screen::Login {
            self.show_login(ui);
            return;
        }
        // Optional per-session hardening: lock as soon as the window loses
        // focus (e.g. Alt+Tab). Checked here β€” not in tick() β€” so it reacts
        // within one repaint without disturbing the idle timer.
        let focus_lost = ui.ctx().input(|i| i.viewport().focused == Some(false));
        if self.lock_on_focus && self.session.is_some() && focus_lost {
            self.lock();
            return;
        }
        self.poll_tray(ui);
        // Shortcuts: Enter / Ctrl+C copy the selected code when no text field
        // or dialog consumes the keystroke. Up/Down moves selection, `/`
        // focuses search, Esc clears search/selection.
        let mut want_copy = false;
        let mut nav: Option<isize> = None;
        let mut want_esc = false;
        let mut want_focus_search = false;
        let wants_kb = ui.ctx().egui_wants_keyboard_input();
        let no_dialog = matches!(self.dialog, Dialog::None);
        // NOTE: egui-winit turns Ctrl+C / Ctrl+Insert into `Event::Copy`
        // (meant for text fields), so no `Key::C` event ever reaches us. When
        // no text field or dialog owns the keystroke, a Copy event means the
        // user hit the copy shortcut: copy the selected code, like Go does.
        ui.ctx().input(|i| {
            if no_dialog && !wants_kb && i.events.iter().any(|e| matches!(e, egui::Event::Copy)) {
                want_copy = true;
            }
        });
        ui.input_mut(|i| {
            if no_dialog && !wants_kb && i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                want_copy = true;
            }
            if no_dialog && !wants_kb {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                    nav = Some(1);
                } else if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                    nav = Some(-1);
                } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                    want_esc = true;
                } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Slash) {
                    want_focus_search = true;
                }
            } else if no_dialog
                && wants_kb
                && i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            {
                // Esc while typing in search: clear it (selection follows).
                want_esc = true;
            }
        });
        if want_copy {
            self.copy_code();
        }
        if let Some(d) = nav {
            self.touch();
            self.selected = move_selection(&self.visible, self.selected, d);
        }
        if want_esc {
            self.touch();
            if !self.search.is_empty() {
                self.search.clear();
                self.apply_filter();
            } else {
                self.selected = None;
            }
        }
        if want_focus_search {
            self.touch();
            ui.memory_mut(|m| {
                m.request_focus(egui::Id::unique("search-field"));
            });
        }
        self.show_main(ui);
        self.show_dialog(ui);
    }
}
