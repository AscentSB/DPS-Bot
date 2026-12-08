//! `/apikey key:<key>`: whitelisted users swap the Hypixel API key from a DM with the bot. Rust only (no JS
//! counterpart).
//!
//! Allowed users: `API_KEY_USERS` (comma or space separated Discord user ids or usernames) plus `OWNER_ID`. An all-digit
//! entry matches the user id, anything else the username (unique on Discord; ids are safer, since a username freed by
//! one person can be claimed by another). The key is checked
//! with one Hypixel request, used at once, and saved to `API_KEY_FILE` (default `hypixel_key`) so it survives
//! restarts. The saved key records which `HYPIXEL_API_KEY` it replaced: when `.env` gets a different key later, the
//! `.env` key wins again, so editing `.env` by hand keeps working.

use std::sync::OnceLock;

use dps_skyblock::hypixel::{check_api_key, set_api_key};
use serde_json::{json, Value};

use crate::transport::{Interaction, Message};

const NOT_ALLOWED: &str = "You are not allowed to change the bot's Hypixel API key.";
const DM_ONLY: &str = "Use /apikey in a DM with the bot.";
const BAD_FORMAT: &str = "That doesn't look like a Hypixel API key (xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx).";

/// The /apikey registration body.
pub fn registration() -> Value {
    json!({
        "name": "apikey",
        "description": "Set the bot's Hypixel API key (allowed users only)",
        "type": 1,
        // Guild install, bot DMs only. A DM command must be global: guild commands never show in DMs.
        "integration_types": [0],
        "contexts": [1],
        "options": [{"type": 3, "name": "key", "description": "The new Hypixel API key", "required": true}],
    })
}

fn allowed_users() -> Vec<String> {
    let list = std::env::var("API_KEY_USERS").unwrap_or_default();
    let owner = std::env::var("OWNER_ID").unwrap_or_default();
    list.split([',', ' ']).chain([owner.as_str()]).map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect()
}

fn is_allowed(user_id: Option<&str>, user_name: Option<&str>) -> bool {
    allowed_users().iter().any(|u| {
        if u.bytes().all(|b| b.is_ascii_digit()) {
            user_id == Some(u.as_str())
        } else {
            user_name.is_some_and(|n| n.eq_ignore_ascii_case(u))
        }
    })
}

/// Hypixel keys are dashed UUIDs.
fn looks_like_key(k: &str) -> bool {
    k.len() == 36
        && k.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() })
}

fn key_file() -> std::path::PathBuf {
    std::env::var("API_KEY_FILE").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "hypixel_key".into()).into()
}

/// FNV-1a of the `.env` key, so the file records which key it replaced without storing it (stable across builds,
/// unlike `DefaultHasher`).
fn fingerprint(s: &str) -> String {
    let h = s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    format!("{h:016x}")
}

fn env_key() -> String {
    std::env::var("HYPIXEL_API_KEY").unwrap_or_default().trim().to_string()
}

fn save(key: &str) -> std::io::Result<()> {
    use std::io::Write;
    let path = key_file();
    let tmp = path.with_extension("tmp");
    let body = json!({ "key": key, "replaces": fingerprint(&env_key()) }).to_string();
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    opts.open(&tmp)?.write_all(body.as_bytes())?;
    std::fs::rename(&tmp, &path)
}

/// The saved key, unless `.env` has changed key since it was saved.
fn saved_key() -> Option<String> {
    let text = std::fs::read_to_string(key_file()).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let key = v["key"].as_str().filter(|k| looks_like_key(k))?;
    if v["replaces"].as_str() != Some(fingerprint(&env_key()).as_str()) {
        println!("HYPIXEL_API_KEY in .env changed after the last /apikey: using the .env key.");
        return None;
    }
    Some(key.to_string())
}

/// At startup: use the key last set with /apikey, if it still applies. True when one was loaded.
pub fn load_saved() -> bool {
    match saved_key() {
        Some(k) => {
            set_api_key(k);
            println!("Using the Hypixel API key set with /apikey.");
            true
        }
        None => false,
    }
}

fn client() -> &'static dps_skyblock::http::Client {
    static C: OnceLock<dps_skyblock::http::Client> = OnceLock::new();
    C.get_or_init(dps_skyblock::http::new_client)
}

/// Every reply is ephemeral, and the key is never echoed or logged.
pub async fn handle(i: Interaction) {
    if !is_allowed(i.user_id.as_deref(), i.user_name.as_deref()) {
        let _ = i.reply(Message::text(NOT_ALLOWED).ephemeral()).await;
        return;
    }
    if i.guild_id.is_some() {
        let _ = i.reply(Message::text(DM_ONLY).ephemeral()).await;
        return;
    }
    let key = i.get_string("key").unwrap_or_default().trim().to_ascii_lowercase();
    if !looks_like_key(&key) {
        let _ = i.reply(Message::text(BAD_FORMAT).ephemeral()).await;
        return;
    }
    if i.defer_reply_ephemeral().await.is_err() {
        return;
    }
    let text = match check_api_key(client(), &key).await {
        Err(e) => format!("Key not changed. {e}"),
        Ok(()) => {
            set_api_key(key.clone());
            let who = format!("{} ({})", i.user_name.as_deref().unwrap_or("?"), i.user_id.as_deref().unwrap_or("?"));
            match save(&key) {
                Ok(()) => {
                    println!("Hypixel API key changed with /apikey by {who}.");
                    "Hypixel API key updated and saved.".to_string()
                }
                Err(e) => {
                    eprintln!("Hypixel API key changed with /apikey by {who}, but saving it failed: {e}");
                    format!("Hypixel API key updated, but saving it failed ({e}): it lasts until the bot restarts.")
                }
            }
        }
    };
    let _ = i.edit_reply(Message::text(text)).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_format() {
        assert!(looks_like_key("0123abcd-4567-89ef-0123-456789abcdef"));
        assert!(!looks_like_key("0123abcd456789ef0123456789abcdef"));
        assert!(!looks_like_key("0123abcd-4567-89ef-0123-456789abcdeg"));
        assert!(!looks_like_key(""));
    }

    #[test]
    fn fingerprint_is_stable() {
        assert_eq!(fingerprint(""), "cbf29ce484222325");
        assert_eq!(fingerprint("a"), "af63dc4c8601ec8c");
    }
}
