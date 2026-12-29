use calc_core::{ProgBase, ProgOp, ProgrammerState};
use mako_theme::ButtonRole;
use mako_ui::{Element, IconKind, Justify, LayoutStyle, ViewContext};

use crate::app::{CalcMessage, ProgMsg};
use crate::i18n::strings;

const PROG_KEY_W: f32 = 58.0;
const PROG_KEY_H: f32 = 36.0;
const PROG_GAP: f32 = 7.0;
/// `PROG_GAP (7) + PROG_GROUP_GAP (16) = 23 DIP` between bitwise | hex+digits | operators.
const PROG_GROUP_SPLIT: f32 = 23.0;

pub(crate) fn build_prog_keypad(
    prog: &ProgrammerState,
    ctx: &ViewContext<'_>,
) -> Element<CalcMessage> {
    let s = strings(ctx.locale);
    let clear_lbl = if prog.has_clearable_entry() {
        s.key_clear
    } else {
        s.key_all_clear
    };
    let pending = prog.active_pending_op();
    let radix = prog.base.radix();

    let key_txt = |id: &str, lbl: &str, role: ButtonRole, msg: ProgMsg, sel: bool, dis: bool| {
        let fsz = if lbl.len() >= 4 {
            11.0
        } else if lbl.len() == 1 {
            15.0
        } else {
            12.5
        };
        Element::button(id, lbl, CalcMessage::Prog(msg))
            .role(role)
            .keypad()
            .font_size(fsz)
            .selected(sel)
            .disabled(dis)
            .into_element()
    };
    let key_ico = |id: &str, icon: IconKind, role: ButtonRole, msg: ProgMsg, sel: bool| {
        Element::button(id, "", CalcMessage::Prog(msg))
            .icon(icon)
            .role(role)
            .keypad()
            .selected(sel)
            .into_element()
    };
    let digit = |id: &str, lbl: &str, d: u8| {
        key_txt(
            id,
            lbl,
            ButtonRole::Secondary,
            ProgMsg::Digit(d),
            false,
            u64::from(d) >= radix,
        )
    };

    let left_col = Element::grid(
        2,
        PROG_KEY_W,
        PROG_KEY_H,
        vec![
            key_txt(
                "prog-and",
                s.prog_and,
                ButtonRole::Scientific,
                ProgMsg::Op(ProgOp::And),
                pending == Some(ProgOp::And),
                false,
            ),
            key_txt(
                "prog-or",
                s.prog_or,
                ButtonRole::Scientific,
                ProgMsg::Op(ProgOp::Or),
                pending == Some(ProgOp::Or),
                false,
            ),
            key_txt(
                "prog-nor",
                s.prog_nor,
                ButtonRole::Scientific,
                ProgMsg::Op(ProgOp::Nor),
                pending == Some(ProgOp::Nor),
                false,
            ),
            key_txt(
                "prog-xor",
                s.prog_xor,
                ButtonRole::Scientific,
                ProgMsg::Op(ProgOp::Xor),
                pending == Some(ProgOp::Xor),
                false,
            ),
            key_txt(
                "prog-rol",
                s.prog_rol,
                ButtonRole::Scientific,
                ProgMsg::RotateLeft,
                false,
                false,
            ),
            key_txt(
                "prog-ror",
                s.prog_ror,
                ButtonRole::Scientific,
                ProgMsg::RotateRight,
                false,
                false,
            ),
            key_txt(
                "prog-2s",
                s.prog_twos,
                ButtonRole::Scientific,
                ProgMsg::TwosComp,
                false,
                false,
            ),
            key_txt(
                "prog-1s",
                s.prog_ones,
                ButtonRole::Scientific,
                ProgMsg::OnesComp,
                false,
                false,
            ),
            key_txt(
                "prog-bflip",
                s.prog_byte_flip,
                ButtonRole::Scientific,
                ProgMsg::ByteFlip,
                false,
                false,
            ),
            key_txt(
                "prog-wflip",
                s.prog_word_flip,
                ButtonRole::Scientific,
                ProgMsg::WordFlip,
                false,
                false,
            ),
            key_txt(
                "prog-ff",
                s.prog_ff,
                ButtonRole::Scientific,
                ProgMsg::AppendFF,
                false,
                prog.base != ProgBase::Hex,
            ),
            key_txt(
                "prog-00",
                s.prog_00,
                ButtonRole::Scientific,
                ProgMsg::Append00,
                false,
                false,
            ),
        ],
    )
    .id("prog-grid-left")
    .gap(PROG_GAP)
    .into_element();

    let mid_col = Element::grid(
        4,
        PROG_KEY_W,
        PROG_KEY_H,
        vec![
            key_ico(
                "key-bksp",
                IconKind::Backspace,
                ButtonRole::Subtle,
                ProgMsg::Backspace,
                false,
            ),
            key_txt(
                "key-clear",
                clear_lbl,
                ButtonRole::Subtle,
                ProgMsg::Clear,
                false,
                false,
            ),
            key_txt(
                "prog-lparen",
                "(",
                ButtonRole::Subtle,
                ProgMsg::OpenParen,
                false,
                false,
            ),
            key_txt(
                "prog-rparen",
                ")",
                ButtonRole::Subtle,
                ProgMsg::CloseParen,
                false,
                false,
            ),
            digit("prog-d", "D", 0xD),
            digit("prog-e", "E", 0xE),
            digit("prog-f", "F", 0xF),
            key_txt(
                "prog-shl1",
                "<<",
                ButtonRole::Scientific,
                ProgMsg::ShiftLeft1,
                false,
                false,
            ),
            digit("prog-a", "A", 0xA),
            digit("prog-b", "B", 0xB),
            digit("prog-c", "C", 0xC),
            key_txt(
                "prog-shr1",
                ">>",
                ButtonRole::Scientific,
                ProgMsg::ShiftRight1,
                false,
                false,
            ),
            digit("key-7", "7", 7),
            digit("key-8", "8", 8),
            digit("key-9", "9", 9),
            key_txt(
                "prog-shl",
                "x<<y",
                ButtonRole::Scientific,
                ProgMsg::Op(ProgOp::ShiftLeft),
                pending == Some(ProgOp::ShiftLeft),
                false,
            ),
            digit("key-4", "4", 4),
            digit("key-5", "5", 5),
            digit("key-6", "6", 6),
            key_txt(
                "prog-shr",
                "x>>y",
                ButtonRole::Scientific,
                ProgMsg::Op(ProgOp::ShiftRight),
                pending == Some(ProgOp::ShiftRight),
                false,
            ),
            digit("key-1", "1", 1),
            digit("key-2", "2", 2),
            digit("key-3", "3", 3),
            digit("key-0", "0", 0),
        ],
    )
    .id("prog-grid-mid")
    .gap(PROG_GAP)
    .into_element();

    let right_col = Element::grid(
        1,
        PROG_KEY_W,
        PROG_KEY_H,
        vec![
            key_ico(
                "key-div",
                IconKind::Divide,
                ButtonRole::Primary,
                ProgMsg::Op(ProgOp::Div),
                pending == Some(ProgOp::Div),
            ),
            key_ico(
                "key-mul",
                IconKind::Multiply,
                ButtonRole::Primary,
                ProgMsg::Op(ProgOp::Mul),
                pending == Some(ProgOp::Mul),
            ),
            key_ico(
                "key-sub",
                IconKind::Minus,
                ButtonRole::Primary,
                ProgMsg::Op(ProgOp::Sub),
                pending == Some(ProgOp::Sub),
            ),
            key_ico(
                "key-add",
                IconKind::Plus,
                ButtonRole::Primary,
                ProgMsg::Op(ProgOp::Add),
                pending == Some(ProgOp::Add),
            ),
            key_txt(
                "prog-mod",
                s.prog_mod,
                ButtonRole::Primary,
                ProgMsg::Op(ProgOp::Mod),
                pending == Some(ProgOp::Mod),
                false,
            ),
            key_ico(
                "key-eq",
                IconKind::Equals,
                ButtonRole::Primary,
                ProgMsg::Evaluate,
                false,
            ),
        ],
    )
    .id("prog-grid-right")
    .gap(PROG_GAP)
    .into_element();

    Element::hstack(vec![left_col, mid_col, right_col])
        .id("keypad-grid")
        .style(
            LayoutStyle::default()
                .gap(PROG_GROUP_SPLIT)
                .justify(Justify::Center),
        )
        .into_element()
}
