use calc_core::{AngleUnit, BinaryOp, CalcEngine, ScientificOp};
use mako_theme::ButtonRole;
use mako_ui::{Element, ViewContext};

use crate::app::CalcMessage;
use crate::i18n::strings;

pub(crate) const SCI_KEY_W: f32 = 50.0;
pub(crate) const SCI_KEY_H: f32 = 44.0;
pub(crate) const SCI_GAP: f32 = 7.0;

pub(crate) fn build_sci_left_grid(
    engine: &CalcEngine,
    ctx: &ViewContext<'_>,
) -> Element<CalcMessage> {
    let s = strings(ctx.locale);
    let second = engine.second_layer();
    let angle_lbl = match engine.angle_unit() {
        AngleUnit::Deg => s.label_rad,
        AngleUnit::Rad => s.label_deg,
    };

    let specs: Vec<(&str, &str, CalcMessage, bool)> = vec![
        ("sci-lparen", "(", CalcMessage::OpenParen, false),
        ("sci-rparen", ")", CalcMessage::CloseParen, false),
        ("sci-mc", s.key_mc, CalcMessage::MemoryClear, false),
        ("sci-mplus", s.key_m_plus, CalcMessage::MemoryAdd, false),
        ("sci-mminus", s.key_m_minus, CalcMessage::MemorySub, false),
        (
            "sci-mr",
            s.key_mr,
            CalcMessage::MemoryRecall,
            engine.has_memory(),
        ),
        ("sci-2nd", s.key_second, CalcMessage::ToggleSecond, second),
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
            Element::button(id, label, msg)
                .role(role)
                .keypad()
                .font_size(font_sz)
                .into_element()
        })
        .collect();

    Element::grid(6, SCI_KEY_W, SCI_KEY_H, keys)
        .id("keypad-sci-grid")
        .gap(SCI_GAP)
        .into_element()
}
