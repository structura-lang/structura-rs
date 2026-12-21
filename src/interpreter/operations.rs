use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use serde_json::{Value, Result};

#[derive(Serialize, Deserialize)]
pub struct Operation {
    #[serde(rename="type")]
    operation_type: String,

    arguments: HashMap<String, Value>
}

pub fn _eval_value_operation(val: Value) -> Result<()> {
    let _operation: Operation = serde_json::from_value(val)?;

    Ok(())
}