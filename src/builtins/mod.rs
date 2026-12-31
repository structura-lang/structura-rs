use crate::builtins::data::{equal, length};
use crate::builtins::logic::{and, not, or};
use crate::builtins::math::{add, divide, greater_than, less_than, math_equal, modulo, multiply, subtract};
use crate::interpreter::runtime::RuntimeData;

mod math;
mod data;
mod logic;

pub fn register_runtime(runtime_data: &mut RuntimeData) {
    // math
    runtime_data.register_function("add", add, vec![
        "a".to_string(),
        "b".to_string(),
    ]);
    runtime_data.register_function("subtract", subtract, vec![
        "a".to_string(),
        "b".to_string(),
    ]);
    runtime_data.register_function("multiply", multiply, vec![
        "a".to_string(),
        "b".to_string(),
    ]);
    runtime_data.register_function("divide", divide, vec![
        "a".to_string(),
        "b".to_string(),
    ]);
    runtime_data.register_function("modulo", modulo, vec![
        "a".to_string(),
        "b".to_string(),
    ]);
    runtime_data.register_function("less_than", less_than, vec![
        "a".to_string(),
        "b".to_string(),
    ]);
    runtime_data.register_function("greater_than", greater_than, vec![
        "a".to_string(),
        "b".to_string(),
    ]);
    runtime_data.register_function("math_equal", math_equal, vec![
        "a".to_string(),
        "b".to_string(),
    ]);

    // data
    runtime_data.register_function("length", length, vec![
        "arr".to_string(),
    ]);
    runtime_data.register_function("equal", equal, vec![
        "a".to_string(),
        "b".to_string(),
    ]);

    // logic
    runtime_data.register_function("and", and, vec![
        "a".to_string(),
        "b".to_string(),
    ]);
    runtime_data.register_function("or", or, vec![
        "a".to_string(),
        "b".to_string(),
    ]);
    runtime_data.register_function("not", not, vec![
        "a".to_string(),
    ]);
}