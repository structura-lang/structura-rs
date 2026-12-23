mod interpreter;

use std::fs;
use serde_json::Value;
use interpreter::interpreter::execute;


fn main() {
    let program_file = fs::read_to_string("program.json").expect("Failed to read program file!");
    let data_file = fs::read_to_string("data.json").expect("Failed to read data file!");

    let program: Value = serde_json::from_str(program_file.as_str()).expect("Failed to parse program file!");
    let data: Value = serde_json::from_str(data_file.as_str()).expect("Failed to parse data file!");

    let result = execute(program, data).expect("Failed to execute program");

    println!("{}", result);
}
