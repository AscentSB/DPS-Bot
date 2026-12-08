import { ChannelType, SlashCommandBuilder } from 'discord.js';
import { channels } from '../lib/channels.js';

const ALLOWED_TYPES = [
  ChannelType.GuildText,
  ChannelType.GuildAnnouncement,
  ChannelType.PublicThread,
  ChannelType.PrivateThread,
];

const channelOpt = (desc) => (o) => o
  .setName('channel')
  .setDescription(desc)
  .addChannelTypes(...ALLOWED_TYPES);

export const data = new SlashCommandBuilder()
  .setName('dps-channel')
  .setDescription('Manage channels where /dps is enabled (bot admins only)')
  .addSubcommand((c) => c.setName('enable').setDescription('Enable /dps in a channel')
    .addChannelOption(channelOpt('Channel to enable (default: this channel)')))
  .addSubcommand((c) => c.setName('disable').setDescription('Disable /dps in a channel')
    .addChannelOption(channelOpt('Channel to disable (default: this channel)')))
  .addSubcommand((c) => c.setName('list').setDescription('List channels where /dps is enabled in this server'));

export async function execute(interaction, store = channels) {
  if (!store.isAdmin(interaction.user?.id)) {
    return interaction.reply({ content: 'You are not on the bot admin whitelist.', ephemeral: true });
  }
  if (!interaction.guildId) {
    return interaction.reply({ content: 'Run /dps-channel in a server.', ephemeral: true });
  }
  const sub = interaction.options.getSubcommand();
  if (sub === 'list') {
    const list = await store.list(interaction.guildId);
    const content = list.length
      ? `/dps is enabled in: ${list.map((id) => `<#${id}>`).join(', ')}.`
      : '/dps is not enabled in any channel on this server.';
    return interaction.reply({ content, ephemeral: true });
  }
  if (sub === 'enable' || sub === 'disable') {
    const targetId = interaction.options.getChannel('channel')?.id ?? interaction.channelId;
    if (!targetId) {
      return interaction.reply({ content: `Could not determine which channel to ${sub}.`, ephemeral: true });
    }
    if (sub === 'enable') {
      const added = await store.enable(interaction.guildId, targetId);
      const content = added ? `Enabled /dps in <#${targetId}>.` : `/dps is already enabled in <#${targetId}>.`;
      return interaction.reply({ content, ephemeral: true });
    }
    const removed = await store.disable(interaction.guildId, targetId);
    const content = removed ? `Disabled /dps in <#${targetId}>.` : `/dps is not enabled in <#${targetId}>.`;
    return interaction.reply({ content, ephemeral: true });
  }
}
