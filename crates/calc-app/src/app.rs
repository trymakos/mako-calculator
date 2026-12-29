use calc_core::{
    BinaryOp, CalcEngine, CalcMode, ProgBase, ProgOp, ProgrammerState, ScientificOp,
    format_expression_localized, format_localized,
};
use mako_core::{ColorMode, Edges, Locale, ThemeId};
use mako_theme::{ButtonRole, SurfaceRole};
use mako_ui::{
    Align, Command, Element, IconKind, Justify, Key, KeyEvent, Label, LayoutStyle, MakoApp,
    TextAlign, ViewContext, WindowScaffold,
};

use crate::history_ui::build_history_sidebar;
use crate::i18n::strings;
use crate::keypad::build_keypad;
use crate::menus::{build_context_menu, build_mode_menu};
use crate::programmer_ui::build_programmer_view;

const SIDEBAR_W: f32 = 220.0;
const DISPLAY_SIZES_DIP: [f32; 7] = [48.0, 44.0, 40.0, 36.0, 32.0, 28.0, 26.0];
const DISPLAY_FADE_DIP: f32 = 24.0;

/// Programmer-mode specific intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgMsg {
    Digit(u8),
    AppendFF,
    Append00,
    Backspace,
    Clear,
    SetBase(ProgBase),
    CycleWord,
    ToggleSigned,
    CycleChar,
    ToggleBinary,
    ToggleBit(u8),
    BitwiseNot,
    Negate,
    TwosComp,
    OnesComp,
    ShiftLeft1,
    ShiftRight1,
    RotateLeft,
    RotateRight,
    ByteFlip,
    WordFlip,
    OpenParen,
    CloseParen,
    Op(ProgOp),
    Evaluate,
}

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
    Prog(ProgMsg),
    SetMode(CalcMode),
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

/// Declarative Mako Calculator supporting Basic, Scientific 10×5, Programmer 7×6, and History.
#[derive(Debug, Clone)]
pub struct CalculatorApp {
    engine: CalcEngine,
    prog: ProgrammerState,
    mode: CalcMode,
    history_open: bool,
    selected_history: Option<usize>,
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
            prog: ProgrammerState::new(),
            mode: CalcMode::Basic,
            history_open: false,
            selected_history: None,
        }
    }

    pub fn display_value(&self) -> String {
        match self.mode {
            CalcMode::Programmer => self.prog.format_in_base(self.prog.base, ','),
            CalcMode::Basic | CalcMode::Scientific => self.engine.display().to_string(),
        }
    }

    pub fn mode(&self) -> CalcMode {
        self.mode
    }

    pub fn history_open(&self) -> bool {
        self.history_open
    }

    pub fn programmer(&self) -> &ProgrammerState {
        &self.prog
    }

    pub fn load_history(&mut self, entries: Vec<calc_core::HistoryEntry>) {
        self.engine.set_history(entries);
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
            .opens_menu(build_mode_menu(self.mode, self.history_open, ctx))
            .style(LayoutStyle::default().width(sz).height(sz))
            .into_element()
    }

    fn build_sidebar_header(&self, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
        let sz = ctx.theme().chrome.header_btn_size;
        let empty = self.engine.history().is_empty();
        Element::hstack(vec![
            Element::button("btn-clear-history", "", CalcMessage::ClearHistory)
                .icon(IconKind::Trash)
                .role(ButtonRole::Toolbar)
                .circular()
                .disabled(empty)
                .style(LayoutStyle::default().width(sz).height(sz))
                .into_element(),
            Element::button("btn-history", "", CalcMessage::ToggleHistory)
                .icon(IconKind::Sidebar)
                .role(ButtonRole::Toolbar)
                .circular()
                .style(LayoutStyle::default().width(sz).height(sz))
                .into_element(),
        ])
        .id("sidebar-header")
        .style(LayoutStyle::default().gap(6.0).align(Align::Center))
        .into_element()
    }

    fn build_display(&self, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
        let s = strings(ctx.locale);
        let display_text = if self.engine.is_error() {
            s.error_label.to_string()
        } else {
            format_localized(self.engine.display(), s.decimal_sep, s.thousands_sep)
        };
        let expr_text =
            format_expression_localized(self.engine.expression(), s.decimal_sep, s.thousands_sep);
        let boxed = ctx.theme().chrome.show_display_box;
        let pad = if boxed {
            Edges::xy(10.0, 6.0)
        } else {
            Edges::xy(4.0, 0.0)
        };
        let content = Element::vstack(vec![
            Label::new(expr_text)
                .id("display-expr")
                .font_size(15.0)
                .align(TextAlign::Right)
                .secondary()
                .ellipsis()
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

    fn update_prog(&mut self, msg: ProgMsg, now_unix_s: i64) {
        match msg {
            ProgMsg::Digit(d) => self.prog.input_digit(d),
            ProgMsg::AppendFF => self.prog.append_ff(),
            ProgMsg::Append00 => self.prog.append_00(),
            ProgMsg::Backspace => self.prog.backspace(),
            ProgMsg::Clear => self.prog.clear_smart(),
            ProgMsg::SetBase(b) => self.prog.set_base(b),
            ProgMsg::CycleWord => self.prog.cycle_word_size(),
            ProgMsg::ToggleSigned => self.prog.toggle_signed(),
            ProgMsg::CycleChar => self.prog.cycle_char_view(),
            ProgMsg::ToggleBinary => self.prog.toggle_binary(),
            ProgMsg::ToggleBit(b) => self.prog.toggle_bit(b),
            ProgMsg::BitwiseNot => self.prog.bitwise_not(),
            ProgMsg::Negate => self.prog.negate(),
            ProgMsg::TwosComp => self.prog.twos_comp(),
            ProgMsg::OnesComp => self.prog.ones_comp(),
            ProgMsg::ShiftLeft1 => self.prog.shift_left_1(),
            ProgMsg::ShiftRight1 => self.prog.shift_right_1(),
            ProgMsg::RotateLeft => self.prog.rotate_left(),
            ProgMsg::RotateRight => self.prog.rotate_right(),
            ProgMsg::ByteFlip => self.prog.byte_flip(),
            ProgMsg::WordFlip => self.prog.word_flip(),
            ProgMsg::OpenParen => self.prog.open_paren(),
            ProgMsg::CloseParen => self.prog.close_paren(),
            ProgMsg::Op(op) => self.prog.set_op(op),
            ProgMsg::Evaluate => {
                if let Some(entry) = self.prog.evaluate(now_unix_s) {
                    self.engine.push_history(entry);
                    self.selected_history = None;
                }
            }
        }
    }
}

impl MakoApp for CalculatorApp {
    type Message = CalcMessage;

    fn title(&self, locale: Locale) -> String {
        strings(locale).app_title.to_string()
    }

    fn update(&mut self, message: Self::Message, now_unix_s: i64) -> Vec<Command> {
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
            CalcMessage::Evaluate => {
                self.engine.evaluate(now_unix_s);
                self.selected_history = None;
            }
            CalcMessage::Prog(p) => self.update_prog(p, now_unix_s),
            CalcMessage::SetMode(m) => self.mode = m,
            CalcMessage::ToggleHistory => self.history_open = !self.history_open,
            CalcMessage::RecallHistory(idx) => {
                self.selected_history = Some(idx);
                if self.mode == CalcMode::Programmer
                    && let Some(entry) = self.engine.history().get(idx)
                {
                    let res = entry.result.clone();
                    let _ = self.prog.paste_text(&res);
                }
                self.engine.recall_history(idx);
            }
            CalcMessage::ClearHistory => {
                self.engine.clear_history();
                self.selected_history = None;
            }
            CalcMessage::CopyResult => {
                if self.mode != CalcMode::Programmer && self.engine.is_error() {
                    return Vec::new();
                }
                return vec![Command::SetClipboard(self.display_value())];
            }
            CalcMessage::RequestPaste => return vec![Command::RequestPaste],
            CalcMessage::PasteText(text) => match self.mode {
                CalcMode::Programmer => {
                    let _ = self.prog.paste_text(&text);
                }
                CalcMode::Basic | CalcMode::Scientific => {
                    let _ = self.engine.paste_text(&text);
                }
            },
            CalcMessage::SetTheme(id) => return vec![Command::SetTheme(id)],
            CalcMessage::SetColorMode(mode) => return vec![Command::SetColorMode(mode)],
            CalcMessage::NoOp => {}
        }
        Vec::new()
    }

    fn view(&self, ctx: &ViewContext<'_>) -> Element<Self::Message> {
        let content = if self.mode == CalcMode::Programmer {
            build_programmer_view(&self.prog, ctx)
        } else {
            let display_gap = if ctx.theme().chrome.show_display_box {
                8.0
            } else if self.mode == CalcMode::Scientific {
                18.0
            } else {
                4.0
            };
            let keypad = build_keypad(self.mode, &self.engine, ctx);
            Element::vstack(vec![self.build_display(ctx), keypad])
                .id("calc-main")
                .style(LayoutStyle::default().gap(display_gap))
                .into_element()
        };

        let mut scaffold = WindowScaffold::new(self.title(ctx.locale), content)
            .header_left(self.build_header_left(ctx))
            .header_right(self.build_header_right(ctx))
            .sidebar_header(self.build_sidebar_header(ctx))
            .context_menu(build_context_menu(
                self.mode,
                self.history_open,
                !self.engine.history().is_empty(),
                ctx,
            ));

        if self.history_open {
            scaffold = scaffold.sidebar(
                SIDEBAR_W,
                build_history_sidebar(self.engine.history(), self.selected_history, ctx),
            );
        }

        Element::WindowScaffold(scaffold)
    }

    fn on_key(&self, event: KeyEvent) -> Option<Self::Message> {
        if (event.modifiers.ctrl && !event.modifiers.alt) || event.modifiers.meta {
            if let Key::Character(ref ch) = event.key {
                match ch.to_ascii_lowercase().as_str() {
                    "c" => return Some(CalcMessage::CopyResult),
                    "v" => return Some(CalcMessage::RequestPaste),
                    "1" => return Some(CalcMessage::SetMode(CalcMode::Basic)),
                    "2" => return Some(CalcMessage::SetMode(CalcMode::Scientific)),
                    "3" => return Some(CalcMessage::SetMode(CalcMode::Programmer)),
                    "h" => return Some(CalcMessage::ToggleHistory),
                    _ => {}
                }
            }
            return None;
        }
        if self.mode == CalcMode::Programmer {
            return match event.key {
                Key::Enter => Some(CalcMessage::Prog(ProgMsg::Evaluate)),
                Key::Escape => Some(CalcMessage::Prog(ProgMsg::Clear)),
                Key::Backspace => Some(CalcMessage::Prog(ProgMsg::Backspace)),
                Key::Character(ref ch) if ch.len() == 1 => match ch.chars().next()? {
                    c @ '0'..='9' => Some(CalcMessage::Prog(ProgMsg::Digit((c as u8) - b'0'))),
                    c @ 'a'..='f' => Some(CalcMessage::Prog(ProgMsg::Digit(10 + (c as u8) - b'a'))),
                    c @ 'A'..='F' => Some(CalcMessage::Prog(ProgMsg::Digit(10 + (c as u8) - b'A'))),
                    '+' => Some(CalcMessage::Prog(ProgMsg::Op(ProgOp::Add))),
                    '-' => Some(CalcMessage::Prog(ProgMsg::Op(ProgOp::Sub))),
                    '*' => Some(CalcMessage::Prog(ProgMsg::Op(ProgOp::Mul))),
                    '/' => Some(CalcMessage::Prog(ProgMsg::Op(ProgOp::Div))),
                    '%' => Some(CalcMessage::Prog(ProgMsg::Op(ProgOp::Mod))),
                    '&' => Some(CalcMessage::Prog(ProgMsg::Op(ProgOp::And))),
                    '|' => Some(CalcMessage::Prog(ProgMsg::Op(ProgOp::Or))),
                    '^' => Some(CalcMessage::Prog(ProgMsg::Op(ProgOp::Xor))),
                    '~' => Some(CalcMessage::Prog(ProgMsg::BitwiseNot)),
                    '(' => Some(CalcMessage::Prog(ProgMsg::OpenParen)),
                    ')' => Some(CalcMessage::Prog(ProgMsg::CloseParen)),
                    '=' => Some(CalcMessage::Prog(ProgMsg::Evaluate)),
                    _ => None,
                },
                _ => None,
            };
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
