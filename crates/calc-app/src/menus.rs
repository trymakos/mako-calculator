use calc_core::CalcMode;
use mako_core::{ColorMode, ThemeId};
use mako_ui::{ContextMenu, MenuItem, ViewContext};

use crate::app::CalcMessage;
use crate::i18n::strings;

pub(crate) fn build_mode_menu(
    mode: CalcMode,
    history_open: bool,
    ctx: &ViewContext<'_>,
) -> ContextMenu<CalcMessage> {
    let s = strings(ctx.locale);
    let color_lbl = match ctx.color_mode() {
        ColorMode::Dark => s.menu_light_mode,
        ColorMode::Light => s.menu_dark_mode,
    };
    ContextMenu::new(vec![
        MenuItem::action(
            "menu-basic",
            s.mode_basic,
            CalcMessage::SetMode(CalcMode::Basic),
        )
        .shortcut("Ctrl+1")
        .checked(mode == CalcMode::Basic),
        MenuItem::action(
            "menu-scientific",
            s.mode_scientific,
            CalcMessage::SetMode(CalcMode::Scientific),
        )
        .shortcut("Ctrl+2")
        .checked(mode == CalcMode::Scientific),
        MenuItem::action(
            "menu-programmer",
            s.mode_programmer,
            CalcMessage::SetMode(CalcMode::Programmer),
        )
        .shortcut("Ctrl+3")
        .checked(mode == CalcMode::Programmer),
        MenuItem::Separator,
        MenuItem::action("menu-history", s.menu_history, CalcMessage::ToggleHistory)
            .shortcut("Ctrl+H")
            .checked(history_open),
        MenuItem::Separator,
        MenuItem::action(
            "menu-theme-gg",
            s.theme_golden_gate,
            CalcMessage::SetTheme(ThemeId::GoldenGate),
        )
        .checked(ctx.theme_id() == ThemeId::GoldenGate),
        MenuItem::action(
            "menu-theme-m10",
            s.theme_macos_10,
            CalcMessage::SetTheme(ThemeId::MacOs10),
        )
        .checked(ctx.theme_id() == ThemeId::MacOs10),
        MenuItem::Separator,
        MenuItem::action(
            "menu-color-mode",
            color_lbl,
            CalcMessage::SetColorMode(ctx.color_mode().toggle()),
        ),
    ])
}

pub(crate) fn build_context_menu(
    mode: CalcMode,
    history_open: bool,
    has_history: bool,
    ctx: &ViewContext<'_>,
) -> ContextMenu<CalcMessage> {
    let s = strings(ctx.locale);
    let color_lbl = match ctx.color_mode() {
        ColorMode::Dark => s.menu_light_mode,
        ColorMode::Light => s.menu_dark_mode,
    };
    let mut items = vec![
        MenuItem::action("menu-copy", s.menu_copy, CalcMessage::CopyResult).shortcut("Ctrl+C"),
        MenuItem::action("menu-paste", s.menu_paste, CalcMessage::RequestPaste).shortcut("Ctrl+V"),
        MenuItem::Separator,
        MenuItem::action(
            "menu-basic",
            s.mode_basic,
            CalcMessage::SetMode(CalcMode::Basic),
        )
        .shortcut("Ctrl+1")
        .checked(mode == CalcMode::Basic),
        MenuItem::action(
            "menu-scientific",
            s.mode_scientific,
            CalcMessage::SetMode(CalcMode::Scientific),
        )
        .shortcut("Ctrl+2")
        .checked(mode == CalcMode::Scientific),
        MenuItem::action(
            "menu-programmer",
            s.mode_programmer,
            CalcMessage::SetMode(CalcMode::Programmer),
        )
        .shortcut("Ctrl+3")
        .checked(mode == CalcMode::Programmer),
        MenuItem::action("menu-history", s.menu_history, CalcMessage::ToggleHistory)
            .shortcut("Ctrl+H")
            .checked(history_open),
    ];
    if has_history {
        items.push(
            MenuItem::action(
                "menu-clear-history",
                s.menu_clear_history,
                CalcMessage::ClearHistory,
            )
            .destructive(true),
        );
    }
    items.extend([
        MenuItem::Separator,
        MenuItem::action(
            "menu-theme-gg",
            s.theme_golden_gate,
            CalcMessage::SetTheme(ThemeId::GoldenGate),
        )
        .checked(ctx.theme_id() == ThemeId::GoldenGate),
        MenuItem::action(
            "menu-theme-m10",
            s.theme_macos_10,
            CalcMessage::SetTheme(ThemeId::MacOs10),
        )
        .checked(ctx.theme_id() == ThemeId::MacOs10),
        MenuItem::action(
            "menu-color-mode",
            color_lbl,
            CalcMessage::SetColorMode(ctx.color_mode().toggle()),
        ),
    ]);
    ContextMenu::new(items)
}
