use std::collections::HashMap;

use serde::{Serialize, Deserialize};
use serde_json::{Value, Result};

use crate::interpreter::expressions::Expression;
use crate::interpreter::operations::Operation;

#[derive(Serialize, Deserialize)]
struct Function{
    inputs: Vec<String>,
    variables: HashMap<String, Expression>,
    operations: Vec<Operation>,
    output: Expression
}

pub fn eval_value_function(val: Value) -> Result<()> {
    let _function: Function = serde_json::from_value(val)?;

    Ok(())
}