use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use serde_json::Value;
use anyhow::Result;

use crate::interpreter::functions::ParentVariables;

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
    pub fn evaluate(&self, parent_variables: &ParentVariables) -> Result<ReturnReason> {
        println!("Operation: {:?}", self);

        Ok(ReturnReason::Done)
    }
}

pub fn eval_value_operation(val: Value, parent_variables: &ParentVariables) -> Result<ReturnReason> {
    let operation: Operation = serde_json::from_value(val)?;
    operation.evaluate(parent_variables)
}