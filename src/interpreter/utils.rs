use serde_json::Value;
use anyhow::{Ok, Result};

pub fn value_to_strings(value: &Value) -> Result<Vec<String>> {
    let array = value.as_array().ok_or_else(|| anyhow::anyhow!("Expected a JSON array"))?;

    array.iter().map(|v| {
        v.as_str().map(String::from).ok_or_else(|| anyhow::anyhow!("Expected all elements to be strings"))
    }).collect()
}

pub fn get_path(value: &Value, path: &Vec<String>) -> Result<Value> {
    let mut current: Value = value.clone();

    for key in path {
        let obj = current.as_object().ok_or_else(|| anyhow::anyhow!("Key \"{}\" is not a map!", key))?;
        current = obj.get(key).ok_or_else(|| anyhow::anyhow!("Key \"{}\" does not exist!", key))?.clone();
    }

    Ok(current)
}