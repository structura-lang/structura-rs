
use std::collections::HashMap;

use anyhow::{anyhow, Result};
use serde_json::{Number, Value};

fn get_number(inputs: &HashMap<String, Value>, key: &str) -> Result<f64> {
    let value = inputs.get(key).ok_or_else(|| anyhow!("Error getting input {key}"))?;

    value.as_f64().ok_or_else(|| anyhow!("Input {key} is not a number!"))
}

fn number_value(value: f64) -> Result<Value> {
    if !value.is_finite() {
        return Err(anyhow!("Mathematical operation produced a non-finite result"));
    }

    // Preserve integer representation when possible.
    if value.fract() == 0.0 {
        if value >= i64::MIN as f64 && value < 9223372036854775808.0 {
            return Ok(Value::Number(Number::from(value as i64)));
        }

        if value >= 0.0 && value < 18446744073709551616.0 {
            return Ok(Value::Number(Number::from(value as u64)));
        }
    }

    let number = Number::from_f64(value).ok_or_else(|| anyhow!("Could not convert result to JSON number"))?;

    Ok(Value::Number(number))
}

pub fn add(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = get_number(&inputs, "a")?;
    let b = get_number(&inputs, "b")?;

    number_value(a + b)
}

pub fn subtract(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = get_number(&inputs, "a")?;
    let b = get_number(&inputs, "b")?;

    number_value(a - b)
}

pub fn multiply(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = get_number(&inputs, "a")?;
    let b = get_number(&inputs, "b")?;

    number_value(a * b)
}

pub fn divide(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = get_number(&inputs, "a")?;
    let b = get_number(&inputs, "b")?;

    if b == 0.0 {
        return Err(anyhow!("Division by zero"));
    }

    number_value(a / b)
}

pub fn modulo(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = get_number(&inputs, "a")?;
    let b = get_number(&inputs, "b")?;

    if b == 0.0 {
        return Err(anyhow!("Modulo by zero"));
    }

    number_value(a % b)
}

pub fn less_than(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = get_number(&inputs, "a")?;
    let b = get_number(&inputs, "b")?;

    Ok(Value::Bool(a < b))
}

pub fn greater_than(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = get_number(&inputs, "a")?;
    let b = get_number(&inputs, "b")?;

    Ok(Value::Bool(a > b))
}

pub fn math_equal(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = get_number(&inputs, "a")?;
    let b = get_number(&inputs, "b")?;

    Ok(Value::Bool(a == b))
}