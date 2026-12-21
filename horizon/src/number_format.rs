fn round_half_up_one_decimal(value: f64) -> String {
    let tenths = (value * 10.0 + 0.5).floor() as i64;
    format!("{}.{}", tenths / 10, tenths % 10)
}

fn format_magnitude(value: f64, divisor: f64, suffix: &str) -> String {
    let formatted = round_half_up_one_decimal(value / divisor);
    let trimmed = formatted.strip_suffix(".0").unwrap_or(&formatted);
    format!("{trimmed}{suffix}")
}

pub fn compact(value: i64) -> String {
    if value == i64::MIN {
        return format!("-{}", format_magnitude(9_223_372_036_854_775_808.0, 1_000_000_000_000.0, "T"));
    }
    if value < 0 {
        return format!("-{}", compact(-value));
    }
    let as_double = value as f64;
    if value >= 1_000_000_000_000 {
        format_magnitude(as_double, 1_000_000_000_000.0, "T")
    } else if value >= 1_000_000_000 {
        format_magnitude(as_double, 1_000_000_000.0, "B")
    } else if value >= 1_000_000 {
        format_magnitude(as_double, 1_000_000.0, "M")
    } else if value >= 1_000 {
        format_magnitude(as_double, 1_000.0, "K")
    } else {
        value.to_string()
    }
}

pub fn format_exact(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut grouped = String::new();
    for (index, character) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(character);
    }
    if value < 0 { format!("-{grouped}") } else { grouped }
}

#[cfg(test)]
mod number_format_test {
    use super::*;

    #[test]
    fn should_format_zero_and_small_numbers() {
        assert_eq!(compact(0), "0");
        assert_eq!(compact(500), "500");
        assert_eq!(compact(999), "999");
    }

    #[test]
    fn should_format_thousands_with_k() {
        assert_eq!(compact(1000), "1K");
        assert_eq!(compact(1040), "1K");
        assert_eq!(compact(1060), "1.1K");
        assert_eq!(compact(1500), "1.5K");
        assert_eq!(compact(10000), "10K");
        assert_eq!(compact(999999), "1000K");
    }

    #[test]
    fn should_format_millions_with_m() {
        assert_eq!(compact(1_000_000), "1M");
        assert_eq!(compact(1_500_000), "1.5M");
        assert_eq!(compact(10_000_000), "10M");
        assert_eq!(compact(999_000_000), "999M");
    }

    #[test]
    fn should_format_billions_with_b() {
        assert_eq!(compact(1_000_000_000), "1B");
        assert_eq!(compact(2_500_000_000), "2.5B");
        assert_eq!(compact(50_000_000_000), "50B");
    }

    #[test]
    fn should_format_trillions_with_t() {
        assert_eq!(compact(1_000_000_000_000), "1T");
        assert_eq!(compact(5_200_000_000_000), "5.2T");
    }

    #[test]
    fn should_format_negative_numbers_symmetrically() {
        assert_eq!(compact(-1), "-1");
        assert_eq!(compact(-500), "-500");
        assert_eq!(compact(-999), "-999");
        assert_eq!(compact(-1000), "-1K");
        assert_eq!(compact(-1040), "-1K");
        assert_eq!(compact(-1500), "-1.5K");
        assert_eq!(compact(-1_500_000), "-1.5M");
        assert_eq!(compact(-2_500_000_000), "-2.5B");
        assert_eq!(compact(-1_000_000_000_000), "-1T");
    }

    #[test]
    fn should_handle_extreme_long_values() {
        assert_eq!(compact(i64::MIN), "-9223372T");
        assert_eq!(compact(i64::MAX), "9223372T");
    }

    #[test]
    fn should_format_exact_with_grouping_commas() {
        assert_eq!(format_exact(0), "0");
        assert_eq!(format_exact(500), "500");
        assert_eq!(format_exact(1000), "1,000");
        assert_eq!(format_exact(1_500_000), "1,500,000");
        assert_eq!(format_exact(-1500), "-1,500");
        assert_eq!(format_exact(i64::MIN), "-9,223,372,036,854,775,808");
    }
}
