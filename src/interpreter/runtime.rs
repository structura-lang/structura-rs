use std::collections::HashMap;
use serde_json::Value;
use anyhow::{Ok, Result};

use crate::interpreter::functions::Function;

pub type RuntimeFunction = fn(inputs: HashMap<String, Value>) -> Result<Value>;

#[derive(Debug, Default)]
pub struct RuntimeData{
    values: HashMap<String, Value>,
    functions: HashMap<String, (RuntimeFunction, Vec<String>)>
}

impl RuntimeData {
    #[allow(dead_code)]
    pub fn register_value(&mut self, name: &str, value: Value) {
        self.values.insert(name.to_string(), value);
    }

    #[allow(dead_code)]
    pub fn register_function(&mut self, name: &str, function: RuntimeFunction, inputs: Vec<String>) {
        self.functions.insert(name.to_string(), (function, inputs));
    }

    pub(crate) fn get_var(&self, name: &str) -> Result<Value> {
        if let Some(value) = self.values.get(name) {
            return Ok(value.clone());
        }

        if let Some((_, inputs)) = self.functions.get(name) {
            let mut func = Function::default();
            func.inputs = inputs.to_vec();
            func.runtime_function = Some(name.to_string());

            return Ok(serde_json::to_value(&func)?);
        }

        Err(anyhow::anyhow!("Variable '{}' not found", name))
    }

    pub(crate) fn get_function(&self, name: &str) -> Result<&RuntimeFunction> {
        if let Some((func,_)) = self.functions.get(name) {
            return Ok(func);
        }

        Err(anyhow::anyhow!("Function '{}' not found", name))
    }
}
