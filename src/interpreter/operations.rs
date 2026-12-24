use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use serde_json::Value;
use anyhow::{Result, bail};

use crate::interpreter::{expressions::eval_value_expression, functions::ParentVariables};

#[derive(Serialize, Deserialize, Debug)]
pub struct Operation {
    #[serde(rename="type")]
    operation_type: String,

    arguments: HashMap<String, Value>
}

pub enum ReturnReason {
    Done,
    Error,
    Return
}

impl Operation {
    pub fn evaluate(&self, parent_variables: &mut ParentVariables) -> Result<ReturnReason> {
        let operation_type = self.operation_type.as_str();

        match operation_type {
            "store" => {
                let value_expression = self.arguments.get("value").ok_or_else(|| anyhow::anyhow!("\"arguments/value\" expression missing!"))?;
                let target_expression = self.arguments.get("target_var").ok_or_else(|| anyhow::anyhow!("\"arguments/target_var\" expression missing!"))?;

                let value = eval_value_expression(value_expression.clone(), parent_variables)?;
                let target = eval_value_expression(target_expression.clone(), parent_variables)?;

                let target_str = target.as_str().ok_or_else(|| anyhow::anyhow!("target_var is not a string!"))?;

                if !parent_variables.variables.contains_key(target_str) {
                    bail!("Target variable does not exist!");
                }

                parent_variables.variables.insert(target_str.to_owned(), value.clone()); // how to do this

                return Ok(ReturnReason::Done);
            },
            _ => anyhow::bail!("Unknown operation type: {}", operation_type)
        }
    }
}

pub fn eval_value_operation(val: Value, parent_variables: &mut ParentVariables) -> Result<ReturnReason> {
    let operation: Operation = serde_json::from_value(val)?;
    operation.evaluate(parent_variables)
}