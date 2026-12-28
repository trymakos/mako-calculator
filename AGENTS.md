# AGENTS.md — mako-calculator

Concise, non-negotiable engineering rules for humans and AI agents working on `mako-calculator`.

## Hard Rules (Enforced by `cargo test`)

1. **Max 500 lines per `.rs` file.** Split into focused modules before hitting the limit.
2. **`#![forbid(unsafe_code)]` in 100% of crates.** This app contains zero `unsafe` code.
3. **No direct OS or raw rendering dependencies:** Never add `windows`, `winapi`, `wayland-client`, `wgpu`, `tiny-skia`, `softbuffer`, or `winit` directly to this repo. All UI, layout, windowing, and menus go strictly through `mako-sdk`.
4. **One menu (`mako-ui::ContextMenu`):** Never improvise custom context menus, ad-hoc buttons outside the SDK, or manual hit-testing. If a primitive is missing, stop and propose adding it to `mako-sdk`.
5. **No hardcoded user-facing text:** Every visible string comes from this repository's local i18n catalog.
6. **RAM & idle budget:** < 20 MB at rest and 0% CPU at idle.

## Workflow Protocol (Anti-Drift & Anti-Hack)

1. **Challenge structural issues:** If you notice broken logic, missing `mako-sdk` primitives, or an emerging workaround, **STOP and tell the user** before editing.
2. **One failing test per requirement (TDD):** For every requested item (e.g., window-resize bug + context-menu bug), write a failing headless `mako-test` for **each item** first.
3. **Mandatory verification before completion:**
   - Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (includes `architecture_rules`).
   - Report a **Requirement → File(s) → Test → Status** matrix proving **every** requested item was satisfied.
