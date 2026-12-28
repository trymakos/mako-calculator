/// Formats a canonical numeric string with locale thousands & decimal separators while preserving
/// in-progress trailing decimal points and zeros during typing.
pub fn format_localized(raw: &str, decimal_sep: char, thousands_sep: char) -> String {
    if let Some((mantissa, exp)) = split_scientific(raw) {
        let mut out = String::with_capacity(raw.len() + 2);
        let (neg, m_rest) = match mantissa.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, mantissa),
        };
        if neg {
            out.push('−');
        }
        out.push_str(&m_rest.replace('.', &decimal_sep.to_string()));
        out.push('e');
        out.push_str(exp);
        return out;
    }
    let (neg, rest) = match raw.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, raw),
    };
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (rest, None),
    };
    if int_part.is_empty() || !int_part.bytes().all(|b| b.is_ascii_digit()) {
        return raw.to_string();
    }
    let mut grouped = String::with_capacity(raw.len() + int_part.len() / 3 + 2);
    if neg {
        grouped.push('−');
    }
    let len = int_part.len();
    for (idx, ch) in int_part.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            grouped.push(thousands_sep);
        }
        grouped.push(ch);
    }
    if let Some(frac) = frac_part {
        grouped.push(decimal_sep);
        grouped.push_str(frac);
    }
    grouped
}

fn split_scientific(raw: &str) -> Option<(&str, &str)> {
    let (mantissa, exp) = raw.split_once('e').or_else(|| raw.split_once('E'))?;
    let m = mantissa.strip_prefix('-').unwrap_or(mantissa);
    let mut saw_dot = false;
    let mut saw_digit = false;
    for b in m.bytes() {
        if b.is_ascii_digit() {
            saw_digit = true;
        } else if b == b'.' && !saw_dot {
            saw_dot = true;
        } else {
            return None;
        }
    }
    let e = exp
        .strip_prefix('+')
        .or_else(|| exp.strip_prefix('-'))
        .unwrap_or(exp);
    if !saw_digit || e.is_empty() || !e.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((mantissa, exp))
}

/// Formats a stored expression like `"10 + 5555"` into compact localized macOS notation `"10+5.555"`,
/// while preserving spaces around word operators (`AND`, `OR`, `XOR`, `NOR`, `Mod`).
pub fn format_expression_localized(expr: &str, decimal_sep: char, thousands_sep: char) -> String {
    let tokens: Vec<&str> = expr.split_whitespace().collect();
    let mut out = String::with_capacity(expr.len() + 8);
    let mut prev_alnum = false;
    for token in tokens {
        let is_decimal = is_decimal_token(token);
        let starts_alnum = token
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric());
        let ends_alnum = token
            .chars()
            .last()
            .is_some_and(|c| c.is_ascii_alphanumeric());
        if prev_alnum && starts_alnum {
            out.push(' ');
        }
        if is_decimal {
            out.push_str(&format_localized(token, decimal_sep, thousands_sep));
        } else {
            out.push_str(token);
        }
        prev_alnum = ends_alnum;
    }
    out
}

fn is_decimal_token(token: &str) -> bool {
    if split_scientific(token).is_some() {
        return true;
    }
    let rest = token.strip_prefix('-').unwrap_or(token);
    if rest.is_empty() {
        return false;
    }
    let mut saw_dot = false;
    rest.bytes().all(|b| {
        if b.is_ascii_digit() {
            true
        } else if b == b'.' && !saw_dot {
            saw_dot = true;
            true
        } else {
            false
        }
    })
}

pub(crate) fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    let abs = value.abs();
    if !(1e-9..1e12).contains(&abs) {
        let raw = format!("{value:.3e}");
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
