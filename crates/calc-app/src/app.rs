use calc_core::{BinaryOp, CalcEngine, CalcMode, ScientificOp};
use mako_core::{ColorMode, Edges, Locale, ThemeId};
use mako_theme::{ButtonRole, SurfaceRole};
use mako_ui::{
    Align, Command, ContextMenu, Element, Justify, Key, KeyEvent, Label, LayoutStyle, MakoApp,
    MenuItem, TextAlign, ViewContext, WindowScaffold,
};

use crate::i18n::strings;
use crate::keypad::build_keypad;

const SIDEBAR_W: f32 = 220.0;
const HEADER_BTN_SIZE: f32 = 28.0;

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
    Evaluate,
    ToggleMode,
    ToggleHistory,
    RecallHistory(usize),
    ClearHistory,
    CopyResult,
    RequestPaste,
    PasteText(String),
    ToggleTheme,
    ToggleColorMode,
}

/// Declarative Mako Calculator application (Phase 0 pilot).
#[derive(Debug, Clone)]
pub struct CalculatorApp {
    engine: CalcEngine,
    mode: CalcMode,
    history_open: bool,
    active_theme: ThemeId,
    active_color_mode: ColorMode,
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
            active_theme: ThemeId::GoldenGate,
            active_color_mode: ColorMode::Dark,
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

    fn build_toolbar(&self, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
        let mode_glyph = match self.mode {
            CalcMode::Basic => "fx",
            CalcMode::Scientific => "123",
        };
        let era_glyph = match ctx.theme_id() {
            ThemeId::GoldenGate => "27",
            ThemeId::MacOs10 => "10",
        };
        Element::hstack(vec![
            Element::button("btn-history", "≡", CalcMessage::ToggleHistory)
                .role(ButtonRole::Toolbar)
                .font_size(14.0)
                .style(
                    LayoutStyle::default()
                        .width(HEADER_BTN_SIZE)
                        .height(HEADER_BTN_SIZE),
                )
                .into_element(),
            Element::button("btn-mode", mode_glyph, CalcMessage::ToggleMode)
                .role(ButtonRole::Toolbar)
                .font_size(11.0)
                .style(
                    LayoutStyle::default()
                        .width(HEADER_BTN_SIZE)
                        .height(HEADER_BTN_SIZE),
                )
                .into_element(),
            Element::button("btn-theme", era_glyph, CalcMessage::ToggleTheme)
                .role(ButtonRole::Toolbar)
                .font_size(11.0)
                .style(
                    LayoutStyle::default()
                        .width(HEADER_BTN_SIZE)
                        .height(HEADER_BTN_SIZE),
                )
                .into_element(),
        ])
        .id("toolbar")
        .style(
            LayoutStyle::default()
                .gap(6.0)
                .align(Align::Center)
                .justify(Justify::End),
        )
        .into_element()
    }

    fn build_history_sidebar(&self, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
        let s = strings(ctx.locale);
        let mut rows = vec![
            Element::hstack(vec![
                Label::new(s.history_title)
                    .id("history-heading")
                    .font_size(13.5)
                    .style(LayoutStyle::default().grow(1.0))
                    .into_element(),
                Element::button(
                    "btn-clear-history",
                    s.clear_history,
                    CalcMessage::ClearHistory,
                )
                .role(ButtonRole::Toolbar)
                .font_size(11.0)
                .style(LayoutStyle::default().height(24.0).min_width(48.0))
                .into_element(),
            ])
            .style(LayoutStyle::default().gap(6.0).align(Align::Center))
            .into_element(),
        ];

        if self.engine.history().is_empty() {
            rows.push(
                Label::new(s.history_empty)
                    .id("history-empty")
                    .font_size(12.0)
                    .secondary()
                    .into_element(),
            );
        } else {
            for (idx, item) in self.engine.history().iter().take(8).enumerate() {
                let label = format!("{} = {}", item.expression, item.result);
                rows.push(
                    Element::button(
                        format!("history-item-{idx}"),
                        label,
                        CalcMessage::RecallHistory(idx),
                    )
                    .role(ButtonRole::Scientific)
                    .font_size(12.0)
                    .style(LayoutStyle::default().height(30.0))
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
            self.engine.display().to_string()
        };
        let pad = if ctx.theme().chrome.show_display_box {
            Edges::xy(10.0, 8.0)
        } else {
            Edges::new(4.0, 4.0, 6.0, 4.0)
        };
        let content = Element::vstack(vec![
            Label::new(self.engine.expression())
                .id("display-expr")
                .font_size(14.0)
                .align(TextAlign::Right)
                .secondary()
                .into_element(),
            Label::new(display_text)
                .id("display-value")
                .font_size(40.0)
                .align(TextAlign::Right)
                .into_element(),
        ])
        .style(LayoutStyle::default().gap(2.0).justify(Justify::End))
        .into_element();

        Element::panel(SurfaceRole::Inset, content)
            .id("display-panel")
            .style(LayoutStyle::default().padding(pad).min_height(78.0))
            .into_element()
    }

    fn build_context_menu(&self, ctx: &ViewContext<'_>) -> ContextMenu<CalcMessage> {
        let s = strings(ctx.locale);
        ContextMenu::new(vec![
            MenuItem::action("menu-copy", s.menu_copy, CalcMessage::CopyResult).shortcut("Ctrl+C"),
            MenuItem::action("menu-paste", s.menu_paste, CalcMessage::RequestPaste)
                .shortcut("Ctrl+V"),
            MenuItem::Separator,
            MenuItem::action("menu-mode", s.menu_toggle_mode, CalcMessage::ToggleMode),
            MenuItem::action(
                "menu-history",
                s.menu_toggle_history,
                CalcMessage::ToggleHistory,
            ),
            MenuItem::Separator,
            MenuItem::action("menu-theme", s.menu_switch_theme, CalcMessage::ToggleTheme),
            MenuItem::action(
                "menu-color-mode",
                s.menu_toggle_color_mode,
                CalcMessage::ToggleColorMode,
            ),
        ])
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
            CalcMessage::Clear => self.engine.clear_all(),
            CalcMessage::ToggleSign => self.engine.toggle_sign(),
            CalcMessage::Percent => self.engine.percent(),
            CalcMessage::BinaryOp(op) => self.engine.set_binary_op(op),
            CalcMessage::Scientific(op) => self.engine.apply_scientific(op),
            CalcMessage::Evaluate => self.engine.evaluate(),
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
            CalcMessage::ToggleTheme => {
                self.active_theme = self.active_theme.toggle();
                return vec![Command::SetTheme(self.active_theme)];
            }
            CalcMessage::ToggleColorMode => {
                self.active_color_mode = self.active_color_mode.toggle();
                return vec![Command::SetColorMode(self.active_color_mode)];
            }
        }
        Vec::new()
    }

    fn view(&self, ctx: &ViewContext<'_>) -> Element<Self::Message> {
        let gap = ctx.theme().chrome.control_gap;
        let keypad = build_keypad(self.mode, self.engine.has_clearable_entry(), ctx);
        let content = Element::vstack(vec![self.build_display(ctx), keypad])
            .id("calc-main")
            .style(LayoutStyle::default().gap(gap))
            .into_element();

        let mut scaffold = WindowScaffold::new(self.title(ctx.locale), content)
            .toolbar(self.build_toolbar(ctx))
            .context_menu(self.build_context_menu(ctx));

        if self.history_open {
            scaffold = scaffold.sidebar(SIDEBAR_W, self.build_history_sidebar(ctx));
        }

        Element::WindowScaffold(scaffold)
    }

    fn on_key(&self, event: KeyEvent) -> Option<Self::Message> {
        if event.modifiers.ctrl || event.modifiers.meta {
            if let Key::Character(ref ch) = event.key {
                match ch.to_ascii_lowercase().as_str() {
                    "c" => return Some(CalcMessage::CopyResult),
                    "v" => return Some(CalcMessage::RequestPaste),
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
