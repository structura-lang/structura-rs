use serde_json::Value;
use anyhow::{Ok, Result};

pub fn value_to_strings(value: &Value) -> Result<Vec<String>> {
    let array = value.as_array().ok_or_else(|| anyhow::anyhow!("Expected a JSON array"))?;

    array.iter().map(|v| {
        v.as_str().map(String::from).ok_or_else(|| anyhow::anyhow!("Expected all elements to be strings"))
    }).collect()
}

pub fn get_path(map: &Value, path: &Vec<String>) -> Result<Value> {
    let mut current: Value = map.clone();

    for key in path {
        let obj = current.as_object().ok_or_else(|| anyhow::anyhow!("Key \"{}\" is not a map!", key))?;
        current = obj.get(key).ok_or_else(|| anyhow::anyhow!("Key \"{}\" does not exist!", key))?.clone();
    }

    Ok(current)
}

pub fn set_path(map: &mut Value, path: &Vec<String>, value: &Value) -> Result<()> {
    let (last_key, parent_path) = path.split_last().ok_or_else(|| anyhow::anyhow!("Path cannot be empty!"))?;

    let mut current = map;

    for key in parent_path {
        current = current.as_object_mut().ok_or_else(|| anyhow::anyhow!("Key \"{}\" is not a map!", key))?.get_mut(key).ok_or_else(|| anyhow::anyhow!("Key \"{}\" does not exist!", key))?;
    }

    let obj = current.as_object_mut().ok_or_else(|| anyhow::anyhow!("Parent of \"{}\" is not a map!", last_key))?;

    obj.insert(last_key.clone(), value.clone());

    Ok(())
}

pub fn delete_path(map: &mut Value, path: &Vec<String>) -> Result<()> {
    let (last_key, parent_path) = path.split_last().ok_or_else(|| anyhow::anyhow!("Path cannot be empty!"))?;

    let mut current = map;

    for key in parent_path {
        current = current.as_object_mut().ok_or_else(|| anyhow::anyhow!("Key \"{}\" is not a map!", key))?.get_mut(key).ok_or_else(|| anyhow::anyhow!("Key \"{}\" does not exist!", key))?;
    }

    let obj = current.as_object_mut().ok_or_else(|| anyhow::anyhow!("Parent of \"{}\" is not a map!", last_key))?;

    obj.remove(last_key).ok_or_else(|| anyhow::anyhow!("Key \"{}\" does not exist!", last_key))?;

    Ok(())
}