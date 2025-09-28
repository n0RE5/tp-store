use tp::{KvStore, Value};

pub async fn process_command(command: &str, store: &KvStore) -> anyhow::Result<String> {
    let parts: Vec<&str> = command.trim().split_whitespace().collect();

    if parts.is_empty() {
        return Ok("ERROR: Command is empty".to_string());
    }

    match parts[0].to_uppercase().as_str() {
        "SET" => {
            if parts.len() < 3 {
                return Ok("ERROR: SET requires key and value".to_string())
            }
            let key = parts[1].to_string();
            let value = Value::String(parts[2..].join(" "));
            store.set(key, value)?;
            Ok("OK".to_string())
        },
        "GET" => {
            if parts.len() != 2 {
                return Ok("ERROR: GET requires key".to_string())
            }
            let key = parts[1].to_string();
            match store.get(&key)? {
                Some(value) => Ok(format!("{:?}", value)),
                None => Ok("(nil)".to_string()),
            }
        },
        "DEL" => {
            if parts.len() != 2 {
                return Ok("ERROR: DEL requires key".to_string())
            }
            let key = parts[1].to_string();
            let deleted = store.delete(&key)?;
            Ok(if deleted { "1".to_string() } else { "0".to_string() })
        },
        "KEYS" => {
            let keys = store.keys();
            Ok(keys?.join("\n"))
        },
        "PING" => Ok("PONG".to_string()),
        _ => Ok("ERROR: Unknown command".to_string()),
    }
}