use super::*;

fn acc(name: &str, issuer: &str) -> totp::Account {
    totp::Account {
        name: name.into(),
        issuer: issuer.into(),
        secret: "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".into(),
        digits: 6,
        period: 30,
        algorithm: "SHA1".into(),
    }
}

#[test]
fn filter_sorts_and_matches() {
    let all = vec![acc("bob", "B"), acc("Alice", ""), acc("alice", "A")];
    let v = filter(&all, "");
    assert_eq!(v, vec![1, 2, 0]);
    let v = filter(&all, "ali");
    assert_eq!(v, vec![1, 2]);
    let v = filter(&all, "b");
    assert_eq!(v, vec![0]);
}

#[test]
fn duplicates_rejected() {
    let lang = "en";
    assert!(duplicate_error(lang, &[acc("a", "I"), acc("A", "i")]).is_some());
    let same_secret = vec![acc("a", "I"), acc("b", "J")];
    assert!(duplicate_error(lang, &same_secret).is_some());
    let mut diff = vec![acc("a", "I"), acc("b", "J")];
    diff[1].digits = 8;
    assert!(duplicate_error(lang, &diff).is_none());
}

#[test]
fn export_qr_renders_offline() {
    let a = acc("alice", "Example");
    let uri = totp::provisioning_uri(&a).unwrap();
    let img = qr_color_image(&uri).unwrap();
    assert!(!img.pixels().is_empty());
    assert!(img.width() >= 100 && img.height() >= 100);
    // Fail closed on payloads that exceed QR capacity.
    assert!(qr_color_image(&"x".repeat(8000)).is_err());
}

#[test]
fn password_strength_scores_classes() {
    assert_eq!(password_strength(""), 0);
    assert_eq!(password_strength("short"), 0);
    assert_eq!(password_strength("abcdefghijkl"), 1);
    assert_eq!(password_strength("Abcdefghijkl"), 2);
    assert_eq!(password_strength("Abcdefghijk1"), 3);
    assert_eq!(password_strength("Abcdefghijk1!"), 4);
    // Long but single-class stays weak.
    assert_eq!(password_strength("aaaaaaaaaaaaaaaa"), 1);
}

#[test]
fn pin_key_normalizes() {
    assert_eq!(pin_key(" Alice ", "Example"), pin_key("alice", "example"));
    assert_ne!(pin_key("a", "x"), pin_key("a", "y"));
}

#[test]
fn pinned_sort_first() {
    let all = vec![acc("bob", "B"), acc("Alice", ""), acc("alice", "A")];
    let vis = filter(&all, "");
    assert_eq!(vis, vec![1, 2, 0]);
    let mut pinned = HashSet::new();
    pinned.insert(pin_key("bob", "B"));
    let ordered = order_pinned(&all, &vis, &pinned);
    assert_eq!(ordered, vec![0, 1, 2]);
    assert!(order_pinned(&all, &[], &pinned).is_empty());
}

#[test]
fn backup_dest_appends_bak() {
    assert_eq!(backup_dest_default("vault.dat"), "vault.dat.bak");
    assert_eq!(backup_dest_default("a/b/v.dat"), "a/b/v.dat.bak");
}

#[test]
fn display_path_strips_verbatim_prefix() {
    assert_eq!(display_vault_path(r"\\?\C:\a\vault.dat"), r"C:\a\vault.dat");
    assert_eq!(
        display_vault_path(r"\\?\UNC\srv\share\v.dat"),
        r"\\srv\share\v.dat"
    );
    assert_eq!(display_vault_path("/home/u/vault.dat"), "/home/u/vault.dat");
}

#[test]
fn clock_backwards_detected() {
    assert!(clock_went_backwards(1000, 900));
    assert!(!clock_went_backwards(1000, 1000));
    assert!(!clock_went_backwards(1000, 1059));
    assert!(!clock_went_backwards(1000, 5000));
    assert!(!clock_went_backwards(0, 900));
}

#[test]
fn font_scale_round_trips() {
    assert!((font_scale_from_idx(0) - 0.9).abs() < 1e-6);
    assert!((font_scale_from_idx(1) - 1.0).abs() < 1e-6);
    assert!((font_scale_from_idx(2) - 1.15).abs() < 1e-6);
    assert!((font_scale_from_idx(3) - 1.3).abs() < 1e-6);
    assert!((font_scale_from_idx(99) - 1.0).abs() < 1e-6);
    assert_eq!(font_idx_from_scale(0.9), 0);
    assert_eq!(font_idx_from_scale(1.0), 1);
    assert_eq!(font_idx_from_scale(1.15), 2);
    assert_eq!(font_idx_from_scale(1.3), 3);
}

#[test]
fn next_code_matches_period_boundary() {
    let a = acc("alice", "Example");
    assert_eq!(a.period, 30);
    let (c30, _) = totp::code(&a, 30).unwrap();
    assert_eq!(next_code_text(&a, 0).unwrap(), spaced(&c30));
    // Same following period anywhere inside the first window.
    assert_eq!(next_code_text(&a, 29).unwrap(), spaced(&c30));
    let (c60, _) = totp::code(&a, 60).unwrap();
    assert_eq!(next_code_text(&a, 30).unwrap(), spaced(&c60));
    assert!(next_code_text(&a, -1).is_none());
    let mut bad = acc("b", "B");
    bad.period = 0;
    assert!(next_code_text(&bad, 100).is_none());
}

#[test]
fn backup_file_round_trip() {
    let dir = std::env::temp_dir();
    let tag = format!(
        "totpvault-baktest-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let src = dir.join(format!("{tag}.dat"));
    let dest = dir.join(format!("{tag}.dat.bak"));
    std::fs::write(&src, b"ciphertext-bytes").unwrap();
    let n = backup_vault_file(src.to_str().unwrap(), dest.to_str().unwrap()).unwrap();
    assert_eq!(n, 16);
    assert_eq!(std::fs::read(&dest).unwrap(), b"ciphertext-bytes");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&dest).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "backup must be owner-only");
    }
    std::fs::remove_file(&src).ok();
    std::fs::remove_file(&dest).ok();
    assert!(backup_vault_file("/no/such/dir/v.dat", "/no/such/dir/v.dat.bak").is_err());
}

#[test]
fn tray_icon_pixels_sane() {
    let (px, w, h) = tray_icon_rgba();
    assert_eq!((w, h), (32, 32));
    assert_eq!(px.len(), 32 * 32 * 4);
    let at = |x: u32, y: u32| -> [u8; 4] {
        let i = ((y * w + x) * 4) as usize;
        [px[i], px[i + 1], px[i + 2], px[i + 3]]
    };
    assert_eq!(at(0, 0)[3], 0); // transparent corner
    assert_eq!(at(31, 31)[3], 0);
    assert_eq!(at(14, 22), [255, 255, 255, 255]); // body
    assert_eq!(at(16, 22), [10, 110, 100, 255]); // keyhole slot
    assert_eq!(at(16, 7), [255, 255, 255, 255]); // shackle top
    assert_eq!(at(16, 30), [13, 148, 136, 255]); // teal base
}

#[test]
fn star_points_alternate_radii_top_first() {
    let pts = star_points([0.0, 0.0], 10.0, 4.0);
    assert_eq!(pts.len(), 10);
    for (i, p) in pts.iter().enumerate() {
        let d = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let want = if i % 2 == 0 { 10.0 } else { 4.0 };
        assert!((d - want).abs() < 1e-4, "{i}: {d}");
    }
    // First vertex is the top point.
    assert!(pts[0][0].abs() < 1e-4);
    assert!((pts[0][1] + 10.0).abs() < 1e-4);
}

#[test]
fn star_button_registers_click_inside_card() {
    use std::cell::Cell;
    use std::rc::Rc;
    // Faithful miniature of the card: a hover-only slot inside the frame,
    // the card interact over the whole card, and the clickable star
    // painted last (on top) β€” exactly like show_main. egui delivers a
    // click only to the topmost widget, so painting order is load-bearing.
    fn show_card(
        ui: &mut egui::Ui,
        star_rect: &Rc<Cell<Option<egui::Rect>>>,
        star_clicked: &Rc<Cell<bool>>,
        star_hovered: &Rc<Cell<bool>>,
        card_clicked: &Rc<Cell<bool>>,
    ) {
        let frame = egui::Frame::group(ui.style());
        let mut slot = None;
        let inner = frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                let (s, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                slot = Some(s);
            });
        });
        let card = ui.interact(
            inner.response.rect,
            ui.make_persistent_id("card"),
            egui::Sense::click(),
        );
        if card.clicked() {
            card_clicked.set(true);
        }
        if let Some(r) = slot {
            let resp = star_button_at(
                ui,
                ui.make_persistent_id("pin"),
                r,
                false,
                ACCENT_LIGHT,
                "tip",
            );
            star_rect.set(Some(resp.rect));
            star_hovered.set(resp.hovered());
            if resp.clicked() {
                star_clicked.set(true);
            }
        }
    }
    let ctx = egui::Context::default();
    // No fonts in headless passes (vector-only paint, like __run_test_ui).
    ctx.set_fonts(egui::FontDefinitions::empty());
    let star_rect = Rc::new(Cell::new(None));
    let star_clicked = Rc::new(Cell::new(false));
    let star_hovered = Rc::new(Cell::new(false));
    let card_clicked = Rc::new(Cell::new(false));
    // run_ui returns texture deltas nobody applies headless: drop them
    // explicitly, like __run_test_ui does.
    let screen = Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(800.0, 600.0),
    ));
    let run_card = |mut raw: egui::RawInput| {
        raw.screen_rect = screen;
        raw.focused = true;
        // 0.37 routes sizing/hit-testing through the viewport map; the
        // legacy top-level screen_rect alone is not enough headless.
        let vp_id = raw.viewport_id;
        if let Some(vp) = raw.viewports.get_mut(&vp_id) {
            vp.inner_rect = screen;
            vp.focused = Some(true);
        }
        ctx.run_ui(raw, |ui| {
            show_card(ui, &star_rect, &star_clicked, &star_hovered, &card_clicked);
        })
        .drop_without_applying_deltas();
    };
    run_card(egui::RawInput::default());
    let rect = star_rect.get().expect("star laid out");
    assert!(rect.width() > 20.0 && rect.height() > 20.0);
    // Move-only pass: pointer tracking must see the star as hovered.
    let mut raw = egui::RawInput::default();
    raw.events.push(egui::Event::PointerMoved(rect.center()));
    run_card(raw);
    assert!(star_hovered.get(), "star must be hovered");
    for pressed in [true, false] {
        let mut raw = egui::RawInput::default();
        raw.events.push(egui::Event::PointerMoved(rect.center()));
        raw.events.push(egui::Event::PointerButton {
            pos: rect.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        });
        run_card(raw);
    }
    assert!(star_clicked.get(), "star button must report clicked");
    assert!(
        !card_clicked.get(),
        "card under the star must not steal the click"
    );
}

#[test]
fn close_hides_only_with_tray() {
    assert!(should_hide_on_close(true, true, false));
    assert!(!should_hide_on_close(true, true, true));
    assert!(!should_hide_on_close(false, true, false));
    assert!(!should_hide_on_close(true, false, false));
}

#[test]
fn new_ui_keys_translated_everywhere() {
    for lang in i18n::supported() {
        for key in [
            "login.caps",
            "main.next",
            "settings.compact",
            "settings.contrast",
            "settings.tray",
            "tray.show",
            "tray.unavailable",
            "pin.tip",
            "pin.pinned",
            "pin.unpinned",
            "btn.backup",
            "backup.title",
            "status.backup_ok",
            "main.clear",
            "main.empty_title",
            "main.empty_hint",
            "main.no_results",
            "card.copy_tip",
            "status.clears_in",
            "settings.security",
            "settings.appearance",
            "settings.behavior",
            "acct.show_secret",
            "acct.hide_secret",
            "acct.preview",
            "acct.live_invalid",
            "about.copy_path",
            "about.keys2",
        ] {
            let s = i18n::get(lang, key, &[0.into(), "x".into()]);
            assert!(!s.is_empty() && s != key, "{key} missing in {lang}");
        }
    }
}

#[test]
fn move_selection_wraps_and_keeps_index() {
    assert_eq!(move_selection(&[], None, 1), None);
    assert_eq!(move_selection(&[5], None, 1), Some(5));
    assert_eq!(move_selection(&[1, 2, 3], Some(2), 1), Some(3));
    assert_eq!(move_selection(&[1, 2, 3], Some(3), 1), Some(1));
    assert_eq!(move_selection(&[1, 2, 3], Some(1), -1), Some(3));
    assert_eq!(move_selection(&[1, 2, 3], Some(9), 1), Some(1));
}

#[test]
fn clipboard_secs_left_rounds_up() {
    let t0 = Instant::now();
    assert_eq!(clipboard_secs_left(t0, t0), 0);
    assert_eq!(clipboard_secs_left(t0 + Duration::from_secs(15), t0), 15);
    assert_eq!(clipboard_secs_left(t0 + Duration::from_millis(1500), t0), 2);
    assert_eq!(clipboard_secs_left(t0, t0 + Duration::from_secs(1)), 0);
}

#[test]
fn preview_code_validates_before_render() {
    let good = preview_code(
        "alice",
        "Example",
        "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
        "6",
        "30",
        "SHA1",
        0,
    );
    assert!(good.is_some());
    assert!(preview_code("alice", "Example", "!!!", "6", "30", "SHA1", 0).is_none());
    assert!(
        preview_code(
            "alice",
            "Example",
            "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
            "7",
            "30",
            "SHA1",
            0
        )
        .is_none()
    );
    assert!(
        preview_code(
            "",
            "Example",
            "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
            "6",
            "30",
            "SHA1",
            0
        )
        .is_none()
    );
}

#[test]
fn new_settings_default_off() {
    let f = SettingsForm::default();
    assert!(!f.compact && !f.contrast && !f.lock_focus && !f.copy_select && !f.tray);
}
