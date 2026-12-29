# Architecture — mako-calculator

`mako-calculator` strictly follows the Mako v2 layered boundary model:

```text
crates/calc-core   ──► 100% pure domain (no UI, no SDK, no OS)
crates/calc-app    ──► Declarative MVU UI over mako-sdk + local i18n
```

## Boundaries

- **`calc-core`:** Arbitrary-precision decimal arithmetic, PEMDAS evaluation, scientific mode, unit converter, calculation history, and preferences. Compiles and tests in milliseconds with zero graphical dependencies. *(Cleanly ported and split from Mako's original `calc-core`, respecting the 500-line file cap.)* It reads no wall clock: `evaluate(now_unix_s)` and history entries take the timestamp explicitly.
- **`calc-app`:** Implements `mako_ui::MakoApp`:
  - `State`: wraps `calc-core` state plus ephemeral UI state (sidebar open, active mode).
  - `Message`: semantic intents (`KeyPressed`, `ToggleHistory`, `SwitchMode`, `CopyResult`, `SwitchTheme`).
  - `update(&mut self, message, now_unix_s)`: pure transitions; evaluations stamp history with the injected clock.
  - `view(&self, ctx)`: declares responsive layout through `mako-ui` (`WindowScaffold` / `Grid` / `Button` / `ContextMenu`). History buckets use `ctx.now_unix_s`. Expanding into wider modes or opening the history panel derives preferred/minimum window size directly from the layout tree—never from fragile manual math.

## Enforced Contracts

- **Clock:** production uses the session clock (`mako_core::now_unix_seconds` inside `UiSession`); tests inject a fixed value with `TestHarness::set_now_unix_s`. Time reaches the app only through `update(..., now_unix_s)` and `ViewContext::now_unix_s`.
- **Text:** every visible label comes from `src/i18n.rs` (`EN_US`/`PT_BR`). `calc-core` emits only canonical operator/control tokens (`AND`, `OR`, `XOR`, `NOR`, `Mod`, `CTL`); the UI localizes them with `localize_prog_expression`/`prog_control` before display. `crates/calc-app/tests/no_loose_text.rs` scans both crates and fails on loose words. Exempt: IDs, key bindings, shortcuts, single-character symbols, math notation and the documented technical badge formats.
- **Architecture:** `crates/calc-core/tests/architecture_rules.rs` enforces the 500-line cap, `#![forbid(unsafe_code)]`, the forbidden-dependency list (including `arboard`), no `../mako-sdk` path in any manifest, and SDK dependencies pinned by tag.

## Forbidden Direct Dependencies

This repository must **never** directly depend on:
- `windows`, `windows-sys`, `winapi`, `arboard`
- `wayland-client`, `x11rb`
- `wgpu`, `tiny-skia`, `softbuffer`, `winit` (all access goes through the `mako-sdk` facade)
