use std::collections::HashMap;
use serde_json::Value;
use anyhow::Result;

use crate::interpreter::functions::Function;

pub type RuntimeFunction = fn(inputs: HashMap<String, Value>) -> Result<Value>;

#[derive(Debug, Default)]
pub struct RuntimeData{
    values: HashMap<String, Value>,
    functions: HashMap<String, Function>
}

impl RuntimeData {
        fn register_value(&mut self, name: String, value: Value) {
            self.values.insert(name, value);
        }

        fn register_function(&mut self, name: String, function: RuntimeFunction, inputs: Vec<String>) {
            let mut func = Function::default();
            func.inputs = inputs;
            func.runtime_function = Some(function);

            self.functions.insert(name, func);
        }
}