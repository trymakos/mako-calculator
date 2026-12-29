# Calculator Cutover (B6) — Readiness and Gate

**Date:** 2026-12-29  
**Status:** **DEFERRED — not executed.** The production calculator in Mako is still the monorepo implementation. This document records what the cutover must satisfy before it can happen; it made no changes to `X:\Projects\mako`.

## What "cutover" means

Cutover is the step that puts the v2 SDK-based calculator in this repository into the production `mako-calculator.exe` slot shipped with Mako, and makes Mako users launch and use it through the existing Dock, menu bar, shortcuts and installer. It is not an SDK pin bump and not a merge of the two codebases. The executable name already matches, so the file path is compatible; the behaviour is not yet.

## Current state (evidence gathered 2026-12-29)

| Area | Production calculator today (`X:\Projects\mako`) | v2 candidate (`mako-calculator`) |
| --- | --- | --- |
| Code | `shell/platform-windows/src/calculator` (7 files, 8,067 lines) + `shell/calc-core` (8 files, 5,286 lines) + `shell/calculator-bin` (2 files, 102 lines) | `crates/calc-app` (10 files, 1,995 lines) + `crates/calc-core` (7 files, 1,354 lines) |
| Modes and features | Basic, Scientific, Programmer; RPN stack; converter dual-display; history | Basic, Scientific, Programmer; history; no RPN or converter code found |
| Persistence | `calculator.json` preferences (mode, converter, history, RPN, always-on-top, angle unit, thousands separator, decimals, programmer options, window position) and `calculator-history.json` | No filesystem persistence or preferences in app or core; history is in memory |
| Single instance and IPC | Named mutex `Local\MakoCalculator_SingleInstance_v1`; `CalculatorMessage::{Focus, OpenExpression, SetMode, AppearanceChanged, Close}` over `\\.\pipe\mako-calculator-<user>` | No single-instance guard, IPC listener or shell IPC contract |
| Live shell appearance | Receives `AppearanceChanged` from Mako and applies theme, accent, glass, language and reduced motion | Local "Demo Theme Switch" menu only; no shell synchronisation |
| OS integration and assets | `mako-calculator.ico` embedded through `calculator-bin/build.rs`; referenced by installed apps, shortcuts, tracker and packaging | `assets/` contains only a README; no icon/build script |
| Packaging and release | `scripts/package-release.ps1` builds `calculator-bin` and packages `mako-calculator.exe`; `installer/mako.iss` installs it and creates the shortcut; main CI builds/tests it | CI only (`.github/workflows/ci.yml`); no release workflow, installer or redistributable artifact |
| SDK | In-tree monorepo code | Pinned to SDK `v0.2.0` (`382a2ab`); SDK `main` is now `a873865` and its B4/B5 additions are untagged |
| Acceptance | The calculator currently shipped with Mako | 37 tests pass plus 1 ignored, 10 visual baselines; Win11 idle WorkingSet 0.20–0.30 MiB, Linux CI RSS 10.62–10.64 MiB; Win10 runtime still pending in [acceptance.md](acceptance.md) |

The production calculator's behaviour is defined by `shell/shell-ipc/src/lib.rs` (`CalculatorMessage` and `CalculatorMode`), `shell/platform-windows/src/calculator/mod.rs`, `shell/calc-core/src/prefs.rs` and `shell/calc-core/src/history.rs`. The current Mako launcher spawns `mako-calculator.exe` from the Dock's folder and, before spawning, tries to send a message over the pipe (`shell/platform-windows/src/tracker.rs`); a second launch focuses the running instance through the same pipe (`shell/calculator-bin/src/main.rs`).

## Why cutover is deferred (NO-GO today)

1. **The target repository is frozen.** `X:\Projects\mako` is the reference-only monorepo and currently has unrelated uncommitted files under `shell/platform-windows/src/file_dialogs/`, `title_strip/` and untracked `docs/architecture-v2-design.md`. A cutover needs a deliberate unfreeze window, ownership of those changes and a rollback plan.
2. **SDK/platform prerequisites are missing.** The new app follows a hard rule that it never imports OS APIs directly. Single-instance locking, the named-pipe listener and external appearance injection into a running session are not SDK capabilities today. B5 only recorded where `mako-ipc` will live; no `mako-ipc` crate, transport, or external theme-injection API exists. This cannot be solved by adding Windows APIs to the calculator.
3. **Behaviour parity is unresolved.** The old calculator persists preferences and history, remembers window position, supports RPN and a converter, and reacts to Mako's appearance changes. The v2 pilot has none of the persistence, IPC or shell-appearance paths, and its MVP does not include RPN or the converter. Cutting over without an explicit must-have/descoped decision would silently regress existing users.
4. **Packaging and acceptance are not ready.** The v2 repository has CI but no release artifact, installer, icon or Windows 10 runtime result. The old path is wired into `package-release.ps1`, the installer and main CI.
5. **The integration surface is not just a binary copy.** The production path is spread across IPC, launch/focus, appearance notification, installed-app identity, shortcut registration, packaging and tests. The full list is below.

## Decisions needed before implementation

- **IPC route:** implement the current `shell-ipc` `CalculatorMessage` contract in the v2 app through an SDK transport (compatibility path), or migrate the shell to `mako-ipc` first and then cut over the calculator with the new protocol.
- **Parity list:** which current behaviours are must-have at cutover: single instance/focus, open-expression/mode from shell, live appearance, preference and history migration, window position, always-on-top, RPN, converter, numeric/programmer formatting options. Anything dropped needs explicit sign-off and a user-visible note.
- **Unfreeze and owner:** when the monorepo may be changed, who validates the release bundle, and what the rollback artifact is.
- **Release contract:** the SDK tag to pin, the calculator version to ship, and where the redistributable `mako-calculator.exe` comes from (built from this repo's release workflow or elsewhere).

### Two viable paths

| Path | What it means | Trade-off |
| --- | --- | --- |
| **A. Compatibility cutover** (recommended for the earliest production cutover) | Add the existing `CalculatorMessage`/single-instance contract behind an SDK-provided IPC/transport layer, keep the required parity, then swap packaging. The current shell keeps working. | Gets the calculator out without waiting for the new shell, but carries a legacy protocol shim that must be retired in the `mako-ipc` migration. |
| **B. Cut over after the shell moves to `mako-ipc`** | Migrate the shell and its IPC first, then port the calculator to `mako-ipc` and the new appearance path before cutover. | Cleaner end state, but couples calculator cutover to the larger shell migration and delays production use. |

Path A should only be taken with an explicit parity sign-off; otherwise B is the safer scoped route.

## Staged plan when B6 is picked up

### B6a — Freeze the cutover contract (no monorepo edits)

- Choose path A or B and record it.
- Turn the parity list into a checked, testable matrix with owners.
- Define the preference/history migration (read `calculator.json` and `calculator-history.json`, preserve or explicitly reset) and rollback.
- Design any required SDK platform surface: single-instance lock, pipe transport and an external appearance/theme injection path.

### B6b — SDK/platform prerequisites (in `mako-sdk`)

- Create `mako-ipc` (protocol only, per the B5 decision) and the transport adapter.
- Add the minimal host/session capability the calculator needs to receive `Focus`, `OpenExpression`, `SetMode` and `AppearanceChanged` equivalents without violating the app's no-OS-dependency rule.
- Add tests that do not open real windows or steal focus.

### B6c — Calculator parity (in this repository, with the old calculator still production)

- Add single-instance/focus and IPC message handling.
- Add the shell appearance mapping and live theme/quality/locale/reduced-motion updates.
- Add preference and history persistence plus migration from the production files; preserve window position if it is kept.
- Implement or explicitly descope RPN, converter and formatting options.
- Add the executable icon, release workflow and artifact; bump/define the calculator version and pin a released SDK tag.
- Verify Windows 10 and Windows 11 runtime, idle CPU/RAM, keyboard, pointer and theme flows.

### B6d — Mako integration and rollback rehearsal (requires unfreezing `mako`)

- Point the release pipeline at the v2 artifact while keeping the `mako-calculator.exe` name and installer path.
- Update the launcher, pipe listener and appearance notification contract if path B changes them.
- Remove or deprecate the old calculator implementation and its tests/build entries once parity is accepted.
- Rehearse rollback from the previous release bundle and confirm preferences/history remain readable.

## Files the eventual cutover must touch in the monorepo

| Path (today at `bd5419d`) | Role today | Cutover effect |
| --- | --- | --- |
| `scripts/package-release.ps1` | Builds `calculator-bin` (line 49) and packages `mako-calculator.exe` (line 64) | Source/build changes from old crate to the v2 artifact; keep the filename and checksum steps |
| `installer/mako.iss` | Installs `mako-calculator.exe` (line 56, 84) and creates the Mako Calculator shortcut | Path/name can stay; validate icon, uninstall/upgrade and rollback behaviour |
| `.github/workflows/ci.yml` | Builds `calculator-bin` and runs its snapshot test path | Replace/remove old-calculator jobs once the old crate is retired |
| `shell/platform-windows/src/tracker.rs` | `spawn_open_calculator` launches `mako-calculator.exe` and sends `CalculatorMessage`; `spawn_notify_calculator` sends appearance changes | Must match the new app's IPC/appearance contract, or be rewritten for `mako-ipc` |
| `shell/platform-windows/src/finder_ipc.rs` | Listens on the calculator pipe and routes `CalculatorMessage` | Update if the protocol/transport changes |
| `shell/shell-ipc/src/lib.rs` | Defines `CalculatorMode` and `CalculatorMessage` | Retained for path A; retired or adapted for path B / `mako-ipc` |
| `shell/platform-windows/src/installed_apps.rs`, `system_shortcuts.rs` | Identify and launch/register `mako-calculator.exe` | Verify identity, icon and shortcut behaviour against the new binary |
| `shell/calculator-bin/`, `shell/platform-windows/src/calculator/`, `shell/calc-core/` and workspace manifests/lockfile | Old calculator implementation, assets and build entries | Remove or archive after parity and rollback rehearsal |

## GO criteria for the actual cutover

- [ ] Path A/B and the parity matrix are signed off; every must-have is verified and every descope is explicit.
- [ ] Single instance, focus, open-expression/mode, appearance sync and close work against the current Mako shell (or the migrated shell for path B).
- [ ] Preference/history migration is verified from real production files; no data loss; window-position behaviour is decided and tested.
- [ ] Icon, name, shortcut, installer, uninstall/upgrade and the release bundle are validated on clean Windows 10 and Windows 11 machines.
- [ ] The v2 calculator's tests, SDK pin/release tag, reproducible build, checksum and CI are green.
- [ ] Idle RAM/CPU on Windows meets the acceptance budget (and the measured numbers are recorded).
- [ ] The monorepo freeze is lifted with a rollback artifact available; rollback from the new bundle to the previous one is rehearsed.
- [ ] Old calculator code is removed/deprecated only after the above, not in the same step as the first production swap.

## Rollback

Keep the previous signed release bundle and old `mako-calculator.exe`; record the packaging/launcher commit to revert; do not destroy `calculator.json`, `calculator-history.json` or other user data during migration; confirm the old app can still read what the new app leaves behind (or restore backups).

## Status

**No cutover was performed.** No monorepo files were changed, no SDK tag was cut, no calculator code was modified and no release was published by this gate. The production calculator remains the old implementation until the prerequisites above are satisfied.
