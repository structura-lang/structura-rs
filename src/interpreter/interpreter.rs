use serde_json::Value;
use anyhow::Result;

use crate::interpreter::functions::eval_value_function;

pub fn execute(program: Value, data: Value) -> Result<Value> {
    let inputs = serde_json::from_value(data)?;

    eval_value_function(program, inputs)
}