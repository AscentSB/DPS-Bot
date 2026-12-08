import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

// Channels where /dps is enabled, kept per guild in channels.json next to package.json (CHANNELS_FILE to move it).
// Whitelisted bot admins (ADMIN_IDS and OWNER_ID) manage enabled channels with /dps-channel.

const DEFAULT_FILE = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..', 'channels.json');

export function parseAdmins(adminIds = process.env.ADMIN_IDS, ownerId = process.env.OWNER_ID) {
  const set = new Set();
  for (const part of String(adminIds ?? '').split(/[\s,]+/)) {
    const id = part.trim();
    if (id) set.add(id);
  }
  const owner = String(ownerId ?? '').trim();
  if (owner) set.add(owner);
  return set;
}

export function formatChannelLinks(channelIds) {
  const links = channelIds.map((id) => `<#${id}>`);
  if (links.length === 0) return '';
  if (links.length === 1) return links[0];
  if (links.length === 2) return `${links[0]} or ${links[1]}`;
  return `${links.slice(0, -1).join(', ')}, or ${links.at(-1)}`;
}

export function wrongChannelReply(guildId, allowedChannels) {
  if (allowedChannels.length > 0) {
    return `Please use /dps in ${formatChannelLinks(allowedChannels)}.`;
  }
  if (guildId) {
    return '/dps is not enabled in any channel on this server yet. A bot admin can enable one with /dps-channel enable.';
  }
  return 'Please use /dps in an enabled server channel.';
}

function sanitizeGuilds(raw) {
  const map = new Map();
  if (!raw || typeof raw !== 'object') return map;
  for (const [gid, list] of Object.entries(raw)) {
    const guildId = String(gid).trim();
    if (!guildId || !Array.isArray(list)) continue;
    const seen = new Set();
    const cleaned = [];
    for (const item of list) {
      if (typeof item !== 'string') continue;
      const cid = item.trim();
      if (cid && !seen.has(cid)) {
        seen.add(cid);
        cleaned.push(cid);
      }
    }
    if (cleaned.length > 0) map.set(guildId, cleaned);
  }
  return map;
}

export function createChannelStore({
  file = process.env.CHANNELS_FILE || DEFAULT_FILE,
  admins = parseAdmins(),
  defaultGuildId = process.env.GUILD_ID?.trim() || null,
} = {}) {
  const adminSet = admins instanceof Set ? new Set(admins) : new Set(admins);
  let guilds = null;
  let loading = null;
  let writing = Promise.resolve();

  const load = () => loading ??= fs.readFile(file, 'utf8')
    .then((text) => { guilds = sanitizeGuilds(JSON.parse(text)?.guilds); })
    .catch((err) => {
      if (err.code !== 'ENOENT') console.error('channels.json unreadable, starting empty:', err.message);
      guilds = new Map();
    });

  // Writes run one at a time through a temp file so a crash never leaves a half-written file.
  const save = () => writing = writing.then(async () => {
    const tmp = `${file}.tmp`;
    const body = JSON.stringify({ guilds: Object.fromEntries(guilds) }) + '\n';
    await fs.writeFile(tmp, body);
    await fs.rename(tmp, file);
  }).catch((err) => console.error('channels.json write failed:', err.message));

  return {
    isAdmin(userId) {
      return Boolean(userId && adminSet.has(String(userId)));
    },
    async enable(guildId, channelId) {
      await load();
      const list = guilds.get(guildId) ?? [];
      if (list.includes(channelId)) return false;
      guilds.set(guildId, [...list, channelId]);
      save();
      return true;
    },
    async disable(guildId, channelId) {
      await load();
      const list = guilds.get(guildId);
      if (!list || !list.includes(channelId)) return false;
      const next = list.filter((id) => id !== channelId);
      if (next.length > 0) guilds.set(guildId, next);
      else guilds.delete(guildId);
      save();
      return true;
    },
    async list(guildId) {
      await load();
      return [...(guilds.get(guildId) ?? [])];
    },
    async check(guildId, channelId) {
      await load();
      if (guildId) {
        const list = guilds.get(guildId) ?? [];
        return { allowed: Boolean(channelId && list.includes(channelId)), channels: [...list] };
      }
      let fallback = [];
      if (defaultGuildId && guilds.get(defaultGuildId)?.length) {
        fallback = guilds.get(defaultGuildId);
      } else if (guilds.size === 1) {
        fallback = guilds.values().next().value;
      }
      return { allowed: false, channels: [...fallback] };
    },
    flush: () => writing,
  };
}

export const channels = createChannelStore();
