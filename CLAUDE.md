# DPS Bot: notes for Claude

Discord bot (`/dps archer|berserker|mage`) for Hypixel SkyBlock M7. It reads a player's profile and ranks DPS upgrades by weighted % DPS per million coins. README.md covers setup, commands, threads and caches. This file holds the game rules the owner settled, so later work keeps them.

## Working on the code

- Node ESM, discord.js 14, worker threads, `node:test`. Run `npm test` before every push (all tests must pass).
- Never write the Hypixel API key or Discord token into files, tests or commits. `.env` is ignored by git.
- Prices: bazaar instant buy, else auction house lowest BIN, and an NPC shop that sells the item for less wins (`src/data/npcShop.json` from NEU, `npm run update-data`; parts of an NPC cost are priced the same way). NPC sell prices (what an NPC pays you) are never used. No guessed prices unless a rule below says so.
- Match the code around you: short comments that say why, config values in `src/config/*`, tests in `test/planner.test.js` for planner rules.
- Scratch profile dumps: `npm run debug-profile <ign>` (needs `HYPIXEL_API_KEY`).
- Rust port in `rust/` (what the Dockerfile ships; Node image is `Dockerfile.node`). The JS in `src/` is the reference: make every rule change in both, with the same labels (`rust/PORTING_NOTES.md`). Test with `cargo test --release --workspace` in `rust/`; parity and bot tests need `rust/testdata/` from `rust/oracle/`.

## Layout

- `src/commands/dps.js`: slash command, buttons, sessions (30s inactivity), run counter (`src/lib/usage.js`, DMs the owner at each new digit).
- `src/commands/dpsChannel.js` & `src/lib/channels.js` (Rust: `rust/crates/bot/src/channels.rs`): `/dps-channel enable|disable|list` admin-whitelisted (`ADMIN_IDS`, `OWNER_ID`) channel gating persisted in `channels.json` (`CHANNELS_FILE`); `/dps` outside an enabled channel replies ephemerally with `<#channel_id>` links before cooldown.
- `src/calc/stats.js`: damage model (`evaluate`), pets, Legion, SA cloak, Dungeon potion and Jellyfish.
- `src/calc/formulas.js`: hit formulas (`archerDamage`, `berserkerDamage`, Mage).
- `src/calc/upgrades.js`: candidates (`availableUpgrades`), scoring, greedy planner (`planUpgrades`), profile upgrades (`profileUpgrades`).
- `src/api/*`: Hypixel, Mojang, price fetch (price worker). `src/worker/*`: plan workers and eval pool (eval workers rebuild the same candidate list, so candidate code must stay deterministic).
- `src/lib/drops.js`: floor-scaled dungeon drop pricing.
- `rust/crates/*`: `core` (config, formulas), `calc` (`candidates.rs` = availableUpgrades, `parts.rs` = pricing helpers, planner), `skyblock` (APIs), `bot` (Discord).

## Damage model rules

- Dungeon speed: every point over 100 counts for 2/3 (200 -> 167, 300 -> 233). The speed caps (500, Mage boss 450) are dungeon speed, so 500 needs 700 on the stat sheet; tuning fills to that and the reply shows dungeon speed.
- Defense: Withers 9000, dragons 12500. Archer and Berserker use arrows per volley and attack speed.
- Boss mobs always take 90% less damage, at any hit size (not "above 1,000,000"). Every target is a boss, so scoring skips it (it never changes the ranking), but the shown "Damage now / after" boss numbers apply it (x0.1, `BOSS_DAMAGE_TAKEN`). RCM (per Wither Impact) hits clear mobs and stays unreduced.
- Tuning is shared by both bosses and first buys the fastest hit rate in reach for whichever needs more (a Terminator needs 100 attack speed, the Mage beam about 82). Points that do not reach the next tick go to speed and damage instead. Mage may use a Tier Boosted Ender Dragon only if the beam still gets there. F7 (Mage normal floor) has no dragons, so only the withers count there.
- Sharpness and Smite give 5/10/15/20/30/40/50% (0.23.5, the mob types release; owner confirms VI and VII). Ender Slayer gives the same, and so does Gravity up to VI (Dragon Hunter's new name, NBT key `dragon_hunter`): Airborne mobs, so dragons, on swords and bows (in-game text).
- The only SkyBlock wiki to trust is https://hypixelskyblock.minecraft.wiki/ (owner, 2026-10-30).
- Solo Archer Doubleshot: 151% at Archer 50 (1.01 + 1% per level): one extra full-damage arrow plus a 51% chance of another.
- Crit chance over 100% (overload formula) counts only with the Overload enchant on a bow. Otherwise crit chance stops at 100%. An overloaded hit deals +10% per Overload level (1.5x at V only; in-game text).
- Overload counts only on normal arrow hits, never on ferocity procs (owner, 2026-11-25): a Berserker ferocity hit uses crit chance capped at 100%.
- A Berserker's arrows are ranged and its ferocity hits are melee: Skeletor boosts only the arrows, Barbarian Duke X only the ferocity hits.
- Legion: +0.1% combat stats per level per player (0.5% at V, 0.27.3). 4 players vs Withers (all classes) and vs dragons for Mage, 1 everywhere else and in RCM.
- 0.27.3 (owner, 2026-11-17; the wiki is out of date on these): General's Medallion max +5% (5 secret digits; back from 6 to 5, owner, 2026-11-25), Golden Dragon Shining Scales +15 strength per Gold collection digit.
- Shadow Assassin cloak: 1.1x once per 3s, cooldown cut by Mage class CDR (25% base doubled solo + level/2 %, max 25: 75% at Mage 50), averaged over hits. LCM scrolls show "(Shadow Assassin Cloak ability)".
- Dungeon VII potion is assumed. The best owned Jellyfish boosts it (data file: +50% at Legendary 100). Confirmed by the owner: +50%, it does not double, and it scales every potion effect.
- The One (necklace ultimate): +0.1 / +0.2 strength per maxed collection. Collections count co-op wide, including members who left.
- Solo class ("stats are doubled"): only each passive's base doubles, never the class-level part (Mage intelligence 2 x 250 + 5 per level, CDR 2 x 25 + level/2, ability damage 2 x 5 + 1 per 5 levels, Berserk 2 x 40 + 0.75 per level). Measured on 769 ADR solo-class lines (alldata combat-solo-class): after - before is the same for every player whatever the level, and before minus that is exactly the per-level value at the tab-list class level. Archer arrow damage is +150%, +50% as the only Archer and +1.6% per level (0.19.4 patch notes on hypixel.net), so +280% or x3.8 at level 50 solo. The +50 solo part matches the recordings.
- Book of Progression gives no damage: Extra Infliction was removed from the game (owner, 2026-11-17). No switch step.
- Berserker additive damage: Warrior (Combat level) + Berserk class bonus (2 x 40 + 0.75 per level) + Lust for Blood (24 per level, 1200 at Berserk 50 solo; owner, 2026-11-25: not halved by the solo-class rule).
- Pets: no fixed pet per boss. The owned pet that does the most damage against each boss is active (RCM still keeps an owned Golden Dragon).
- Golden Dragon strength uses gold collection digits (the player's own gold only) and the bank: co-op bank on co-ops, the one bank on solo profiles. Members with a deletion notice count as gone.

## Planner rules

- Every upgrade has a `key` (kind, slot, item id, gem slot, level) that no other one in the list shares. Steps are banned by key, never by label, so labels are free to change.
- If an item will later be replaced, do not put many coins into it (25M doomed cap per replaced piece). Replacing early items is fine.
- Floor-scaled dungeon drops are priced from fully boosted (50%) listings at the highest floor the player can enter: c36+ F10, c34-35 F9, c32-33 F8. Drops below F10 follow the 25M cap.
- Archer and Berserker at cata 36+: Skeleton Master Chestplate is the only chestplate (infinite arrows), unless the reply's "Skeleton Master chest" button is turned off. Necron's legs and boots should win the other slots.
- Archer and Berserker swap to clear boots (fastest owned, e.g. Maxor's) for the clear by default. The reply's "Clear boots" button turned off means no clear boots and no clear boots buys: the boss boots also carry the clear speed (speed cap via tuning).
- Golden Necron Head is free at 50 completions ("Claim" step). Diamond Necron Head = Golden + 8 Enchanted Diamond Blocks (~1.6M), upgrades transfer.
- Armor bundles: any mix of pieces can be bought as one step. Copy bundles exist for all classes.
- Mage: detect the RCM Hyperion among 2+ blades. Spare blades become a dual-wield copy, dragon weapon or boss weapon, costing only missing upgrades.
- A Hyperion with Ultimate Wise, Swarm or Combo is the RCM Hyperion: never upgraded into an LCM one (no Chimera, no spare conversion that adds it). A Hyperion with Chimera is the LCM Hyperion: never upgraded into an RCM one (no Swarm). Every mode.
- A max Mage has three Hyperions: RCM, LCM and the LCM one's dual-wield copy. An RCM Hyperion worn for LCM gets an "LCM Hyperion" step (a second Hyperion copying its upgrades, Chimera in place of its ultimate); an LCM one worn for RCM gets an "RCM Hyperion" step (Swarm). Dual wield is never offered on the RCM Hyperion.
- Golden Dragon stays the RCM pet (no Pigman, no pet buys in RCM when a GDrag is owned). Balloon Snake is banned in RCM only.
- First Strike V on a Prosecute weapon is never swapped for Triple Strike. FS IV or none gets Triple Strike.
- Unsold enchant levels: enchanting table enchants cost 1 Grand Experience Bottle (2 if 75 levels). Smite VII = VI + Severed Hand, Ender Slayer VII = VI + End Stone Idol (bazaar item upgrades).
- Sharpness and Smite stack on one sword (Hypixel allows both); only Bane of Arthropods conflicts with them.
- Enrichments (0.27.3): +1 tuning point each, no stat, any kind (owner, 2026-11-17). Special and Very Special accessories cannot be enriched, and ones enriched earlier give no point (checked in game, 2026-12-23). Only the cheapest enrichment is offered (`ACCESSORY_ENRICHMENT` replaced the per-stat ones), no Enrichment Swapper steps, and the Mage clear set can take them too.
- Gear re-pick (2026-11-17): buildLoadout picks owned gear under the profile's power and saved tuning, then picks the best power and split; it re-picks gear (up to `GEAR_REPICK_ROUNDS`) until nothing changes, so an identical copy with the better reforge is worn instead of a reforge step being offered (lepriest: Blended vs Brilliant Soulweaver Gloves under Bizarre vs Hurtful).
- Outclassed armor (owner, 2026-11-17): a worn armor piece that some allowed step would still replace at the plan's last loadout gets the 25M replaced-piece budget too (`outclassed` in greedyPlan / `greedy`), so short plans never spend over 25M on a piece a longer plan replaces.
- 0.27.3 (patch notes, 2026-11-17): floor-scaled dungeon items no longer get +1 rarity from the stat boost (owner: "all bumps are gone"); their base tier is the items resource tier (Skeleton Master Legendary). Special / Very Special accessories give 0 Accessory Power. The Rift Prism is a normal Rare accessory (no +11 consume, recombobulatable). Black Cat: +75 speed, +40 attack speed, Hunter +100 speed cap only.
- Bank deposit steps merge into one.
- 0.28 (patch notes, 2026-12-08): reforging (blacksmith and every stone) needs Mining V (`REFORGE_MINING_LEVEL`); a hidden skills API counts as met. Gordian Knot (Tangled) and Blade Oil (Slippery) lost their combat bonuses before release (wiki history, 0.27.4), so only their stat lines count. Fragging covers the new slayer-fragment STARRED_ items, the Terminator included (`STARRED_TERMINATOR` fires like a Terminator). Itchy is 10 strength, 40 crit damage, 30 attack speed (20 defense, not modeled). NEU's talisman_upgrades lacks the Wolf Artifact and Fish Affinity chains, so update-data merges them in (`EXTRA_UPGRADES`).
- Removed items are never bought (`REMOVED_ITEMS`): Personal Compactors, removed 2026-11-09.
- Hatcessories (Crab, Sloth, Balloon and Cake Hats) are one accessory and all equal: owning any one blocks the others. Of owned hats the highest rarity counts, then a recombobulated one, then an enriched one. Balloon Hats (`BALLOON_HAT_2024`, `BALLOON_HAT_2025`) and the Cake Hat (`CAKE_HAT_2026`) are missing from the Hypixel items resource, so `MISSING_ITEMS` adds them as Special accessories.
- "Show max levels": only the best buyable accessory of each family is offered (Wither Relic, never Wither Artifact); a lower tier shows only when the higher ones can't be bought.
- A step with anything bought from an NPC names the NPC in parentheses: "(buy from Combat Merchant)" for a one-part step, else each NPC item by name ("(Intimidation Ring from Fear Mongerer, Intimidation Talisman from Combat Merchant)").

## Profile upgrades (no coins)

- Skills, slayers, class and cata levels, SkyBlock level, Harp songs.
- Gold collection digits (Golden Dragon), one row per unmaxed collection when The One is worn. The Gold row's label shows the strength against the main boss with what raises it: the pet item, Chimera on the weapon (active Golden Dragon) and a Chimera Ragnarock (strongest owned pet), e.g. "+15 strength, +110.3 with Chimera".
- Quest accessories (soulbound), listed only when magical power rises: free ones (unpriced) and ones an NPC sells for coins (Odger's teeth, Lucius, Kuudra Follower; the cost and NPC go in the label, never in the coin list). In a chain, list only the next tier that changes rarity.
- 2 IQ Points shows as "+2% intelligence" (additive intelligence).
- It is always day in dungeons: Day and Sunshine Crystals give their strength, Night and Moonlight Crystals only Accessory Power.
- Blood God Crest and Sigil: +1 / +2 strength per digit of the kill counter on the item (`blood_god_kills`, max 7 digits). The next digit is a profile upgrade.
- Pocket Espresso Machine works like the Handy Blood Chalice: off by default, "Enable" row for Mage (+100 intelligence, needs Enderman Slayer IV).
- Handy Blood Chalice in the bag counts as off (API does not show the toggle). "Enable Handy Blood Chalice" row: +20 ferocity (Berserker vs withers only), needs Enderman Slayer V; below that, the Enderman Slayer 4 → 5 row also enables it.
