# AGENTS.md — mako-calculator

Concise, non-negotiable engineering rules for humans and AI agents working on `mako-calculator`.

## Hard Rules (Enforced by `cargo test`)

1. **Max 500 lines per `.rs` file.** Split into focused modules before hitting the limit.
2. **`#![forbid(unsafe_code)]` in 100% of crates.** This app contains zero `unsafe` code.
3. **No direct OS or raw rendering dependencies:** Never add `windows`, `winapi`, `arboard`, `wayland-client`, `wgpu`, `tiny-skia`, `softbuffer`, or `winit` directly to this repo. All UI, layout, windowing, clipboard, and menus go strictly through `mako-sdk`.
4. **One menu (`mako-ui::ContextMenu`):** Never improvise custom context menus, ad-hoc buttons outside the SDK, or manual hit-testing. If a primitive is missing, stop and propose adding it to `mako-sdk`.
5. **No hardcoded user-facing text:** Every visible string comes from this repository's local i18n catalog, enforced by `crates/calc-app/tests/no_loose_text.rs` over both `calc-app` and `calc-core`. `calc-core` may emit canonical operator/control tokens (`AND`, `OR`, `XOR`, `NOR`, `Mod`, `CTL`); the UI localizes them through `localize_prog_expression`/`prog_control` before display. Only IDs, keyboard bindings, shortcuts, single-character symbols, math notation and the documented technical formats are exempt.
6. **RAM & idle budget:** < 20 MB at rest and 0% CPU at idle.
7. **Injected time:** `MakoApp::update` receives `now_unix_s`; `view` reads `ctx.now_unix_s`. Never call the system clock in `calc-core` or `calc-app`; tests inject time via `TestHarness::set_now_unix_s`.

## Workflow Protocol (Anti-Drift & Anti-Hack)

1. **Challenge structural issues:** If you notice broken logic, missing `mako-sdk` primitives, or an emerging workaround, **STOP and tell the user** before editing.
2. **One failing test per requirement (TDD):** For every requested item (e.g., window-resize bug + context-menu bug), write a failing headless `mako-test` for **each item** first.
3. **Mandatory verification before completion:**
   - Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (includes `architecture_rules`).
   - Report a **Requirement → File(s) → Test → Status** matrix proving **every** requested item was satisfied.
