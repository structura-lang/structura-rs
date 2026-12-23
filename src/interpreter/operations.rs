use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use serde_json::Value;
use anyhow::Result;

#[derive(Serialize, Deserialize, Debug)]
pub struct Operation {
    #[serde(rename="type")]
    operation_type: String,

    arguments: HashMap<String, Value>
}

impl Operation {
    pub fn evaluate(&self) -> Result<Value> {
        println!("Operation: {:?}", self);

        Ok(Value::Null)
    }
}

pub fn eval_value_operation(val: Value) -> Result<Value> {
    let operation: Operation = serde_json::from_value(val)?;
    operation.evaluate()
}