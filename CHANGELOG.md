# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versions are `X.Y.Z` and release tags are `vX.Y.Z` (must match `VERSION`).

## [3.2.1] - 2026-12-21

### Changed

- Dependencies: `eframe` 0.37 → 0.38, `tray-icon` 0.26 → 0.28 (brings `muda`
  0.21 → 0.22), plus lockfile bumps (37 crates; `serde_json` 1.0.156,
  `zeroize` 1.9.2, `sha2` 0.11.3). Fixes the yanked `pin-project-lite` 0.2.18.
- Lockfile patch refresh: `serde` 1.0.230, `serde_json` 1.0.157, `rand`
  0.10.5, `indexmap` 2.15, `ksni` 0.3.9, `tokio` 1.54.2, `unicode-segmentation`
  1.14.
- Lockfile patch refresh: `eframe`/`egui` 0.38.1, `tokio` 1.55.0, `cc` 1.15.0,
  `libc` 0.2.192, `smallvec` 1.16.7, `zune-jpeg` 0.5.17 (35 crates total).
- Split `app.rs` into modules (logic, core, theme, views, login, main_view,
  dialog, tests); atomic prefs write; release `panic = "abort"`; CI installs
  cargo-audit/cargo-deny via prebuilt binaries.

## [3.2.0] - 2026-11-24

### Added

- UI/UX pass: per-card Copy button + right-click menu (Copy/Edit/Export/
  Delete/Pin), Up/Down + `/` + Esc keyboard flow, full-width search with
  Clear, empty-vault onboarding and no-results state, thin progress bar under
  each card, copy/pin/backup toasts, live clipboard countdown in the status
  bar, live code preview + inline validation in Add/Edit (with show/hide
  secret and period presets), multiline Import with parse preview, grouped
  Settings sections, About copy-path plus new shortcut help. All strings
  translated (EN/DE/EL/ES/FR/IT/ZH).
- Deterministic hostile-input robustness tests for vault bytes, URIs and QR
  images (fail-closed, never panic; complement to a future libFuzzer setup).
- Supply-chain gates: `cargo-deny` policy (`deny.toml`: crates.io-only,
  permissive licenses, no wildcards) enforced in CI, plus an informational
  `cargo-geiger` unsafe-usage report.
- Dependabot: weekly Cargo and GitHub Actions update PRs.

### Changed

- Dependencies: `rand` 0.8 → 0.10, `qrcode` 0.14 → 0.15, plus lockfile patch
  bumps (`ahash`, `crc32fast`, `litrs`, `zlib-rs`).
- Single-instance lock uses `std::fs::File::try_lock`; dropped `fs2`
  (unmaintained upstream) and avoided adding `fs4`.
- CI: `actions/checkout` v6 → v7.

## [3.1.0] - 2026-11-15

### Fixed

- Pin is now a vector-drawn 5-pointed star (the ★/☆ glyphs rendered as tofu
  in Segoe UI/Consolas); error dialog title no longer uses ⚠.
- Pin toggle actually works: the star is painted and sensed on top of the
  card interact (egui delivers a click only to the topmost widget, so the
  card used to swallow it). Toggling also selects the card and reports
  pin/unpin in the status bar.

## [3.0.0] - 2026-11-15

### Added

- Export shows the provisioning URI as an offline QR code for phone scanning.
- Backup vault (`⋯` → Backup vault) copies the encrypted file as-is; every save also keeps a best-effort `<vault>.bak` of the previous ciphertext.
- Pins (★) keep accounts on top; optional copy-on-select; per-session font size, compact rows and high contrast.
- Optional lock on window focus loss; password-strength meter; Caps Lock warning on login; backwards-clock warning.
- Selected account shows its next-period code.
- Optional system-tray icon (Settings): left-click shows/hides, menu for Show/Lock/Quit; closing the window hides to tray instead of quitting.

## [2.0.0] - 2026-11-08

### Changed

- **Major rewrite in Rust**: the app is now pure Rust with an `egui` GUI
  (`app/`, `crates/`), built and released for Windows, Linux **and macOS**.
  Vault format v1 is unchanged — 1.x vaults open directly in 2.0.
- Go/Fyne 1.x implementation archived read-only in `archived/go/`; Rust is now
  the repo root (`Cargo.toml`, `crates/`, `app/`, `interop/`).
- Binary renamed from `totpvault-rs` to `totpvault` (`totpvault.exe` on
  Windows); release assets are `totpvault-v2.0.0-{windows-amd64.zip,
  linux-amd64.tar.gz, macos-arm64.tar.gz}` + `SHA256SUMS`.
- CI now runs `cargo fmt --check`, `cargo test --locked`,
  `cargo clippy --all-targets --locked -- -D warnings` and `cargo audit` on
  all three platforms, then packages all three binaries.

## [1.2.0] - 2026-11-07

### Changed

- Toolbar is one row (account actions + overflow ⋯ menu for Import / Paste /
  Settings / About / Lock) instead of two rows; Ctrl+C copies the selected
  code (skipped in dialogs and text fields); rows are condensed to
  code+countdown on one line over the progress bar.

## [1.1.0] - 2026-11-06

### Fixed

- Toolbar `Import URI` / `Paste QR` showed raw `btn.*` keys in every language;
  the two message IDs now exist in all 7 tables, with a regression test
  (`TestAllUIKeysTranslated`) scanning `ui.go` for untranslated IDs.
- Toolbar is two icon rows (account actions / vault & app) instead of one
  scrolling strip; every button has a theme icon, Lock uses logout icon.
- App + window icon: embedded teal padlock (`icon.svg`) via `SetIcon`.
- README screenshots (software-rendered UI).

## [1.0.0] - 2026-11-06

### Added

- Interface languages: English (source), French, German, Italian, Spanish,
  Chinese (Simplified) and Greek. OS language auto-detected, switchable in
  Settings, persisted in app preferences. Backend validation errors are shown
  translated via the new offline `internal/i18n` package (no new
  dependencies; `go-locale` promoted from indirect to direct).

## [0.3.0] - 2026-11-06

### Added

- Alphabetical account sorting; search status shows `showing X of Y`.
- Duplicate protection on save (same name+issuer, or same secret with identical settings).
- Optional `Hide codes until selected` in Settings (select-to-reveal, skips HMAC for hidden rows).
- Enter copies the selected code; countdown goes bold under 6 seconds.
- About dialog with vault path, backup reminder, clock note and shortcuts.
- `Show secret` toggle in Add/Edit; delete confirm shows issuer and permanent-loss warning.
- Startup failures also print to stderr with non-zero exit (headless-safe).

### Fixed

- Stale-index guards on edit/delete (abort instead of wrong overwrite/panic).
- Lock wipes dialog secrets via `clearOnLock` and untracks dismissed dialogs.
- QR decode checks dimensions via `DecodeConfig` before full decode.
- Auto-lock wall-clock backstop for sleep/hibernate; shutdown drains queued KDF work.
- Failed QR pastes no longer reset selection; invalid idle minutes rejected.
- Deleted-vault save maps to `ErrChanged`; `ChangePassword` releases old key slice.
- Unreadable vault path shows Retry/Quit; vault dir tightened to `0700` on POSIX.
- Ticker relaxed to 500 ms (same UX, less HMAC churn on large vaults).
- New edge tests: TOTP validation branches, vault size/account limits and password policy.

## [0.2.1] - 2026-10-15

### Added

- **Export**: copy a selected account's `otpauth://totp/...` provisioning URI
  to the clipboard for import in another app. Copies only after confirmation
  and the clipboard clears after 15 seconds if unchanged.
- Scoop install instructions for Windows (`README.md`).

### Fixed

- `ParseURI`: correctly handle `%3A`-encoded `issuer:name` separators in the
  label and keep `issuer`/`label` mismatch checks fail-closed.

## [0.2.0] - 2026-10-10

### Added

- **Paste QR**: import a TOTP account straight from a QR screenshot in the OS
  clipboard (`Paste QR` button). The image is decoded fully offline and the
  enclosed `otpauth://totp/...` URI goes through the existing validation —
  anything else is rejected and nothing is saved.
- New `internal/qrimg` package: pure offline QR decode (PNG/JPEG, ≤5 MiB,
  ≤4000 px/side, ≤16 M pixels, single symbol) with round-trip + reject tests.
- New pinned offline dependencies (no network): `golang.design/x/clipboard`
  `v0.11.0` (OS image clipboard, Cgo-free) and `github.com/piglig/go-qr/v2`
  `v2.6.0` (zero-runtime-dep QR decode).
- Docs: `README.md` (Paste QR usage), `SECURITY.md` (QR paste threat notes),
  `ARCHITECTURE.md` (paste flow + `qrimg`), `AGENTS.md` (limits + deps).

## [0.1.2] - 2026-10-08 and earlier

Changelog starts at `0.2.0`; `0.1.0`–`0.1.2` were the initial releases
(offline encrypted vault, RFC 6238 codes, Fyne desktop UI, CI-built
Windows/Linux binaries). See `docs/VALIDATION.md` for the initial checks.
