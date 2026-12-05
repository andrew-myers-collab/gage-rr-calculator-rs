//! Number text in the same form as the original: shortest float text
//! (Python `repr`), the `g` format, and rounding to 6 decimal places.

/// Split Rust exponent text such as "1.234e-5" into ("1.234", -5).
fn split_exp(text: &str) -> (String, i32) {
    match text.find('e') {
        Some(pos) => {
            let exp: i32 = text[pos + 1..].parse().unwrap_or(0);
            (text[..pos].to_string(), exp)
        }
        None => (text.to_string(), 0),
    }
}

/// Exponent suffix with a sign and at least two digits, for example "e-05".
fn exp_suffix(exp: i32) -> String {
    let sign = if exp < 0 { '-' } else { '+' };
    format!("e{}{:02}", sign, exp.abs())
}

/// Remove trailing zeros after a decimal point, then a bare point.
fn strip_zeros(text: &str) -> String {
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text.to_string()
    }
}

/// Shortest text that reads back to the same float, in the Python `repr` form.
pub fn repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    let sign = if x.is_sign_negative() { "-" } else { "" };
    if x == 0.0 {
        return format!("{}0.0", sign);
    }
    let (mant, exp) = split_exp(&format!("{:e}", x.abs()));
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let body = if exp < -4 || exp >= 16 {
        format!("{}{}", mant, exp_suffix(exp))
    } else if exp >= 0 {
        let whole = exp as usize + 1;
        if digits.len() <= whole {
            format!("{}{}.0", digits, "0".repeat(whole - digits.len()))
        } else {
            format!("{}.{}", &digits[..whole], &digits[whole..])
        }
    } else {
        format!("0.{}{}", "0".repeat((-exp - 1) as usize), digits)
    };
    format!("{}{}", sign, body)
}

/// The `g` format with a precision (significant digits), as in Python.
pub fn fmt_g(x: f64, precision: usize) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    let p = if precision == 0 { 1 } else { precision };
    let sign = if x.is_sign_negative() { "-" } else { "" };
    let a = x.abs();
    if a == 0.0 {
        return format!("{}0", sign);
    }
    let (mant, exp) = split_exp(&format!("{:.*e}", p - 1, a));
    let body = if exp >= -4 && exp < p as i32 {
        let decimals = (p as i32 - 1 - exp) as usize;
        strip_zeros(&format!("{:.*}", decimals, a))
    } else {
        format!("{}{}", strip_zeros(&mant), exp_suffix(exp))
    };
    format!("{}{}", sign, body)
}

/// Round to 6 decimal places from the exact decimal value, as Python `round(x, 6)`.
pub fn round6(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    format!("{:.6}", x).parse::<f64>().unwrap_or(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repr_matches_python_forms() {
        assert_eq!(repr(0.05), "0.05");
        assert_eq!(repr(8.0), "8.0");
        assert_eq!(repr(100.0), "100.0");
        assert_eq!(repr(123.456), "123.456");
        assert_eq!(repr(0.000123), "0.000123");
        assert_eq!(repr(1.2e-5), "1.2e-05");
        assert_eq!(repr(1e16), "1e+16");
        assert_eq!(repr(-0.0), "-0.0");
        assert_eq!(repr(0.403), "0.403");
    }

    #[test]
    fn g_format_matches_python_forms() {
        assert_eq!(fmt_g(0.78125, 4), "0.7812");
        assert_eq!(fmt_g(0.0008859, 4), "0.0008859");
        assert_eq!(fmt_g(0.0, 4), "0");
        assert_eq!(fmt_g(123456.0, 4), "1.235e+05");
        assert_eq!(fmt_g(1e-5, 4), "1e-05");
        assert_eq!(fmt_g(9.99996, 4), "10");
        assert_eq!(fmt_g(2.0, 6), "2");
        assert_eq!(fmt_g(0.05, 6), "0.05");
        assert_eq!(fmt_g(0.5997, 4), "0.5997");
    }

    #[test]
    fn round6_uses_decimal_value() {
        assert_eq!(round6(1.23456789), 1.234568);
        assert_eq!(round6(2.0), 2.0);
        assert_eq!(repr(round6(0.0000012345)), "1e-06");
    }
}
