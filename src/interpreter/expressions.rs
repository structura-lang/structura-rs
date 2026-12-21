use serde::{Serialize, Deserialize};
use serde_json::{Value, Result};

#[derive(Serialize, Deserialize)]
pub struct Expression{
    #[serde(rename="type")]
    expression_type: String,

    data: Value
}

pub fn _eval_value_expression(val: Value) -> Result<()> {
    let _expression: Expression = serde_json::from_value(val)?;

    Ok(())
}