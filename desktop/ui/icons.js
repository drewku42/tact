// Shared crisp vector icons for League roles, objectives, and Data Dragon item/champ/spell extraction.

const ROLE_SVG_PATHS = {
  top: '<path d="M3 3h11v3H6v8H3V3zm5 5h8v8H8V8zm2 2v4h4v-4h-4z" fill="currentColor" opacity="0.95"/>',
  jungle: '<path d="M10 2c-1.8 2.6-2.4 5.2-1.8 8.2C6.4 8.7 5.2 7.2 4.6 5.2 3.4 8 4 11.4 6.7 13.8L8.5 18h3l1.8-4.2C16 11.4 16.6 8 15.4 5.2c-.6 2-1.8 3.5-3.6 5 .6-3 0-5.6-1.8-8.2z" fill="currentColor"/>',
  mid: '<path d="M3 14.5L14.5 3H17v2.5L5.5 17H3v-2.5zM3 3h6v2.5H5.5V9H3V3zm14 14h-6v-2.5h3.5V11H17v6z" fill="currentColor"/>',
  adc: '<path d="M17 17H6v-3h8V6h3v11zM4 4h8v8H4V4zm2 2v4h4V6H6z" fill="currentColor" opacity="0.95"/>',
  support: '<path d="M10 2l2.6 4.2L17 7.5l-3.4 3.4.8 4.6L10 13.3l-4.4 2.2.8-4.6L3 7.5l4.4-1.3L10 2z" fill="currentColor"/>',
};

const OBJ_SVG_PATHS = {
  dragon: '<path d="M10 2C7 4.2 5.5 7 6.2 10.2 4.8 9.2 4 8 3.7 6.6 2.6 9.5 3.4 13.4 6.5 15.5 7.6 16.2 8.8 16.6 10 17c1.2-.4 2.4-.8 3.5-1.5 3.1-2.1 3.9-6 2.8-8.9-.3 1.4-1.1 2.6-2.5 3.6.7-3.2-.8-6-3.8-8.2z" fill="currentColor"/>',
  grub: '<circle cx="6.5" cy="7.5" r="2.6" fill="currentColor"/><circle cx="13.5" cy="7.5" r="2.6" fill="currentColor"/><circle cx="10" cy="13.5" r="2.8" fill="currentColor"/>',
  baron: '<path d="M3 14l2-8 5 3.5L15 6l2 8H3zm2 2h10v2H5v-2z" fill="currentColor"/>',
  ward: '<path d="M10 3C5.8 3 2.5 6.3 1.5 10c1 3.7 4.3 7 8.5 7s7.5-3.3 8.5-7C17.5 6.3 14.2 3 10 3zm0 10.5a3.5 3.5 0 1 1 0-7 3.5 3.5 0 0 1 0 7z" fill="currentColor"/><circle cx="10" cy="10" r="1.6" fill="#0b0e14"/>',
};

export function roleSvg(role, size = 14, cls = '') {
  const key = String(role || '').toLowerCase();
  const path = ROLE_SVG_PATHS[key] || ROLE_SVG_PATHS.adc;
  return `<svg class="role-svg ${cls}" width="${size}" height="${size}" viewBox="0 0 20 20" aria-hidden="true">${path}</svg>`;
}

export function objSvg(kind, size = 12, cls = '') {
  const path = OBJ_SVG_PATHS[kind] || '';
  if (!path) return '';
  return `<svg class="obj-svg ${cls}" width="${size}" height="${size}" viewBox="0 0 20 20" aria-hidden="true">${path}</svg>`;
}

/**
 * Known situational pivot items -> Data Dragon item IDs (used when static data isn't loaded
 * or when a pivot string contains a descriptive phrase like "Executioner's Calling (800g) → Mortal Reminder").
 */
const PIVOT_ITEM_KEYWORDS = [
  ["mortal reminder", "Mortal Reminder", "3033"],
  ["lord dominik", "Lord Dominik's Regards", "3036"],
  ["last whisper", "Last Whisper", "3035"],
  ["executioner", "Executioner's Calling", "3123"],
  ["quicksilver", "Quicksilver Sash", "3140"],
  ["qss", "Quicksilver Sash", "3140"],
  ["mercurial scimitar", "Mercurial Scimitar", "3139"],
  ["hexdrinker", "Hexdrinker", "3155"],
  ["maw of malmortius", "Maw of Malmortius", "3156"],
  ["guardian angel", "Guardian Angel", "3026"],
  ["zhonya", "Zhonya's Hourglass", "3157"],
  ["plated steelcaps", "Plated Steelcaps", "3047"],
  ["steelcaps", "Plated Steelcaps", "3047"],
  ["mercury's treads", "Mercury's Treads", "3111"],
  ["terminus", "Terminus", "3302"],
  ["blade of the ruined king", "Blade of the Ruined King", "3153"],
  ["serylda", "Serylda's Grudge", "6694"],
  ["black cleaver", "Black Cleaver", "3071"],
  ["liandry", "Liandry's Torment", "6653"],
  ["void staff", "Void Staff", "3135"],
  ["serpent's fang", "Serpent's Fang", "6695"],
  ["oblivion orb", "Oblivion Orb", "3916"],
  ["morellonomicon", "Morellonomicon", "3165"],
  ["bramble vest", "Bramble Vest", "3076"],
  ["thornmail", "Thornmail", "3075"],
  ["chempunk", "Chempunk Chainsword", "6609"],
  ["banshee", "Banshee's Veil", "3102"],
  ["bloodthirster", "Bloodthirster", "3072"],
  ["wit's end", "Wit's End", "3091"],
  ["kaenic", "Kaenic Rookern", "2504"],
  ["frozen heart", "Frozen Heart", "3110"],
  ["doran's shield", "Doran's Shield", "1054"],
  ["farsight", "Farsight Alteration", "3363"],
  ["control ward", "Control Ward", "2055"],
];

export function extractPivotIcons(text, iconFn, size = 22, ddVersion = '15.23.1') {
  const lower = String(text || '').toLowerCase();
  const seen = new Set();
  const html = [];
  for (const [kw, name, fallbackId] of PIVOT_ITEM_KEYWORDS) {
    if (lower.includes(kw) && !seen.has(fallbackId)) {
      seen.add(fallbackId);
      const fromArt = iconFn ? iconFn('item', name, size) : '';
      if (fromArt) {
        html.push(fromArt);
      } else {
        html.push(
          `<img class="ic item" src="https://ddragon.leagueoflegends.com/cdn/${ddVersion}/img/item/${fallbackId}.png" alt="${name}" width="${size}" height="${size}" loading="lazy" data-tip="${name}">`
        );
      }
      if (html.length >= 2) break;
    }
  }
  return html.join('');
}
