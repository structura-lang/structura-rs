use serde_json::{Result, Value};

use crate::interpreter::functions::eval_value_function;

pub fn execute(program: Value, _data: Value) -> Result<()> {
    eval_value_function(program)?;

    Ok(())
}