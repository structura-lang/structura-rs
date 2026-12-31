use std::collections::HashMap;

use serde::{Serialize, Deserialize};
use anyhow::{Result, bail};
use serde_json::Value;

use crate::interpreter::expressions::Expression;
use crate::interpreter::operations::{Operation, ReturnReason};
use crate::interpreter::runtime::{RuntimeData};

#[derive(Serialize, Deserialize, Debug, Default)]
pub(crate) struct Function{
    pub(crate) inputs: Vec<String>,
    variables: HashMap<String, Expression>,
    operations: Vec<Operation>,
    output: Expression,

    pub(crate) runtime_function: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct ParentVariables{
    pub inputs: HashMap<String, Value>,
    pub variables: HashMap<String, Value>,
    pub other: HashMap<String, Value>
}

impl Function {
    fn evaluate(&self, rd: &RuntimeData, inputs: HashMap<String, Value>) -> Result<Value> {
        let mut validated_inputs: HashMap<String, Value> = HashMap::new();

        for input_name in self.inputs.iter() {
            let input = inputs.get(input_name).ok_or_else(|| anyhow::anyhow!("Input \"{}\" missing!", input_name))?;
            validated_inputs.insert(input_name.clone(), input.clone());
        }

        if let Some(runtime_function) = &self.runtime_function {
            let func = rd.get_function(runtime_function).cloned()?;

            return func(validated_inputs);
        } else {
            let mut parent_variables = ParentVariables::default();

            parent_variables.inputs = validated_inputs.clone();

            let mut function_variables: HashMap<String, Value> = HashMap::new();

            for (var_name, var_expression) in self.variables.iter() {
                let eval = var_expression.evaluate(rd, &parent_variables)?;
                function_variables.insert(var_name.to_string(), eval);
            }

            parent_variables.variables = function_variables;

            for operation in &self.operations {
                let reason = operation.evaluate(rd, &mut parent_variables)?;

                if matches!(reason, ReturnReason::Return) {
                    break;
                }

                if !matches!(reason, ReturnReason::Done) {
                    bail!("Invalid return reason!");
                }
            }

            self.output.evaluate(rd, &parent_variables)
        }
    }
}

pub fn eval_value_function(val: Value, rd: &RuntimeData, inputs: HashMap<String, Value>) -> Result<Value> {
    let function: Function = serde_json::from_value(val)?;
    function.evaluate(rd, inputs)
}