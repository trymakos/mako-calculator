use calc_core::{BinaryOp, CalcEngine, CalcMode};
use mako_theme::ButtonRole;
use mako_ui::{Element, IconKind, LayoutStyle, ViewContext};

use crate::app::CalcMessage;
use crate::i18n::strings;
use crate::sci_keypad::{SCI_GAP, SCI_KEY_H, SCI_KEY_W, build_sci_left_grid};

const BASIC_KEY_SIZE: f32 = 46.0;
const BASIC_GAP: f32 = 8.0;
/// `SCI_GAP (7) + SCI_GROUP_GAP (5) = 12 DIP` between cols 0–5 (sci) and cols 6–9 (basic).
const SCI_SPLIT_GAP: f32 = 12.0;

pub(crate) fn build_keypad(
    mode: CalcMode,
    engine: &CalcEngine,
    ctx: &ViewContext<'_>,
) -> Element<CalcMessage> {
    match mode {
        CalcMode::Basic | CalcMode::Programmer => {
            build_basic_grid(engine, ctx, BASIC_KEY_SIZE, BASIC_KEY_SIZE, BASIC_GAP)
        }
        CalcMode::Scientific => {
            let left = build_sci_left_grid(engine, ctx);
            let right = build_basic_grid(engine, ctx, SCI_KEY_W, SCI_KEY_H, SCI_GAP);
            Element::hstack(vec![left, right])
                .id("keypad-sci-split")
                .style(LayoutStyle::default().gap(SCI_SPLIT_GAP))
                .into_element()
        }
    }
}

fn build_basic_grid(
    engine: &CalcEngine,
    ctx: &ViewContext<'_>,
    key_w: f32,
    key_h: f32,
    gap: f32,
) -> Element<CalcMessage> {
    let s = strings(ctx.locale);
    let clear_lbl = if engine.has_clearable_entry() {
        s.key_clear
    } else {
        s.key_all_clear
    };
    let pending = engine.active_pending_op();
    let circular = (key_w - key_h).abs() < 0.5 && ctx.theme().hints.keypad_button_radius >= 20.0;
    let d_sz = if key_h >= 46.0 { 22.0 } else { 20.0 };

    let keys = vec![
        icon_key(
            "key-bksp",
            IconKind::Backspace,
            ButtonRole::Subtle,
            CalcMessage::Backspace,
            false,
            circular,
        ),
        text_key(
            "key-clear",
            clear_lbl,
            18.0,
            ButtonRole::Subtle,
            CalcMessage::Clear,
            false,
            circular,
        ),
        text_key(
            "key-percent",
            "%",
            19.0,
            ButtonRole::Subtle,
            CalcMessage::Percent,
            false,
            circular,
        ),
        icon_key(
            "key-div",
            IconKind::Divide,
            ButtonRole::Primary,
            CalcMessage::BinaryOp(BinaryOp::Div),
            pending == Some(BinaryOp::Div),
            circular,
        ),
        text_key(
            "key-7",
            "7",
            d_sz,
            ButtonRole::Secondary,
            CalcMessage::Digit('7'),
            false,
            circular,
        ),
        text_key(
            "key-8",
            "8",
            d_sz,
            ButtonRole::Secondary,
            CalcMessage::Digit('8'),
            false,
            circular,
        ),
        text_key(
            "key-9",
            "9",
            d_sz,
            ButtonRole::Secondary,
            CalcMessage::Digit('9'),
            false,
            circular,
        ),
        icon_key(
            "key-mul",
            IconKind::Multiply,
            ButtonRole::Primary,
            CalcMessage::BinaryOp(BinaryOp::Mul),
            pending == Some(BinaryOp::Mul),
            circular,
        ),
        text_key(
            "key-4",
            "4",
            d_sz,
            ButtonRole::Secondary,
            CalcMessage::Digit('4'),
            false,
            circular,
        ),
        text_key(
            "key-5",
            "5",
            d_sz,
            ButtonRole::Secondary,
            CalcMessage::Digit('5'),
            false,
            circular,
        ),
        text_key(
            "key-6",
            "6",
            d_sz,
            ButtonRole::Secondary,
            CalcMessage::Digit('6'),
            false,
            circular,
        ),
        icon_key(
            "key-sub",
            IconKind::Minus,
            ButtonRole::Primary,
            CalcMessage::BinaryOp(BinaryOp::Sub),
            pending == Some(BinaryOp::Sub),
            circular,
        ),
        text_key(
            "key-1",
            "1",
            d_sz,
            ButtonRole::Secondary,
            CalcMessage::Digit('1'),
            false,
            circular,
        ),
        text_key(
            "key-2",
            "2",
            d_sz,
            ButtonRole::Secondary,
            CalcMessage::Digit('2'),
            false,
            circular,
        ),
        text_key(
            "key-3",
            "3",
            d_sz,
            ButtonRole::Secondary,
            CalcMessage::Digit('3'),
            false,
            circular,
        ),
        icon_key(
            "key-add",
            IconKind::Plus,
            ButtonRole::Primary,
            CalcMessage::BinaryOp(BinaryOp::Add),
            pending == Some(BinaryOp::Add),
            circular,
        ),
        icon_key(
            "key-sign",
            IconKind::PlusMinus,
            ButtonRole::Secondary,
            CalcMessage::ToggleSign,
            false,
            circular,
        ),
        text_key(
            "key-0",
            "0",
            d_sz,
            ButtonRole::Secondary,
            CalcMessage::Digit('0'),
            false,
            circular,
        ),
        text_key(
            "key-dot",
            s.decimal_key,
            24.0,
            ButtonRole::Secondary,
            CalcMessage::Decimal,
            false,
            circular,
        ),
        icon_key(
            "key-eq",
            IconKind::Equals,
            ButtonRole::Primary,
            CalcMessage::Evaluate,
            false,
            circular,
        ),
    ];

    Element::grid(4, key_w, key_h, keys)
        .id("keypad-grid")
        .gap(gap)
        .into_element()
}

fn text_key(
    id: &str,
    label: &str,
    font_size: f32,
    role: ButtonRole,
    msg: CalcMessage,
    selected: bool,
    circular: bool,
) -> Element<CalcMessage> {
    let mut btn = Element::button(id, label, msg)
        .role(role)
        .keypad()
        .selected(selected)
        .font_size(font_size);
    if circular {
        btn = btn.circular();
    }
    btn.into_element()
}

fn icon_key(
    id: &str,
    icon: IconKind,
    role: ButtonRole,
    msg: CalcMessage,
    selected: bool,
    circular: bool,
) -> Element<CalcMessage> {
    let mut btn = Element::button(id, "", msg)
        .icon(icon)
        .role(role)
        .keypad()
        .selected(selected);
    if circular {
        btn = btn.circular();
    }
    btn.into_element()
}
