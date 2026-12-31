use std::collections::HashMap;
use serde_json::Value;
use anyhow::{Ok, Result};

pub fn and(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_bool().ok_or_else(||anyhow::anyhow!("Input a is not a boolean!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_bool().ok_or_else(||anyhow::anyhow!("Input b is not a boolean!"))?;

    Ok(Value::Bool(a && b))
}

pub fn or(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_bool().ok_or_else(||anyhow::anyhow!("Input a is not a boolean!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_bool().ok_or_else(||anyhow::anyhow!("Input b is not a boolean!"))?;

    Ok(Value::Bool(a || b))
}

pub fn not(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_bool().ok_or_else(||anyhow::anyhow!("Input a is not a boolean!"))?;

    Ok(Value::Bool(!a))
}