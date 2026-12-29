# Mako Calculator

Official Calculator application for the **Mako** ecosystem and **Phase 0 pilot app** for the v2 architecture (`mako-sdk`).

License: **GNU General Public License v3.0** (`GPL-3.0-only`). See [LICENSE](LICENSE).

> **Production status:** this repository is the v2 pilot. The production Mako calculator is still the monorepo implementation; cutover is **deferred** pending the readiness gate in [docs/cutover.md](docs/cutover.md).

## Pilot Goals

- **Ultra-low RAM:** **< 20 MB** at rest (no GPU context initialized).
- **0% CPU at idle:** Event-driven dirty-rect rendering via `mako-render-cpu`.
- **Portable from Day 1:** Windows 10, Windows 11, and Linux.
- **Live Theme Switching:** Instant switch between **Golden Gate (Liquid Glass)** and **macOS 10 (Aqua)** without restarting.
- **100% Headless Testable:** Every layout, window-resize, and `ContextMenu` requirement verified via `mako-test`.

## Acceptance Evidence

Measured Phase 0 results and reproduction commands are recorded in [docs/acceptance.md](docs/acceptance.md): with SDK **v0.2.0** pinned, the Windows 11 idle WorkingSet was **0.20–0.30 MiB** (peak 16.38 MiB) and the Linux CI (untrimmed) RSS was **10.62–10.64 MiB**, both with **0.000%** measured idle CPU. 37 calculator tests and 46 SDK tests pass, plus 10 visual baselines. B2 adds the injected session clock, the 2 MiB LRU glyph cache, the `no_loose_text` catalog gate over app and core, localized canonical core tokens and hardened dependency/tag rules.

## Planned Layout

| Directory | Safety | Responsibility |
| --- | --- | --- |
| `crates/calc-core` | `#![forbid(unsafe_code)]` | Pure math engine (decimal, scientific, programmer, history); converter, RPN and preference persistence are not yet ported (B6 parity gaps; see [docs/cutover.md](docs/cutover.md)) — zero UI/OS |
| `crates/calc-app` | `#![forbid(unsafe_code)]` | Declarative MVU UI over `mako-sdk` + app-local i18n catalog |
| `assets/` | — | Application icons and static metadata |

## Local Development with `mako-sdk`

Keep `mako-sdk` and `mako-calculator` as sibling directories (`../mako-sdk`), then copy [.cargo/config.toml.example](.cargo/config.toml.example) to `.cargo/config.toml` to develop against local SDK changes in real time.

## Documentation

- [App Architecture](docs/architecture.md)
- [Pilot Specification (MVP)](docs/spec.md)
- [Acceptance Evidence](docs/acceptance.md)
- [Cutover Readiness (B6, deferred)](docs/cutover.md)
- [Engineering & AI Rules](AGENTS.md)
