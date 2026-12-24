use std::collections::HashMap;

use serde::{Serialize, Deserialize};
use anyhow::{Result, bail};
use serde_json::Value;

use crate::interpreter::expressions::Expression;
use crate::interpreter::operations::{Operation, ReturnReason};

#[derive(Serialize, Deserialize, Debug)]
struct Function{
    inputs: Vec<String>,
    variables: HashMap<String, Expression>,
    operations: Vec<Operation>,
    output: Expression
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct ParentVariables{
    pub inputs: HashMap<String, Value>,
    pub variables: HashMap<String, Value>,
}

impl Function {
    fn evaluate(&self, inputs: Value) -> Result<Value> {
        let inputs = inputs
        .as_object()
        .ok_or_else(|| anyhow::anyhow!("Expected inputs to be a JSON object"))?;

        let mut validated_inputs: HashMap<String, Value> = HashMap::new();

        for input_name in self.inputs.iter() {
            let input = inputs.get(input_name).ok_or_else(|| anyhow::anyhow!("Input \"{}\" missing!", input_name))?;
            validated_inputs.insert(input_name.clone(), input.clone());
        }

        let mut parent_variables = ParentVariables::default();

        parent_variables.inputs = validated_inputs.clone();

        let mut function_variables: HashMap<String, Value> = HashMap::new();

        for (var_name, var_expression) in self.variables.iter() {
            let eval = var_expression.evaluate(&parent_variables)?;
            function_variables.insert(var_name.to_string(), eval);
        }

        parent_variables.variables = function_variables;

        // evaluate operations
        for operation in &self.operations {
            let reason = operation.evaluate(&mut parent_variables)?;

            if matches!(reason, ReturnReason::Return) {
                break;
            }

            if !matches!(reason, ReturnReason::Done) {
                bail!("Invalid return reason!");
            }
        }

        self.output.evaluate(&parent_variables)
    }
}

pub fn eval_value_function(val: Value, inputs: Value) -> Result<Value> {
    let function: Function = serde_json::from_value(val)?;
    function.evaluate(inputs)
}