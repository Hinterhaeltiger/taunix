//! Chat with Claude: when a Claude account is set and Settings › Accounts › Claude allows it, questions go to
//! taunus-accountsd (`{"ask"}` with this chat's own conversation), which runs Claude with its tools and the skills.
//! The answer comes in one piece.
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

fn request(req: Value, wait: Duration) -> Result<Value, String> {
    let path = taunus_core::paths::runtime_dir().join("taunus-accountsd.sock");
    let mut s = UnixStream::connect(path).map_err(|_| "the accounts service is not running".to_string())?;
    s.set_read_timeout(Some(wait)).ok();
    let mut req = req;
    req["rid"] = json!(3);
    s.write_all(format!("{req}\n").as_bytes()).map_err(|e| e.to_string())?;
    for line in BufReader::new(s).lines() {
        let line = line.map_err(|_| "no answer in time".to_string())?;
        match serde_json::from_str::<Value>(&line) {
            Ok(v) if v["reply"] == 3 => return Ok(v),
            _ => {}
        }
    }
    Err("the accounts service closed the connection".into())
}

/// Questions go to Claude.
pub fn enabled() -> bool {
    if !taunus_core::settings::Settings::load().assistant_claude() {
        return false;
    }
    request(json!({"state": true}), Duration::from_secs(3))
        .is_ok_and(|v| v["accounts"].as_array().into_iter().flatten().any(|a| a["kind"] == "claude" && a["has_secret"] == true))
}

/// `convo`: the conversation, ending with the question (user/assistant turns; no system prompt).
pub fn ask(convo: &[(String, String)]) -> Result<String, String> {
    let (q, earlier) = convo.split_last().ok_or("nothing to ask")?;
    let earlier: Vec<Value> = earlier.iter().filter(|(r, _)| r != "system").map(|(r, c)| json!({"role": r, "content": c})).collect();
    let v = request(json!({"ask": q.1, "conversation": earlier}), Duration::from_secs(150))?;
    match v["answer"].as_str() {
        Some(a) => Ok(a.to_string()),
        None => Err(v["error"].as_str().unwrap_or("Claude did not answer").to_string()),
    }
}
