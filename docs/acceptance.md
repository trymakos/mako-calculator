# Phase 0 Acceptance Evidence — 2026-12-29

This file records what was actually run for the Phase 0 acceptance blocks B1 and B2. It is evidence, not a target list; the requirements live in [spec.md](spec.md).

## Environment and build

| Item | Value |
| --- | --- |
| SDK | `v0.2.0` tag → commit `382a2ab` |
| Calculator | `main` at `3ae4856` (verified code commit; docs/measurement-script update follows; SDK pinned to `v0.2.0`) |
| OS | Microsoft Windows NT 10.0.26200.0 (Windows 11), x64 |
| Logical processors | 16 |
| Build | `cargo build --release -p calc-app`; SDK source fetched from tag `v0.2.0` (local mirror before publication) |
| Binary | 1,395,712 bytes; SHA-256 `8d77e1f3bbc9e39caaedf844414a2746fc903a75e38027628a445c5914158b37` |

## B2 contract gates

- **Clock:** `MakoApp::update` receives `now_unix_s`; both `ViewContext` sites and the calculator's history rendering use it. `calc-core` no longer reads the system clock and takes timestamps explicitly. Tests: SDK `injected_clock_reaches_update_and_view_and_follows_session_changes`; calculator `clock_injection_controls_history_timestamps_and_buckets` (Today → Yesterday one day later).
- **Glyph cache:** `mako-render-cpu` keeps a 2 MiB bitmap budget with LRU eviction. Before the change, the test reproduced **2,104,661 bytes** cached (`D@140`, over budget); after it, the real-glyph budget test and the synthetic LRU/refresh test pass, and `release_idle` resets the byte count to 0.
- **Text ownership:** `calc-app/tests/no_loose_text.rs` scans both `calc-app` and `calc-core` and fails on loose words. It reported 21 hardcoded labels (for example `2nd`, `mc`, `HEX`, `AND`) before they moved into the local EN/PT catalog, and then the `"Error"` literal in core. `calc-core` now emits only canonical tokens (`AND`, `OR`, `XOR`, `NOR`, `Mod`, `CTL`), which the UI localizes through `localize_prog_expression`/`prog_control`; copying an error produces no clipboard command. Self-tests cover IDs, shortcuts, single-character symbols, math notation, technical formats, and core-only canonical tokens. The rendered baselines are unchanged.
- **Architecture rules:** `calc-core/tests/architecture_rules.rs` now scans dependency tables and subtable/target headers in every manifest (renamed `package =`, `workspace = true`, `[dependencies.x]`, `[target...dev-dependencies]`/`build-dependencies`), forbids `arboard` in addition to the OS/raw-render list, rejects `../mako-sdk` paths in any manifest, and requires all five SDK dependencies to be pinned by the same `tag =` (no `branch`/`path`). SDK pure-crate roots fail if missing.
- New SDK unit tests: `glyph_cache_stays_within_byte_budget_while_rasterizing`, `glyph_cache_evicts_least_recently_used_under_byte_budget`, `release_idle_resets_glyph_cache_budget`, and `injected_clock_reaches_update_and_view_and_follows_session_changes`.

## Windows idle measurement

Command, after the release build:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\measure.ps1 -Runs 2
```

Method: the script parks the pointer at screen `(2,2)` (and restores it afterwards), starts the release calculator, waits 3.5 s so the 2 s `IdleMemoryPolicy` releases the DIB and font caches, records current/private/peak WorkingSet, samples `TotalProcessorTime` for 10 s, then closes the window via `CloseMainWindow()` and waits up to 5 s.

| Run | WorkingSet after settle | WorkingSet after 10 s sample | Private after settle | Peak WorkingSet | CPU time over 10 s | % of one core | % of 16 cores | Close |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | 0.20 MiB | 0.30 MiB | 3.57 MiB | 16.36 MiB | 0.0000 s | 0.000% | 0.000% | WM_CLOSE, exit 0 |
| 2 | 0.30 MiB | 0.30 MiB | 3.59 MiB | 16.38 MiB | 0.0000 s | 0.000% | 0.000% | WM_CLOSE, exit 0 |
| 3 | 0.30 MiB | 0.30 MiB | 3.57 MiB | 16.36 MiB | 0.0000 s | 0.000% | 0.000% | WM_CLOSE, exit 0 |

**Result: PASS.**

- Idle WorkingSet: **0.20–0.30 MiB** (0.30 MiB after the 10 s sample) — under the `< 20 MB` target and the plan's tighter `< 2 MB` target.
- Peak WorkingSet: **16.38 MiB** — also under 20 MB.
- Idle CPU: **0.0000 s over 10 s = 0.000%** of one core and of all 16 logical processors in all three runs. CPU is measured from .NET `Process.TotalProcessorTime`; this means no measurable CPU time at that resolution, not a proof of mathematical zero.
- All three runs closed cleanly with exit code 0; no forced kill.
- `PrivateMemorySize` (3.57–3.59 MiB) is listed so the very small WorkingSet is not read alone.
- The CPU renderer creates no GPU context; GPU usage was not instrumented.
- Pointer/focus interference matters: before the script parked the pointer, an unparked run over the centered window measured 4.60 MiB and 0.0156 s CPU (hover/focus work), which is not idle. The recorded run used pointer parking; the script restores the pointer position afterwards.

Script negative checks: a fake executable exiting with code 7 produced `RESULT: FAIL` (exit 1); a fake process that refuses to close was killed, reported `forced_close=True`, failed, and left no process; `RUNS=0` and `SAMPLE_SECONDS=0` in `measure.sh` exited 2 before launching anything.

## Automated tests and visual baselines

Commands:

```powershell
cargo test --workspace
cargo test -p calc-app --test visual_snapshots snapshot_baselines_match
```

On 2026-12-29, after B2:

- `mako-sdk` workspace: **46 passed, 0 failed**.
- `mako-calculator` workspace: **37 passed, 0 failed, 1 ignored** (the ignored test is the offline PNG audit; both visual assertion tests ran and passed).
- Calculator test breakdown: acceptance matrix 9, visual snapshot tests 2 (+1 ignored audit), `no_loose_text` 3, architecture rules 6, `headless_pilot` 10, calc-core engine 4 + programmer 3.
- New acceptance test list (`crates/calc-app/tests/acceptance_matrix.rs`, 9 passed):
  - `physical_keyboard_covers_digits_operators_enter_backspace_and_escape`
  - `programmer_keyboard_hex_backspace_and_clear_work`
  - `all_theme_color_and_mode_combinations_relayout_without_clipping`
  - `history_drawer_keeps_layout_clean_in_both_themes_and_color_modes`
  - `theme_switch_roundtrip_via_canonical_menu_restores_geometry`
  - `clock_injection_controls_history_timestamps_and_buckets`
  - `pt_br_error_is_localized_and_never_copies_english`
  - `pt_br_control_badge_uses_the_catalog_label`
  - `program_expression_tokens_follow_the_catalog`
- Existing `headless_pilot` suite: 10 passed, including `idle_frame_emits_zero_dirty_rects` and Ctrl+C / Ctrl+V.
- Visual baselines: the same 10 committed PNGs under `crates/calc-app/tests/snapshots/`, **685,056 bytes total**, remain byte-identical after B2.
  - `snapshot_baselines_match` renders all 10 scenes and compares bytes with the committed files.
  - A one-pixel change in `07_basic_dark_2x.png` made the test fail, naming that file; restoring it made the test pass again (B1).
  - `history_fixture_is_stable_around_utc_midnight` pins the fixture's `Today` / `Last7Days` buckets at `now=86430` and `now=172799`.
  - `mako-test` writes zlib-compressed PNGs; `png_output_is_compressed_and_roundtrips` decodes the IDAT and verifies the RGBA scanlines. The compressed audit is pixel-identical to the earlier uncompressed output (31,896,610 → 685,056 bytes).
  - Baseline test runs on Windows; it is marked ignored on non-Windows until a Linux baseline is generated.

## Linux measurement (CI)

The `measure-linux` job in `.github/workflows/ci.yml` builds the release on `ubuntu-latest` and runs:

```bash
xvfb-run -a bash scripts/measure.sh
```

The final B2 code run, [calculator CI run 52472750550](https://github.com/trymakos/mako-calculator/actions/runs/52472750550), passed all jobs (`check` on Windows and Ubuntu, `measure-linux`):

| Item | Value |
| --- | --- |
| OS | Linux 7.0.0-1024-azure x86_64 |
| Logical processors | 4 |
| Build | release profile, `cargo build --release -p calc-app` |
| Binary | 3,342,696 bytes; SHA-256 `52c7b6607075c2ca09b6a8367496607f4b878b439467a1c47736b1b44638296a` |
| Run | 2 runs, 3.5 s settle, 10 s CPU sample, under `xvfb-run` |

| Run | WorkingSet (VmRSS) after settle | after 10 s sample | RSS anon | Peak | CPU time over 10 s | % of one core | % of 4 cores | Exit |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | 10.64 MiB | 10.64 MiB | 3.62 MiB | 10.64 MiB | 0.0000 s | 0.000% | 0.000% | SIGTERM, 143 |
| 2 | 10.62 MiB | 10.62 MiB | 3.62 MiB | 10.62 MiB | 0.0000 s | 0.000% | 0.000% | SIGTERM, 143 |

**Result: PASS** against the `< 20 MB` target: idle RSS **10.62–10.64 MiB**, peak 10.64 MiB, idle CPU 0.0000 s over 10 s (0.000%), no forced kill. The SDK CI run [52469648331](https://github.com/trymakos/mako-sdk/actions/runs/52469648331) passed too.

Linux methodology caveats: the current Linux host does not implement the Windows 2 s idle trim, so `scripts/measure.sh` waits 3.5 s and measures the untrimmed idle app; Linux RSS is therefore not directly comparable to the trimmed Windows WorkingSet. The script closes the app with SIGTERM. Under Xvfb (no window manager) the app has no close-request path, so exit status 143 (terminated by SIGTERM) is the documented accepted termination; exit 0 is also accepted. Any other exit status, or needing SIGKILL, fails the run.

## Pin and clean-clone verification

- SDK tag: `v0.2.0` on commit `382a2ab` (annotated), published.
- Calculator `Cargo.toml`: all five SDK dependencies use `tag = "v0.2.0"`; `.cargo/config.toml.example` includes `mako-glass`.
- `Cargo.lock`: all seven `mako-*` crates record `git+https://github.com/trymakos/mako-sdk.git?tag=v0.2.0#382a2abc084eba2b75c5cf9974eed9e4912d90ec`; no path sources.
- Local `[patch]` caveat: Cargo resolves the git ref before applying `[patch]`, so local development with `[patch]` requires the pinned tag to exist on the remote. With a local-only tag, Cargo tries GitHub and fails with `failed to find tag v0.2.0`.
- Pre-publication checks: with `.cargo/config.toml` moved aside and the tag fetched from a bare local mirror of the SDK, `cargo test --workspace` passed. After publication a GitHub clean clone passed 33 tests at the initial B2 commit `32a55bd`; after the review fixes below, the verified code commit is `3ae4856`.
- **Published and verified on GitHub:** `mako-sdk` `main` is at `382a2ab` and tag `v0.2.0` is on the remote. A fresh clone of `mako-calculator` `main` at `3ae4856` from GitHub, outside the repository tree and without `.cargo/config.toml`, ran `cargo test --workspace`: **37 passed, 0 failed, 1 ignored**, exit 0, and `Cargo.lock` remained on `?tag=v0.2.0#382a2ab…`. CI run 52472750550 passed all jobs; SDK CI run 52469648331 passed. A final docs/measurement-script commit follows (application code unchanged).

## Not covered by this evidence

- Windows 10 (only Windows 11 build 26200 was measured).
- Linux's missing 2 s idle trim (measurement is untrimmed; see caveats above).
- GPU usage (CPU renderer; not instrumented).
- Accessibility and the remaining B0 documentation cleanup (renderer/host/GPU/accesskit claims); B2 covers the clock, cache, text ownership and architecture contracts.
- Visual baselines on non-Windows platforms.
