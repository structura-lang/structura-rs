mod interpreter;

use std::collections::HashMap;
use std::fs;
use anyhow::{Result, Ok};
use serde_json::{Number, Value};
use interpreter::interpreter::execute;
use interpreter::runtime::RuntimeData;


fn main() {
    let program_file = fs::read_to_string("program.json").expect("Failed to read program file!");
    let data_file = fs::read_to_string("data.json").expect("Failed to read data file!");

    let program: Value = serde_json::from_str(program_file.as_str()).expect("Failed to parse program file!");
    let data: Value = serde_json::from_str(data_file.as_str()).expect("Failed to parse data file!");

    let mut rd = RuntimeData::default();
    rd.register_value("test", Value::String("Hello World!".to_string()));
    rd.register_function("add", add, vec![
        "a".to_string(),
        "b".to_string(),
    ]);

    let result = execute(program, data, &rd).expect("Failed to execute program");

    println!("{}", result);
}

fn add(inputs: HashMap<String, Value>) -> Result<Value> {
    let a = inputs.get("a").ok_or_else(||anyhow::anyhow!("Error getting input a"))?.as_f64().ok_or_else(||anyhow::anyhow!("Input a is not a number!"))?;
    let b = inputs.get("b").ok_or_else(||anyhow::anyhow!("Error getting input b"))?.as_f64().ok_or_else(||anyhow::anyhow!("Input b is not a number!"))?;
    
    let c = a + b;

    let num = Number::from_f64(c).ok_or_else(||anyhow::anyhow!("Result b is not a number!"))?;
    
    Ok(Value::Number(num))
}