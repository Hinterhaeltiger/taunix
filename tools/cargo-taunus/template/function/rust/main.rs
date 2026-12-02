//! {title} ({app_id}): an AI function. {description}
//! The arguments (function.json `parameters`) come as one JSON object on stdin; the result goes to stdout as JSON.
use serde_json::{json, Value};
use std::io::Read;

fn main() {
    let mut input = String::new();
    let result = std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|e| e.to_string())
        .and_then(|_| serde_json::from_str::<Value>(&input).map_err(|e| format!("the arguments are not JSON: {e}")))
        .and_then(|args| call(&args));
    match result {
        Ok(v) => println!("{v}"),
        Err(e) => {
            println!("{}", json!({ "error": e }));
            std::process::exit(1);
        }
    }
}

fn call(args: &Value) -> Result<Value, String> {
    let who = args.get("who").and_then(Value::as_str).ok_or("\"who\" is missing")?;
    Ok(json!({ "greeting": format!("Hello, {who}!") }))
}
