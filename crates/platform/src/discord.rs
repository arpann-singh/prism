//! Direct Discord Local IPC (`\\.\pipe\discord-ipc-0..9`).
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};

fn encode_frame(opcode: u32, json: &str) -> Vec<u8> {
    let bytes = json.as_bytes();
    let mut out = Vec::with_capacity(8 + bytes.len());
    out.extend_from_slice(&opcode.to_le_bytes());
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
    out
}

fn read_frame(f: &mut File) -> Option<(u32, String)> {
    let mut hdr = [0u8; 8];
    f.read_exact(&mut hdr).ok()?;
    let opcode = u32::from_le_bytes(hdr[0..4].try_into().ok()?);
    let len = u32::from_le_bytes(hdr[4..8].try_into().ok()?) as usize;
    if len > 256 * 1024 {
        return None;
    }
    let mut buf = vec![0u8; len];
    f.read_exact(&mut buf).ok()?;
    Some((opcode, String::from_utf8_lossy(&buf).into_owned()))
}

fn json_str<'a>(src: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{key}\":\"");
    let start = src.find(&pat)? + pat.len();
    let end = src[start..].find('"')?;
    let val = &src[start..start + end];
    (!val.is_empty()).then_some(val)
}

/// Connects to Discord's local IPC pipe with `client_id` and returns the signed-in Discord user name on READY.
pub fn connect(client_id: &str) -> Option<String> {
    let id = client_id.trim();
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    for idx in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{idx}");
        let Ok(mut pipe) = OpenOptions::new().read(true).write(true).open(&path) else { continue };
        let handshake = format!(r#"{{"v":1,"client_id":"{id}"}}"#);
        if pipe.write_all(&encode_frame(0, &handshake)).is_err() {
            continue;
        }
        if let Some((_, body)) = read_frame(&mut pipe) {
            if body.contains("\"READY\"") {
                let user = json_str(&body, "global_name").or_else(|| json_str(&body, "username")).unwrap_or("Connected");
                return Some(user.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_round_trip_and_user_parse() {
        let f = encode_frame(0, r#"{"v":1,"client_id":"123"}"#);
        assert_eq!(u32::from_le_bytes(f[0..4].try_into().unwrap()), 0);
        assert_eq!(u32::from_le_bytes(f[4..8].try_into().unwrap()) as usize, f.len() - 8);
        let ready = r#"{"cmd":"DISPATCH","evt":"READY","data":{"user":{"username":"arpan","global_name":"Arpan"}}}"#;
        assert_eq!(json_str(ready, "global_name"), Some("Arpan"));
        assert_eq!(json_str(ready, "username"), Some("arpan"));
    }
}
