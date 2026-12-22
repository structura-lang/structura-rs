use std::collections::HashMap;

use serde::{Serialize, Deserialize};
use anyhow::Result;
use serde_json::Value;

use crate::interpreter::expressions::Expression;
use crate::interpreter::operations::Operation;

#[derive(Serialize, Deserialize, Debug)]
struct Function{
    inputs: Vec<String>,
    variables: HashMap<String, Expression>,
    operations: Vec<Operation>,
    output: Expression
}

impl Function {
    fn evaluate(&self, inputs: Value) -> Result<()> {
        let inputs = inputs
        .as_object()
        .ok_or_else(|| anyhow::anyhow!("Expected inputs to be a JSON object"))?;

        let mut validated_inputs: HashMap<&String, &Value> = HashMap::new();        

        for input_name in self.inputs.iter() {
            let input = inputs.get(input_name).ok_or_else(|| anyhow::anyhow!("Input \"{}\" missing!", input_name))?;
            validated_inputs.insert(input_name, input);
        }

        println!("Function: {:?}", self);
        println!("Inputs: {:?}", validated_inputs);

        Ok(())
    }
}

pub fn eval_value_function(val: Value, inputs: Value) -> Result<()> {
    let function: Function = serde_json::from_value(val)?;
    function.evaluate(inputs)
}