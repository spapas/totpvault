use super::*;

pub(super) fn load_font_file(path: &std::path::Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok().filter(|b| !b.is_empty())
}

pub(super) fn install_fonts(ctx: &egui::Context) {
    // System UI fonts first (native look), egui's embedded fonts stay as
    // fallback. CJK and other scripts are served on demand by the
    // `system_fonts` provider (memory-mapped, not copied into RAM), so we
    // deliberately do NOT preload the ~16 MB msyh.ttc here.
    let mut defs = egui::FontDefinitions::default();
    let mut prop_first: Vec<String> = Vec::new();
    let mut mono_first: Vec<String> = Vec::new();

    if let Ok(windir) = std::env::var("WINDIR") {
        let fonts = std::path::Path::new(&windir).join("Fonts");
        for (file, name, mono) in [
            ("segoeui.ttf", "segoe-ui", false),
            ("seguisb.ttf", "segoe-ui-sb", false),
            ("consola.ttf", "consolas", true),
        ] {
            if let Some(bytes) = load_font_file(&fonts.join(file)) {
                defs.font_data
                    .insert(name.to_string(), egui::FontData::from_owned(bytes).into());
                if mono {
                    mono_first.push(name.to_string());
                } else {
                    prop_first.push(name.to_string());
                }
            }
        }
        // CJK and other scripts are served on demand by the `system_fonts`
        // provider (memory-mapped, not copied into RAM): no preload here.
    } else {
        // Linux: Noto Sans as the native-ish proportional font.
        let file = "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf";
        if let Some(bytes) = load_font_file(std::path::Path::new(file)) {
            defs.font_data.insert(
                "noto-sans".to_string(),
                egui::FontData::from_owned(bytes).into(),
            );
            prop_first.push("noto-sans".to_string());
        }
    }

    for (fam, first) in [
        (egui::FontFamily::Proportional, &prop_first),
        (egui::FontFamily::Monospace, &mono_first),
    ] {
        let mut chain = first.clone();
        if let Some(existing) = defs.families.get(&fam) {
            chain.extend(existing.iter().cloned());
        }
        defs.families.insert(fam, chain);
    }
    ctx.set_fonts(defs);
}

/// Brand accent: teal padlock (matches the app icon).
pub const ACCENT_LIGHT: egui::Color32 = egui::Color32::from_rgb(13, 148, 136);
pub const ACCENT_DARK: egui::Color32 = egui::Color32::from_rgb(45, 212, 191);
pub const DANGER: egui::Color32 = egui::Color32::from_rgb(220, 60, 60);

/// Refined theme on top of the egui light/dark base: teal accent, rounded
/// controls, comfortable type sizes. `hc` is the optional high-contrast
/// override (pure black/white text, maximum-contrast selection).
pub(super) fn apply_theme(ctx: &egui::Context, dark: bool, hc: bool) {
    let mut style = (*ctx.global_style()).clone();
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let accent = if dark { ACCENT_DARK } else { ACCENT_LIGHT };
    visuals.selection.bg_fill = accent;
    visuals.selection.stroke.color = egui::Color32::WHITE;
    visuals.hyperlink_color = accent;
    if hc {
        visuals.override_text_color = Some(if dark {
            egui::Color32::WHITE
        } else {
            egui::Color32::BLACK
        });
        visuals.selection.bg_fill = if dark {
            egui::Color32::YELLOW
        } else {
            egui::Color32::BLUE
        };
        visuals.selection.stroke.color = if dark {
            egui::Color32::BLACK
        } else {
            egui::Color32::WHITE
        };
    }
    for w in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        w.corner_radius = egui::CornerRadius::same(7);
    }
    visuals.window_corner_radius = egui::CornerRadius::same(10);
    visuals.menu_corner_radius = egui::CornerRadius::same(10);
    style.visuals = visuals;
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.indent = 20.0;
    if let Some(fid) = style.text_styles.get_mut(&egui::TextStyle::Body) {
        fid.size = 15.0;
    }
    if let Some(fid) = style.text_styles.get_mut(&egui::TextStyle::Button) {
        fid.size = 14.0;
    }
    if let Some(fid) = style.text_styles.get_mut(&egui::TextStyle::Heading) {
        fid.size = 24.0;
    }
    if let Some(fid) = style.text_styles.get_mut(&egui::TextStyle::Monospace) {
        fid.size = 15.0;
    }
    ctx.set_global_style(style);
}

/// Avatar palette: muted 500-level tones readable on light and dark.
const AVATAR_COLORS: [egui::Color32; 12] = [
    egui::Color32::from_rgb(13, 148, 136),
    egui::Color32::from_rgb(37, 99, 235),
    egui::Color32::from_rgb(124, 58, 237),
    egui::Color32::from_rgb(219, 39, 119),
    egui::Color32::from_rgb(234, 88, 12),
    egui::Color32::from_rgb(22, 163, 74),
    egui::Color32::from_rgb(220, 38, 38),
    egui::Color32::from_rgb(8, 145, 178),
    egui::Color32::from_rgb(202, 138, 4),
    egui::Color32::from_rgb(101, 163, 13),
    egui::Color32::from_rgb(79, 70, 229),
    egui::Color32::from_rgb(190, 24, 93),
];

pub(super) fn avatar_color(key: &str) -> egui::Color32 {
    let mut h: u64 = 0xcbf29ce4842225;
    for b in key.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    AVATAR_COLORS[(h % AVATAR_COLORS.len() as u64) as usize]
}

/// Vertices of a 5-pointed star (even indices = outer radius, starting at
/// the top). Pure geometry, no paint β€” unit-tested below.
pub fn star_points(center: [f32; 2], r_outer: f32, r_inner: f32) -> Vec<[f32; 2]> {
    (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { r_outer } else { r_inner };
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / 10.0;
            [center[0] + a.cos() * r, center[1] + a.sin() * r]
        })
        .collect()
}

/// Star toggle button, vector-drawn (β…/β† are tofu in Segoe UI/Consolas).
/// Filled teal = pinned on top, gray outline = free. Pure paint, no I/O.
///
/// Must be painted AFTER (on top of) the card `interact`, because egui
/// delivers a click only to the topmost widget: a card-level interact
/// registered later covers an inner button and the button would never fire.
/// Callers reserve the slot with a hover-only allocation inside the row and
/// paint here afterwards.
pub(super) fn star_button_at(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: egui::Rect,
    pinned: bool,
    accent: egui::Color32,
    tip: &str,
) -> egui::Response {
    let resp = ui.interact(rect, id, egui::Sense::click());
    let p = ui.painter_at(rect);
    let c = rect.center();
    if ui.rect_contains_pointer(rect) {
        p.circle_filled(
            c,
            13.0,
            egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 32),
        );
    }
    // Concave star: fan of 10 center triangles (convex_polygon assumes
    // convexity, so one call for the whole star would render wrong).
    let pts: Vec<egui::Pos2> = star_points([c.x, c.y], 9.5, 4.0)
        .into_iter()
        .map(|[x, y]| egui::pos2(x, y))
        .collect();
    if pinned {
        for i in 0..10 {
            p.add(egui::Shape::convex_polygon(
                vec![c, pts[i], pts[(i + 1) % 10]],
                accent,
                egui::Stroke::NONE,
            ));
        }
    } else {
        p.add(egui::Shape::closed_line(
            pts,
            egui::Stroke::new(2.0, ui.visuals().weak_text_color()),
        ));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tip)
}

/// Colored disc with the account's initial (issuer, else name).
pub(super) fn avatar(ui: &mut egui::Ui, account: &totp::Account, diameter: f32) {
    let key = if account.issuer.is_empty() {
        account.name.clone()
    } else {
        account.issuer.clone()
    };
    let ch = key
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or("?".to_string());
    let (rect, _) = ui.allocate_exact_size(egui::vec2(diameter, diameter), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.circle_filled(rect.center(), diameter / 2.0, avatar_color(&key));
    p.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        ch,
        egui::FontId::proportional(diameter * 0.45),
        egui::Color32::WHITE,
    );
}

/// Countdown ring: track + remaining arc + seconds in the middle.
pub(super) fn countdown_ring(ui: &mut egui::Ui, frac: f32, seconds: i64, accent: egui::Color32) {
    countdown_ring_sized(ui, frac, seconds, accent, 52.0);
}

/// Sized variant so compact rows use a smaller ring. Pure paint.
pub(super) fn countdown_ring_sized(
    ui: &mut egui::Ui,
    frac: f32,
    seconds: i64,
    accent: egui::Color32,
    size: f32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let c = rect.center();
    let r = size / 2.0 - 4.0;
    let faint = egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 48);
    p.circle_stroke(c, r, egui::Stroke::new(4.0, faint));
    let danger = seconds <= 5;
    let col = if danger { DANGER } else { accent };
    if frac > 0.001 {
        let steps = 40;
        let start = -std::f32::consts::FRAC_PI_2;
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let a = start + frac * std::f32::consts::TAU * (i as f32 / steps as f32);
            pts.push(c + egui::vec2(a.cos(), a.sin()) * r);
        }
        p.line(pts, egui::Stroke::new(4.0, col));
    }
    p.text(
        c,
        egui::Align2::CENTER_CENTER,
        seconds.to_string(),
        egui::FontId::monospace(13.0),
        if danger {
            DANGER
        } else {
            ui.visuals().weak_text_color()
        },
    );
}

/// Teal padlock mark for the login screen (echoes the app icon).
pub(super) fn lock_mark(ui: &mut egui::Ui, dark: bool) {
    let size = 72.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let accent = if dark { ACCENT_DARK } else { ACCENT_LIGHT };
    p.rect_filled(
        egui::Rect::from_min_size(rect.min + egui::vec2(12.0, 30.0), egui::vec2(48.0, 36.0)),
        9.0,
        accent,
    );
    let sc = egui::pos2(rect.center().x, rect.min.y + 30.0);
    let mut pts = Vec::with_capacity(24);
    for i in 0..=24 {
        let a = std::f32::consts::PI + std::f32::consts::PI * (i as f32 / 24.0);
        pts.push(sc + egui::vec2(a.cos(), a.sin()) * 13.0);
    }
    p.line(pts, egui::Stroke::new(6.0, accent));
    let kc = egui::pos2(rect.center().x, rect.min.y + 46.0);
    p.circle_filled(kc, 4.5, egui::Color32::WHITE);
    p.rect_filled(
        egui::Rect::from_min_size(kc + egui::vec2(-2.0, 2.0), egui::vec2(4.0, 8.0)),
        1.5,
        egui::Color32::WHITE,
    );
}

/// Eye-icon toggle for password fields (vector-drawn, no font glyphs).
/// Open eye = text visible (`show`); slashed eye = hidden.
/// Returns true when clicked. `height` should match the neighbor field.
pub(super) fn eye_toggle(
    ui: &mut egui::Ui,
    height: f32,
    show: bool,
    tip: &str,
    accent: egui::Color32,
) -> bool {
    let b = ui
        .add_sized(egui::vec2(30.0, height), egui::Button::new(""))
        .on_hover_text(tip);
    let p = ui.painter_at(b.rect);
    let c = b.rect.center();
    let col = if b.hovered() || b.has_focus() {
        accent
    } else {
        ui.visuals().weak_text_color()
    };
    let stroke = egui::Stroke::new(1.5, col);
    p.add(egui::Shape::ellipse_stroke(c, egui::vec2(8.0, 5.0), stroke));
    p.circle_filled(c, 2.0, col);
    if !show {
        p.line_segment(
            [c + egui::vec2(-6.5, 4.5), c + egui::vec2(6.5, -4.5)],
            stroke,
        );
    }
    b.clicked()
}

#[cfg(windows)]
pub(super) fn system_dark_mode() -> bool {
    // HKCU\...\Personalize\AppsUseLightTheme: 0 = dark, 1 = light.
    std::process::Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "/v",
            "AppsUseLightTheme",
        ])
        .output()
        .map(|o| {
            let s = String::from_utf8_lossy(&o.stdout);
            s.lines()
                .any(|l| l.contains("AppsUseLightTheme") && l.trim_end().ends_with("0x0"))
        })
        .unwrap_or(false)
}

#[cfg(not(windows))]
pub(super) fn system_dark_mode() -> bool {
    false
}
