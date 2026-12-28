# Pilot Specification (MVP) — mako-calculator

Objective acceptance criteria to validate **Phase 0** (`mako-sdk` + `mako-calculator`).

## MVP Scope

1. **Basic Mode:** Standard operations (`+`, `−`, `×`, `÷`, `%`, `±`, `.`/`,`, `C`/`AC`, backspace, `=`) via pointer click and physical keyboard.
2. **Scientific Mode:** Clean horizontal expansion with scientific functions; **the window must automatically resize** when toggling modes without clipping buttons or breaking alignment.
3. **Left History Sidebar:** Opening/closing the history drawer smoothly **extends and shrinks the window** without overlapping the keypad.
4. **Canonical Context Menu:** Right-clicking the display or window area opens exclusively `mako_ui::ContextMenu` (Copy, Paste, Switch Mode, Toggle History, Demo Theme Switch).
5. **Live Theme Switching:** Instant switching between **Golden Gate (Liquid Glass)** and **macOS 10 (Aqua)** (Light/Dark), validating token, material, button-shape, and chrome-geometry adaptation.
6. **Local i18n:** Initial `en-US` and `pt-BR` catalogs with zero hardcoded strings in source files.

## Acceptance Criteria (Tests & Performance)

- [ ] **Idle RAM:** Working Set **< 20 MB** on Windows 10/11 and comparable RSS on Linux.
- [ ] **Idle CPU:** **0%** once interactions/animations settle.
- [ ] **Headless Coverage (`mako-test`):**
  - [ ] Enabling Scientific mode expands window width and keeps all buttons inside visible bounds.
  - [ ] Opening the left history drawer extends window geometry without layout collisions.
  - [ ] Right-click opens `mako_ui::ContextMenu` with working Copy/Paste/Mode actions.
  - [ ] Switching themes between *Golden Gate* and *macOS 10* recomputes layout cleanly without overflow or panics.
  - [ ] Physical keyboard flows (digits, operators, Enter, Escape, Backspace, Ctrl+C/Ctrl+V) pass 100%.
