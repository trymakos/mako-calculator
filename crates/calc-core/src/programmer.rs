use crate::prog_types::{
    CharPreview, CharView, ProgBase, ProgOp, WordSize, decode_char_preview, group_chars,
};
use crate::types::HistoryEntry;

/// Bit-accurate integer & bitwise state machine for Programmer mode.
#[derive(Debug, Clone)]
pub struct ProgrammerState {
    pub base: ProgBase,
    pub word_size: WordSize,
    pub signed: bool,
    pub char_view: CharView,
    pub show_binary: bool,
    value: u64,
    accumulator: Option<u64>,
    pending_op: Option<ProgOp>,
    parens: Vec<(Option<u64>, Option<ProgOp>)>,
    expression: String,
    fresh_entry: bool,
    pub error: bool,
}

impl Default for ProgrammerState {
    fn default() -> Self {
        Self::new()
    }
}

impl ProgrammerState {
    pub fn new() -> Self {
        Self {
            base: ProgBase::Dec,
            word_size: WordSize::Bit64,
            signed: true,
            char_view: CharView::Off,
            show_binary: false,
            value: 0,
            accumulator: None,
            pending_op: None,
            parens: Vec::new(),
            expression: String::new(),
            fresh_entry: true,
            error: false,
        }
    }

    pub fn raw_value(&self) -> u64 {
        self.value & self.word_size.mask()
    }

    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub fn active_pending_op(&self) -> Option<ProgOp> {
        if self.fresh_entry {
            self.pending_op
        } else {
            None
        }
    }

    pub fn has_clearable_entry(&self) -> bool {
        !self.error && (!self.fresh_entry || self.raw_value() != 0)
    }

    pub fn bit(&self, idx: u8) -> bool {
        if u32::from(idx) >= self.word_size.bits() {
            return false;
        }
        ((self.raw_value() >> idx) & 1) != 0
    }

    pub fn toggle_bit(&mut self, idx: u8) {
        if u32::from(idx) >= self.word_size.bits() {
            return;
        }
        self.error = false;
        self.value = (self.raw_value() ^ (1u64 << idx)) & self.word_size.mask();
        self.fresh_entry = false;
    }

    pub fn set_base(&mut self, base: ProgBase) {
        self.base = base;
    }

    pub fn cycle_word_size(&mut self) {
        self.word_size = self.word_size.next();
        self.value &= self.word_size.mask();
    }

    pub fn toggle_signed(&mut self) {
        self.signed = !self.signed;
    }

    pub fn cycle_char_view(&mut self) {
        self.char_view = self.char_view.next();
    }

    pub fn toggle_binary(&mut self) {
        self.show_binary = !self.show_binary;
    }

    pub fn input_digit(&mut self, digit: u8) {
        let radix = self.base.radix();
        if u64::from(digit) >= radix {
            return;
        }
        if self.error {
            self.clear_all();
        }
        let base_val = if self.fresh_entry {
            0
        } else {
            self.raw_value()
        };
        if let Some(next) = base_val
            .checked_mul(radix)
            .and_then(|v| v.checked_add(u64::from(digit)))
        {
            let masked = next & self.word_size.mask();
            if masked == next {
                self.value = masked;
                self.fresh_entry = false;
            }
        }
    }

    pub fn append_ff(&mut self) {
        if self.base == ProgBase::Hex {
            self.input_digit(0xF);
            self.input_digit(0xF);
        }
    }

    pub fn append_00(&mut self) {
        self.input_digit(0);
        self.input_digit(0);
    }

    pub fn backspace(&mut self) {
        if self.error {
            self.clear_all();
            return;
        }
        if self.fresh_entry {
            return;
        }
        let next = self.raw_value() / self.base.radix();
        self.value = next;
        if next == 0 {
            self.fresh_entry = true;
        }
    }

    pub fn clear_smart(&mut self) {
        if self.has_clearable_entry() && self.accumulator.is_some() {
            self.value = 0;
            self.fresh_entry = true;
        } else {
            self.clear_all();
        }
    }

    pub fn clear_all(&mut self) {
        self.value = 0;
        self.accumulator = None;
        self.pending_op = None;
        self.parens.clear();
        self.expression.clear();
        self.fresh_entry = true;
        self.error = false;
    }

    pub fn bitwise_not(&mut self) {
        self.error = false;
        self.value = (!self.raw_value()) & self.word_size.mask();
        self.fresh_entry = true;
    }

    pub fn negate(&mut self) {
        if !self.signed || self.error {
            return;
        }
        self.value = self.raw_value().wrapping_neg() & self.word_size.mask();
    }

    pub fn twos_comp(&mut self) {
        self.error = false;
        self.value = self.raw_value().wrapping_neg() & self.word_size.mask();
        self.fresh_entry = true;
    }

    pub fn ones_comp(&mut self) {
        self.bitwise_not();
    }

    pub fn shift_left_1(&mut self) {
        self.error = false;
        self.value = (self.raw_value() << 1) & self.word_size.mask();
        self.fresh_entry = true;
    }

    pub fn shift_right_1(&mut self) {
        self.error = false;
        let v = self.raw_value();
        self.value = if self.signed {
            (self.as_signed(v) >> 1) as u64 & self.word_size.mask()
        } else {
            v >> 1
        };
        self.fresh_entry = true;
    }

    pub fn rotate_left(&mut self) {
        self.error = false;
        let bits = self.word_size.bits();
        let v = self.raw_value();
        let msb = (v >> (bits - 1)) & 1;
        self.value = ((v << 1) | msb) & self.word_size.mask();
        self.fresh_entry = true;
    }

    pub fn rotate_right(&mut self) {
        self.error = false;
        let bits = self.word_size.bits();
        let v = self.raw_value();
        let lsb = v & 1;
        self.value = ((v >> 1) | (lsb << (bits - 1))) & self.word_size.mask();
        self.fresh_entry = true;
    }

    pub fn byte_flip(&mut self) {
        self.error = false;
        let v = self.raw_value();
        self.value = match self.word_size {
            WordSize::Bit8 => v,
            WordSize::Bit16 => u64::from((v as u16).swap_bytes()),
            WordSize::Bit32 => u64::from((v as u32).swap_bytes()),
            WordSize::Bit64 => v.swap_bytes(),
        };
        self.fresh_entry = true;
    }

    pub fn word_flip(&mut self) {
        self.error = false;
        let v = self.raw_value();
        self.value = match self.word_size {
            WordSize::Bit8 => v,
            WordSize::Bit16 => u64::from((v as u16).swap_bytes()),
            WordSize::Bit32 => ((v & 0xFFFF) << 16) | ((v >> 16) & 0xFFFF),
            WordSize::Bit64 => {
                let w0 = (v & 0xFFFF) << 48;
                let w1 = ((v >> 16) & 0xFFFF) << 32;
                let w2 = ((v >> 32) & 0xFFFF) << 16;
                let w3 = (v >> 48) & 0xFFFF;
                w0 | w1 | w2 | w3
            }
        };
        self.fresh_entry = true;
    }

    pub fn open_paren(&mut self) {
        if self.error {
            self.clear_all();
        }
        if self.parens.len() < 16 {
            self.parens
                .push((self.accumulator.take(), self.pending_op.take()));
            self.value = 0;
            self.fresh_entry = true;
        }
    }

    pub fn close_paren(&mut self) {
        if self.error {
            return;
        }
        let Some((acc, op)) = self.parens.pop() else {
            return;
        };
        if self.pending_op.is_some() {
            let _ = self.eval_pending(false, 0);
        }
        self.accumulator = acc;
        self.pending_op = op;
        self.fresh_entry = false;
    }

    pub fn set_op(&mut self, op: ProgOp) {
        if self.error {
            self.clear_all();
        }
        if !self.fresh_entry && self.pending_op.is_some() {
            let _ = self.eval_pending(false, 0);
            if self.error {
                return;
            }
        }
        let acc = self.raw_value();
        self.accumulator = Some(acc);
        self.pending_op = Some(op);
        self.expression = format!("{} {}", self.format_in_base(self.base, ','), op.symbol());
        self.fresh_entry = true;
    }

    pub fn evaluate(&mut self, now_unix_s: i64) -> Option<HistoryEntry> {
        if self.error {
            return None;
        }
        while !self.parens.is_empty() {
            self.close_paren();
            if self.error {
                return None;
            }
        }
        self.eval_pending(true, now_unix_s)
    }

    pub fn paste_text(&mut self, raw: &str) -> bool {
        let clean: String = raw
            .trim()
            .trim_start_matches("0x")
            .trim_start_matches("0X")
            .chars()
            .filter(|c| *c != ' ' && *c != '_' && *c != ',' && *c != '.')
            .collect();
        if let Ok(parsed) = u64::from_str_radix(&clean, self.base.radix() as u32) {
            self.error = false;
            self.value = parsed & self.word_size.mask();
            self.fresh_entry = false;
            return true;
        }
        false
    }

    pub fn char_preview(&self) -> Option<CharPreview> {
        if self.error {
            return None;
        }
        decode_char_preview(self.raw_value(), self.char_view)
    }

    /// Formats the current register value in `base` with clean digit grouping.
    pub fn format_in_base(&self, base: ProgBase, thousands_sep: char) -> String {
        let v = self.raw_value();
        match base {
            ProgBase::Hex => group_chars(&format!("{v:X}"), 4, ' '),
            ProgBase::Bin => group_chars(&format!("{v:b}"), 4, ' '),
            ProgBase::Oct => group_chars(&format!("{v:o}"), 3, ' '),
            ProgBase::Dec => {
                if self.signed {
                    let s = self.as_signed(v);
                    if s < 0 {
                        let mag = s.unsigned_abs().to_string();
                        format!("−{}", group_chars(&mag, 3, thousands_sep))
                    } else {
                        group_chars(&s.to_string(), 3, thousands_sep)
                    }
                } else {
                    group_chars(&v.to_string(), 3, thousands_sep)
                }
            }
        }
    }

    fn as_signed(&self, v: u64) -> i64 {
        let bits = self.word_size.bits();
        let shift = 64 - bits;
        ((v << shift) as i64) >> shift
    }

    fn eval_pending(&mut self, record: bool, now_unix_s: i64) -> Option<HistoryEntry> {
        let (Some(lhs), Some(op)) = (self.accumulator, self.pending_op) else {
            return None;
        };
        let rhs = self.raw_value();
        let mask = self.word_size.mask();
        let res = match op {
            ProgOp::And => lhs & rhs,
            ProgOp::Or => lhs | rhs,
            ProgOp::Xor => lhs ^ rhs,
            ProgOp::Nor => (!(lhs | rhs)) & mask,
            ProgOp::ShiftLeft => {
                let sh = rhs.min(64) as u32;
                if sh >= self.word_size.bits() {
                    0
                } else {
                    (lhs << sh) & mask
                }
            }
            ProgOp::ShiftRight => {
                let sh = rhs.min(64) as u32;
                if self.signed {
                    let s = self.as_signed(lhs);
                    let shifted = if sh >= 64 {
                        if s < 0 { -1 } else { 0 }
                    } else {
                        s >> sh
                    };
                    (shifted as u64) & mask
                } else if sh >= 64 {
                    0
                } else {
                    lhs >> sh
                }
            }
            ProgOp::Add => lhs.wrapping_add(rhs) & mask,
            ProgOp::Sub => lhs.wrapping_sub(rhs) & mask,
            ProgOp::Mul => lhs.wrapping_mul(rhs) & mask,
            ProgOp::Div => {
                if rhs == 0 {
                    self.error = true;
                    return None;
                }
                if self.signed {
                    let (a, b) = (self.as_signed(lhs), self.as_signed(rhs));
                    (a.wrapping_div(b) as u64) & mask
                } else {
                    (lhs / rhs) & mask
                }
            }
            ProgOp::Mod => {
                if rhs == 0 {
                    self.error = true;
                    return None;
                }
                if self.signed {
                    let (a, b) = (self.as_signed(lhs), self.as_signed(rhs));
                    (a.wrapping_rem(b) as u64) & mask
                } else {
                    (lhs % rhs) & mask
                }
            }
        };

        let base = self.base;
        let lhs_str = self.format_raw_in_base(lhs, base);
        let rhs_str = self.format_raw_in_base(rhs, base);
        self.value = res;
        self.accumulator = Some(res);
        self.pending_op = None;
        self.fresh_entry = true;
        let expr = format!("{lhs_str} {} {rhs_str}", op.symbol());
        let res_str = self.format_in_base(base, ',');
        self.expression = format!("{expr} =");
        record.then_some(HistoryEntry {
            expression: expr,
            result: res_str,
            timestamp_unix_s: now_unix_s,
        })
    }

    fn format_raw_in_base(&self, v: u64, base: ProgBase) -> String {
        let mut tmp = self.clone();
        tmp.value = v & tmp.word_size.mask();
        tmp.format_in_base(base, ',')
    }
}
