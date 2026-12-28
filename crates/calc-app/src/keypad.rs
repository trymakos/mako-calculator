use calc_core::{AngleUnit, BinaryOp, CalcEngine, CalcMode, ScientificOp};
use mako_theme::ButtonRole;
use mako_ui::{Element, IconKind, LayoutStyle, ViewContext};

use crate::app::CalcMessage;
use crate::i18n::strings;

const BASIC_KEY_SIZE: f32 = 46.0;
const BASIC_GAP: f32 = 8.0;
const SCI_KEY_W: f32 = 50.0;
const SCI_KEY_H: f32 = 44.0;
const SCI_GAP: f32 = 7.0;
/// `SCI_GAP (7) + SCI_GROUP_GAP (5) = 12 DIP` between cols 0–5 (sci) and cols 6–9 (basic).
const SCI_SPLIT_GAP: f32 = 12.0;

pub(crate) fn build_keypad(
    mode: CalcMode,
    engine: &CalcEngine,
    ctx: &ViewContext<'_>,
) -> Element<CalcMessage> {
    match mode {
        CalcMode::Basic => build_basic_grid(engine, ctx, BASIC_KEY_SIZE, BASIC_KEY_SIZE, BASIC_GAP),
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
        // Row 0: [⌫, AC/C, %, ÷]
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
        // Row 1: [7, 8, 9, ×]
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
        // Row 2: [4, 5, 6, −]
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
        // Row 3: [1, 2, 3, +]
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
        // Row 4: [⁺⁄₋, 0, ,/., =]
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

fn build_sci_left_grid(engine: &CalcEngine, ctx: &ViewContext<'_>) -> Element<CalcMessage> {
    let s = strings(ctx.locale);
    let second = engine.second_layer();
    let angle_lbl = match engine.angle_unit() {
        AngleUnit::Deg => s.label_rad,
        AngleUnit::Rad => s.label_deg,
    };

    let specs: Vec<(&str, &str, CalcMessage, bool)> = vec![
        // Row 0
        ("sci-lparen", "(", CalcMessage::OpenParen, false),
        ("sci-rparen", ")", CalcMessage::CloseParen, false),
        ("sci-mc", "mc", CalcMessage::MemoryClear, false),
        ("sci-mplus", "m+", CalcMessage::MemoryAdd, false),
        ("sci-mminus", "m-", CalcMessage::MemorySub, false),
        (
            "sci-mr",
            "mr",
            CalcMessage::MemoryRecall,
            engine.has_memory(),
        ),
        // Row 1
        ("sci-2nd", "2nd", CalcMessage::ToggleSecond, second),
        (
            "sci-sq",
            "x²",
            CalcMessage::Scientific(ScientificOp::Square),
            false,
        ),
        (
            "sci-cube",
            "x³",
            CalcMessage::Scientific(ScientificOp::Cube),
            false,
        ),
        (
            "sci-pow",
            "xʸ",
            CalcMessage::BinaryOp(BinaryOp::Pow),
            engine.active_pending_op() == Some(BinaryOp::Pow),
        ),
        (
            "sci-exp",
            if second { "yˣ" } else { "eˣ" },
            if second {
                CalcMessage::BinaryOp(BinaryOp::Pow)
            } else {
                CalcMessage::Scientific(ScientificOp::Exp)
            },
            false,
        ),
        (
            "sci-pow10",
            if second { "2ˣ" } else { "10ˣ" },
            CalcMessage::Scientific(if second {
                ScientificOp::Pow2
            } else {
                ScientificOp::Pow10
            }),
            false,
        ),
        // Row 2
        (
            "sci-inv",
            "¹/x",
            CalcMessage::Scientific(ScientificOp::Reciprocal),
            false,
        ),
        (
            "sci-sqrt",
            "²√x",
            CalcMessage::Scientific(ScientificOp::Sqrt),
            false,
        ),
        (
            "sci-cbrt",
            "³√x",
            CalcMessage::Scientific(ScientificOp::Cbrt),
            false,
        ),
        (
            "sci-yroot",
            "ʸ√x",
            CalcMessage::BinaryOp(BinaryOp::YRoot),
            engine.active_pending_op() == Some(BinaryOp::YRoot),
        ),
        (
            "sci-ln",
            if second { "logᵧ" } else { "ln" },
            if second {
                CalcMessage::BinaryOp(BinaryOp::LogY)
            } else {
                CalcMessage::Scientific(ScientificOp::Ln)
            },
            false,
        ),
        (
            "sci-log",
            if second { "log₂" } else { "log₁₀" },
            CalcMessage::Scientific(if second {
                ScientificOp::Log2
            } else {
                ScientificOp::Log10
            }),
            false,
        ),
        // Row 3
        (
            "sci-fact",
            "x!",
            CalcMessage::Scientific(ScientificOp::Factorial),
            false,
        ),
        (
            "sci-sin",
            if second { s.fn_asin } else { s.fn_sin },
            CalcMessage::Scientific(if second {
                ScientificOp::Asin
            } else {
                ScientificOp::Sin
            }),
            false,
        ),
        (
            "sci-cos",
            if second { s.fn_acos } else { s.fn_cos },
            CalcMessage::Scientific(if second {
                ScientificOp::Acos
            } else {
                ScientificOp::Cos
            }),
            false,
        ),
        (
            "sci-tan",
            if second { s.fn_atan } else { s.fn_tan },
            CalcMessage::Scientific(if second {
                ScientificOp::Atan
            } else {
                ScientificOp::Tan
            }),
            false,
        ),
        (
            "sci-e",
            "e",
            CalcMessage::Scientific(ScientificOp::Euler),
            false,
        ),
        (
            "sci-ee",
            "EE",
            CalcMessage::BinaryOp(BinaryOp::Ee),
            engine.active_pending_op() == Some(BinaryOp::Ee),
        ),
        // Row 4
        (
            "sci-rand",
            s.label_rand,
            CalcMessage::Scientific(ScientificOp::Rand),
            false,
        ),
        (
            "sci-sinh",
            if second { s.fn_asinh } else { s.fn_sinh },
            CalcMessage::Scientific(if second {
                ScientificOp::Asinh
            } else {
                ScientificOp::Sinh
            }),
            false,
        ),
        (
            "sci-cosh",
            if second { s.fn_acosh } else { s.fn_cosh },
            CalcMessage::Scientific(if second {
                ScientificOp::Acosh
            } else {
                ScientificOp::Cosh
            }),
            false,
        ),
        (
            "sci-tanh",
            if second { s.fn_atanh } else { s.fn_tanh },
            CalcMessage::Scientific(if second {
                ScientificOp::Atanh
            } else {
                ScientificOp::Tanh
            }),
            false,
        ),
        (
            "sci-pi",
            "π",
            CalcMessage::Scientific(ScientificOp::Pi),
            false,
        ),
        ("sci-angle", angle_lbl, CalcMessage::ToggleAngle, false),
    ];

    let keys = specs
        .into_iter()
        .map(|(id, label, msg, toggled)| {
            let role = if toggled {
                ButtonRole::Subtle
            } else {
                ButtonRole::Scientific
            };
            let font_sz = if label.chars().count() >= 5 {
                12.0
            } else {
                14.0
            };
            text_key(id, label, font_sz, role, msg, false, false)
        })
        .collect();

    Element::grid(6, SCI_KEY_W, SCI_KEY_H, keys)
        .id("keypad-sci-grid")
        .gap(SCI_GAP)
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
