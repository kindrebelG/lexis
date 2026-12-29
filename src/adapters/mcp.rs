//! A Model Context Protocol server over newline-delimited JSON-RPC. Knows the
//! protocol and nothing about lexis: tools come from outside.

use serde_json::{json, Value};
use std::io::{BufRead, Read, Write};

/// Newest first. A client that asks for another one is offered the newest.
const VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
/// Requests are a few hundred bytes; anything like this is a mistake.
const MAX_LINE: u64 = 1024 * 1024;
/// Ids are repeated in answers.
const MAX_ID: usize = 200;

pub trait Toolbox {
    fn instructions(&self) -> &str;
    /// Tool definitions as the protocol lists them.
    fn list(&self) -> Value;
    /// `None`: no such tool. `Some(Err(_))`: the tool ran and failed. A text
    /// is handed on as it is, anything else as data.
    fn call(&self, name: &str, arguments: &Value) -> Option<Result<Value, String>>;
}

const PARSE: i64 = -32700;
const INVALID: i64 = -32600;
const NO_METHOD: i64 = -32601;
const BAD_PARAMS: i64 = -32602;

/// Answer requests until the input ends.
pub fn serve(mut input: impl BufRead, mut output: impl Write, tools: &dyn Toolbox) -> std::io::Result<()> {
    loop {
        let mut line = Vec::new();
        if (&mut input).take(MAX_LINE + 1).read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        let reply = if line.len() as u64 > MAX_LINE && line.last() != Some(&b'\n') {
            skip_line(&mut input)?;
            Some(failure(Value::Null, INVALID, "message too long"))
        } else if line.iter().all(u8::is_ascii_whitespace) {
            None
        } else {
            match serde_json::from_slice::<Value>(&line) {
                Ok(message) => answer(&message, tools),
                Err(_) => Some(failure(Value::Null, PARSE, "not JSON")),
            }
        };
        if let Some(reply) = reply {
            serde_json::to_writer(&mut output, &reply)?;
            output.write_all(b"\n")?;
            output.flush()?;
        }
    }
}

fn skip_line(input: &mut impl BufRead) -> std::io::Result<()> {
    loop {
        let buffer = input.fill_buf()?;
        let (used, ended) = match buffer.iter().position(|b| *b == b'\n') {
            Some(i) => (i + 1, true),
            None => (buffer.len(), buffer.is_empty()),
        };
        input.consume(used);
        if ended {
            return Ok(());
        }
    }
}

fn success(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn failure(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn answer(message: &Value, tools: &dyn Toolbox) -> Option<Value> {
    let method = message["method"].as_str();
    let id = match message.get("id") {
        // Notifications, and answers to questions we never ask, get no reply.
        None if method.is_some() => return None,
        Some(_) if method.is_none() && (message.get("result").is_some() || message.get("error").is_some()) => return None,
        Some(id) if id.is_number() || id.as_str().is_some_and(|s| s.len() <= MAX_ID) => id.clone(),
        _ => return Some(failure(Value::Null, INVALID, "not a request")),
    };
    let Some(method) = method.filter(|_| message["jsonrpc"] == "2.0") else {
        return Some(failure(id, INVALID, "not a JSON-RPC 2.0 request"));
    };
    let params = &message["params"];
    Some(match method {
        "initialize" => {
            let asked = params["protocolVersion"].as_str();
            let version = VERSIONS.iter().find(|v| Some(**v) == asked).unwrap_or(&VERSIONS[0]);
            success(id, json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "lexis", "version": env!("CARGO_PKG_VERSION") },
                "instructions": tools.instructions(),
            }))
        }
        "ping" => success(id, json!({})),
        "tools/list" => success(id, json!({ "tools": tools.list() })),
        "tools/call" => {
            let none = json!({});
            let arguments = params.get("arguments").filter(|a| !a.is_null()).unwrap_or(&none);
            match params["name"].as_str().and_then(|name| tools.call(name, arguments)) {
                None => failure(id, BAD_PARAMS, "no such tool"),
                Some(Ok(Value::String(text))) => success(id, json!({ "content": [{ "type": "text", "text": text }], "isError": false })),
                Some(Ok(v)) => success(id, json!({ "content": [{ "type": "text", "text": v.to_string() }], "structuredContent": v, "isError": false })),
                Some(Err(why)) => success(id, json!({ "content": [{ "type": "text", "text": why }], "isError": true })),
            }
        }
        _ => failure(id, NO_METHOD, "no such method"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    impl Toolbox for Echo {
        fn instructions(&self) -> &str {
            "echo"
        }
        fn list(&self) -> Value {
            json!([{ "name": "echo" }])
        }
        fn call(&self, name: &str, arguments: &Value) -> Option<Result<Value, String>> {
            (name == "echo").then(|| if arguments["fail"] == true { Err("asked to fail".into()) } else { Ok(arguments.clone()) })
        }
    }

    fn talk(input: &str) -> Vec<Value> {
        let mut out = vec![];
        serve(input.as_bytes(), &mut out, &Echo).unwrap();
        String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    #[test]
    fn unknown_versions_are_offered_the_newest() {
        let ask = |v: &str| talk(&format!("{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{{\"protocolVersion\":\"{v}\"}}}}\n"))[0]["result"]["protocolVersion"].clone();
        assert_eq!(ask("2025-06-18"), "2025-06-18");
        assert_eq!(ask("1999-01-01"), VERSIONS[0]);
    }

    #[test]
    fn errors_are_answered_and_the_conversation_goes_on() {
        let long = format!("\"{}\"\n", "x".repeat(MAX_LINE as usize + 10));
        let replies = talk(&format!(
            "nonsense\n\n[]\n{{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}}\n\
             {{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"nope\"}}\n{long}\
             {{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{{\"name\":\"nope\"}}}}\n\
             {{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{{\"name\":\"echo\",\"arguments\":{{\"fail\":true}}}}}}\n\
             {{\"jsonrpc\":\"2.0\",\"id\":\"five\",\"method\":\"ping\"}}\n"
        ));
        let codes: Vec<i64> = replies.iter().filter_map(|r| r["error"]["code"].as_i64()).collect();
        assert_eq!(codes, [PARSE, INVALID, NO_METHOD, INVALID, BAD_PARAMS]);
        assert_eq!(replies[5]["result"]["isError"], true);
        let long_id = format!("{{\"jsonrpc\":\"2.0\",\"id\":\"{}\",\"method\":\"ping\"}}\n", "x".repeat(MAX_ID + 1));
        assert_eq!((&talk(&long_id)[0]["id"], &talk(&long_id)[0]["error"]["code"]), (&Value::Null, &json!(INVALID)));
        assert_eq!(replies[6], json!({ "jsonrpc": "2.0", "id": "five", "result": {} }));
    }
}
