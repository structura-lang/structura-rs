use serde_json::Value;
use anyhow::Result;

use crate::interpreter::functions::eval_value_function;

pub fn execute(program: Value, data: Value) -> Result<Value> {
    eval_value_function(program, data)
}