use calc_core::{BinaryOp, CalcEngine, CalcMode, ScientificOp, format_localized};
use mako_core::{ColorMode, Edges, Locale, ThemeId};
use mako_theme::{ButtonRole, SurfaceRole};
use mako_ui::{
    Align, Command, ContextMenu, Element, FontWeight, IconKind, Justify, Key, KeyEvent, Label,
    LayoutStyle, MakoApp, MenuItem, TextAlign, ViewContext, WindowScaffold,
};

use crate::i18n::strings;
use crate::keypad::build_keypad;

const SIDEBAR_W: f32 = 220.0;
const DISPLAY_SIZES_DIP: [f32; 7] = [48.0, 44.0, 40.0, 36.0, 32.0, 28.0, 26.0];
const DISPLAY_FADE_DIP: f32 = 24.0;

/// Semantic intents dispatched by `CalculatorApp`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcMessage {
    Digit(char),
    Decimal,
    Backspace,
    Clear,
    ToggleSign,
    Percent,
    BinaryOp(BinaryOp),
    Scientific(ScientificOp),
    OpenParen,
    CloseParen,
    MemoryClear,
    MemoryAdd,
    MemorySub,
    MemoryRecall,
    ToggleSecond,
    ToggleAngle,
    Evaluate,
    SetMode(CalcMode),
    ToggleMode,
    ToggleHistory,
    RecallHistory(usize),
    ClearHistory,
    CopyResult,
    RequestPaste,
    PasteText(String),
    SetTheme(ThemeId),
    SetColorMode(ColorMode),
    NoOp,
}

/// Declarative Mako Calculator application matching Mako's exact layout and multi-era themes.
#[derive(Debug, Clone)]
pub struct CalculatorApp {
    engine: CalcEngine,
    mode: CalcMode,
    history_open: bool,
}

impl Default for CalculatorApp {
    fn default() -> Self {
        Self::new()
    }
}

impl CalculatorApp {
    pub fn new() -> Self {
        Self {
            engine: CalcEngine::new(),
            mode: CalcMode::Basic,
            history_open: false,
        }
    }

    pub fn display_value(&self) -> &str {
        self.engine.display()
    }

    pub fn mode(&self) -> CalcMode {
        self.mode
    }

    pub fn history_open(&self) -> bool {
        self.history_open
    }

    fn build_header_left(&self, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
        let sz = ctx.theme().chrome.header_btn_size;
        Element::button("btn-history", "", CalcMessage::ToggleHistory)
            .icon(IconKind::Sidebar)
            .role(ButtonRole::Toolbar)
            .circular()
            .style(LayoutStyle::default().width(sz).height(sz))
            .into_element()
    }

    fn build_header_right(&self, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
        let sz = ctx.theme().chrome.header_btn_size;
        Element::button("btn-mode", "", CalcMessage::NoOp)
            .icon(IconKind::CalculatorMode)
            .role(ButtonRole::Toolbar)
            .circular()
            .opens_menu(self.build_mode_menu(ctx))
            .style(LayoutStyle::default().width(sz).height(sz))
            .into_element()
    }

    fn build_sidebar_header(&self, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
        let sz = ctx.theme().chrome.header_btn_size;
        let mut items = Vec::new();
        if !self.engine.history().is_empty() {
            items.push(
                Element::button("btn-clear-history", "", CalcMessage::ClearHistory)
                    .icon(IconKind::Trash)
                    .role(ButtonRole::Toolbar)
                    .circular()
                    .style(LayoutStyle::default().width(sz).height(sz))
                    .into_element(),
            );
        }
        items.push(
            Element::button("btn-history", "", CalcMessage::ToggleHistory)
                .icon(IconKind::Sidebar)
                .role(ButtonRole::Toolbar)
                .circular()
                .style(LayoutStyle::default().width(sz).height(sz))
                .into_element(),
        );
        Element::hstack(items)
            .id("sidebar-header")
            .style(LayoutStyle::default().gap(6.0).align(Align::Center))
            .into_element()
    }

    fn build_history_sidebar(&self, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
        let s = strings(ctx.locale);
        let mut rows = vec![
            Label::new(s.history_title)
                .id("history-heading")
                .font_size(12.5)
                .weight(FontWeight::Semibold)
                .secondary()
                .style(LayoutStyle::default().padding(Edges::xy(4.0, 2.0)))
                .into_element(),
        ];

        if self.engine.history().is_empty() {
            rows.push(
                Label::new(s.history_empty)
                    .id("history-empty")
                    .font_size(12.0)
                    .secondary()
                    .style(LayoutStyle::default().padding(Edges::xy(4.0, 4.0)))
                    .into_element(),
            );
        } else {
            for (idx, item) in self.engine.history().iter().take(7).enumerate() {
                let localized_res = format_localized(&item.result, s.decimal_sep, s.thousands_sep);
                let label = format!("{} = {}", item.expression, localized_res);
                rows.push(
                    Element::button(
                        format!("history-item-{idx}"),
                        label,
                        CalcMessage::RecallHistory(idx),
                    )
                    .role(ButtonRole::Scientific)
                    .font_size(12.5)
                    .style(LayoutStyle::default().height(34.0))
                    .into_element(),
                );
            }
        }

        Element::vstack(rows)
            .id("history-sidebar")
            .style(LayoutStyle::default().gap(6.0))
            .into_element()
    }

    fn build_display(&self, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
        let s = strings(ctx.locale);
        let display_text = if self.engine.is_error() {
            s.error_label.to_string()
        } else {
            format_localized(self.engine.display(), s.decimal_sep, s.thousands_sep)
        };
        let boxed = ctx.theme().chrome.show_display_box;
        let pad = if boxed {
            Edges::xy(10.0, 6.0)
        } else {
            Edges::xy(4.0, 0.0)
        };
        let content = Element::vstack(vec![
            Label::new(self.engine.expression())
                .id("display-expr")
                .font_size(15.0)
                .align(TextAlign::Right)
                .secondary()
                .style(LayoutStyle::default().height(18.0))
                .into_element(),
            Label::new(display_text)
                .id("display-value")
                .font_size(48.0)
                .align(TextAlign::Right)
                .fade_left(DISPLAY_FADE_DIP)
                .quantized_sizes(&DISPLAY_SIZES_DIP)
                .style(LayoutStyle::default().height(42.0))
                .into_element(),
        ])
        .style(LayoutStyle::default().justify(Justify::End))
        .into_element();

        Element::panel(SurfaceRole::Inset, content)
            .id("display-panel")
            .style(LayoutStyle::default().padding(pad))
            .into_element()
    }

    fn build_mode_menu(&self, ctx: &ViewContext<'_>) -> ContextMenu<CalcMessage> {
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
            .checked(self.mode == CalcMode::Basic),
            MenuItem::action(
                "menu-scientific",
                s.mode_scientific,
                CalcMessage::SetMode(CalcMode::Scientific),
            )
            .shortcut("Ctrl+2")
            .checked(self.mode == CalcMode::Scientific),
            MenuItem::Separator,
            MenuItem::action("menu-history", s.menu_history, CalcMessage::ToggleHistory)
                .shortcut("Ctrl+H")
                .checked(self.history_open),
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

    fn build_context_menu(&self, ctx: &ViewContext<'_>) -> ContextMenu<CalcMessage> {
        let s = strings(ctx.locale);
        let color_lbl = match ctx.color_mode() {
            ColorMode::Dark => s.menu_light_mode,
            ColorMode::Light => s.menu_dark_mode,
        };
        let mut items = vec![
            MenuItem::action("menu-copy", s.menu_copy, CalcMessage::CopyResult).shortcut("Ctrl+C"),
            MenuItem::action("menu-paste", s.menu_paste, CalcMessage::RequestPaste)
                .shortcut("Ctrl+V"),
            MenuItem::Separator,
            MenuItem::action(
                "menu-basic",
                s.mode_basic,
                CalcMessage::SetMode(CalcMode::Basic),
            )
            .shortcut("Ctrl+1")
            .checked(self.mode == CalcMode::Basic),
            MenuItem::action(
                "menu-scientific",
                s.mode_scientific,
                CalcMessage::SetMode(CalcMode::Scientific),
            )
            .shortcut("Ctrl+2")
            .checked(self.mode == CalcMode::Scientific),
            MenuItem::action("menu-history", s.menu_history, CalcMessage::ToggleHistory)
                .shortcut("Ctrl+H")
                .checked(self.history_open),
        ];
        if !self.engine.history().is_empty() {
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
}

impl MakoApp for CalculatorApp {
    type Message = CalcMessage;

    fn title(&self, locale: Locale) -> String {
        strings(locale).app_title.to_string()
    }

    fn update(&mut self, message: Self::Message) -> Vec<Command> {
        match message {
            CalcMessage::Digit(d) => self.engine.input_digit(d),
            CalcMessage::Decimal => self.engine.input_decimal(),
            CalcMessage::Backspace => self.engine.backspace(),
            CalcMessage::Clear => self.engine.clear_smart(),
            CalcMessage::ToggleSign => self.engine.toggle_sign(),
            CalcMessage::Percent => self.engine.percent(),
            CalcMessage::BinaryOp(op) => self.engine.set_binary_op(op),
            CalcMessage::Scientific(op) => self.engine.apply_scientific(op),
            CalcMessage::OpenParen => self.engine.open_paren(),
            CalcMessage::CloseParen => self.engine.close_paren(),
            CalcMessage::MemoryClear => self.engine.memory_clear(),
            CalcMessage::MemoryAdd => self.engine.memory_add(),
            CalcMessage::MemorySub => self.engine.memory_sub(),
            CalcMessage::MemoryRecall => self.engine.memory_recall(),
            CalcMessage::ToggleSecond => self.engine.toggle_second(),
            CalcMessage::ToggleAngle => self.engine.toggle_angle(),
            CalcMessage::Evaluate => self.engine.evaluate(),
            CalcMessage::SetMode(m) => self.mode = m,
            CalcMessage::ToggleMode => self.mode = self.mode.toggle(),
            CalcMessage::ToggleHistory => self.history_open = !self.history_open,
            CalcMessage::RecallHistory(idx) => self.engine.recall_history(idx),
            CalcMessage::ClearHistory => self.engine.clear_history(),
            CalcMessage::CopyResult => {
                return vec![Command::SetClipboard(self.engine.display().to_string())];
            }
            CalcMessage::RequestPaste => return vec![Command::RequestPaste],
            CalcMessage::PasteText(text) => {
                let _ = self.engine.paste_text(&text);
            }
            CalcMessage::SetTheme(id) => return vec![Command::SetTheme(id)],
            CalcMessage::SetColorMode(mode) => return vec![Command::SetColorMode(mode)],
            CalcMessage::NoOp => {}
        }
        Vec::new()
    }

    fn view(&self, ctx: &ViewContext<'_>) -> Element<Self::Message> {
        let display_gap = if ctx.theme().chrome.show_display_box {
            8.0
        } else {
            match self.mode {
                CalcMode::Basic => 4.0,
                CalcMode::Scientific => 18.0,
            }
        };
        let keypad = build_keypad(self.mode, &self.engine, ctx);
        let content = Element::vstack(vec![self.build_display(ctx), keypad])
            .id("calc-main")
            .style(LayoutStyle::default().gap(display_gap))
            .into_element();

        let mut scaffold = WindowScaffold::new(self.title(ctx.locale), content)
            .header_left(self.build_header_left(ctx))
            .header_right(self.build_header_right(ctx))
            .sidebar_header(self.build_sidebar_header(ctx))
            .context_menu(self.build_context_menu(ctx));

        if self.history_open {
            scaffold = scaffold.sidebar(SIDEBAR_W, self.build_history_sidebar(ctx));
        }

        Element::WindowScaffold(scaffold)
    }

    fn on_key(&self, event: KeyEvent) -> Option<Self::Message> {
        // Ignore Ctrl+Alt (AltGr on Windows pt-BR ABNT2 keyboards) so printable symbols pass through.
        if (event.modifiers.ctrl && !event.modifiers.alt) || event.modifiers.meta {
            if let Key::Character(ref ch) = event.key {
                match ch.to_ascii_lowercase().as_str() {
                    "c" => return Some(CalcMessage::CopyResult),
                    "v" => return Some(CalcMessage::RequestPaste),
                    "1" => return Some(CalcMessage::SetMode(CalcMode::Basic)),
                    "2" => return Some(CalcMessage::SetMode(CalcMode::Scientific)),
                    "h" => return Some(CalcMessage::ToggleHistory),
                    _ => {}
                }
            }
            return None;
        }
        match event.key {
            Key::Enter => Some(CalcMessage::Evaluate),
            Key::Escape => Some(CalcMessage::Clear),
            Key::Backspace => Some(CalcMessage::Backspace),
            Key::Character(ref ch) if ch.len() == 1 => match ch.chars().next()? {
                d @ '0'..='9' => Some(CalcMessage::Digit(d)),
                '.' | ',' => Some(CalcMessage::Decimal),
                '+' => Some(CalcMessage::BinaryOp(BinaryOp::Add)),
                '-' => Some(CalcMessage::BinaryOp(BinaryOp::Sub)),
                '*' | 'x' | 'X' => Some(CalcMessage::BinaryOp(BinaryOp::Mul)),
                '/' => Some(CalcMessage::BinaryOp(BinaryOp::Div)),
                '^' => Some(CalcMessage::BinaryOp(BinaryOp::Pow)),
                '%' => Some(CalcMessage::Percent),
                '(' => Some(CalcMessage::OpenParen),
                ')' => Some(CalcMessage::CloseParen),
                '=' => Some(CalcMessage::Evaluate),
                _ => None,
            },
            _ => None,
        }
    }

    fn on_paste(&self, text: String) -> Option<Self::Message> {
        Some(CalcMessage::PasteText(text))
    }
}
