use std::collections::HashMap;

use serde::{Serialize, Deserialize};
use serde_json::Value;
use anyhow::{Ok, Result, bail};

use crate::interpreter::functions::{ParentVariables, eval_value_function};
use crate::interpreter::runtime::RuntimeData;
use crate::interpreter::utils::{get_path, value_to_strings};

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Expression{
    #[serde(rename="type")]
    expression_type: String,

    data: Value
}

impl Expression {
    pub fn evaluate(&self, rd: &RuntimeData, parent_variables: &ParentVariables) -> Result<Value> {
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
            "runtime" => {
                let runtime_value_name = self.data.as_str().ok_or_else(|| anyhow::anyhow!("\"data\" field is not a string!"))?;

                rd.get_var(runtime_value_name)
            }
            "get" => {
                let data = self.data.as_object().ok_or_else(|| anyhow::anyhow!("\"data\" field is not a map!"))?;
                let from_expression = data.get("from").ok_or_else(|| anyhow::anyhow!("\"from\" expression missing!"))?;
                let from = eval_value_expression(from_expression.clone(), rd, parent_variables)?;

                let path_exists = data.contains_key("path");
                let index_exists = data.contains_key("index");

                if path_exists && index_exists {
                    bail!("\"path\" and \"index\" are mutually exclusive!");
                }

                if !path_exists && !index_exists {
                    bail!("\"path\" or \"index\" expressions missing!");
                }

                if path_exists {
                    let path_expression = data.get("path").ok_or_else(|| anyhow::anyhow!("\"path\" expression missing!"))?;

                    let path_value = eval_value_expression(path_expression.clone(), rd, parent_variables)?;
                    let path = value_to_strings(&path_value)?;
                    
                    return get_path(&from, &path);
                }

                if index_exists {
                    let index_expression = data.get("index").ok_or_else(|| anyhow::anyhow!("\"path\" expression missing!"))?;

                    let index_value = eval_value_expression(index_expression.clone(), rd, parent_variables)?;
                    let index = usize::try_from(
                        index_value.as_i64().ok_or_else(|| anyhow::anyhow!("\"index\" is not an integer!"))?
                    ).map_err(|_| anyhow::anyhow!("\"index\" cannot be negative!"))?;

                    let from_array = from.as_array().ok_or_else(|| anyhow::anyhow!("\"from\" expression returned wrong type!"))?;

                    return from_array.get(index).ok_or_else(|| anyhow::anyhow!("\"index\" value out of bounds!")).cloned();
                }

                bail!("This error should be unreachable. How did you get here?");
            }
            "call" => {
                let data = self.data.as_object().ok_or_else(|| anyhow::anyhow!("\"data\" field is not a map!"))?;

                let function_expression = data.get("function").ok_or_else(|| anyhow::anyhow!("\"function\" expression missing!"))?;
                let function = eval_value_expression(function_expression.clone(), rd, parent_variables)?;

                let input_expressions = data.get("inputs_from").ok_or_else(|| anyhow::anyhow!("\"inputs_from\" expression missing!"))?;
                let input_expressions_map = input_expressions.as_object().ok_or_else(|| anyhow::anyhow!("\"inputs_from\" is not an array"))?;

                let mut inputs: HashMap<String, Value> = Default::default();

                for (input_name, input_expression) in input_expressions_map.iter() {
                    let input = eval_value_expression(input_expression.clone(), rd, parent_variables)?;

                    inputs.insert(input_name.to_string(), input);
                }

                eval_value_function(function, rd, inputs)
            }
            "loop" => {
                let loop_object = self.data.as_str().ok_or_else(|| anyhow::anyhow!("\"data\" field is not a string!"))?;

                let loop_data_value = parent_variables.other.get("loop").ok_or_else(|| anyhow::anyhow!("Cannot evaluate \"loop\" expression outside loop!"))?;
                let loop_data = loop_data_value.as_object().ok_or_else(|| anyhow::anyhow!("Invalid loop data!"))?;

                loop_data.get(loop_object).ok_or_else(|| anyhow::anyhow!("Loop object does not exist!")).cloned()
            }
            _ => anyhow::bail!("Unknown expression type: {}", expression_type)
        }
    }
}

pub fn eval_value_expression(val: Value, rd: &RuntimeData, parent_variables: &ParentVariables) -> Result<Value> {
    let expression: Expression = serde_json::from_value(val)?;
    expression.evaluate(rd, parent_variables)
}