use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use serde_json::{Value, Map};
use anyhow::{Ok, Result, bail};

use crate::interpreter::expressions::Expression;
use crate::interpreter::runtime::RuntimeData;
use crate::interpreter::{expressions::eval_value_expression, functions::ParentVariables};
use crate::interpreter::utils::{value_to_strings, set_path, delete_path};

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Operation {
    #[serde(rename="type")]
    operation_type: String,

    arguments: HashMap<String, Value>
}
#[derive(Debug)]
pub enum ReturnReason {
    Done,
    Return,
    Break,
    Continue
}

impl Operation {
    pub fn evaluate(&self, rd: &RuntimeData, parent_variables: &mut ParentVariables) -> Result<ReturnReason> {
        let operation_type = self.operation_type.as_str();

        match operation_type {
            "store" => {
                let value_expression = self.arguments.get("value").ok_or_else(|| anyhow::anyhow!("\"arguments/value\" expression missing!"))?;
                let target_expression = self.arguments.get("target_var").ok_or_else(|| anyhow::anyhow!("\"arguments/target_var\" expression missing!"))?;

                let value = eval_value_expression(value_expression, rd, parent_variables)?;
                let target = eval_value_expression(target_expression, rd, parent_variables)?;

                let target_str = target.as_str().ok_or_else(|| anyhow::anyhow!("target_var is not a string!"))?;

                let target = parent_variables.variables.get_mut(target_str).ok_or_else(|| anyhow::anyhow!("Target variable does not exist!"))?;

                *target = value;

                return Ok(ReturnReason::Done);
            },
            "set" => {
                let value_expression = self.arguments.get("value").ok_or_else(|| anyhow::anyhow!("\"arguments/value\" expression missing!"))?;
                let value = eval_value_expression(value_expression, rd, parent_variables)?;

                let path_exists = self.arguments.contains_key("path");
                let index_exists = self.arguments.contains_key("index");

                if path_exists && index_exists {
                    bail!("\"path\" and \"index\" are mutually exclusive!");
                }

                if !path_exists && !index_exists {
                    bail!("\"path\" or \"index\" expressions missing!");
                }

                let target_expression = self.arguments.get("target_var").ok_or_else(|| anyhow::anyhow!("\"arguments/target_var\" expression missing!"))?;
                let target = eval_value_expression(target_expression, rd, parent_variables)?;
                let target_str = target.as_str().ok_or_else(|| anyhow::anyhow!("target_var is not a string!"))?;

                if path_exists {
                    let path_expression = self.arguments.get("path").ok_or_else(|| anyhow::anyhow!("\"path\" expression missing!"))?;

                    let path_value = eval_value_expression(path_expression, rd, parent_variables)?;
                    let path = value_to_strings(&path_value)?;

                    let target_map = parent_variables.variables.get_mut(target_str).ok_or_else(|| anyhow::anyhow!("Variable \"{}\" does not exist!", target_str))?;

                    set_path(target_map, &path, &value)?;
                    
                    return Ok(ReturnReason::Done);
                }

                if index_exists {
                    let index_expression = self.arguments.get("index").ok_or_else(|| anyhow::anyhow!("\"index\" expression missing!"))?;

                    let index_value = eval_value_expression(index_expression, rd, parent_variables)?;
                    let index = usize::try_from(
                        index_value.as_i64().ok_or_else(|| anyhow::anyhow!("\"index\" is not an integer!"))?
                    ).map_err(|_| anyhow::anyhow!("\"index\" cannot be negative!"))?;

                    let target_map = parent_variables.variables.get_mut(target_str).ok_or_else(|| anyhow::anyhow!("Variable \"{}\" does not exist!", target_str))?;
                    let target_array = target_map.as_array_mut().ok_or_else(|| anyhow::anyhow!("Target is not an array"))?;

                    if index >= target_array.len() {
                        bail!("Index out of range!");
                    }

                    target_array[index] = value;

                    return Ok(ReturnReason::Done);
                }

                bail!("This error should be unreachable. How did you get here?");
            }
            "append" => {
                let value_expression = self.arguments.get("value").ok_or_else(|| anyhow::anyhow!("\"arguments/value\" expression missing!"))?;
                let value = eval_value_expression(value_expression, rd, parent_variables)?;

                let target_expression = self.arguments.get("target_var").ok_or_else(|| anyhow::anyhow!("\"arguments/target_var\" expression missing!"))?;
                let target = eval_value_expression(target_expression, rd, parent_variables)?;
                let target_str = target.as_str().ok_or_else(|| anyhow::anyhow!("target_var is not a string!"))?;

                let target_map = parent_variables.variables.get_mut(target_str).ok_or_else(|| anyhow::anyhow!("Variable \"{}\" does not exist!", target_str))?;
                let target_array = target_map.as_array_mut().ok_or_else(|| anyhow::anyhow!("Target is not an array"))?;

                target_array.push(value);

                return Ok(ReturnReason::Done);
            }
            "remove" => {
                let path_exists = self.arguments.contains_key("path");
                let index_exists = self.arguments.contains_key("index");

                if path_exists && index_exists {
                    bail!("\"path\" and \"index\" are mutually exclusive!");
                }

                if !path_exists && !index_exists {
                    bail!("\"path\" or \"index\" expressions missing!");
                }

                let target_expression = self.arguments.get("target_var").ok_or_else(|| anyhow::anyhow!("\"arguments/target_var\" expression missing!"))?;
                let target = eval_value_expression(target_expression, rd, parent_variables)?;
                let target_str = target.as_str().ok_or_else(|| anyhow::anyhow!("target_var is not a string!"))?;

                if path_exists {
                    let path_expression = self.arguments.get("path").ok_or_else(|| anyhow::anyhow!("\"path\" expression missing!"))?;

                    let path_value = eval_value_expression(path_expression, rd, parent_variables)?;
                    let path = value_to_strings(&path_value)?;

                    let target_map = parent_variables.variables.get_mut(target_str).ok_or_else(|| anyhow::anyhow!("Variable \"{}\" does not exist!", target_str))?;

                    delete_path(target_map, &path)?;

                    return Ok(ReturnReason::Done);
                }

                if index_exists {
                    let index_expression = self.arguments.get("index").ok_or_else(|| anyhow::anyhow!("\"index\" expression missing!"))?;

                    let index_value = eval_value_expression(index_expression, rd, parent_variables)?;
                    let index = usize::try_from(
                        index_value.as_i64().ok_or_else(|| anyhow::anyhow!("\"index\" is not an integer!"))?
                    ).map_err(|_| anyhow::anyhow!("\"index\" cannot be negative!"))?;

                    let target_map = parent_variables.variables.get_mut(target_str).ok_or_else(|| anyhow::anyhow!("Variable \"{}\" does not exist!", target_str))?;
                    let target_array = target_map.as_array_mut().ok_or_else(|| anyhow::anyhow!("Target is not an array"))?;

                    if index >= target_array.len() {
                        bail!("Index out of range!");
                    }

                    target_array.remove(index);
                    return Ok(ReturnReason::Done);
                }

                bail!("This error should be unreachable. How did you get here?");
            }
            "if" => {
                let condition_expression = self.arguments.get("condition").ok_or_else(|| anyhow::anyhow!("\"arguments/condition\" expression missing!"))?;
                let condition_value = eval_value_expression(condition_expression, rd, parent_variables)?;
                let conndition = &condition_value.as_bool().ok_or_else(|| anyhow::anyhow!("condition is not a boolean!"))?;

                let then_expression = self.arguments.get("then").ok_or_else(|| anyhow::anyhow!("\"arguments/then\" operations list missing!"))?;
                let then_operations = then_expression.as_array().ok_or_else(|| anyhow::anyhow!("\"arguments/then\" is not a list of operations!"))?;

                let else_expression = self.arguments.get("else").ok_or_else(|| anyhow::anyhow!("\"arguments/else\" operations list missing!"))?;
                let else_operations = else_expression.as_array().ok_or_else(|| anyhow::anyhow!("\"arguments/else\" is not a list of operations!"))?;

                if *conndition {
                    for operation in then_operations {
                        let reason = eval_value_operation(operation, rd, parent_variables)?;

                        if !matches!(reason, ReturnReason::Done) {
                            return Ok(reason);
                        }
                    }
                } else {
                        for operation in else_operations {
                        let reason = eval_value_operation(operation, rd, parent_variables)?;

                        if !matches!(reason, ReturnReason::Done) {
                            return Ok(reason);
                        }
                    }
                }

                return Ok(ReturnReason::Done);
            }
            "while" => {
                let condition_value = self.arguments.get("condition").ok_or_else(|| anyhow::anyhow!("\"arguments/condition\" expression missing!"))?;
                let condition_expression = Expression::deserialize(condition_value)?;

                let operations_expression = self.arguments.get("operations").ok_or_else(|| anyhow::anyhow!("\"arguments/operations\" operations list missing!"))?.as_array().ok_or_else(|| anyhow::anyhow!("Failed to deserialize operations!"))?;
                let operations: Vec<Operation> = serde_json::from_value(Value::Array(operations_expression.to_vec()))?;

                'outer: loop {
                    let condition_value = condition_expression.evaluate(rd, parent_variables)?;
                    let condition = condition_value.as_bool().ok_or_else(|| anyhow::anyhow!("condition is not a boolean!"))?;

                    if !condition {
                        break;
                    }

                    for operation in &operations {
                        let reason = operation.evaluate(rd,  parent_variables)?;

                        if matches!(reason, ReturnReason::Return) {
                            return Ok(reason);
                        }

                        if matches!(reason, ReturnReason::Break) {
                            break 'outer;
                        }

                        if matches!(reason, ReturnReason::Continue) {
                            continue 'outer;
                        }
                    }
                }

                return Ok(ReturnReason::Done);
            }
            "for_each" => {
                let in_expression = self.arguments.get("in").ok_or_else(|| anyhow::anyhow!("\"arguments/in\" expression missing!"))?;
                let in_value = eval_value_expression(in_expression, rd, parent_variables)?;
                let in_array = in_value.as_array().ok_or_else(|| anyhow::anyhow!("condition is not an array!"))?;

                let operations_expression = self.arguments.get("operations").ok_or_else(|| anyhow::anyhow!("\"arguments/operations\" operations list missing!"))?.as_array().ok_or_else(|| anyhow::anyhow!("Failed to deserialize operations!"))?;
                let operations: Vec<Operation> = serde_json::from_value(Value::Array(operations_expression.to_vec()))?;

                let previous_loop_context = parent_variables.other.remove("loop");

                let result = (|| -> Result<ReturnReason> {
                    'outer: for (index, item) in in_array.iter().enumerate() {
                        let mut loop_vars = Map::new();
                        loop_vars.insert("index".into(), Value::Number(index.into()));
                        loop_vars.insert("item".into(), item.clone());

                        parent_variables.other.insert(
                            "loop".into(),
                            Value::Object(loop_vars),
                        );

                        for operation in &operations {
                            let reason = operation.evaluate(rd, parent_variables)?;

                            match reason {
                                ReturnReason::Return => return Ok(ReturnReason::Return),
                                ReturnReason::Break => break 'outer,
                                ReturnReason::Continue => continue 'outer,
                                ReturnReason::Done => {}
                            }
                        }
                    }

                    Ok(ReturnReason::Done)
                })();

                parent_variables.other.remove("loop");

                if let Some(previous) = previous_loop_context {
                    parent_variables.other.insert("loop".into(), previous);
                }

                return result;
            }
            "return" => {
                Ok(ReturnReason::Return)
            }
            "break" => {
                Ok(ReturnReason::Break)
            }
            "continue" => {
                Ok(ReturnReason::Continue)
            }
            _ => anyhow::bail!("Unknown operation type: {}", operation_type)
        }
    }
}

pub fn eval_value_operation(val: &Value, rd: &RuntimeData, parent_variables: &mut ParentVariables) -> Result<ReturnReason> {
    let operation = Operation::deserialize(val)?;
    operation.evaluate(rd, parent_variables)
}