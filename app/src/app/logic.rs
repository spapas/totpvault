use super::*;

pub(super) fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub(super) fn spaced(code: &str) -> String {
    match code.len() {
        6 => format!("{} {}", &code[..3], &code[3..]),
        8 => format!("{} {}", &code[..4], &code[4..]),
        _ => code.to_string(),
    }
}

/// Offline QR encode for the export dialog: validated `otpauth://` URI bytes
/// -> grayscale modules -> `egui::ColorImage`. Fails closed when the payload
/// does not fit a single QR symbol (some long but valid URIs exceed QR
/// capacity); callers show the error instead of saving anything.
pub(super) fn qr_color_image(uri: &str) -> Result<egui::ColorImage, String> {
    let code =
        qrcode::QrCode::new(uri.as_bytes()).map_err(|e| format!("could not render QR: {e}"))?;
    // 360px box keeps one dialog readable without DPR-dependent scaling.
    let img = code
        .render::<image::Luma<u8>>()
        .max_dimensions(360, 360)
        .quiet_zone(true)
        .build();
    let (w, h) = (img.width() as usize, img.height() as usize);
    if w == 0 || h == 0 || w > 2000 || h > 2000 {
        return Err("could not render QR".to_string());
    }
    Ok(egui::ColorImage::from_gray(
        [w, h],
        img.into_raw().as_slice(),
    ))
}

/// Password strength 0β€“4 (offline heuristic, no network): one point each for
/// 12+ chars (runes), mixed case, a digit, a non-alphanumeric. Pure.
pub fn password_strength(pw: &str) -> u8 {
    let runes = pw.chars().count();
    let mut score = 0u8;
    if runes >= 12 {
        score += 1;
    }
    let (mut lower, mut upper, mut digit, mut symbol) = (false, false, false, false);
    for c in pw.chars() {
        if c.is_ascii_lowercase() {
            lower = true;
        } else if c.is_ascii_uppercase() {
            upper = true;
        } else if c.is_ascii_digit() {
            digit = true;
        } else if !c.is_alphanumeric() {
            symbol = true;
        } else {
            // Non-ASCII alphanumeric: counts as a class on its own.
            symbol = true;
        }
    }
    if lower && upper {
        score += 1;
    }
    if digit {
        score += 1;
    }
    if symbol {
        score += 1;
    }
    score.min(4)
}

/// Stable pin key: lowercase trimmed `name\0issuer`. Pure.
pub fn pin_key(name: &str, issuer: &str) -> String {
    format!(
        "{}\x00{}",
        name.trim().to_lowercase(),
        issuer.trim().to_lowercase()
    )
}

/// Pinned accounts first, alphabetical order preserved inside each group.
/// `visible` must already be sorted by [`filter`]. Pure.
pub fn order_pinned(
    accounts: &[totp::Account],
    visible: &[usize],
    pinned: &HashSet<String>,
) -> Vec<usize> {
    let mut pin = Vec::new();
    let mut rest = Vec::new();
    for &i in visible {
        let a = &accounts[i];
        if pinned.contains(&pin_key(&a.name, &a.issuer)) {
            pin.push(i);
        } else {
            rest.push(i);
        }
    }
    pin.extend(rest);
    pin
}

/// Default backup destination: `<vault>.bak`. Pure.
pub fn backup_dest_default(vault_path: &str) -> String {
    format!("{vault_path}.bak")
}

/// Display form of the vault path: strip the Windows verbatim `\\?\` prefix
/// produced by `canonicalize` (`\\?\C:\...` β†’ `C:\...`,
/// `\\?\UNC\srv\share` β†’ `\\srv\share`). Pure.
pub fn display_vault_path(p: &str) -> String {
    if let Some(rest) = p.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = p.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        p.to_string()
    }
}

/// True when the wall clock jumped clearly backwards (codes may be wrong).
/// Pure: both inputs are Unix seconds, 0 = unknown clock.
pub fn clock_went_backwards(prev_wall: i64, now_wall: i64) -> bool {
    prev_wall > 0 && now_wall > 0 && now_wall + 60 < prev_wall
}

/// Per-session font scale steps used by Settings. Pure.
pub fn font_scale_from_idx(idx: usize) -> f32 {
    match idx {
        0 => 0.9,
        2 => 1.15,
        3 => 1.3,
        _ => 1.0,
    }
}

pub fn font_idx_from_scale(scale: f32) -> usize {
    if (scale - 0.9).abs() < 0.01 {
        0
    } else if (scale - 1.15).abs() < 0.01 {
        2
    } else if (scale - 1.3).abs() < 0.01 {
        3
    } else {
        1
    }
}

/// Move keyboard selection inside `visible` (which holds account indices).
/// `delta` is +1 (Down) / -1 (Up); wraps around. Pure.
pub fn move_selection(visible: &[usize], selected: Option<usize>, delta: isize) -> Option<usize> {
    if visible.is_empty() {
        return None;
    }
    let Some(pos) = selected.and_then(|s| visible.iter().position(|&v| v == s)) else {
        if delta < 0 {
            return visible.last().copied();
        }
        return visible.first().copied();
    };
    let n = visible.len() as isize;
    let next = (pos as isize + delta).rem_euclid(n);
    visible.get(next as usize).copied()
}

/// Seconds left on the 15 s clipboard timer, rounded up. Pure.
pub fn clipboard_secs_left(until: Instant, now: Instant) -> u64 {
    if now >= until {
        0
    } else {
        let d = until - now;
        d.as_secs() + u64::from(d.subsec_nanos() > 0)
    }
}

/// Live preview for the account form: parse digits/period, normalize and
/// render the current code. `None` = fields not yet valid. Pure.
pub fn preview_code(
    name: &str,
    issuer: &str,
    secret: &str,
    digits_str: &str,
    period_str: &str,
    algorithm: &str,
    now: i64,
) -> Option<String> {
    let digits: u32 = digits_str.trim().parse().ok()?;
    let period: i64 = period_str.trim().parse().ok()?;
    let a = totp::normalize(totp::Account {
        name: name.to_string(),
        issuer: issuer.to_string(),
        secret: secret.to_string(),
        digits,
        period,
        algorithm: algorithm.to_string(),
    })
    .ok()?;
    totp::code(&a, now).ok().map(|(c, _)| spaced(&c))
}

/// True while Caps Lock is engaged. Windows-only via direct user32 import
/// (no new dependency, OS API only); other platforms return false, where the
/// login screen simply omits the warning. Pure query, no I/O.
#[cfg(windows)]
pub(super) fn caps_lock_on() -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetKeyState(n_virt_key: i32) -> i16;
    }
    const VK_CAPITAL: i32 = 0x14;
    unsafe { GetKeyState(VK_CAPITAL) & 1 == 1 }
}

#[cfg(not(windows))]
pub(super) fn caps_lock_on() -> bool {
    false
}

/// Code of the *next* period, shown only for the selected account so extra
/// HMAC work stays O(1) per tick. Pure.
pub fn next_code_text(account: &totp::Account, now: i64) -> Option<String> {
    if account.period < 1 || now < 0 {
        return None;
    }
    let cur = now.div_euclid(account.period);
    let t = cur.saturating_add(1).saturating_mul(account.period);
    totp::code(account, t).ok().map(|(c, _)| spaced(&c))
}

/// Copy the encrypted vault file as-is (manual Backup dialog and the
/// best-effort auto-`.bak` share this one path). No crypto here. Pure I/O.
///
/// POSIX: tightened to 0600 like the vault itself β€” `fs::copy` alone would
/// leave 0644 (group/other-readable). Fails the backup if tightening fails
/// rather than leaving a readable copy behind.
pub fn backup_vault_file(src: &str, dest: &str) -> std::io::Result<u64> {
    let n = std::fs::copy(src, dest)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dest, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(n)
}

/// 32x32 RGBA padlock for the tray: transparent rounded square, teal base,
/// white shackle + body, dark keyhole. Pure.
pub fn tray_icon_rgba() -> (Vec<u8>, u32, u32) {
    const S: u32 = 32;
    const TEAL: [u8; 4] = [13, 148, 136, 255];
    const WHITE: [u8; 4] = [255, 255, 255, 255];
    const DARK: [u8; 4] = [10, 110, 100, 255];
    let mut px = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        for x in 0..S {
            // Rounded-square mask, radius 7 on a 32px box.
            let dx = ((x as i32 - 16).abs() - 9).max(0) as f32;
            let dy = ((y as i32 - 16).abs() - 9).max(0) as f32;
            if dx * dx + dy * dy > 49.0 {
                continue; // transparent corner
            }
            let mut c = TEAL;
            // Shackle ring, center (16,13), r 5.5, upper part only.
            let sx = x as f32 - 16.0;
            let sy = y as f32 - 13.0;
            if ((sx * sx + sy * sy).sqrt() - 5.5).abs() <= 1.4 && y <= 14 {
                c = WHITE;
            }
            // Body x 10..22, y 14..26.
            if (10..22).contains(&x) && (14..26).contains(&y) {
                c = WHITE;
            }
            // Keyhole: dot (16,19) r 2 + slot x 16, y 20..25.
            let kx = x as f32 - 16.0;
            let ky = y as f32 - 19.0;
            if (kx * kx + ky * ky).sqrt() <= 2.0 || (x == 16 && (20..25).contains(&y)) {
                c = DARK;
            }
            let i = ((y * S + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&c);
        }
    }
    (px, S, S)
}

/// Close-to-tray interception: hide instead of quitting. Pure.
pub fn should_hide_on_close(tray_enabled: bool, close_requested: bool, allow_close: bool) -> bool {
    tray_enabled && close_requested && !allow_close
}

/// Case-insensitive name+issuer substring filter, sorted by (name, issuer).
/// Pure: unit-tested below.
pub fn filter(accounts: &[totp::Account], query: &str) -> Vec<usize> {
    let q = query.to_lowercase();
    let mut vis: Vec<usize> = accounts
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            (a.name.clone() + " " + &a.issuer)
                .to_lowercase()
                .contains(&q)
        })
        .map(|(i, _)| i)
        .collect();
    vis.sort_by(|&i, &j| {
        let (a, b) = (&accounts[i], &accounts[j]);
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.issuer.to_lowercase().cmp(&b.issuer.to_lowercase()))
    });
    vis
}

/// Reject accidental double add/import: same name+issuer or same
/// secret-with-identical-settings. Mirrors Go `duplicateError`.
pub fn duplicate_error(lang: &str, accounts: &[totp::Account]) -> Option<String> {
    use std::collections::HashMap;
    let mut seen_id: HashMap<String, usize> = HashMap::new();
    let mut seen_secret: HashMap<String, usize> = HashMap::new();
    for (i, a) in accounts.iter().enumerate() {
        let id = format!(
            "{}\x00{}",
            a.name.trim().to_lowercase(),
            a.issuer.trim().to_lowercase()
        );
        if let Some(&j) = seen_id.get(&id) {
            return Some(i18n::get(
                lang,
                "dup.account",
                &[a.name.clone().into(), (j + 1).into(), (i + 1).into()],
            ));
        }
        seen_id.insert(id, i);
        let sid = format!(
            "{}\x00{}\x00{}\x00{}",
            a.secret, a.digits, a.period, a.algorithm
        );
        if let Some(&j) = seen_secret.get(&sid) {
            return Some(i18n::get(
                lang,
                "dup.secret",
                &[(j + 1).into(), (i + 1).into()],
            ));
        }
        seen_secret.insert(sid, i);
    }
    None
}
