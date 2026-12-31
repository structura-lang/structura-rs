use std::collections::HashMap;
use serde_json::{Number, Value};
use anyhow::{Ok, Result};

pub fn add(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input a is not a number!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input b is not a number!"))?;

    let c = a.checked_add(b).ok_or_else(|| anyhow::anyhow!("Integer overflow while adding a and b"))?;

    Ok(Value::Number(Number::from(c)))
}

pub fn subtract(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input a is not a number!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input b is not a number!"))?;

    let c = a.checked_sub(b).ok_or_else(|| anyhow::anyhow!("Integer overflow while adding a and b"))?;

    Ok(Value::Number(Number::from(c)))
}

pub fn multiply(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input a is not a number!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input b is not a number!"))?;

    let c = a.checked_mul(b).ok_or_else(|| anyhow::anyhow!("Integer overflow while adding a and b"))?;

    Ok(Value::Number(Number::from(c)))
}

pub fn divide(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input a is not a number!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input b is not a number!"))?;

    let c = a.checked_div(b).ok_or_else(|| anyhow::anyhow!("Integer overflow while adding a and b"))?;

    Ok(Value::Number(Number::from(c)))
}

pub fn modulo(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input a is not a number!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input b is not a number!"))?;

    let c = a.checked_rem(b).ok_or_else(|| anyhow::anyhow!("Integer overflow while adding a and b"))?;

    Ok(Value::Number(Number::from(c)))
}

pub fn less_than(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input a is not a number!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input b is not a number!"))?;

    Ok(Value::Bool(a < b))
}

pub fn greater_than(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input a is not a number!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input b is not a number!"))?;

    Ok(Value::Bool(a > b))
}

pub fn math_equal(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input a is not a number!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_i64().ok_or_else(||anyhow::anyhow!("Input b is not a number!"))?;

    Ok(Value::Bool(a == b))
}