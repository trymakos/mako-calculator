use std::path::PathBuf;

use calc_app::CalculatorApp;
use calc_core::{HistoryEntry, now_unix_seconds};
use mako_core::{Color, ColorMode, Locale, MotionPreference, ThemeId};
use mako_test::TestHarness;
use mako_ui::{Key, Modifiers, TrafficButton};

fn snapshot_dir() -> PathBuf {
    std::env::var_os("MAKO_CALC_SNAPSHOT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("mako-calc-snapshots"))
}

fn realistic_history() -> Vec<HistoryEntry> {
    let now = now_unix_seconds();
    let three_days_ago = now.saturating_sub(3 * 86_400);
    vec![
        HistoryEntry {
            expression: "99".into(),
            result: "99".into(),
            timestamp_unix_s: now.saturating_sub(60),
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
    h.set_locale(Locale::PtBr);
    h.set_color_mode(mode);
    h.click("btn-history");
    h.click("history-item-0");
    h
}

#[test]
#[ignore = "Offline PNG visual audit; run with -- --ignored"]
fn render_visual_audit_snapshots() {
    let dir = snapshot_dir();
    let dark_bg = Color::rgb(12, 12, 14);
    let light_bg = Color::rgb(228, 232, 238);

    // 1. History sidebar Dark (1x & 2x) matching user's reference screenshot.
    let mut h_dark = open_history_harness(ColorMode::Dark);
    h_dark
        .write_snapshot_png(1.0, dark_bg, dir.join("01_history_dark_1x.png"))
        .expect("write 01_history_dark_1x.png");
    h_dark
        .write_snapshot_png(2.0, dark_bg, dir.join("02_history_dark_2x.png"))
        .expect("write 02_history_dark_2x.png");

    // 2. Hover over Close traffic light to verify crisp hover glyphs on 3D orbs.
    h_dark.hover_traffic_light(TrafficButton::Close);
    h_dark
        .write_snapshot_png(2.0, dark_bg, dir.join("03_history_hover_orbs_2x.png"))
        .expect("write 03_history_hover_orbs_2x.png");

    // 3. History sidebar Light (2x) to verify frosted milky disabled orb & elevated white toolbar.
    let mut h_light = open_history_harness(ColorMode::Light);
    h_light
        .write_snapshot_png(2.0, light_bg, dir.join("04_history_light_2x.png"))
        .expect("write 04_history_light_2x.png");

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
    h_prog
        .write_snapshot_png(2.0, dark_bg, dir.join("05_programmer_dark_2x.png"))
        .expect("write 05_programmer_dark_2x.png");

    // 5. Programmer mode Light (2x) in DEC mode to verify base-gated disabled hex keys.
    h_prog.set_color_mode(ColorMode::Light);
    h_prog.click("prog-base-dec");
    h_prog
        .write_snapshot_png(2.0, light_bg, dir.join("06_programmer_light_2x.png"))
        .expect("write 06_programmer_light_2x.png");

    // 6. Basic Dark 2x + macOS 10 Light 2x.
    let mut h_basic = TestHarness::new(CalculatorApp::new());
    h_basic.set_locale(Locale::PtBr);
    h_basic
        .write_snapshot_png(2.0, dark_bg, dir.join("07_basic_dark_2x.png"))
        .expect("write 07_basic_dark_2x.png");

    h_basic.set_theme(ThemeId::MacOs10);
    h_basic.set_color_mode(ColorMode::Light);
    h_basic
        .write_snapshot_png(2.0, light_bg, dir.join("08_basic_macos10_light_2x.png"))
        .expect("write 08_basic_macos10_light_2x.png");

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
    h_mid
        .write_snapshot_png(2.0, dark_bg, dir.join("09_mid_sidebar_open_2x.png"))
        .expect("write 09_mid_sidebar_open_2x.png");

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
    h_sci_mid
        .write_snapshot_png(2.0, dark_bg, dir.join("10_mid_sci_morph_and_press_2x.png"))
        .expect("write 10_mid_sci_morph_and_press_2x.png");
}
