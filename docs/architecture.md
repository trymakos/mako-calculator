# Architecture — mako-calculator

`mako-calculator` strictly follows the Mako v2 layered boundary model:

```text
crates/calc-core   ──► 100% pure domain (no UI, no SDK, no OS)
crates/calc-app    ──► Declarative MVU UI over mako-sdk + local i18n
```

## Boundaries

- **`calc-core`:** Arbitrary-precision decimal arithmetic, PEMDAS evaluation, scientific mode, unit converter, calculation history, and preferences. Compiles and tests in milliseconds with zero graphical dependencies. *(Cleanly ported and split from Mako's original `calc-core`, respecting the 500-line file cap.)*
- **`calc-app`:** Implements `mako_ui::MakoApp`:
  - `State`: wraps `calc-core` state plus ephemeral UI state (sidebar open, active mode).
  - `Message`: semantic intents (`KeyPressed`, `ToggleHistory`, `SwitchMode`, `CopyResult`, `SwitchTheme`).
  - `view(&self, ctx)`: declares responsive layout through `mako-ui` (`WindowScaffold` / `Grid` / `Button` / `ContextMenu`). Expanding into wider modes or opening the history panel derives preferred/minimum window size directly from the layout tree—never from fragile manual math.

## Forbidden Direct Dependencies

This repository must **never** directly depend on:
- `windows`, `windows-sys`, `winapi`
- `wayland-client`, `x11rb`
- `wgpu`, `tiny-skia`, `softbuffer`, `winit` (all access goes through the `mako-sdk` facade)
