use std::f64::consts::{E, PI};

const MAX_HISTORY: usize = 64;

/// Calculator layout/feature mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalcMode {
    #[default]
    Basic,
    Scientific,
}

impl CalcMode {
    pub const fn toggle(self) -> Self {
        match self {
            Self::Basic => Self::Scientific,
            Self::Scientific => Self::Basic,
        }
    }
}

/// Binary arithmetic operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

impl BinaryOp {
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "−",
            Self::Mul => "×",
            Self::Div => "÷",
            Self::Pow => "^",
        }
    }
}

/// Unary scientific functions and constants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScientificOp {
    Sin,
    Cos,
    Tan,
    Sqrt,
    Square,
    Reciprocal,
    Ln,
    Log10,
    Pi,
    Euler,
    Abs,
    Exp,
}

/// Completed calculation record stored in history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub expression: String,
    pub result: String,
}

/// Pure calculator state machine.
#[derive(Debug, Clone)]
pub struct CalcEngine {
    entry: String,
    accumulator: Option<f64>,
    pending_op: Option<BinaryOp>,
    expression: String,
    fresh_entry: bool,
    error: bool,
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

    pub fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    pub fn has_clearable_entry(&self) -> bool {
        self.entry != "0" || self.pending_op.is_some() || self.error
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
        } else if self.entry.len() < 16 {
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

    pub fn clear_all(&mut self) {
        self.entry = "0".to_string();
        self.accumulator = None;
        self.pending_op = None;
        self.expression.clear();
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
            self.evaluate_pending(false);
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

    pub fn evaluate(&mut self) {
        if self.error {
            return;
        }
        self.evaluate_pending(true);
    }

    pub fn apply_scientific(&mut self, op: ScientificOp) {
        if self.error {
            self.clear_all();
        }
        let val = self.current_value();
        let result = match op {
            ScientificOp::Sin => snap_trig_zero(val.to_radians().sin()),
            ScientificOp::Cos => snap_trig_zero(val.to_radians().cos()),
            ScientificOp::Tan => {
                let rad = val.to_radians();
                if rad.cos().abs() < 1e-12 {
                    self.set_error();
                    return;
                }
                snap_trig_zero(rad.tan())
            }
            ScientificOp::Sqrt => {
                if val < 0.0 {
                    self.set_error();
                    return;
                }
                val.sqrt()
            }
            ScientificOp::Square => val * val,
            ScientificOp::Reciprocal => {
                if val == 0.0 {
                    self.set_error();
                    return;
                }
                1.0 / val
            }
            ScientificOp::Ln => {
                if val <= 0.0 {
                    self.set_error();
                    return;
                }
                val.ln()
            }
            ScientificOp::Log10 => {
                if val <= 0.0 {
                    self.set_error();
                    return;
                }
                val.log10()
            }
            ScientificOp::Pi => PI,
            ScientificOp::Euler => E,
            ScientificOp::Abs => val.abs(),
            ScientificOp::Exp => val.exp(),
        };

        if !result.is_finite() {
            self.set_error();
            return;
        }
        self.entry = format_number(result);
        self.fresh_entry = true;
    }

    pub fn paste_text(&mut self, raw: &str) -> bool {
        let cleaned: String = raw.trim().replace(',', ".");
        if let Ok(val) = cleaned.parse::<f64>()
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

    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    fn current_value(&self) -> f64 {
        self.entry.parse::<f64>().unwrap_or(0.0)
    }

    fn set_error(&mut self) {
        self.error = true;
        self.entry = "Error".to_string();
        self.accumulator = None;
        self.pending_op = None;
        self.fresh_entry = true;
    }

    fn evaluate_pending(&mut self, record_history: bool) {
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
                },
            );
            if self.history.len() > MAX_HISTORY {
                self.history.truncate(MAX_HISTORY);
            }
        }
    }
}

fn snap_trig_zero(v: f64) -> f64 {
    if v.abs() < 1e-12 { 0.0 } else { v }
}

fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    let abs = value.abs();
    if !(1e-9..1e12).contains(&abs) {
        let raw = format!("{value:.6e}");
        if let Some((mantissa, exp)) = raw.split_once('e') {
            let trimmed_m = mantissa.trim_end_matches('0').trim_end_matches('.');
            return format!("{trimmed_m}e{exp}");
        }
        return raw;
    }
    let rounded = format!("{value:.10}");
    let trimmed = rounded.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floating_point_addition_stays_clean() {
        let mut calc = CalcEngine::new();
        calc.input_digit('0');
        calc.input_decimal();
        calc.input_digit('1');
        calc.set_binary_op(BinaryOp::Add);
        calc.input_digit('0');
        calc.input_decimal();
        calc.input_digit('2');
        calc.evaluate();
        assert_eq!(calc.display(), "0.3");
        assert_eq!(calc.history().len(), 1);
    }

    #[test]
    fn division_by_zero_sets_error_safely() {
        let mut calc = CalcEngine::new();
        calc.input_digit('9');
        calc.set_binary_op(BinaryOp::Div);
        calc.input_digit('0');
        calc.evaluate();
        assert!(calc.is_error());
    }

    #[test]
    fn scientific_sqrt_and_paste_work() {
        let mut calc = CalcEngine::new();
        assert!(calc.paste_text("144"));
        calc.apply_scientific(ScientificOp::Sqrt);
        assert_eq!(calc.display(), "12");
    }

    #[test]
    fn scientific_extremes_use_compact_notation_and_tan_90_errors() {
        let mut calc = CalcEngine::new();
        assert!(calc.paste_text("100"));
        calc.apply_scientific(ScientificOp::Exp);
        assert!(
            calc.display().contains('e') && calc.display().len() <= 16,
            "large result must use compact scientific notation, got {}",
            calc.display()
        );

        calc.clear_all();
        assert!(calc.paste_text("10"));
        calc.set_binary_op(BinaryOp::Pow);
        assert!(calc.paste_text("-14"));
        calc.evaluate();
        assert_ne!(calc.display(), "0", "1e-14 must not silently clamp to 0");
        assert!(calc.display().contains('e'));

        calc.clear_all();
        assert!(calc.paste_text("90"));
        calc.apply_scientific(ScientificOp::Tan);
        assert!(calc.is_error(), "tan(90 deg) pole must produce Error");
    }
}
