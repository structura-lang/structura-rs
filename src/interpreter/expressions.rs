use serde::{Serialize, Deserialize};
use serde_json::Value;
use anyhow::{Ok, Result};

use crate::interpreter::functions::ParentVariables;

#[derive(Serialize, Deserialize, Debug)]
pub struct Expression{
    #[serde(rename="type")]
    expression_type: String,

    data: Value
}

impl Expression {
    pub fn evaluate(&self, parent_variables: &ParentVariables) -> Result<Value> {
        let expression_type = self.expression_type.as_str();

        match expression_type {
            "literal" => Ok(self.data.clone()),
            "variable" => {
                let var_name = self.data.as_str().ok_or_else(|| anyhow::anyhow!("\"data\" field is not a string!"))?;

                parent_variables.variables.get(var_name).cloned().ok_or_else(|| anyhow::anyhow!("Variable {} is not defined!", var_name))
            },
            "input" => {
                let input_name = self.data.as_str().ok_or_else(|| anyhow::anyhow!("\"data\" field is not a string!"))?;

                parent_variables.inputs.get(input_name).cloned().ok_or_else(|| anyhow::anyhow!("Input {} is not defined!", input_name))
            },
            _ => anyhow::bail!("Unknown expression type: {}", expression_type)
        }
    }
}

pub fn eval_value_expression(val: Value, parent_variables: &ParentVariables) -> Result<Value> {
    let expression: Expression = serde_json::from_value(val)?;
    expression.evaluate(parent_variables)
}