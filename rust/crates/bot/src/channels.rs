//! Channels where /dps is enabled (port of src/lib/channels.js and src/commands/dpsChannel.js).
//! Persisted per guild in channels.json in the working directory (CHANNELS_FILE to move it).
//! Whitelisted bot admins (ADMIN_IDS and OWNER_ID) manage enabled channels with /dps-channel.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use indexmap::IndexMap;
use parking_lot::Mutex;
use serde_json::{json, Value};
use tokio::sync::Mutex as AsyncMutex;
use tokio::task::JoinHandle;

use crate::transport::{Interaction, Message};

pub const NOT_ADMIN: &str = "You are not on the bot admin whitelist.";
pub const GUILD_ONLY: &str = "Run /dps-channel in a server.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelCheck {
    pub allowed: bool,
    pub channels: Vec<String>,
}

/// Parse whitelisted admin user IDs from ADMIN_IDS (comma/whitespace separated) plus OWNER_ID.
pub fn parse_admins(admin_ids: Option<&str>, owner_id: Option<&str>) -> HashSet<String> {
    let mut set = HashSet::new();
    if let Some(raw) = admin_ids {
        for part in raw.split(|c: char| c == ',' || c.is_whitespace()) {
            let id = part.trim();
            if !id.is_empty() {
                set.insert(id.to_string());
            }
        }
    }
    if let Some(owner) = owner_id {
        let id = owner.trim();
        if !id.is_empty() {
            set.insert(id.to_string());
        }
    }
    set
}

pub fn format_channel_links(channels: &[String]) -> String {
    let links: Vec<String> = channels.iter().map(|id| format!("<#{id}>")).collect();
    match links.as_slice() {
        [] => String::new(),
        [only] => only.clone(),
        [a, b] => format!("{a} or {b}"),
        many => {
            let (last, head) = many.split_last().expect("non-empty");
            format!("{}, or {last}", head.join(", "))
        }
    }
}

pub fn wrong_channel_reply(guild_id: Option<&str>, channels: &[String]) -> String {
    if !channels.is_empty() {
        return format!("Please use /dps in {}.", format_channel_links(channels));
    }
    if guild_id.is_some() {
        return "/dps is not enabled in any channel on this server yet. A bot admin can enable one with /dps-channel enable.".into();
    }
    "Please use /dps in an enabled server channel.".into()
}

fn parse_guilds(text: &str) -> Result<IndexMap<String, Vec<String>>, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let mut out = IndexMap::new();
    if let Some(obj) = v["guilds"].as_object() {
        for (gid, list) in obj {
            let guild_id = gid.trim();
            if guild_id.is_empty() {
                continue;
            }
            let Some(arr) = list.as_array() else { continue };
            let mut seen = HashSet::new();
            let mut cleaned = Vec::new();
            for item in arr {
                let Some(s) = item.as_str() else { continue };
                let cid = s.trim();
                if !cid.is_empty() && seen.insert(cid.to_string()) {
                    cleaned.push(cid.to_string());
                }
            }
            if !cleaned.is_empty() {
                out.insert(guild_id.to_string(), cleaned);
            }
        }
    }
    Ok(out)
}

struct Inner {
    file: PathBuf,
    admins: HashSet<String>,
    default_guild_id: Option<String>,
    guilds: AsyncMutex<Option<IndexMap<String, Vec<String>>>>,
    /// Latest map, read by the writer when it runs.
    latest: Mutex<IndexMap<String, Vec<String>>>,
    writer: Mutex<Option<JoinHandle<()>>>,
}

#[derive(Clone)]
pub struct ChannelStore(Arc<Inner>);

impl ChannelStore {
    pub fn new(file: PathBuf, admins: HashSet<String>, default_guild_id: Option<String>) -> Self {
        ChannelStore(Arc::new(Inner {
            file,
            admins,
            default_guild_id,
            guilds: AsyncMutex::new(None),
            latest: Mutex::new(IndexMap::new()),
            writer: Mutex::new(None),
        }))
    }

    /// Process-wide store: CHANNELS_FILE or channels.json, ADMIN_IDS + OWNER_ID, optional GUILD_ID.
    pub fn from_env() -> Self {
        let file = std::env::var("CHANNELS_FILE")
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("channels.json"));
        let admin_ids = std::env::var("ADMIN_IDS").ok();
        let owner_id = std::env::var("OWNER_ID").ok();
        let default_guild_id = std::env::var("GUILD_ID").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        Self::new(file, parse_admins(admin_ids.as_deref(), owner_id.as_deref()), default_guild_id)
    }

    pub fn is_admin(&self, user_id: Option<&str>) -> bool {
        user_id.is_some_and(|id| !id.is_empty() && self.0.admins.contains(id))
    }

    async fn load(&self) {
        let mut guard = self.0.guilds.lock().await;
        if guard.is_some() {
            return;
        }
        let map = match tokio::fs::read_to_string(&self.0.file).await {
            Ok(text) => match parse_guilds(&text) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("channels.json unreadable, starting empty: {e}");
                    IndexMap::new()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => IndexMap::new(),
            Err(e) => {
                eprintln!("channels.json unreadable, starting empty: {e}");
                IndexMap::new()
            }
        };
        *self.0.latest.lock() = map.clone();
        *guard = Some(map);
    }

    /// Writes run one at a time through a temp file so a crash never leaves a half-written file.
    fn save(&self) {
        let inner = self.0.clone();
        let mut slot = self.0.writer.lock();
        let prev = slot.take();
        *slot = Some(tokio::spawn(async move {
            if let Some(p) = prev {
                let _ = p.await;
            }
            let snapshot = inner.latest.lock().clone();
            let mut tmp = inner.file.clone().into_os_string();
            tmp.push(".tmp");
            let tmp = PathBuf::from(tmp);
            let res = async {
                tokio::fs::write(&tmp, format!("{}\n", json!({ "guilds": snapshot }))).await?;
                tokio::fs::rename(&tmp, &inner.file).await
            }
            .await;
            if let Err(e) = res {
                eprintln!("channels.json write failed: {e}");
            }
        }));
    }

    pub async fn enable(&self, guild_id: &str, channel_id: &str) -> bool {
        self.load().await;
        let added = {
            let mut guard = self.0.guilds.lock().await;
            let map = guard.get_or_insert_with(IndexMap::new);
            let entry = map.entry(guild_id.to_string()).or_default();
            if entry.iter().any(|c| c == channel_id) {
                false
            } else {
                entry.push(channel_id.to_string());
                *self.0.latest.lock() = map.clone();
                true
            }
        };
        if added {
            self.save();
        }
        added
    }

    pub async fn disable(&self, guild_id: &str, channel_id: &str) -> bool {
        self.load().await;
        let removed = {
            let mut guard = self.0.guilds.lock().await;
            let map = guard.get_or_insert_with(IndexMap::new);
            let changed = if let Some(list) = map.get_mut(guild_id) {
                let before = list.len();
                list.retain(|c| c != channel_id);
                let did = list.len() != before;
                if list.is_empty() {
                    map.shift_remove(guild_id);
                }
                did
            } else {
                false
            };
            if changed {
                *self.0.latest.lock() = map.clone();
            }
            changed
        };
        if removed {
            self.save();
        }
        removed
    }

    pub async fn list(&self, guild_id: &str) -> Vec<String> {
        self.load().await;
        let guard = self.0.guilds.lock().await;
        guard.as_ref().and_then(|m| m.get(guild_id)).cloned().unwrap_or_default()
    }

    pub async fn check(&self, guild_id: Option<&str>, channel_id: Option<&str>) -> ChannelCheck {
        self.load().await;
        let guard = self.0.guilds.lock().await;
        let empty = IndexMap::new();
        let map = guard.as_ref().unwrap_or(&empty);
        if let Some(gid) = guild_id {
            let channels = map.get(gid).cloned().unwrap_or_default();
            let allowed = channel_id.is_some_and(|cid| channels.iter().any(|c| c == cid));
            return ChannelCheck { allowed, channels };
        }
        let fallback = if let Some(default_gid) = self.0.default_guild_id.as_deref() {
            map.get(default_gid).filter(|v| !v.is_empty()).cloned()
        } else {
            None
        }
        .or_else(|| if map.len() == 1 { map.values().next().cloned() } else { None })
        .unwrap_or_default();
        ChannelCheck { allowed: false, channels: fallback }
    }

    /// Wait for pending writes.
    pub async fn flush(&self) {
        let h = self.0.writer.lock().take();
        if let Some(h) = h {
            let _ = h.await;
        }
    }
}

static GLOBAL: OnceLock<ChannelStore> = OnceLock::new();

pub fn global() -> &'static ChannelStore {
    GLOBAL.get_or_init(ChannelStore::from_env)
}

fn log<T>(r: crate::transport::Result<T>) {
    if let Err(e) = r {
        eprintln!("{e}");
    }
}

/// Handle `/dps-channel enable|disable|list` (port of src/commands/dpsChannel.js).
pub async fn handle_command(store: &ChannelStore, i: Interaction) {
    if !store.is_admin(i.user_id.as_deref()) {
        return log(i.reply(Message::text(NOT_ADMIN).ephemeral()).await);
    }
    let Some(guild_id) = i.guild_id.as_deref() else {
        return log(i.reply(Message::text(GUILD_ONLY).ephemeral()).await);
    };
    match i.get_subcommand() {
        Some("list") => {
            let list = store.list(guild_id).await;
            let content = if list.is_empty() {
                "/dps is not enabled in any channel on this server.".to_string()
            } else {
                let links: Vec<String> = list.iter().map(|id| format!("<#{id}>")).collect();
                format!("/dps is enabled in: {}.", links.join(", "))
            };
            log(i.reply(Message::text(content).ephemeral()).await);
        }
        Some(sub @ ("enable" | "disable")) => {
            let Some(target_id) = i.get_string("channel").or(i.channel_id.as_deref()) else {
                return log(i.reply(Message::text(format!("Could not determine which channel to {sub}.")).ephemeral()).await);
            };
            let content = if sub == "enable" {
                if store.enable(guild_id, target_id).await {
                    format!("Enabled /dps in <#{target_id}>.")
                } else {
                    format!("/dps is already enabled in <#{target_id}>.")
                }
            } else if store.disable(guild_id, target_id).await {
                format!("Disabled /dps in <#{target_id}>.")
            } else {
                format!("/dps is not enabled in <#{target_id}>.")
            };
            log(i.reply(Message::text(content).ephemeral()).await);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::Rest;

    fn tmp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dps-bot-channels-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    async fn run_cmd(store: &ChannelStore, raw: Value) -> Value {
        let (tx, rx) = tokio::sync::oneshot::channel();
        let rest = Rest::with_base(Rest::default_client(), "http://127.0.0.1:1");
        let i = Interaction::from_raw_http(&raw, tx, rest);
        handle_command(store, i.clone()).await;
        i.finish();
        rx.await.unwrap()
    }

    #[test]
    fn admin_parsing_and_link_formatting() {
        let admins = parse_admins(Some(" 111, 222  333 "), Some("444"));
        assert_eq!(admins.len(), 4);
        for id in ["111", "222", "333", "444"] {
            assert!(admins.contains(id));
        }
        assert_eq!(format_channel_links(&[]), "");
        assert_eq!(format_channel_links(&["1".into()]), "<#1>");
        assert_eq!(format_channel_links(&["1".into(), "2".into()]), "<#1> or <#2>");
        assert_eq!(format_channel_links(&["1".into(), "2".into(), "3".into()]), "<#1>, <#2>, or <#3>");
        assert_eq!(wrong_channel_reply(Some("g1"), &["1".into()]), "Please use /dps in <#1>.");
        assert_eq!(
            wrong_channel_reply(Some("g1"), &[]),
            "/dps is not enabled in any channel on this server yet. A bot admin can enable one with /dps-channel enable."
        );
        assert_eq!(wrong_channel_reply(None, &[]), "Please use /dps in an enabled server channel.");
    }

    #[tokio::test]
    async fn enable_disable_list_persist_and_reload() {
        let dir = tmp_dir("persist");
        let file = dir.join("channels.json");
        let store = ChannelStore::new(file.clone(), parse_admins(Some("admin1"), None), None);
        assert!(store.enable("g1", "c1").await);
        assert!(!store.enable("g1", "c1").await);
        assert!(store.enable("g1", "c2").await);
        assert_eq!(store.list("g1").await, vec!["c1", "c2"]);
        store.flush().await;
        assert!(!dir.join("channels.json.tmp").exists());

        let reloaded = ChannelStore::new(file.clone(), parse_admins(Some("admin1"), None), None);
        assert_eq!(reloaded.list("g1").await, vec!["c1", "c2"]);
        assert_eq!(reloaded.check(Some("g1"), Some("c1")).await, ChannelCheck { allowed: true, channels: vec!["c1".into(), "c2".into()] });
        assert_eq!(reloaded.check(Some("g1"), Some("c9")).await, ChannelCheck { allowed: false, channels: vec!["c1".into(), "c2".into()] });
        assert_eq!(reloaded.check(None, Some("dm")).await, ChannelCheck { allowed: false, channels: vec!["c1".into(), "c2".into()] });

        assert!(reloaded.disable("g1", "c1").await);
        assert!(!reloaded.disable("g1", "c1").await);
        assert_eq!(reloaded.list("g1").await, vec!["c2"]);
        reloaded.flush().await;

        let again = ChannelStore::new(file, HashSet::new(), None);
        assert_eq!(again.list("g1").await, vec!["c2"]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn corrupt_file_starts_empty() {
        let dir = tmp_dir("corrupt");
        let file = dir.join("channels.json");
        std::fs::write(&file, "not valid json").unwrap();
        let store = ChannelStore::new(file, HashSet::new(), None);
        assert!(store.list("g1").await.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn command_enforces_admin_whitelist_and_updates_channels() {
        let dir = tmp_dir("cmd");
        let file = dir.join("channels.json");
        let store = ChannelStore::new(file, parse_admins(Some("admin1"), Some("owner1")), None);

        let mk = |user: &str, guild: Option<&str>, channel: &str, sub: &str, opt_ch: Option<&str>| {
            let mut opts = Vec::new();
            if let Some(c) = opt_ch {
                opts.push(json!({ "name": "channel", "type": 7, "value": c }));
            }
            let mut body = json!({
                "type": 2,
                "id": "i1",
                "application_id": "app",
                "token": "tok",
                "channel_id": channel,
                "member": { "user": { "id": user } },
                "data": { "name": "dps-channel", "type": 1, "options": [{ "type": 1, "name": sub, "options": opts }] }
            });
            if let Some(g) = guild {
                body["guild_id"] = json!(g);
            }
            body
        };

        // Non-admin rejected ephemerally.
        let r = run_cmd(&store, mk("random", Some("g1"), "c1", "enable", None)).await;
        assert_eq!(r["data"]["content"], NOT_ADMIN);
        assert_eq!(r["data"]["flags"], 64);

        // DM rejected for admin.
        let r = run_cmd(&store, mk("admin1", None, "dm", "enable", None)).await;
        assert_eq!(r["data"]["content"], GUILD_ONLY);

        // Admin enables current channel, then another explicit channel, lists, and disables.
        let r = run_cmd(&store, mk("admin1", Some("g1"), "c1", "enable", None)).await;
        assert_eq!(r["data"]["content"], "Enabled /dps in <#c1>.");
        let r = run_cmd(&store, mk("owner1", Some("g1"), "c1", "enable", Some("c2"))).await;
        assert_eq!(r["data"]["content"], "Enabled /dps in <#c2>.");
        let r = run_cmd(&store, mk("admin1", Some("g1"), "c1", "list", None)).await;
        assert_eq!(r["data"]["content"], "/dps is enabled in: <#c1>, <#c2>.");
        let r = run_cmd(&store, mk("admin1", Some("g1"), "c1", "disable", Some("c1"))).await;
        assert_eq!(r["data"]["content"], "Disabled /dps in <#c1>.");
        let r = run_cmd(&store, mk("admin1", Some("g1"), "c1", "list", None)).await;
        assert_eq!(r["data"]["content"], "/dps is enabled in: <#c2>.");

        store.flush().await;
        std::fs::remove_dir_all(dir).unwrap();
    }
}
