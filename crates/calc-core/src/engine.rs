use crate::format::format_number;
use crate::scientific::eval_unary;
use crate::types::{AngleUnit, BinaryOp, HistoryEntry, ScientificOp};

const MAX_HISTORY: usize = 64;

#[derive(Debug, Clone)]
struct ParenFrame {
    accumulator: Option<f64>,
    pending_op: Option<BinaryOp>,
    expression: String,
}

/// Pure calculator state machine supporting Basic, Scientific 10×5, memory, parens, and `C`/`AC`.
#[derive(Debug, Clone)]
pub struct CalcEngine {
    entry: String,
    accumulator: Option<f64>,
    pending_op: Option<BinaryOp>,
    expression: String,
    fresh_entry: bool,
    error: bool,
    angle: AngleUnit,
    second_layer: bool,
    memory: f64,
    has_memory: bool,
    parens: Vec<ParenFrame>,
    rng_state: u64,
    history: Vec<HistoryEntry>,
}

impl Default for CalcEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl CalcEngine {
    pub fn new() -> Self {
        Self {
            entry: "0".to_string(),
            accumulator: None,
            pending_op: None,
            expression: String::new(),
            fresh_entry: true,
            error: false,
            angle: AngleUnit::Deg,
            second_layer: false,
            memory: 0.0,
            has_memory: false,
            parens: Vec::new(),
            rng_state: 0x9E37_79B9_7F4A_7C15,
            history: Vec::new(),
        }
    }

    pub fn display(&self) -> &str {
        &self.entry
    }

    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub fn is_error(&self) -> bool {
        self.error
    }

    pub fn angle_unit(&self) -> AngleUnit {
        self.angle
    }

    pub fn second_layer(&self) -> bool {
        self.second_layer
    }

    pub fn has_memory(&self) -> bool {
        self.has_memory
    }

    /// Pending operator waiting for the right-hand operand (highlights key inverted in UI).
    pub fn active_pending_op(&self) -> Option<BinaryOp> {
        if self.fresh_entry {
            self.pending_op
        } else {
            None
        }
    }

    pub fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    pub fn set_history(&mut self, entries: Vec<HistoryEntry>) {
        self.history = entries;
        if self.history.len() > MAX_HISTORY {
            self.history.truncate(MAX_HISTORY);
        }
    }

    /// True when pressing the Clear key clears only the current entry (`C`) instead of all (`AC`).
    pub fn has_clearable_entry(&self) -> bool {
        !self.error && (!self.fresh_entry || self.entry != "0")
    }

    pub fn toggle_angle(&mut self) {
        self.angle = self.angle.toggle();
    }

    pub fn toggle_second(&mut self) {
        self.second_layer = !self.second_layer;
    }

    pub fn memory_clear(&mut self) {
        self.memory = 0.0;
        self.has_memory = false;
    }

    pub fn memory_add(&mut self) {
        if !self.error {
            self.memory += self.current_value();
            self.has_memory = true;
            self.fresh_entry = true;
        }
    }

    pub fn memory_sub(&mut self) {
        if !self.error {
            self.memory -= self.current_value();
            self.has_memory = true;
            self.fresh_entry = true;
        }
    }

    pub fn memory_recall(&mut self) {
        if self.has_memory {
            self.error = false;
            self.entry = format_number(self.memory);
            self.fresh_entry = false;
        }
    }

    pub fn open_paren(&mut self) {
        if self.error {
            self.clear_all();
        }
        if self.parens.len() < 16 {
            self.parens.push(ParenFrame {
                accumulator: self.accumulator.take(),
                pending_op: self.pending_op.take(),
                expression: std::mem::take(&mut self.expression),
            });
            self.entry = "0".to_string();
            self.fresh_entry = true;
        }
    }

    pub fn close_paren(&mut self) {
        if self.error {
            return;
        }
        let Some(frame) = self.parens.pop() else {
            return;
        };
        if self.pending_op.is_some() {
            self.evaluate_pending(false, 0);
            if self.error {
                return;
            }
        }
        self.accumulator = frame.accumulator;
        self.pending_op = frame.pending_op;
        self.expression = frame.expression;
        self.fresh_entry = false;
    }

    pub fn input_digit(&mut self, digit: char) {
        if !digit.is_ascii_digit() {
            return;
        }
        if self.error {
            self.clear_all();
        }
        if self.fresh_entry || self.entry == "0" {
            self.entry = digit.to_string();
            self.fresh_entry = false;
        } else if self.entry.len() < 18 {
            self.entry.push(digit);
        }
    }

    pub fn input_decimal(&mut self) {
        if self.error {
            self.clear_all();
        }
        if self.fresh_entry {
            self.entry = "0.".to_string();
            self.fresh_entry = false;
        } else if !self.entry.contains('.') {
            self.entry.push('.');
        }
    }

    pub fn backspace(&mut self) {
        if self.error {
            self.clear_all();
            return;
        }
        if self.fresh_entry {
            return;
        }
        self.entry.pop();
        if self.entry.is_empty() || self.entry == "-" {
            self.entry = "0".to_string();
            self.fresh_entry = true;
        }
    }

    /// Smart Clear key matching macOS Calculator: first press (`C`) clears the active entry;
    /// second press (`AC`) resets the accumulator, pending op, and expression.
    pub fn clear_smart(&mut self) {
        if self.has_clearable_entry() && self.accumulator.is_some() {
            self.entry = "0".to_string();
            self.fresh_entry = true;
        } else {
            self.clear_all();
        }
    }

    pub fn clear_all(&mut self) {
        self.entry = "0".to_string();
        self.accumulator = None;
        self.pending_op = None;
        self.expression.clear();
        self.parens.clear();
        self.fresh_entry = true;
        self.error = false;
    }

    pub fn toggle_sign(&mut self) {
        if self.error {
            return;
        }
        let val = self.current_value();
        if val == 0.0 {
            return;
        }
        self.entry = format_number(-val);
    }

    pub fn percent(&mut self) {
        if self.error {
            return;
        }
        let val = self.current_value();
        let next = match (self.accumulator, self.pending_op) {
            (Some(acc), Some(BinaryOp::Add | BinaryOp::Sub)) => acc * (val / 100.0),
            _ => val / 100.0,
        };
        self.entry = format_number(next);
        self.fresh_entry = true;
    }

    pub fn set_binary_op(&mut self, op: BinaryOp) {
        if self.error {
            self.clear_all();
        }
        if !self.fresh_entry && self.pending_op.is_some() {
            self.evaluate_pending(false, 0);
            if self.error {
                return;
            }
        }
        let acc = self.current_value();
        self.accumulator = Some(acc);
        self.pending_op = Some(op);
        self.expression = format!("{} {}", format_number(acc), op.symbol());
        self.fresh_entry = true;
    }

    pub fn evaluate(&mut self, now_unix_s: i64) {
        if self.error {
            return;
        }
        while !self.parens.is_empty() {
            self.close_paren();
            if self.error {
                return;
            }
        }
        self.evaluate_pending(true, now_unix_s);
    }

    pub fn apply_scientific(&mut self, op: ScientificOp) {
        if self.error {
            self.clear_all();
        }
        let rand_val = self.next_unit_random();
        let Some(result) = eval_unary(op, self.current_value(), self.angle, rand_val) else {
            self.set_error();
            return;
        };
        self.entry = format_number(result);
        self.fresh_entry = true;
    }

    pub fn paste_text(&mut self, raw: &str) -> bool {
        let cleaned = raw.trim().replace(' ', "");
        let normalized = if cleaned.contains(',') && cleaned.contains('.') {
            if cleaned.rfind(',') > cleaned.rfind('.') {
                cleaned.replace('.', "").replace(',', ".")
            } else {
                cleaned.replace(',', "")
            }
        } else {
            cleaned.replace(',', ".")
        };
        if let Ok(val) = normalized.parse::<f64>()
            && val.is_finite()
        {
            self.error = false;
            self.entry = format_number(val);
            self.fresh_entry = false;
            return true;
        }
        false
    }

    pub fn recall_history(&mut self, index: usize) {
        if let Some(item) = self.history.get(index).cloned() {
            self.error = false;
            self.entry = item.result;
            self.expression = item.expression;
            self.fresh_entry = true;
        }
    }

    pub fn push_history(&mut self, entry: HistoryEntry) {
        self.history.insert(0, entry);
        if self.history.len() > MAX_HISTORY {
            self.history.truncate(MAX_HISTORY);
        }
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    fn next_unit_random(&mut self) -> f64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        (x >> 11) as f64 / ((1u64 << 53) as f64)
    }

    fn current_value(&self) -> f64 {
        self.entry.parse::<f64>().unwrap_or(0.0)
    }

    fn set_error(&mut self) {
        self.error = true;
        self.entry = "Error".to_string();
        self.accumulator = None;
        self.pending_op = None;
        self.parens.clear();
        self.fresh_entry = true;
    }

    fn evaluate_pending(&mut self, record_history: bool, now_unix_s: i64) {
        let (Some(acc), Some(op)) = (self.accumulator, self.pending_op) else {
            return;
        };
        let rhs = self.current_value();
        let res = match op {
            BinaryOp::Add => acc + rhs,
            BinaryOp::Sub => acc - rhs,
            BinaryOp::Mul => acc * rhs,
            BinaryOp::Div => {
                if rhs == 0.0 {
                    self.set_error();
                    return;
                }
                acc / rhs
            }
            BinaryOp::Pow => acc.powf(rhs),
            BinaryOp::YRoot => {
                if rhs == 0.0 || (acc < 0.0 && rhs.fract() != 0.0) {
                    self.set_error();
                    return;
                }
                acc.powf(1.0 / rhs)
            }
            BinaryOp::LogY => {
                if acc <= 0.0 || rhs <= 0.0 || (rhs - 1.0).abs() < 1e-12 {
                    self.set_error();
                    return;
                }
                acc.ln() / rhs.ln()
            }
            BinaryOp::Ee => acc * 10.0_f64.powf(rhs),
        };
        if !res.is_finite() {
            self.set_error();
            return;
        }
        let expr = format!(
            "{} {} {}",
            format_number(acc),
            op.symbol(),
            format_number(rhs)
        );
        let formatted = format_number(res);
        self.expression = format!("{expr} =");
        self.entry = formatted.clone();
        self.accumulator = Some(res);
        self.pending_op = None;
        self.fresh_entry = true;

        if record_history {
            self.history.insert(
                0,
                HistoryEntry {
                    expression: expr,
                    result: formatted,
                    timestamp_unix_s: now_unix_s,
                },
            );
            if self.history.len() > MAX_HISTORY {
                self.history.truncate(MAX_HISTORY);
            }
        }
    }
}
