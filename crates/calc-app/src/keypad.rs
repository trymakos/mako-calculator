use calc_core::{BinaryOp, CalcMode, ScientificOp};
use mako_theme::ButtonRole;
use mako_ui::{Element, ViewContext};

use crate::app::CalcMessage;
use crate::i18n::strings;

const BASIC_KEY_W: f32 = 46.0;
const BASIC_KEY_H: f32 = 46.0;
const SCI_KEY_W: f32 = 50.0;
const SCI_KEY_H: f32 = 44.0;

type KeySpec<'a> = (&'a str, &'a str, ButtonRole, CalcMessage, u16);

pub(crate) fn build_keypad(
    mode: CalcMode,
    has_clearable: bool,
    ctx: &ViewContext<'_>,
) -> Element<CalcMessage> {
    let s = strings(ctx.locale);
    let clear_lbl = if has_clearable {
        s.key_clear
    } else {
        s.key_all_clear
    };
    let gap = ctx.theme().chrome.control_gap;

    let basic_rows: [[KeySpec<'_>; 4]; 4] = [
        [
            (
                "key-clear",
                clear_lbl,
                ButtonRole::Subtle,
                CalcMessage::Clear,
                1,
            ),
            (
                "key-sign",
                "±",
                ButtonRole::Subtle,
                CalcMessage::ToggleSign,
                1,
            ),
            (
                "key-percent",
                "%",
                ButtonRole::Subtle,
                CalcMessage::Percent,
                1,
            ),
            (
                "key-div",
                "÷",
                ButtonRole::Primary,
                CalcMessage::BinaryOp(BinaryOp::Div),
                1,
            ),
        ],
        [
            (
                "key-7",
                "7",
                ButtonRole::Secondary,
                CalcMessage::Digit('7'),
                1,
            ),
            (
                "key-8",
                "8",
                ButtonRole::Secondary,
                CalcMessage::Digit('8'),
                1,
            ),
            (
                "key-9",
                "9",
                ButtonRole::Secondary,
                CalcMessage::Digit('9'),
                1,
            ),
            (
                "key-mul",
                "×",
                ButtonRole::Primary,
                CalcMessage::BinaryOp(BinaryOp::Mul),
                1,
            ),
        ],
        [
            (
                "key-4",
                "4",
                ButtonRole::Secondary,
                CalcMessage::Digit('4'),
                1,
            ),
            (
                "key-5",
                "5",
                ButtonRole::Secondary,
                CalcMessage::Digit('5'),
                1,
            ),
            (
                "key-6",
                "6",
                ButtonRole::Secondary,
                CalcMessage::Digit('6'),
                1,
            ),
            (
                "key-sub",
                "−",
                ButtonRole::Primary,
                CalcMessage::BinaryOp(BinaryOp::Sub),
                1,
            ),
        ],
        [
            (
                "key-1",
                "1",
                ButtonRole::Secondary,
                CalcMessage::Digit('1'),
                1,
            ),
            (
                "key-2",
                "2",
                ButtonRole::Secondary,
                CalcMessage::Digit('2'),
                1,
            ),
            (
                "key-3",
                "3",
                ButtonRole::Secondary,
                CalcMessage::Digit('3'),
                1,
            ),
            (
                "key-add",
                "+",
                ButtonRole::Primary,
                CalcMessage::BinaryOp(BinaryOp::Add),
                1,
            ),
        ],
    ];

    let sci_rows: [[(&str, &str, CalcMessage); 3]; 5] = [
        [
            ("sci-sin", "sin", CalcMessage::Scientific(ScientificOp::Sin)),
            ("sci-cos", "cos", CalcMessage::Scientific(ScientificOp::Cos)),
            ("sci-tan", "tan", CalcMessage::Scientific(ScientificOp::Tan)),
        ],
        [
            (
                "sci-sqrt",
                "√x",
                CalcMessage::Scientific(ScientificOp::Sqrt),
            ),
            (
                "sci-sq",
                "x²",
                CalcMessage::Scientific(ScientificOp::Square),
            ),
            ("sci-pow", "xʸ", CalcMessage::BinaryOp(BinaryOp::Pow)),
        ],
        [
            ("sci-ln", "ln", CalcMessage::Scientific(ScientificOp::Ln)),
            (
                "sci-log",
                "log",
                CalcMessage::Scientific(ScientificOp::Log10),
            ),
            (
                "sci-inv",
                "1/x",
                CalcMessage::Scientific(ScientificOp::Reciprocal),
            ),
        ],
        [
            ("sci-pi", "π", CalcMessage::Scientific(ScientificOp::Pi)),
            ("sci-e", "e", CalcMessage::Scientific(ScientificOp::Euler)),
            ("sci-abs", "|x|", CalcMessage::Scientific(ScientificOp::Abs)),
        ],
        [
            ("sci-exp", "eˣ", CalcMessage::Scientific(ScientificOp::Exp)),
            ("sci-bksp", "⌫", CalcMessage::Backspace),
            ("sci-copy", "Cp", CalcMessage::CopyResult),
        ],
    ];

    let (columns, key_w, key_h) = match mode {
        CalcMode::Basic => (4, BASIC_KEY_W, BASIC_KEY_H),
        CalcMode::Scientific => (7, SCI_KEY_W, SCI_KEY_H),
    };

    let mut buttons = Vec::with_capacity(columns * 5);
    for (row_idx, row) in basic_rows.into_iter().enumerate() {
        if mode == CalcMode::Scientific {
            for (id, label, msg) in &sci_rows[row_idx] {
                buttons.push(keypad_btn(
                    id,
                    label,
                    ButtonRole::Scientific,
                    msg.clone(),
                    1,
                    13.0,
                ));
            }
        }
        for (id, label, role, msg, span) in row {
            buttons.push(keypad_btn(id, label, role, msg, span, 18.0));
        }
    }

    if mode == CalcMode::Scientific {
        for (id, label, msg) in &sci_rows[4] {
            buttons.push(keypad_btn(
                id,
                label,
                ButtonRole::Scientific,
                msg.clone(),
                1,
                13.0,
            ));
        }
    }
    buttons.push(keypad_btn(
        "key-0",
        "0",
        ButtonRole::Secondary,
        CalcMessage::Digit('0'),
        2,
        18.0,
    ));
    buttons.push(keypad_btn(
        "key-dot",
        ".",
        ButtonRole::Secondary,
        CalcMessage::Decimal,
        1,
        18.0,
    ));
    buttons.push(keypad_btn(
        "key-eq",
        "=",
        ButtonRole::Primary,
        CalcMessage::Evaluate,
        1,
        18.0,
    ));

    Element::grid(columns, key_w, key_h, buttons)
        .id("keypad-grid")
        .gap(gap)
        .into_element()
}

fn keypad_btn(
    id: &str,
    label: &str,
    role: ButtonRole,
    msg: CalcMessage,
    span: u16,
    font_size: f32,
) -> Element<CalcMessage> {
    Element::button(id, label, msg)
        .role(role)
        .keypad()
        .col_span(span)
        .font_size(font_size)
        .into_element()
}
