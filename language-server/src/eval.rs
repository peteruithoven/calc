use fasteval::EmptyNamespace;

pub fn evaluate_expression(expression: &str) -> Result<String, String> {
    let expression = expression.trim();
    if expression.is_empty() {
        return Err("expression is empty".to_string());
    }

    let mut namespace = EmptyNamespace;
    let value = fasteval::ez_eval(expression, &mut namespace).map_err(|error| error.to_string())?;

    Ok(format_number(value))
}

fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }

    let rounded = value.round();
    if (value - rounded).abs() < 1e-10 {
        return format!("{rounded:.0}");
    }

    let formatted = format!("{value:.10}");
    formatted.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::evaluate_expression;

    #[test]
    fn evaluates_basic_math() {
        assert_eq!(evaluate_expression("2 + 2").unwrap(), "4");
    }

    #[test]
    fn trims_float_noise() {
        assert_eq!(evaluate_expression("10 / 4").unwrap(), "2.5");
    }
}
