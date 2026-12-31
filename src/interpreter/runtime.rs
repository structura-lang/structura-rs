use std::collections::HashMap;
use serde_json::Value;
use anyhow::{Ok, Result};

use crate::interpreter::functions::Function;

pub type RuntimeFunction = fn(inputs: HashMap<String, Value>) -> Result<Value>;

#[derive(Debug, Default)]
pub struct RuntimeData{
    values: HashMap<String, Value>,
    functions: HashMap<String, Function>
}

impl RuntimeData {
    pub fn register_value(&mut self, name: &str, value: Value) {
        self.values.insert(name.to_string(), value);
    }

    pub fn register_function(&mut self, name: &str, function: RuntimeFunction, inputs: Vec<String>) {
        let mut func = Function::default();
        func.inputs = inputs;
        func.runtime_function = Some(function);

        self.functions.insert(name.to_string(), func);
    }

    pub(crate) fn get_var(&self, name: &str) -> Result<Value> {
        if self.values.contains_key(name) {
            return Ok(self.values.get(name).cloned().unwrap_or(Value::Null));
        }

        Ok(Value::Null)
    }
}