use calc_app::CalculatorApp;
use calc_core::CalcMode;
use mako_core::{ColorMode, Locale, ThemeId};
use mako_test::TestHarness;
use mako_ui::{Key, Modifiers, PaintCmd};

fn ctrl() -> Modifiers {
    Modifiers {
        ctrl: true,
        ..Modifiers::default()
    }
}

fn tap(h: &mut TestHarness<CalculatorApp>, ch: &str) {
    h.press_key(Key::Character(ch.into()), Modifiers::default());
}

fn key(h: &mut TestHarness<CalculatorApp>, key: Key) {
    h.press_key(key, Modifiers::default());
}

#[test]
fn physical_keyboard_covers_digits_operators_enter_backspace_and_escape() {
    let mut h = TestHarness::new(CalculatorApp::new());

    tap(&mut h, "1");
    tap(&mut h, "2");
    assert_eq!(h.app().display_value(), "12");
    key(&mut h, Key::Backspace);
    assert_eq!(h.app().display_value(), "1");

    tap(&mut h, "+");
    tap(&mut h, "3");
    key(&mut h, Key::Enter);
    assert_eq!(h.app().display_value(), "4");

    tap(&mut h, "*");
    tap(&mut h, "6");
    key(&mut h, Key::Enter);
    assert_eq!(h.app().display_value(), "24");

    tap(&mut h, "/");
    tap(&mut h, "8");
    key(&mut h, Key::Enter);
    assert_eq!(h.app().display_value(), "3");

    tap(&mut h, "-");
    tap(&mut h, "1");
    key(&mut h, Key::Enter);
    assert_eq!(h.app().display_value(), "2");

    tap(&mut h, "^");
    tap(&mut h, "3");
    key(&mut h, Key::Enter);
    assert_eq!(h.app().display_value(), "8");

    key(&mut h, Key::Escape);
    assert_eq!(h.app().display_value(), "0");

    tap(&mut h, "1");
    tap(&mut h, ".");
    tap(&mut h, "5");
    assert_eq!(h.app().display_value(), "1.5");
    tap(&mut h, "+");
    tap(&mut h, "2");
    key(&mut h, Key::Enter);
    assert_eq!(h.app().display_value(), "3.5");

    key(&mut h, Key::Escape);
    tap(&mut h, "5");
    tap(&mut h, "0");
    tap(&mut h, "%");
    assert_eq!(h.app().display_value(), "0.5");

    key(&mut h, Key::Escape);
    tap(&mut h, "2");
    tap(&mut h, "*");
    tap(&mut h, "(");
    tap(&mut h, "3");
    tap(&mut h, "+");
    tap(&mut h, "4");
    tap(&mut h, ")");
    key(&mut h, Key::Enter);
    assert_eq!(h.app().display_value(), "14");
}

#[test]
fn programmer_keyboard_hex_backspace_and_clear_work() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.press_key(Key::Character("3".into()), ctrl());
    assert_eq!(h.app().mode(), CalcMode::Programmer);
    h.click("prog-base-hex");

    tap(&mut h, "f");
    tap(&mut h, "f");
    assert_eq!(h.app().display_value(), "FF");
    key(&mut h, Key::Backspace);
    assert_eq!(h.app().display_value(), "F");
    key(&mut h, Key::Escape);
    assert_eq!(h.app().display_value(), "0");
    h.assert_no_clipped_buttons();
}

#[test]
fn all_theme_color_and_mode_combinations_relayout_without_clipping() {
    let modes = [
        (CalcMode::Basic, "1", "key-0", 232.0_f32),
        (CalcMode::Scientific, "2", "sci-sin", 592.0_f32),
        (CalcMode::Programmer, "3", "prog-base-hex", 516.0_f32),
    ];

    for theme in [ThemeId::GoldenGate, ThemeId::MacOs10] {
        for color in [ColorMode::Dark, ColorMode::Light] {
            let mut h = TestHarness::new(CalculatorApp::new());
            h.set_theme(theme);
            h.set_color_mode(color);
            assert_eq!(h.theme().id, theme);
            assert_eq!(h.theme().mode, color);

            for (mode, shortcut, node, golden_gate_width) in modes {
                h.press_key(Key::Character(shortcut.into()), ctrl());
                assert_eq!(h.app().mode(), mode, "{theme:?}/{color:?}");
                assert_eq!(h.theme().id, theme);
                assert_eq!(h.theme().mode, color);
                assert!(
                    h.has_node(node),
                    "missing node `{node}` for {mode:?} in {theme:?}/{color:?}"
                );
                h.assert_no_clipped_buttons();

                if theme == ThemeId::GoldenGate {
                    assert_eq!(
                        h.window_size().width,
                        golden_gate_width,
                        "Golden Gate {mode:?} width changed"
                    );
                } else {
                    assert!(h.window_size().width > 0.0);
                    assert!(h.window_size().height > 0.0);
                }

                let frame = h.render();
                assert!(
                    !frame.paint_list.commands.is_empty(),
                    "empty frame for {mode:?} in {theme:?}/{color:?}"
                );
            }
        }
    }
}

#[test]
fn history_drawer_keeps_layout_clean_in_both_themes_and_color_modes() {
    for theme in [ThemeId::GoldenGate, ThemeId::MacOs10] {
        for color in [ColorMode::Dark, ColorMode::Light] {
            let mut h = TestHarness::new(CalculatorApp::new());
            h.set_theme(theme);
            h.set_color_mode(color);

            tap(&mut h, "1");
            tap(&mut h, "+");
            tap(&mut h, "2");
            key(&mut h, Key::Enter);

            h.click("btn-history");
            assert!(h.app().history_open(), "{theme:?}/{color:?}");
            assert!(h.has_node("history-item-0"), "{theme:?}/{color:?}");
            assert!(!h.rect("history-sidebar").intersects(h.rect("keypad-grid")));
            h.assert_no_clipped_buttons();
            assert!(!h.render().paint_list.commands.is_empty());
        }
    }
}

#[test]
fn theme_switch_roundtrip_via_canonical_menu_restores_geometry() {
    let mut h = TestHarness::new(CalculatorApp::new());
    let golden_gate_size = h.window_size();

    h.right_click_node("display-value");
    h.click_menu_item("menu-theme-m10");
    assert_eq!(h.theme().id, ThemeId::MacOs10);
    assert!(h.theme().chrome.separate_titlebar);
    let macos10_size = h.window_size();
    assert_ne!(macos10_size, golden_gate_size);
    h.assert_no_clipped_buttons();

    h.right_click_node("display-value");
    h.click_menu_item("menu-theme-gg");
    assert_eq!(h.theme().id, ThemeId::GoldenGate);
    assert!(!h.theme().chrome.separate_titlebar);
    assert_eq!(h.window_size(), golden_gate_size);
    h.assert_no_clipped_buttons();
}

#[test]
fn clock_injection_controls_history_timestamps_and_buckets() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.set_now_unix_s(86_430);

    tap(&mut h, "1");
    tap(&mut h, "+");
    tap(&mut h, "2");
    key(&mut h, Key::Enter);
    h.click("btn-history");

    let today = h.render();
    assert!(
        today
            .paint_list
            .commands
            .iter()
            .any(|c| matches!(c, PaintCmd::Text { text, .. } if text == "Today")),
        "entry stamped from the injected clock must render under Today"
    );

    h.set_now_unix_s(86_430 + 86_400);
    let next_day = h.render();
    assert!(
        !next_day
            .paint_list
            .commands
            .iter()
            .any(|c| matches!(c, PaintCmd::Text { text, .. } if text == "Today"))
    );
    assert!(
        next_day
            .paint_list
            .commands
            .iter()
            .any(|c| matches!(c, PaintCmd::Text { text, .. } if text == "Yesterday")),
        "the same entry must move to Yesterday one day later"
    );
}

#[test]
fn pt_br_error_is_localized_and_never_copies_english() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.set_locale(Locale::PtBr);
    tap(&mut h, "9");
    tap(&mut h, "/");
    tap(&mut h, "0");
    key(&mut h, Key::Enter);

    let frame = h.render();
    assert!(
        frame
            .paint_list
            .commands
            .iter()
            .any(|c| matches!(c, PaintCmd::Text { text, .. } if text == "Erro")),
        "the error state must display the pt-BR catalog label"
    );
    assert_ne!(h.app().display_value(), "Error");

    h.press_key(Key::Character("c".into()), ctrl());
    assert!(
        h.take_commands().is_empty(),
        "copying an error must not leak an English token to the clipboard"
    );
}

#[test]
fn pt_br_control_badge_uses_the_catalog_label() {
    let mut h = TestHarness::new(CalculatorApp::new());
    h.set_locale(Locale::PtBr);
    h.press_key(Key::Character("3".into()), ctrl());
    h.click("prog-base-hex");
    tap(&mut h, "1");
    h.click("prog-char");
    h.click("prog-char");
    let frame = h.render();
    assert!(
        frame
            .paint_list
            .commands
            .iter()
            .any(|c| matches!(c, PaintCmd::Text { text, .. } if text.contains("CTL U+0001"))),
        "control-character badge must use the catalog CTL label"
    );
}

#[test]
fn program_expression_tokens_follow_the_catalog() {
    let mut custom = *calc_app::i18n::strings(Locale::EnUs);
    custom.prog_and = "E";
    custom.prog_mod = "Mód";
    assert_eq!(
        calc_app::i18n::localize_prog_expression("FF AND 0F", &custom),
        "FF E 0F"
    );
    assert_eq!(
        calc_app::i18n::localize_prog_expression("FF Mod 0F", &custom),
        "FF Mód 0F"
    );
    assert_eq!(
        calc_app::i18n::localize_prog_expression("10+5.555", &custom),
        "10+5.555"
    );
}
