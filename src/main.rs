mod interpreter;
mod builtins;

use std::fs;
use serde_json::Value;
use interpreter::interpreter::execute;
use interpreter::runtime::RuntimeData;
use builtins::register_runtime;


fn main() {
    let program_file = fs::read_to_string("program.json").expect("Failed to read program file!");
    let data_file = fs::read_to_string("data.json").expect("Failed to read data file!");

    let program: Value = serde_json::from_str(program_file.as_str()).expect("Failed to parse program file!");
    let data: Value = serde_json::from_str(data_file.as_str()).expect("Failed to parse data file!");

    let mut rd = RuntimeData::default();
    register_runtime(&mut rd);

    let result = execute(program, data, &rd).expect("Failed to execute program");

    println!("{}", result);
}