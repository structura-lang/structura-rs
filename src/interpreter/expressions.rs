use serde::{Serialize, Deserialize};
use serde_json::Value;
use anyhow::Result;

#[derive(Serialize, Deserialize, Debug)]
pub struct Expression{
    #[serde(rename="type")]
    expression_type: String,

    data: Value
}

impl Expression {
    fn evaluate(&self) -> Result<()> {
        println!("Expression: {:?}", self);

        Ok(())
    }
}

pub fn eval_value_expression(val: Value) -> Result<()> {
    let expression: Expression = serde_json::from_value(val)?;
    expression.evaluate()
}