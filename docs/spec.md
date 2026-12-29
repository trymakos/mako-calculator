# Pilot Specification (MVP) — mako-calculator

Objective acceptance criteria to validate **Phase 0** (`mako-sdk` + `mako-calculator`).

## MVP Scope

1. **Basic Mode:** Standard operations (`+`, `−`, `×`, `÷`, `%`, `±`, `.`/`,`, `C`/`AC`, backspace, `=`) via pointer click and physical keyboard.
2. **Scientific Mode:** Clean horizontal expansion with scientific functions; **the window must automatically resize** when toggling modes without clipping buttons or breaking alignment.
3. **Left History Sidebar:** Opening/closing the history drawer smoothly **extends and shrinks the window** without overlapping the keypad.
4. **Canonical Context Menu:** Right-clicking the display or window area opens exclusively `mako_ui::ContextMenu` (Copy, Paste, Switch Mode, Toggle History, Demo Theme Switch).
5. **Live Theme Switching:** Instant switching between **Golden Gate (Liquid Glass)** and **macOS 10 (Aqua)** (Light/Dark), validating token, material, button-shape, and chrome-geometry adaptation.
6. **Local i18n:** Initial `en-US` and `pt-BR` catalogs with zero hardcoded strings in source files, enforced by `crates/calc-app/tests/no_loose_text.rs`.

## Acceptance Criteria (Tests & Performance)

- [x] **Idle RAM (Windows):** Working Set **0.20–0.30 MiB** after the idle policy (peak 14.20 MiB; private 3.30–3.38 MiB) — under the 20 MB target. See [acceptance.md](acceptance.md).
- [x] **Idle RAM (Linux):** RSS **10.51–10.56 MiB** after a 3.5 s settle in CI (Ubuntu/Xvfb, untrimmed; peak 10.56 MiB) — under the 20 MB target. See [acceptance.md](acceptance.md).
- [x] **Idle CPU (Windows):** **0.0000 s over 10 s** (0.000% of one core and of 16 logical processors) at rest — see [acceptance.md](acceptance.md).
- [x] **Idle CPU (Linux):** **0.0000 s over 10 s** (0.000% of one core and of 4 logical processors) in the same CI run.
- [x] **Headless Coverage (`mako-test`):**
  - [x] Enabling Scientific mode expands window width and keeps all buttons inside visible bounds.
  - [x] Opening the left history drawer extends window geometry without layout collisions.
  - [x] Right-click opens `mako_ui::ContextMenu` with working Copy/Paste/Mode actions.
  - [x] Switching themes between *Golden Gate* and *macOS 10* recomputes layout cleanly without overflow or panics.
  - [x] Physical keyboard flows (digits, operators, Enter, Escape, Backspace, Ctrl+C/Ctrl+V) pass 100%.

Exact test names and evidence: [acceptance.md](acceptance.md). Windows 10 runtime measurement is still pending; the Linux run has the untrimmed-idle and SIGTERM-termination caveats recorded there.
