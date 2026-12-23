// Accessory Power (formerly Magical Power) settings.
// Source: https://hypixelskyblock.minecraft.wiki/w/Accessory_Power and /w/Accessory_Powers

// Accessory Power each accessory gives, by rarity (after recombobulation).
// 0.27.3: SPECIAL accessories give no Accessory Power (Very Special too: their recombobulators can be reclaimed).
export const AP_BY_RARITY = {
  COMMON: 3, UNCOMMON: 5, RARE: 8, EPIC: 12, LEGENDARY: 16, MYTHIC: 22, DIVINE: 28, SPECIAL: 0, VERY_SPECIAL: 0,
};

// Dungeon accessories give double Accessory Power inside dungeons. The Hegemony Artifact always gives double.
// The profile's Accessory Power is usually read outside a dungeon, so it can come out lower than the bot's number.
export const DUNGEON_AP_MULTIPLIER = 2;

export const DOUBLE_AP_ITEMS = ['HEGEMONY_ARTIFACT'];

// 0.27.3: the Rift Prism can no longer be consumed for +11 Accessory Power. Consumed ones were refunded to the
// Accessory Bag, so it is an ordinary Rare accessory (recombobulatable) read from the bag.

// Power stats multiplier = 29.97 * ln(0.0019 * AP + 1) ^ 1.2
export const POWER_SCALE = 29.97;
export const POWER_LOG_FACTOR = 0.0019;
export const POWER_EXPONENT = 1.2;

// Stats per point of the power multiplier. A stat = value * multiplier.
// Stone powers are listed on the wiki as "base" values. They convert with
//   value = base / 100 * 24 * statFactor   (statFactor: strength 1, crit damage 1, crit chance 0.4, intelligence 1.5, speed 0.5, attack speed 0.3)
// "bonus" stats are flat unique power bonuses.
const STAT_FACTOR = { strength: 1, critDamage: 1, critChance: 0.4, intelligence: 1.5, speed: 0.5, attackSpeed: 0.3 };
function stone(base, bonus = {}) {
  const stats = {};
  for (const [k, v] of Object.entries(base)) stats[k] = (v / 100) * 24 * STAT_FACTOR[k];
  return { stats, bonus };
}

export const POWERS = {
  // Starter and intermediate powers (values already per multiplier point).
  fortuitous: { stats: { strength: 4.8, critChance: 4.35, critDamage: 4.8 } },
  pretty: { stats: { strength: 4.8, intelligence: 10.8, critChance: 0.475, critDamage: 1.2, speed: 0.65 } },
  protected: { stats: { strength: 2.4, critChance: 0.475, critDamage: 1.2 } },
  simple: { stats: { strength: 3.6, intelligence: 5.4, critChance: 1.45, critDamage: 3.6, speed: 1.2 } },
  warrior: { stats: { strength: 8.4, critChance: 2.4, critDamage: 6 } },
  commando: { stats: { strength: 8.4, critChance: 0.475, critDamage: 8.4 } },
  disciplined: { stats: { strength: 7.2, critChance: 1.45, critDamage: 7.2 } },
  inspired: { stats: { strength: 4.8, intelligence: 16.2, critChance: 0.95, critDamage: 3.6 } },
  ominous: { stats: { strength: 3.6, intelligence: 6.1, critChance: 1.45, critDamage: 3.6, speed: 0.95, attackSpeed: 0.9 } },
  prepared: { stats: { strength: 1.95, critChance: 0.4, critDamage: 0.95 } },
  // Stone powers.
  forceful: stone({ strength: 75, critDamage: 20 }, { ferocity: 4 }),
  bloody: stone({ strength: 45, critDamage: 45, intelligence: 10 }, { attackSpeed: 10 }),
  bubba: stone({ strength: 20, critChance: 10, critDamage: 45, attackSpeed: 25 }),
  shaded: stone({ strength: 20, critDamage: 75, speed: 5 }, { attackSpeed: 3, ferocity: 3 }),
  sanguisuge: stone({ strength: 60, critDamage: 20, critChance: 10 }, { intelligence: 100 }),
  bizarre: stone({ intelligence: 120, strength: -10, critDamage: -10 }, { abilityDamage: 5 }),
  adept: stone({ intelligence: 10 }),
  sighted: stone({ intelligence: 100 }, { abilityDamage: 3 }),
  crumbly: stone({ intelligence: 15, critChance: 5, attackSpeed: 10 }, { speed: 25 }),
  itchy: stone({ strength: 10, critDamage: 40, attackSpeed: 30 }, { strength: 15, critDamage: 15 }),
  frozen: stone({}, { strength: 25, critDamage: 25 }),
  slender: stone({ strength: 25, critDamage: 25, intelligence: 25, speed: 5, attackSpeed: 15 }, { strength: 50 }),
  demonic: stone({ strength: 23, intelligence: 77 }, { critDamage: 50 }),
  silky: stone({ critDamage: 95, speed: 5 }, { attackSpeed: 5 }),
  hurtful: stone({ strength: 20, critDamage: 80 }, { attackSpeed: 15 }),
  strong: stone({ strength: 50, critDamage: 50 }, { strength: 25, critDamage: 25 }),
  mythical: stone({ strength: 17, critChance: 17, critDamage: 17, intelligence: 17, speed: 8 }, { strength: 40 }),
  scorching: stone({ strength: 35, critDamage: 40, attackSpeed: 25 }, { ferocity: 7 }),
  pleasant: stone({}),
  sweet: stone({ speed: 10 }, { speed: 5 }),
  healthy: stone({}),
  buttery: stone({ speed: 20, attackSpeed: 30 }, { attackSpeed: 5 }),
};

// Power stones: consumed at Maxwell to learn a power. Source: https://hypixelskyblock.minecraft.wiki/w/Accessory_Powers
export const POWER_STONES = {
  silky: 'LUXURIOUS_SPOOL', shaded: 'DARK_ORB', bloody: 'BEATING_HEART', bubba: 'BUBBA_BLISTER', sanguisuge: 'DISPLACED_LEECH',
  bizarre: 'ECCENTRIC_PAINTING', sighted: 'ENDER_MONOCLE', adept: 'END_STONE_SHULKER', pleasant: 'PRECIOUS_PEARL',
  hurtful: 'MAGMA_URCHIN', demonic: 'HORNS_OF_TORMENT', sweet: 'ROCK_CANDY', frozen: 'GLACITE_SHARD', slender: 'HAZMAT_ENDERMAN',
  healthy: 'VITAMIN_DEATH', buttery: 'SUNFLOWER_BUTTER', crumbly: 'CHOCOLATE_CHIP', itchy: 'FURBALL', mythical: 'OBSIDIAN_TABLET',
  forceful: 'ACACIA_BIRDHOUSE', scorching: 'SCORCHED_BOOKS', strong: 'MANDRAA',
};
// Starter and intermediate powers need no stone.
export const FREE_POWERS = ['fortuitous', 'pretty', 'protected', 'simple', 'warrior', 'commando', 'disciplined', 'inspired', 'ominous', 'prepared'];


// Power used when the profile has none selected or an unknown one.
export const DEFAULT_POWER = { arch: 'silky', bers: 'silky', mage: 'sighted' };

// Every 10 Accessory Power grants 1 tuning point.
export const AP_PER_TUNING_POINT = 10;
export const TUNING_PER_POINT = { strength: 1, critDamage: 1, critChance: 0.2, intelligence: 2, speed: 1.5, attackSpeed: 0.3 };
// Tuning order: attack speed up to the fastest hit rate in reach (0.3 per point), then speed up to SPEED_CAP
// (1.5 per point), then the rest to crit chance / crit damage (by the profile's split).
// Profile tuning keys -> stat keys.
export const TUNING_KEYS = {
  strength: 'strength', critical_damage: 'critDamage', crit_damage: 'critDamage',
  critical_chance: 'critChance', crit_chance: 'critChance', intelligence: 'intelligence',
  walk_speed: 'speed', speed: 'speed', attack_speed: 'attackSpeed',
};
// How leftover tuning points split over DPS stats when the profile has no tuning yet.
export const DEFAULT_TUNING_SPLIT = {
  arch: { strength: 0.5, critDamage: 0.5 },
  bers: { strength: 0.5, critDamage: 0.5 },
  // Mage is scored as LCM (mage beam), which uses melee stats.
  mage: { strength: 0.5, critDamage: 0.5 },
};

// Hatcessories (Crab / Sloth Hats of Celebration, Balloon Hats, Cake Hats) all count as one accessory:
// only your best one gives Accessory Power and stats, the rest are duplicates.
export const HATCESSORY = /^(PARTY_HAT_|BALLOON_HAT_|CAKE_HAT_)/;
// Hatcessories the Hypixel items resource leaves out (Special, like the Sloth Hat). Added to it so an owned one
// counts in the bag and the other hats are its duplicates.
export const MISSING_ITEMS = [
  { id: 'BALLOON_HAT_2024', name: '5th Anniversary Balloon Hat', category: 'ACCESSORY', tier: 'SPECIAL' },
  { id: 'BALLOON_HAT_2025', name: '6th Anniversary Balloon Hat', category: 'ACCESSORY', tier: 'SPECIAL' },
  { id: 'CAKE_HAT_2026', name: '7th Anniversary Cake Hat', category: 'ACCESSORY', tier: 'SPECIAL' },
];

// Accessories that cannot be recombobulated, on top of every item the Hypixel items resource marks
// with can_recombobulate: false (SkyCrypt SPECIAL_ACCESSORIES).
export const NO_RECOMB = ['BOOK_OF_PROGRESSION', 'PANDORAS_BOX'];

// Enrichments on Legendary and higher accessories. Since 0.27.3 every enrichment gives +1 Tuning Point and no stat of
// its own, so the kind does not matter and the cheapest one is offered. The generic Accessory Enrichment (Elizabeth,
// 5000 bits) replaced the per-stat ones, which are kept for old listings.
export const ENRICHMENTS = {
  accessory: { id: 'ACCESSORY_ENRICHMENT' },
  strength: { id: 'TALISMAN_ENRICHMENT_STRENGTH' },
  critical_damage: { id: 'TALISMAN_ENRICHMENT_CRITICAL_DAMAGE' },
  critical_chance: { id: 'TALISMAN_ENRICHMENT_CRITICAL_CHANCE' },
  intelligence: { id: 'TALISMAN_ENRICHMENT_INTELLIGENCE' },
  walk_speed: { id: 'TALISMAN_ENRICHMENT_WALK_SPEED' },
  attack_speed: { id: 'TALISMAN_ENRICHMENT_ATTACK_SPEED' },
};
export const ENRICHMENT_TUNING_POINTS = 1;
// Special and Very Special accessories cannot be enriched, and ones enriched earlier give no point.
export const ENRICHABLE_RARITIES = ['LEGENDARY', 'MYTHIC', 'DIVINE'];
// Tuning stats that raise damage for each class (leftover points are split between these).
export const CLASS_TUNING_STATS = {
  arch: ['strength', 'critDamage', 'critChance'],
  bers: ['strength', 'critDamage', 'critChance'],
  mage: ['strength', 'critDamage', 'critChance', 'intelligence'],
};
// Mage RCM clear set: leftover tuning goes to intelligence (ability damage cannot be tuned).
export const RCM_TUNING_STATS = ['intelligence'];
export const tuningStats = (ctx) => (ctx?.cls === 'mage' && ctx?.mode === 'rcm' ? RCM_TUNING_STATS : CLASS_TUNING_STATS[ctx?.cls] ?? []);
// Dungeon accessories get the Catacombs boost: x (1 + cata boost). Stars and the
// General's Medallion do not apply, and crit chance and attack speed are not boosted. See accessoryItemStats.
