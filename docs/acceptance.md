# Phase 0 Acceptance Evidence — 2026-12-29

This file records what was actually run for B1. It is evidence, not a target list; the requirements live in [spec.md](spec.md).

## Environment and build

| Item | Value |
| --- | --- |
| SDK | `v0.1.0` tag → commit `41bc0f5` |
| Calculator | branch `b1-acceptance-release`; SDK pinned to `v0.1.0` |
| OS | Microsoft Windows NT 10.0.26200.0 (Windows 11), x64 |
| Logical processors | 16 |
| Build | `cargo build --release -p calc-app` (release profile; SDK read from the tag commit through the local `.cargo/config.toml` `[patch]`, because publication was pending) |
| Binary | 1,389,568 bytes; SHA-256 `fefaac160592c20bfbf680f6e32fc897a0742b8b9c7e2d37696e93160effe248` |

## Windows idle measurement

Command, after the release build:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\measure.ps1 -Runs 2
```

Method: start the release calculator, wait 3.5 s so the 2 s `IdleMemoryPolicy` releases the DIB and font caches, record current/private/peak WorkingSet, sample `TotalProcessorTime` for 10 s, then close the window via `CloseMainWindow()` and wait up to 5 s.

| Run | WorkingSet after settle | WorkingSet after 10 s sample | Private after settle | Peak WorkingSet | CPU time over 10 s | % of one core | % of 16 cores | Close |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | 0.20 MiB | 0.20 MiB | 3.30 MiB | 14.08 MiB | 0.0000 s | 0.000% | 0.000% | WM_CLOSE, exit 0 |
| 2 | 0.20 MiB | 0.30 MiB | 3.38 MiB | 14.20 MiB | 0.0000 s | 0.000% | 0.000% | WM_CLOSE, exit 0 |

**Result: PASS.**

- Idle WorkingSet: **0.20–0.30 MiB** (average 0.25) — under the `< 20 MB` target and the plan's tighter `< 2 MB` target.
- Peak WorkingSet: **14.20 MiB** — also under 20 MB.
- Idle CPU: **0.0000 s over 10 s = 0.000%** of one core and of all 16 logical processors. CPU is measured from .NET `Process.TotalProcessorTime`; this means no measurable CPU time at that resolution, not a proof of mathematical zero.
- Both runs closed cleanly with exit code 0; no forced kill.
- `PrivateMemorySize` (3.30–3.38 MiB) is listed so the very small WorkingSet is not read alone.
- The CPU renderer creates no GPU context; GPU usage was not instrumented.

Script negative checks: a fake executable exiting with code 7 produced `RESULT: FAIL` (exit 1); a fake process that refuses to close was killed, reported `forced_close=True`, failed, and left no process; `RUNS=0` and `SAMPLE_SECONDS=0` in `measure.sh` exited 2 before launching anything. The table above is from the fixed script.

## Automated tests and visual baselines

Commands:

```powershell
cargo test --workspace
cargo test -p calc-app --test visual_snapshots snapshot_baselines_match
```

On 2026-12-29:

- `mako-sdk` workspace: **41 passed, 0 failed**.
- `mako-calculator` workspace: **28 passed, 0 failed, 1 ignored** (the ignored test is the offline PNG audit; the two visual assertion tests ran and passed).
- New acceptance tests (`crates/calc-app/tests/acceptance_matrix.rs`), 5 passed:
  - `physical_keyboard_covers_digits_operators_enter_backspace_and_escape`
  - `programmer_keyboard_hex_backspace_and_clear_work`
  - `all_theme_color_and_mode_combinations_relayout_without_clipping`
  - `history_drawer_keeps_layout_clean_in_both_themes_and_color_modes`
  - `theme_switch_roundtrip_via_canonical_menu_restores_geometry`
- Existing `headless_pilot` suite: 10 passed, including `idle_frame_emits_zero_dirty_rects` and Ctrl+C / Ctrl+V.
- Visual baselines: 10 committed PNGs under `crates/calc-app/tests/snapshots/`, **685,056 bytes total**.
  - `snapshot_baselines_match` renders all 10 scenes and compares bytes with the committed files.
  - A one-pixel change in `07_basic_dark_2x.png` made the test fail, naming that file; restoring it made the test pass again.
  - `history_fixture_is_stable_around_utc_midnight` pins the fixture's `Today` / `Last7Days` buckets at `now=86430` and `now=172799`, so the baselines do not depend on the first minute after UTC midnight.
  - `mako-test` now writes zlib-compressed PNGs; its `png_output_is_compressed_and_roundtrips` test decompresses the IDAT and verifies it matches the RGBA scanlines.
  - The compressed audit is pixel-identical to the previous uncompressed output (31,896,610 → 685,056 bytes).
  - Baseline test runs on Windows; it is marked ignored on non-Windows until a Linux baseline is generated.

## Linux measurement (CI)

The `measure-linux` job in `.github/workflows/ci.yml` builds the release on `ubuntu-latest` and runs:

```bash
xvfb-run -a bash scripts/measure.sh
```

The first published run, [calculator CI run 52466201063](https://github.com/trymakos/mako-calculator/actions/runs/52466201063), ran `measure-linux` successfully on `ubuntu-latest`:

| Item | Value |
| --- | --- |
| OS | Linux 7.0.0-1024-azure x86_64 |
| Logical processors | 4 |
| Build | release profile, `cargo build --release -p calc-app` |
| Binary | 3,333,560 bytes; SHA-256 `f090ad20ab9307b07697ebf7222f60b7eaa97227eadb706359d35591590ab933` |
| Run | 2 runs, 3.5 s settle, 10 s CPU sample, under `xvfb-run` |

| Run | WorkingSet (VmRSS) after settle | after 10 s sample | RSS anon | Peak | CPU time over 10 s | % of one core | % of 4 cores | Exit |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | 10.56 MiB | 10.56 MiB | 3.62 MiB | 10.56 MiB | 0.0000 s | 0.000% | 0.000% | SIGTERM, 143 |
| 2 | 10.51 MiB | 10.51 MiB | 3.62 MiB | 10.51 MiB | 0.0000 s | 0.000% | 0.000% | SIGTERM, 143 |

**Result: PASS** against the `< 20 MB` target: idle RSS **10.51–10.56 MiB**, peak 10.56 MiB, idle CPU 0.0000 s over 10 s (0.000%), no forced kill.

Linux methodology caveats: the current Linux host does not implement the Windows 2 s idle trim, so `scripts/measure.sh` waits 3.5 s and measures the untrimmed idle app; Linux RSS is therefore not directly comparable to the trimmed Windows WorkingSet. The script closes the app with SIGTERM. Under Xvfb (no window manager) the app has no close-request path, so exit status 143 (terminated by SIGTERM) is the documented accepted termination; exit 0 is also accepted. Any other exit status, or needing SIGKILL, fails the run. The `check` job also passed on both `windows-latest` and `ubuntu-latest` in the same CI run; the SDK CI run [52466191092](https://github.com/trymakos/mako-sdk/actions/runs/52466191092) passed too.

## Pin and clean-clone verification

- SDK tag: `v0.1.0` on commit `41bc0f5` (annotated).
- Calculator `Cargo.toml`: all five SDK dependencies use `tag = "v0.1.0"`; `.cargo/config.toml.example` includes `mako-glass`.
- `Cargo.lock`: all seven `mako-*` crates record `git+https://github.com/trymakos/mako-sdk.git?tag=v0.1.0#41bc0f584f02ffc53763a9a742454e22546545fa`; no path sources.
- Local `[patch]` caveat: Cargo resolves the git ref before applying `[patch]`, so local development with `[patch]` requires the pinned tag to exist on the remote. With a local-only tag, Cargo tries GitHub and fails with `failed to find tag v0.1.0`.
- Pre-publication checks:
  - With `.cargo/config.toml` moved aside and the tag fetched from a bare local mirror of the SDK, `cargo test --workspace` passed (27 passed, 1 ignored, before the rollover test was added) and `Cargo.lock` stayed on the tag sources.
  - A fresh clone placed outside the repository tree (so no parent `.cargo/config.toml` could be found) passed the same suite against the mirror; its `Cargo.lock` also stayed on the tag sources.
- **Published and verified on GitHub:** `mako-sdk` `main` is at `41bc0f5` and tag `v0.1.0` is on the remote. At verification time `mako-calculator` `main` was at `cc35454` (later commits are docs-only acceptance updates). A fresh clone of `mako-calculator` `main` from GitHub, outside the repository tree and without `.cargo/config.toml`, ran `cargo test --workspace`: **28 passed, 0 failed, 1 ignored**, exit 0, and `Cargo.lock` remained on `?tag=v0.1.0#41bc0f5…`.

## Not covered by this evidence

- Windows 10 (only Windows 11 build 26200 was measured).
- Linux's missing 2 s idle trim (measurement is untrimmed; see caveats above).
- GPU usage (CPU renderer; not instrumented).
- Accessibility, i18n/hardcoded-string gates and other B2/Phase 1 items.
- Visual baselines on non-Windows platforms.
