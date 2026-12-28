/// Formats a canonical numeric string with locale thousands & decimal separators while preserving
/// in-progress trailing decimal points and zeros during typing.
pub fn format_localized(raw: &str, decimal_sep: char, thousands_sep: char) -> String {
    if raw.contains('e') || raw.contains('E') {
        return raw.replace('.', &decimal_sep.to_string());
    }
    let (neg, rest) = match raw.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, raw),
    };
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (rest, None),
    };
    if !int_part.bytes().all(|b| b.is_ascii_digit()) {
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

pub(crate) fn format_number(value: f64) -> String {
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
