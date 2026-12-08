import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { createChannelStore, formatChannelLinks, parseAdmins, wrongChannelReply } from '../src/lib/channels.js';
import { execute as executeChannelCmd } from '../src/commands/dpsChannel.js';

test('parseAdmins, formatChannelLinks, and wrongChannelReply handle edge cases', () => {
  const admins = parseAdmins(' 111, 222  333 ', '444');
  assert.deepEqual([...admins].sort(), ['111', '222', '333', '444']);
  assert.equal(formatChannelLinks([]), '');
  assert.equal(formatChannelLinks(['1']), '<#1>');
  assert.equal(formatChannelLinks(['1', '2']), '<#1> or <#2>');
  assert.equal(formatChannelLinks(['1', '2', '3']), '<#1>, <#2>, or <#3>');
  assert.equal(wrongChannelReply('g1', ['1']), 'Please use /dps in <#1>.');
  assert.equal(
    wrongChannelReply('g1', []),
    '/dps is not enabled in any channel on this server yet. A bot admin can enable one with /dps-channel enable.',
  );
  assert.equal(wrongChannelReply(null, []), 'Please use /dps in an enabled server channel.');
});

test('channel store persists enabled channels across reloads and recovers from corrupt files', async () => {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'channels-store-'));
  try {
    const file = path.join(dir, 'channels.json');
    const store = createChannelStore({ file, admins: ['admin1'], defaultGuildId: null });
    assert.equal(await store.enable('g1', 'c1'), true);
    assert.equal(await store.enable('g1', 'c1'), false);
    assert.equal(await store.enable('g1', 'c2'), true);
    await store.flush();

    const reloaded = createChannelStore({ file, admins: ['admin1'], defaultGuildId: null });
    assert.deepEqual(await reloaded.list('g1'), ['c1', 'c2']);
    assert.deepEqual(await reloaded.check('g1', 'c1'), { allowed: true, channels: ['c1', 'c2'] });
    assert.deepEqual(await reloaded.check('g1', 'c9'), { allowed: false, channels: ['c1', 'c2'] });
    assert.deepEqual(await reloaded.check(null, 'dm'), { allowed: false, channels: ['c1', 'c2'] });

    assert.equal(await reloaded.disable('g1', 'c1'), true);
    assert.equal(await reloaded.disable('g1', 'c1'), false);
    await reloaded.flush();

    const again = createChannelStore({ file, admins: [], defaultGuildId: null });
    assert.deepEqual(await again.list('g1'), ['c2']);

    const bad = path.join(dir, 'bad.json');
    await fs.writeFile(bad, 'not json');
    const broken = createChannelStore({ file: bad, admins: [], defaultGuildId: null });
    assert.deepEqual(await broken.list('g1'), []);
  } finally {
    await fs.rm(dir, { recursive: true, force: true });
  }
});

test('/dps-channel enforces the admin whitelist and manages channels per guild', async () => {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'channels-cmd-'));
  try {
    const store = createChannelStore({
      file: path.join(dir, 'channels.json'),
      admins: parseAdmins('admin1', 'owner1'),
      defaultGuildId: null,
    });
    const run = async ({ userId, guildId = 'g1', channelId = 'c1', sub, optChannel = null }) => {
      let replied = null;
      await executeChannelCmd({
        user: { id: userId },
        guildId,
        channelId,
        options: {
          getSubcommand: () => sub,
          getChannel: (name) => (name === 'channel' && optChannel ? { id: optChannel } : null),
        },
        reply: async (msg) => { replied = msg; },
      }, store);
      return replied;
    };

    assert.deepEqual(await run({ userId: 'random', sub: 'enable' }), { content: 'You are not on the bot admin whitelist.', ephemeral: true });
    assert.deepEqual(await run({ userId: 'admin1', guildId: null, sub: 'enable' }), { content: 'Run /dps-channel in a server.', ephemeral: true });
    assert.deepEqual(await run({ userId: 'admin1', sub: 'enable' }), { content: 'Enabled /dps in <#c1>.', ephemeral: true });
    assert.deepEqual(await run({ userId: 'admin1', sub: 'enable' }), { content: '/dps is already enabled in <#c1>.', ephemeral: true });
    assert.deepEqual(await run({ userId: 'owner1', sub: 'enable', optChannel: 'c2' }), { content: 'Enabled /dps in <#c2>.', ephemeral: true });
    assert.deepEqual(await run({ userId: 'admin1', sub: 'list' }), { content: '/dps is enabled in: <#c1>, <#c2>.', ephemeral: true });
    assert.deepEqual(await run({ userId: 'admin1', sub: 'disable', optChannel: 'c1' }), { content: 'Disabled /dps in <#c1>.', ephemeral: true });
    assert.deepEqual(await run({ userId: 'admin1', sub: 'list' }), { content: '/dps is enabled in: <#c2>.', ephemeral: true });
    await store.flush();
  } finally {
    await fs.rm(dir, { recursive: true, force: true });
  }
});
