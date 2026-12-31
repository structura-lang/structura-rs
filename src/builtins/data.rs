use std::collections::HashMap;
use serde_json::{Value};
use anyhow::{Ok, Result};

pub fn length(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("arr").ok_or_else(||anyhow::anyhow!("Error getting input arr"))?.as_array().ok_or_else(||anyhow::anyhow!("Input arr is not a array!"))?;

    Ok(Value::from(a.len()))
}

pub fn equal(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?;

    Ok(Value::Bool(a == b))
}