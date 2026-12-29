use std::path::{Path, PathBuf};

use calc_app::CalculatorApp;
use calc_core::{HistoryBucket, HistoryEntry, bucket_for};
use mako_core::{Color, ColorMode, Locale, MotionPreference, ThemeId};
use mako_test::{TEST_NOW_UNIX_S, TestHarness};
use mako_ui::{Key, Modifiers, TrafficButton};

fn snapshot_dir() -> PathBuf {
    std::env::var_os("MAKO_CALC_SNAPSHOT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("mako-calc-snapshots"))
}

fn baseline_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("snapshots")
}

fn realistic_history() -> Vec<HistoryEntry> {
    realistic_history_at(TEST_NOW_UNIX_S)
}

fn realistic_history_at(now: i64) -> Vec<HistoryEntry> {
    let today_start = now - now.rem_euclid(86_400);
    let three_days_ago = now.saturating_sub(3 * 86_400);
    vec![
        HistoryEntry {
            expression: "99".into(),
            result: "99".into(),
            timestamp_unix_s: today_start,
        },
        HistoryEntry {
            expression: "10 + 5555".into(),
            result: "5565".into(),
            timestamp_unix_s: three_days_ago,
        },
        HistoryEntry {
            expression: "77777777903219023901234567 × 23".into(),
            result: "1.789e24".into(),
            timestamp_unix_s: three_days_ago.saturating_sub(300),
        },
        HistoryEntry {
            expression: "2.4 − 6666666666666666666".into(),
            result: "-6.667e18".into(),
            timestamp_unix_s: three_days_ago.saturating_sub(600),
        },
        HistoryEntry {
            expression: "12 ÷ 5".into(),
            result: "2.4".into(),
            timestamp_unix_s: three_days_ago.saturating_sub(900),
        },
        HistoryEntry {
            expression: "888 + 55".into(),
            result: "943".into(),
            timestamp_unix_s: three_days_ago.saturating_sub(1200),
        },
        HistoryEntry {
            expression: "2048 × 16".into(),
            result: "32768".into(),
            timestamp_unix_s: three_days_ago.saturating_sub(1500),
        },
    ]
}

fn open_history_harness(mode: ColorMode) -> TestHarness<CalculatorApp> {
    let mut app = CalculatorApp::new();
    app.load_history(realistic_history());
    let mut h = TestHarness::new(app);
    h.set_now_unix_s(TEST_NOW_UNIX_S);
    h.set_locale(Locale::PtBr);
    h.set_color_mode(mode);
    h.click("btn-history");
    h.click("history-item-0");
    h
}

fn emit_snapshot(
    h: &mut TestHarness<CalculatorApp>,
    dir: &Path,
    name: &'static str,
    scale: f32,
    backdrop: Color,
    names: &mut Vec<&'static str>,
) {
    h.write_snapshot_png(scale, backdrop, dir.join(name))
        .unwrap_or_else(|err| panic!("write {name}: {err}"));
    names.push(name);
}

fn render_all(dir: &Path) -> Vec<&'static str> {
    let dark_bg = Color::rgb(12, 12, 14);
    let light_bg = Color::rgb(228, 232, 238);
    let mut names = Vec::new();

    // 1. History sidebar Dark (1x & 2x) matching user's reference screenshot.
    let mut h_dark = open_history_harness(ColorMode::Dark);
    emit_snapshot(
        &mut h_dark,
        dir,
        "01_history_dark_1x.png",
        1.0,
        dark_bg,
        &mut names,
    );
    emit_snapshot(
        &mut h_dark,
        dir,
        "02_history_dark_2x.png",
        2.0,
        dark_bg,
        &mut names,
    );

    // 2. Hover over Close traffic light to verify crisp hover glyphs on 3D orbs.
    h_dark.hover_traffic_light(TrafficButton::Close);
    emit_snapshot(
        &mut h_dark,
        dir,
        "03_history_hover_orbs_2x.png",
        2.0,
        dark_bg,
        &mut names,
    );

    // 3. History sidebar Light (2x) to verify frosted milky disabled orb & elevated white toolbar.
    let mut h_light = open_history_harness(ColorMode::Light);
    emit_snapshot(
        &mut h_light,
        dir,
        "04_history_light_2x.png",
        2.0,
        light_bg,
        &mut names,
    );

    // 4. Programmer mode Dark (2x) with HEX active & 64-bit binary grid open.
    let mut h_prog = TestHarness::new(CalculatorApp::new());
    h_prog.set_locale(Locale::PtBr);
    h_prog.press_key(
        Key::Character("3".into()),
        Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
    );
    h_prog.click("prog-base-hex");
    for id in [
        "prog-d", "prog-e", "prog-a", "prog-d", "prog-b", "prog-e", "prog-e", "prog-f",
    ] {
        h_prog.click(id);
    }
    h_prog.click("prog-binary");
    emit_snapshot(
        &mut h_prog,
        dir,
        "05_programmer_dark_2x.png",
        2.0,
        dark_bg,
        &mut names,
    );

    // 5. Programmer mode Light (2x) in DEC mode to verify base-gated disabled hex keys.
    h_prog.set_color_mode(ColorMode::Light);
    h_prog.click("prog-base-dec");
    emit_snapshot(
        &mut h_prog,
        dir,
        "06_programmer_light_2x.png",
        2.0,
        light_bg,
        &mut names,
    );

    // 6. Basic Dark 2x + macOS 10 Light 2x.
    let mut h_basic = TestHarness::new(CalculatorApp::new());
    h_basic.set_locale(Locale::PtBr);
    emit_snapshot(
        &mut h_basic,
        dir,
        "07_basic_dark_2x.png",
        2.0,
        dark_bg,
        &mut names,
    );

    h_basic.set_theme(ThemeId::MacOs10);
    h_basic.set_color_mode(ColorMode::Light);
    emit_snapshot(
        &mut h_basic,
        dir,
        "08_basic_macos10_light_2x.png",
        2.0,
        light_bg,
        &mut names,
    );

    // 7. Mid-motion sidebar opening (Standard motion, ~55% open) to verify zero text squish.
    let mut app_mid = CalculatorApp::new();
    app_mid.load_history(realistic_history());
    let mut h_mid = TestHarness::new(app_mid);
    h_mid.set_locale(Locale::PtBr);
    h_mid.set_motion_preference(MotionPreference::Standard);
    h_mid.click("btn-history");
    for _ in 0..14 {
        h_mid.step_animations(1.0 / 120.0);
    }
    emit_snapshot(
        &mut h_mid,
        dir,
        "09_mid_sidebar_open_2x.png",
        2.0,
        dark_bg,
        &mut names,
    );

    // 8. Mid-motion Basic -> Scientific morph + active button press micro-squish.
    let mut h_sci_mid = TestHarness::new(CalculatorApp::new());
    h_sci_mid.set_locale(Locale::PtBr);
    h_sci_mid.set_motion_preference(MotionPreference::Standard);
    h_sci_mid.press_key(
        Key::Character("2".into()),
        Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
    );
    for _ in 0..14 {
        h_sci_mid.step_animations(1.0 / 120.0);
    }
    h_sci_mid.press_down("key-7");
    for _ in 0..8 {
        h_sci_mid.step_animations(1.0 / 120.0);
    }
    emit_snapshot(
        &mut h_sci_mid,
        dir,
        "10_mid_sci_morph_and_press_2x.png",
        2.0,
        dark_bg,
        &mut names,
    );

    names
}

#[test]
#[ignore = "Offline PNG visual audit; run with -- --ignored"]
fn render_visual_audit_snapshots() {
    let _ = render_all(&snapshot_dir());
}

#[test]
#[cfg_attr(
    not(windows),
    ignore = "Windows visual baselines only; generate Linux baselines on a Linux host before enabling"
)]
fn snapshot_baselines_match() {
    let baseline = baseline_dir();
    let temp = std::env::temp_dir().join(format!(
        "mako-calc-snapshot-baseline-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&temp);
    let names = render_all(&temp);

    if std::env::var_os("MAKO_CALC_SNAPSHOT_UPDATE").is_some() {
        std::fs::create_dir_all(&baseline).expect("create baseline directory");
        for &name in &names {
            std::fs::copy(temp.join(name), baseline.join(name))
                .unwrap_or_else(|err| panic!("copy baseline {name}: {err}"));
        }
        let _ = std::fs::remove_dir_all(&temp);
        eprintln!(
            "updated {} visual baselines in {}",
            names.len(),
            baseline.display()
        );
        return;
    }

    let mut mismatches = Vec::new();
    for &name in &names {
        let rendered = std::fs::read(temp.join(name))
            .unwrap_or_else(|err| panic!("read rendered snapshot {name}: {err}"));
        let committed = std::fs::read(baseline.join(name)).unwrap_or_else(|err| {
            panic!(
                "missing visual baseline {}: {err}. Generate with: MAKO_CALC_SNAPSHOT_UPDATE=1 cargo test -p calc-app --test visual_snapshots snapshot_baselines_match -- --nocapture",
                baseline.join(name).display()
            )
        });
        if rendered != committed {
            mismatches.push(name);
        }
    }

    assert!(
        mismatches.is_empty(),
        "visual snapshot mismatch in {mismatches:?}; rendered PNGs are in {}. To accept an intentional change, rerun with MAKO_CALC_SNAPSHOT_UPDATE=1 cargo test -p calc-app --test visual_snapshots snapshot_baselines_match -- --nocapture",
        temp.display()
    );
    let _ = std::fs::remove_dir_all(&temp);
}

#[test]
fn history_fixture_is_stable_around_utc_midnight() {
    for now in [86_430_i64, 172_799, 1_700_000_000] {
        let history = realistic_history_at(now);
        assert_eq!(
            bucket_for(history[0].timestamp_unix_s, now),
            HistoryBucket::Today,
            "first history entry must stay in Today for now={now}"
        );
        for entry in &history[1..] {
            assert_eq!(
                bucket_for(entry.timestamp_unix_s, now),
                HistoryBucket::Last7Days,
                "remaining entries must stay in Last7Days for now={now}"
            );
        }
    }
}
