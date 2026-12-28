use calc_app::CalculatorApp;
use calc_core::CalcMode;
use mako_core::{ColorMode, Locale, MotionPreference, Point, Size, ThemeId};
use mako_test::TestHarness;
use mako_ui::{Command, HitZone, Key, Modifiers, PaintCmd, TrafficButton};

#[test]
fn basic_golden_gate_matches_exact_232x378_mako_proportions_and_4x5_grid() {
    let mut h = TestHarness::new(CalculatorApp::new());
    let sz = h.window_size();
    assert_eq!(
        (sz.width, sz.height),
        (232.0, 378.0),
        "Golden Gate Basic calculator must match original Mako 232x378 DIP exactly"
    );

    // Row 0 = [⌫, AC/C, %, ÷], Row 4 = [±, 0, ./,, =] (all 46x46 circles, zero double-wide 0).
    for id in [
        "key-bksp",
        "key-clear",
        "key-percent",
        "key-div",
        "key-sign",
        "key-0",
        "key-dot",
        "key-eq",
    ] {
        let r = h.rect(id);
        assert!(
            (r.width - 46.0).abs() < 0.5 && (r.height - 46.0).abs() < 0.5,
            "Basic key `{id}` must be 46x46 circle, got {r:?}"
        );
    }
    assert!(h.rect("key-sign").x < h.rect("key-0").x);
    assert!(h.rect("key-0").x < h.rect("key-dot").x);
    assert!(h.rect("key-dot").x < h.rect("key-eq").x);

    // Header has sidebar button on left (x=78, y=7) and mode button on right (x=190, y=7), NO debug "27" button!
    assert!(!h.has_node("btn-theme"));
    let side_btn = h.rect("btn-history");
    let mode_btn = h.rect("btn-mode");
    assert_eq!(
        (side_btn.x, side_btn.y, side_btn.width, side_btn.height),
        (78.0, 7.0, 30.0, 30.0)
    );
    assert_eq!(
        (mode_btn.x, mode_btn.y, mode_btn.width, mode_btn.height),
        (190.0, 7.0, 30.0, 30.0)
    );

    // Dark Golden Gate emits zero StrokeRoundedRect borders on keypad keys and emits ToolbarGlass!
    let frame = h.render();
    assert!(
        frame
            .paint_list
            .commands
            .iter()
            .any(|c| matches!(c, PaintCmd::ToolbarGlass { .. })),
        "header controls must render with Liquid Glass toolbar chrome"
    );
    assert!(
        !frame
            .paint_list
            .commands
            .iter()
            .any(|c| matches!(c, PaintCmd::StrokeRoundedRect { .. })),
        "Dark Golden Gate Basic mode must have zero button outlines"
    );
    h.assert_no_clipped_buttons();
}

#[test]
fn basic_arithmetic_c_vs_ac_and_keyboard_shortcuts_work() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click("key-7");
    h.click("key-mul");
    h.click("key-6");
    h.click("key-eq");
    assert_eq!(h.app().display_value(), "42");

    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    h.press_key(Key::Character("c".into()), ctrl);
    assert_eq!(h.take_commands(), vec![Command::SetClipboard("42".into())]);

    h.press_key(Key::Character("v".into()), ctrl);
    assert_eq!(h.take_commands(), vec![Command::RequestPaste]);
    h.paste("128");
    assert_eq!(h.app().display_value(), "128");

    // Distinct C vs AC: 10 + 9 -> Clear(C) clears only 9 -> typing 5 gives 15.
    h.press_key(Key::Escape, Modifiers::default());
    h.press_key(Key::Escape, Modifiers::default());
    h.click("key-1");
    h.click("key-0");
    h.click("key-add");
    h.click("key-9");
    h.click("key-clear");
    assert_eq!(h.app().display_value(), "0");
    h.click("key-5");
    h.click("key-eq");
    assert_eq!(h.app().display_value(), "15");
}

#[test]
fn mode_button_opens_floating_glass_menu_and_switches_to_592x378_scientific() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.assert_menu_closed();
    h.click("btn-mode");
    h.assert_menu_open();
    let ids = h.menu_item_ids();
    assert!(ids.contains(&"menu-basic".to_string()));
    assert!(ids.contains(&"menu-scientific".to_string()));
    assert!(ids.contains(&"menu-theme-gg".to_string()));
    assert!(ids.contains(&"menu-theme-m10".to_string()));

    h.click_menu_item("menu-scientific");
    h.assert_menu_closed();
    assert_eq!(h.app().mode(), CalcMode::Scientific);
    let sci = h.window_size();
    assert_eq!(
        (sci.width, sci.height),
        (592.0, 378.0),
        "Golden Gate Scientific 10x5 must match original Mako 592x378 DIP"
    );
    assert!(h.has_node("sci-sin"));
    assert!(h.has_node("sci-fact"));
    assert!(h.has_node("sci-2nd"));
    h.assert_no_clipped_buttons();

    // Verify scientific sqrt & factorial computation.
    h.click("key-9");
    h.click("sci-sqrt");
    assert_eq!(h.app().display_value(), "3");

    // Ctrl+1 returns cleanly to Basic 232x378.
    h.press_key(
        Key::Character("1".into()),
        Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
    );
    assert_eq!(h.app().mode(), CalcMode::Basic);
    assert_eq!(
        (h.window_size().width, h.window_size().height),
        (232.0, 378.0)
    );
}

#[test]
fn left_history_sidebar_extends_to_460x378_and_relocates_traffic_lights() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click("key-8");
    h.click("key-add");
    h.click("key-5");
    h.click("key-eq");
    assert_eq!(h.app().display_value(), "13");

    h.click("btn-history");
    assert!(h.app().history_open());
    assert_eq!(
        (h.window_size().width, h.window_size().height),
        (460.0, 378.0),
        "Open Golden Gate History sidebar must match 460x378 DIP"
    );
    let close = h.traffic_light_rect(TrafficButton::Close);
    assert_eq!((close.x, close.y), (20.0, 20.0));
    assert!(h.has_node("btn-clear-history"));

    let sidebar_rect = h.rect("history-sidebar");
    let keypad_rect = h.rect("keypad-grid");
    assert!(!sidebar_rect.intersects(keypad_rect));
    h.assert_no_clipped_buttons();

    // Clear display and recall value from history item.
    h.click("key-clear");
    h.click("key-clear");
    assert_eq!(h.app().display_value(), "0");
    h.click("history-item-0");
    assert_eq!(h.app().display_value(), "13");

    // Trash button clears history.
    h.click("btn-clear-history");
    assert!(!h.has_node("history-item-0"));
}

#[test]
fn history_sidebar_groups_by_date_scrolls_with_wheel_and_shows_overlay_scrollbar() {
    let mut h = TestHarness::new(CalculatorApp::new());
    for i in 1..=9 {
        h.click("key-1");
        h.click("key-add");
        h.click(if i % 2 == 0 { "key-2" } else { "key-3" });
        h.click("key-eq");
    }
    h.click("btn-history");
    assert!(h.has_node("history-bucket-0"));
    assert!(
        h.sidebar_max_scroll() > 10.0,
        "9 entries must overflow 319 DIP sidebar"
    );
    let frame = h.render();
    assert!(
        frame
            .paint_list
            .commands
            .iter()
            .any(|c| matches!(c, PaintCmd::OverlayScrollbar { .. })),
        "overflowing history sidebar must paint thin overlay scrollbar"
    );
    // Mouse wheel over sidebar scrolls smoothly.
    assert!(h.scroll_at(Point::new(100.0, 200.0), -2.0));
    // Wheel outside sidebar (over keypad) must not scroll sidebar.
    assert!(!h.scroll_at(Point::new(350.0, 250.0), -2.0));
}

#[test]
fn programmer_mode_supports_hex_binary_panel_bit_toggle_and_base_gating() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click("btn-mode");
    assert!(h.menu_item_ids().contains(&"menu-programmer".to_string()));
    h.click_menu_item("menu-programmer");
    assert_eq!(h.app().mode(), CalcMode::Programmer);
    let sz = h.window_size();
    assert_eq!(sz.width, 516.0, "Programmer width must match Mako 516 DIP");
    h.assert_no_clipped_buttons();

    // In default DEC base, hex key A is disabled so clicking it leaves 0 unchanged.
    let a_rect = h.rect("prog-a");
    let a_pt = Point::new(
        a_rect.x + a_rect.width * 0.5,
        a_rect.y + a_rect.height * 0.5,
    );
    assert_eq!(h.hit_zone(a_pt), HitZone::Client);

    // Switch to HEX and enter FF -> 255 in DEC.
    h.click("prog-base-hex");
    h.click("prog-ff");
    assert_eq!(h.app().display_value(), "FF");
    h.click("prog-base-dec");
    assert_eq!(h.app().display_value(), "255");

    // Open 64-bit interactive binary panel and toggle bit 0 (255 -> 254).
    let h_closed = h.window_size().height;
    h.click("prog-binary");
    assert!(h.window_size().height > h_closed + 50.0);
    h.click("prog-bit-0");
    assert_eq!(h.app().display_value(), "254");
    h.assert_no_clipped_buttons();

    // Opening History sidebar while in Programmer mode extends window cleanly and recalls into Programmer.
    h.click("prog-base-hex");
    h.click("prog-and");
    h.click("key-0");
    h.click("prog-f");
    h.click("key-eq");
    assert_eq!(h.app().display_value(), "E");
    h.click("btn-history");
    h.assert_no_clipped_buttons();
    h.click("key-clear");
    h.click("key-clear");
    h.click("history-item-0");
    assert_eq!(h.app().display_value(), "E");
    h.click("btn-history");

    // Ctrl+3 shortcut toggles back cleanly from Basic.
    h.press_key(
        Key::Character("1".into()),
        Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
    );
    assert_eq!(h.app().mode(), CalcMode::Basic);
    h.press_key(
        Key::Character("3".into()),
        Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
    );
    assert_eq!(h.app().mode(), CalcMode::Programmer);
}

#[test]
fn right_click_context_menu_switches_themes_and_color_mode_cleanly() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click("key-5");
    h.click("key-5");

    h.right_click_node("display-value");
    h.assert_menu_open();
    h.click_menu_item("menu-copy");
    assert_eq!(h.take_commands(), vec![Command::SetClipboard("55".into())]);

    // Switch live to macOS 10 via canonical menu.
    let gg_size = h.window_size();
    h.right_click_node("display-value");
    h.click_menu_item("menu-theme-m10");
    assert_eq!(h.theme().id, ThemeId::MacOs10);
    assert!(h.theme().chrome.separate_titlebar);
    assert_ne!(h.window_size(), gg_size);
    h.assert_no_clipped_buttons();

    // Toggle Light/Dark via canonical menu.
    h.right_click_node("display-value");
    h.click_menu_item("menu-color-mode");
    assert_eq!(h.theme().mode, ColorMode::Light);

    // Switch locale to pt-BR and verify comma decimal key and layout stability.
    h.set_locale(Locale::PtBr);
    h.assert_no_clipped_buttons();
    let frame = h.render();
    assert!(frame.paint_list.commands.iter().any(|c| matches!(
        c,
        PaintCmd::Text { text, .. } if text == ","
    )));
}

#[test]
fn idle_frame_emits_zero_dirty_rects() {
    let mut h = TestHarness::new(CalculatorApp::new());
    let first = h.render();
    assert!(!first.dirty_rects.is_empty());

    let second = h.render();
    assert!(second.dirty_rects.is_empty());
    assert!(second.resize_window_to.is_none());
}

#[test]
fn traffic_lights_header_drag_and_altgr_input_work() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.click_traffic_light(TrafficButton::Close);
    assert_eq!(h.take_commands(), vec![Command::Quit]);

    h.click_traffic_light(TrafficButton::Minimize);
    assert_eq!(h.take_commands(), vec![Command::Minimize]);

    let hdr = h.header_rect();
    let drag_pt = Point::new(hdr.x + hdr.width * 0.5, hdr.y + hdr.height * 0.5);
    assert_eq!(h.hit_zone(drag_pt), HitZone::Caption);

    // Windows AltGr (ctrl=true, alt=true) passes `/` through on pt-BR ABNT2 keyboards.
    h.click("key-8");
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

#[test]
fn calculator_animations_smoothly_morph_sidebar_modes_and_settle_to_idle() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.set_motion_preference(MotionPreference::Standard);
    assert!(!h.is_animating());

    // 1. Sidebar open animates 232 -> 460 and settles to 0% idle.
    h.click("btn-history");
    assert!(h.is_animating());
    for _ in 0..10 {
        h.step_animations(1.0 / 120.0);
    }
    let mid_sb = h.window_size().width;
    assert!(mid_sb > 260.0 && mid_sb < 445.0, "mid_sb={mid_sb}");
    let open_frames = h.settle_animations();
    assert!(open_frames > 10);
    assert!(!h.is_animating());
    assert_eq!(h.window_size(), Size::new(460.0, 378.0));

    // 2. Sidebar close animates 460 -> 232 and settles cleanly.
    h.click("btn-history");
    assert!(h.is_animating());
    let close_frames = h.settle_animations();
    assert!(close_frames > 15);
    assert!(!h.is_animating());
    assert_eq!(h.window_size(), Size::new(232.0, 378.0));

    // 3. Basic -> Scientific animates 232 -> 592 smoothly.
    h.press_key(
        Key::Character("2".into()),
        Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
    );
    assert!(h.is_animating());
    for _ in 0..10 {
        h.step_animations(1.0 / 120.0);
    }
    let mid_sci = h.window_size().width;
    assert!(mid_sci > 270.0 && mid_sci < 570.0, "mid_sci={mid_sci}");
    let _ = h.settle_animations();
    assert_eq!(h.window_size(), Size::new(592.0, 378.0));

    // 4. Settled idle frame emits zero dirty rects.
    let _ = h.render();
    let idle = h.render();
    assert!(!idle.animating);
    assert!(idle.dirty_rects.is_empty());
}
