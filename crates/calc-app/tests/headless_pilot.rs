use calc_app::CalculatorApp;
use calc_core::CalcMode;
use mako_core::{Locale, Point, ThemeId};
use mako_test::TestHarness;
use mako_ui::{Command, HitZone, Key, Modifiers, TrafficButton};

#[test]
fn basic_arithmetic_and_keyboard_shortcuts_work() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click("key-7");
    h.click("key-mul");
    h.click("key-6");
    h.click("key-eq");
    assert_eq!(h.app().display_value(), "42");

    // Ctrl+C copies current display via Command::SetClipboard.
    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    h.press_key(Key::Character("c".into()), ctrl);
    assert_eq!(h.take_commands(), vec![Command::SetClipboard("42".into())]);

    // Ctrl+V requests paste and applying pasted value updates display.
    h.press_key(Key::Character("v".into()), ctrl);
    assert_eq!(h.take_commands(), vec![Command::RequestPaste]);
    h.paste("128");
    assert_eq!(h.app().display_value(), "128");

    // Escape clears to 0.
    h.press_key(Key::Escape, Modifiers::default());
    assert_eq!(h.app().display_value(), "0");
}

#[test]
fn scientific_mode_expands_window_without_clipping_any_button() {
    let mut h = TestHarness::new(CalculatorApp::new());
    let basic_size = h.window_size();
    h.assert_no_clipped_buttons();

    h.click("btn-mode");
    assert_eq!(h.app().mode(), CalcMode::Scientific);
    let sci_size = h.window_size();
    assert!(
        sci_size.width > basic_size.width + 120.0,
        "expected Scientific mode to widen window (basic={basic_size:?}, sci={sci_size:?})"
    );
    assert!(h.has_node("sci-sin"));
    assert!(h.has_node("sci-sqrt"));
    h.assert_no_clipped_buttons();

    // Verify scientific button actually computes correctly.
    h.click("key-9");
    h.click("sci-sqrt");
    assert_eq!(h.app().display_value(), "3");

    // Collapsing back shrinks window cleanly.
    h.click("btn-mode");
    assert_eq!(h.app().mode(), CalcMode::Basic);
    assert!((h.window_size().width - basic_size.width).abs() < 1.0);
    h.assert_no_clipped_buttons();
}

#[test]
fn left_history_sidebar_extends_window_without_overlapping_keypad() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click("key-8");
    h.click("key-add");
    h.click("key-5");
    h.click("key-eq");
    assert_eq!(h.app().display_value(), "13");

    let closed_size = h.window_size();
    h.click("btn-history");
    assert!(h.app().history_open());
    let open_size = h.window_size();
    assert!(
        open_size.width > closed_size.width + 180.0,
        "expected history sidebar to extend window width (closed={closed_size:?}, open={open_size:?})"
    );

    let sidebar_rect = h.rect("history-sidebar");
    let keypad_rect = h.rect("keypad-grid");
    assert!(
        !sidebar_rect.intersects(keypad_rect),
        "history sidebar {sidebar_rect:?} must not overlap keypad {keypad_rect:?}"
    );
    h.assert_no_clipped_buttons();

    // Clear display and recall value from history item.
    h.click("key-clear");
    assert_eq!(h.app().display_value(), "0");
    h.click("history-item-0");
    assert_eq!(h.app().display_value(), "13");
}

#[test]
fn right_click_opens_canonical_mako_ui_context_menu_and_runs_actions() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click("key-5");
    h.click("key-5");
    h.assert_menu_closed();

    h.right_click_node("display-value");
    h.assert_menu_open();
    let ids = h.menu_item_ids();
    assert!(ids.contains(&"menu-copy".to_string()));
    assert!(ids.contains(&"menu-mode".to_string()));
    assert!(ids.contains(&"menu-history".to_string()));
    assert!(ids.contains(&"menu-theme".to_string()));

    // Trigger Copy via canonical ContextMenu.
    h.click_menu_item("menu-copy");
    h.assert_menu_closed();
    assert_eq!(h.take_commands(), vec![Command::SetClipboard("55".into())]);

    // Trigger Scientific Mode via ContextMenu and verify window widens cleanly.
    let w_before = h.window_size().width;
    h.right_click_node("display-value");
    h.click_menu_item("menu-mode");
    assert_eq!(h.app().mode(), CalcMode::Scientific);
    assert!(h.window_size().width > w_before + 120.0);
    h.assert_no_clipped_buttons();
}

#[test]
fn live_theme_switch_between_golden_gate_and_macos10_recomputes_chrome() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click("btn-history");
    let gg_size = h.window_size();
    assert_eq!(h.theme().id, ThemeId::GoldenGate);
    assert!(!h.theme().chrome.separate_titlebar);
    h.assert_no_clipped_buttons();

    // Switch live via toolbar button to macOS 10 (Aqua).
    h.click("btn-theme");
    assert_eq!(h.theme().id, ThemeId::MacOs10);
    assert!(h.theme().chrome.separate_titlebar);
    let m10_size = h.window_size();
    assert_ne!(
        gg_size, m10_size,
        "structural chrome shift should update layout geometry"
    );
    h.assert_no_clipped_buttons();

    // Locale switch keeps layout intact.
    h.set_locale(Locale::PtBr);
    h.assert_no_clipped_buttons();
}

#[test]
fn idle_frame_emits_zero_dirty_rects() {
    let mut h = TestHarness::new(CalculatorApp::new());
    let first = h.render();
    assert!(!first.dirty_rects.is_empty());

    let second = h.render();
    assert!(
        second.dirty_rects.is_empty(),
        "idle frame must emit zero dirty rects"
    );
    assert!(second.resize_window_to.is_none());
}

#[test]
fn basic_golden_gate_matches_mako_compact_proportions() {
    let h = TestHarness::new(CalculatorApp::new());
    let sz = h.window_size();
    assert!(
        sz.width <= 250.0,
        "Golden Gate Basic calculator should match Mako's compact ~232 DIP width, got {}",
        sz.width
    );
    let key7 = h.rect("key-7");
    assert!((key7.width - 46.0).abs() < 0.5 && (key7.height - 46.0).abs() < 0.5);
    h.assert_no_clipped_buttons();
}

#[test]
fn traffic_lights_close_and_minimize_calculator() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click_traffic_light(TrafficButton::Close);
    assert_eq!(h.take_commands(), vec![Command::Quit]);

    h.click_traffic_light(TrafficButton::Minimize);
    assert_eq!(h.take_commands(), vec![Command::Minimize]);
}

#[test]
fn header_empty_space_is_draggable_caption() {
    let h = TestHarness::new(CalculatorApp::new());
    let hdr = h.header_rect();
    let tl_right = h.traffic_light_rect(TrafficButton::Zoom).right();
    let drag_x = tl_right + 12.0;
    let drag_y = hdr.y + hdr.height * 0.5;
    assert_eq!(h.hit_zone(Point::new(drag_x, drag_y)), HitZone::Caption);

    let mode_btn = h.rect("btn-mode");
    assert_eq!(
        h.hit_zone(Point::new(
            mode_btn.x + mode_btn.width * 0.5,
            mode_btn.y + mode_btn.height * 0.5,
        )),
        HitZone::Client
    );
}

#[test]
fn theme_toggle_stays_in_sync_after_external_theme_and_color_mode_change() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.set_theme(ThemeId::MacOs10);
    h.set_color_mode(mako_core::ColorMode::Light);
    assert_eq!(h.theme().id, ThemeId::MacOs10);
    assert_eq!(h.theme().mode, mako_core::ColorMode::Light);

    // First click on btn-theme must immediately switch MacOs10 -> GoldenGate (not no-op!).
    h.click("btn-theme");
    assert_eq!(h.theme().id, ThemeId::GoldenGate);

    // ContextMenu color-mode toggle must immediately switch Light -> Dark.
    h.right_click_node("display-value");
    h.click_menu_item("menu-color-mode");
    assert_eq!(h.theme().mode, mako_core::ColorMode::Dark);
}

#[test]
fn altgr_character_input_works_on_pt_br_keyboards() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click("key-8");
    // Windows AltGr reports ctrl=true AND alt=true simultaneously.
    let altgr = Modifiers {
        ctrl: true,
        alt: true,
        ..Modifiers::default()
    };
    h.press_key(Key::Character("/".into()), altgr);
    h.click("key-2");
    h.click("key-eq");
    assert_eq!(h.app().display_value(), "4");
}
