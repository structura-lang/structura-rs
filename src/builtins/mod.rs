use crate::builtins::math::{add, divide, greater_than, less_than, math_equal, modulo, multiply, subtract};
use crate::interpreter::runtime::RuntimeData;

mod math;

pub fn register_runtime(runtime_data: &mut RuntimeData) {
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
    runtime_data.register_function("devide", divide, vec![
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
}