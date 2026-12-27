import { objSvg, extractPivotIcons } from './icons.js';

const DD_VER = '15.23.1';
const CHAMP_KEY_MAP = {
  "Kai'Sa": 'Kaisa', "Cho'Gath": 'Chogath', "Kha'Zix": 'Khazix', "Miss Fortune": 'MissFortune',
  "Lee Sin": 'LeeSin', "Dr. Mundo": 'DrMundo', "Jarvan IV": 'JarvanIV', "Master Yi": 'MasterYi',
  "Tahm Kench": 'TahmKench', "Twisted Fate": 'TwistedFate', "Xin Zhao": 'XinZhao',
  "Aurelion Sol": 'AurelionSol', "Bel'Veth": 'Belveth', "K'Sante": 'KSante', "Kog'Maw": 'KogMaw',
  "Rek'Sai": 'RekSai', "Renata Glasc": 'Renata', "Vel'Koz": 'Velkoz', "Wukong": 'MonkeyKing',
};

function hudChampIcon(name, size = 16) {
  if (!name) return '';
  const key = CHAMP_KEY_MAP[name] || String(name).replace(/[^A-Za-z0-9]/g, '');
  return `<img class="hud-ic champ" src="https://ddragon.leagueoflegends.com/cdn/${DD_VER}/img/champion/${key}.png" alt="${esc(name)}" width="${size}" height="${size}">`;
}

function hudItemIcon(itemId, name = '', size = 22, cls = '') {
  if (!itemId) return '';
  return `<img class="hud-ic item ${cls}" src="https://ddragon.leagueoflegends.com/cdn/${DD_VER}/img/item/${itemId}.png" alt="${esc(name || `Item ${itemId}`)}" width="${size}" height="${size}">`;
}

export const esc = (s) =>
  String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

export const signed = (n) =>
  n === null || n === undefined ? '–' : `${n > 0 ? '+' : ''}${Math.round(n).toLocaleString('en-US')}g`;

export function shortFocusLabel(f) {
  const t = String(f.title || '').trim();
  const cur = Number.isInteger(f.current) ? f.current : Number(f.current).toFixed(1);
  const thr = Number.isInteger(f.threshold) ? f.threshold : Number(f.threshold).toFixed(1);
  if (f.metric === 'control_wards') return `${objSvg('ward', 11, 'hud-svg')} ${cur}/${thr}`;
  if (f.metric === 'early_deaths') return `Early ${cur}/${thr}`;
  if (f.metric === 'mid_deaths') return `Mid ${cur}/${thr}`;
  if (f.metric === 'deaths') return `Deaths ${cur}/${thr}`;
  if (f.metric === 'cs_per_min') return `CS/m ${cur}/${thr}`;
  if (f.metric === 'cs_at_10') return `CS@10 ${cur}/${thr}`;
  if (f.metric === 'gold_diff_15') return `GD ${signed(f.current)}`;
  return `${esc(t.slice(0, 14))} ${cur}/${thr}`;
}

function formatObjectives(obj) {
  if (!obj) return '';
  const parts = [];
  if (obj.allyDragons || obj.enemyDragons) {
    parts.push(`<span class="obj-atom">${objSvg('dragon', 11, 'hud-svg')} ${obj.allyDragons}-${obj.enemyDragons}</span>`);
  }
  if (obj.allyGrubs || obj.enemyGrubs) {
    parts.push(`<span class="obj-atom">${objSvg('grub', 11, 'hud-svg')} ${obj.allyGrubs}-${obj.enemyGrubs}</span>`);
  }
  if (obj.allyBarons || obj.enemyBarons) {
    parts.push(`<span class="obj-atom">${objSvg('baron', 11, 'hud-svg')} ${obj.allyBarons}-${obj.enemyBarons}</span>`);
  }
  if (!parts.length) return '';
  const soul = obj.soulStatus ? ` · <b>${esc(obj.soulStatus)}</b>` : '';
  const cls = obj.soulStatus ? 'obj-pill soul' : 'obj-pill';
  return `<span class="${cls}">${parts.join(' · ')}${soul}</span>`;
}

/**
 * Shared telemetry atom builder so every prototype stays 100% consistent
 * with live Rust telemetry while freely reshaping layout, grouping, and chrome.
 */
function buildAtoms(snap, { compactOpp = false } = {}) {
  const csCls = snap.role === 'support' ? '' : snap.csPerMin >= 7.0 ? 'good' : snap.csPerMin >= 6.0 ? '' : 'warn';
  const laneCls = snap.laneGoldDiff == null ? '' : snap.laneGoldDiff >= 300 ? 'good' : snap.laneGoldDiff <= -300 ? 'bad' : '';
  const teamCls = snap.teamGoldDiff >= 500 ? 'good' : snap.teamGoldDiff <= -500 ? 'bad' : '';

  const econ = [];
  if (snap.role !== 'support') {
    const csSub = snap.projectedCs10 ? `<span class="sub">~${snap.projectedCs10}@10</span>` : '';
    econ.push(`<div class="metric"><span class="k">CS/m</span><span class="v ${csCls}">${snap.csPerMin.toFixed(1)}</span>${csSub}</div>`);
  }
  if (snap.laneGoldDiff != null) {
    let spikeHtml = '';
    if (snap.itemSpikeLabel && snap.oppCompletedItems != null) {
      const diff = (snap.myCompletedItems || 0) - snap.oppCompletedItems;
      const cls = diff > 0 ? 'ahead' : diff < 0 ? 'behind' : '';
      spikeHtml = `<span class="spike-tag ${cls}" title="Completed items vs lane opponent">${esc(snap.itemSpikeLabel)}</span>`;
    }
    const opp = !compactOpp && snap.laneOpponent
      ? `<span class="sub opp-chip" title="vs ${esc(snap.laneOpponent)}">${hudChampIcon(snap.laneOpponent, 16)}</span>`
      : '';
    econ.push(`<div class="metric"><span class="k">Lane</span><span class="v ${laneCls}">${signed(snap.laneGoldDiff)}</span>${spikeHtml}${opp}</div>`);
  }
  if ((snap.enemies || []).length > 0 || snap.isMock) {
    econ.push(`<div class="metric"><span class="k">Team</span><span class="v ${teamCls}">${signed(snap.teamGoldDiff)}</span></div>`);
  }

  const objHtml = formatObjectives(snap.objectives);
  if (objHtml) econ.push(objHtml);

  const combat = [];
  if (snap.shutdownGold >= 450) {
    combat.push(`<span class="bounty-pill" title="Unbroken ${snap.killStreak}-kill streak — avoid solo facechecks">★ ${snap.shutdownGold}g</span>`);
  }
  if (snap.tempo && snap.tempo.label) {
    combat.push(`<span class="tempo-pill ${snap.tempo.favorable ? '' : 'danger'}">${esc(snap.tempo.label)}</span>`);
  } else if (snap.manAdvantage) {
    combat.push(`<span class="tempo-pill">${esc(snap.manAdvantage)}</span>`);
  }

  const focuses = snap.focuses || [];
  if (focuses.length) {
    const chips = focuses
      .slice(0, 3)
      .map((f) => `<span class="fchip ${f.passing ? 'pass' : 'miss'}" title="${esc(f.title)}">${f.passing ? '✓' : '•'} ${shortFocusLabel(f)}</span>`)
      .join('');
    combat.push(`<div class="focus-group">${chips}</div>`);
  } else if (!snap.tempo) {
    combat.push(`<span class="cw-pill ${snap.hasControlWard ? 'ok' : 'miss'}">${objSvg('ward', 11, 'hud-svg')} ${snap.hasControlWard ? '✓' : '0'}</span>`);
  }

  return { econ, combat };
}

function buildSubStrip(snap, { shopExpanded = false } = {}) {
  // When the full Shop Advisor drawer is open, keep the screen ultra-clean by showing only the top nudge if any (the drawer already shows Next Buy!)
  const subParts = [];
  if (!shopExpanded) {
    if (snap.nextBuy) {
      const nb = snap.nextBuy;
      const itemIcs = extractPivotIcons(nb.item, null, 18, DD_VER);
      subParts.push(`
        <div class="sub-item ${esc(nb.priority || 'medium')}">
          <span class="sub-tag">${esc(nb.tag || 'OPTION')}</span>
          ${itemIcs ? `<span class="sub-ics">${itemIcs}</span>` : ''}
          <span class="sub-title">${esc(nb.item)}</span>
          ${nb.cost ? `<span class="sub-cost ${nb.canAfford ? 'ready' : ''}">${nb.cost}g${nb.canAfford ? ' · READY' : ''}</span>` : ''}
        </div>
      `);
    } else if (snap.itemPlan?.options?.length && (snap.currentGold || 0) >= 900) {
      const top = snap.itemPlan.options[0];
      subParts.push(`
        <div class="sub-item ${esc(top.priority || 'medium')}">
          <span class="sub-tag">${esc(top.tag || 'NEXT BUY')}</span>
          <span class="sub-ics">${hudItemIcon(top.itemId, top.name, 18)}</span>
          <span class="sub-title">${esc(top.name)}</span>
          <span class="sub-cost ${top.canAfford ? 'ready' : ''}">${top.canAfford ? 'READY' : `-${top.goldNeeded}g`}</span>
        </div>
      `);
    }
  }
  const topNudge = (snap.nudges || [])[0];
  if (topNudge) {
    subParts.push(`
      <div class="sub-item ${esc(topNudge.severity || 'info')}">
        <span class="sub-tag">${topNudge.severity === 'warn' ? 'CHECK' : topNudge.severity === 'good' ? 'TEMPO' : 'TIP'}</span>
        <span class="sub-title">${esc(topNudge.title)}</span>
        ${(!snap.nextBuy || shopExpanded) ? `<span class="sub-body">— ${esc(topNudge.body)}</span>` : ''}
      </div>
    `);
  }
  return subParts.join('<span class="div"></span>');
}

/**
 * Phase 2: Expandable Live Shop & Adaptive Itemization Drawer
 * Auto-opens on the grey death screen (`snap.isDead`) or anytime via `Ctrl+Shift+I`.
 */
export function buildShopDrawer(snap, { shopOpen = false } = {}) {
  const plan = snap?.itemPlan;
  if (!snap?.active || !plan || !(snap.isDead || shopOpen)) return '';

  const ep = plan.enemyProfile || { adPct: 50, apPct: 50, armorItems: 0, mrItems: 0, fedThreats: [] };
  const adPct = Math.max(5, Math.min(95, Number(ep.adPct ?? 50)));
  const apPct = 100 - adPct;
  const goldFmt = `${Math.round(snap.currentGold || 0).toLocaleString('en-US')}g`;
  const modePill = snap.isDead
    ? `<span class="shop-mode dead">RESPAWN ${Math.max(1, Math.round(snap.respawnTimer || 0))}s · AUTO</span>`
    : `<span class="shop-mode manual">SHOP · Ctrl+Shift+I</span>`;

  const threatsHtml = (ep.fedThreats || []).length
    ? `<div class="shop-threats">${ep.fedThreats
        .slice(0, 3)
        .map(
          (ft) => `
            <span class="shop-threat-chip" title="${esc(ft.champion)} (${esc(ft.kda)})">
              ${hudChampIcon(ft.champion, 16)}
              <b>${esc(ft.champion)}</b>
              <span class="shop-threat-tag">${esc(ft.tag)}</span>
            </span>
          `
        )
        .join('')}</div>`
    : '';

  const cardsHtml = (plan.options || [])
    .slice(0, 3)
    .map((opt, idx) => {
      const rankLbl = `#${idx + 1}`;
      const pricePill = opt.canAfford
        ? `<span class="shop-price ready">BUY NOW</span>`
        : `<span class="shop-price">-${opt.goldNeeded}g</span>`;
      const compsHtml = (opt.components || [])
        .map((c) => {
          const stCls = c.owned ? 'owned' : c.canAfford ? 'afford' : '';
          const subLbl = c.owned ? '✓' : `${c.cost}g`;
          return `
            <span class="shop-comp ${stCls}" title="${esc(c.name)} (${c.cost}g)${c.owned ? ' — Owned' : c.canAfford ? ' — Affordable now' : ''}">
              ${hudItemIcon(c.itemId, c.name, 18)}
              <span class="shop-comp-lbl">${esc(c.name)}</span>
              <span class="shop-comp-st">${subLbl}</span>
            </span>
          `;
        })
        .join('');
      return `
        <div class="shop-card ${idx === 0 ? 'rank-1' : ''} prio-${esc(opt.priority || 'core')}">
          <div class="shop-card-top">
            <div class="shop-item-ic-wrap">
              ${hudItemIcon(opt.itemId, opt.name, 36)}
              <span class="shop-rank">${rankLbl}</span>
            </div>
            <div class="shop-card-id">
              <div class="shop-card-row">
                <strong class="shop-item-name">${esc(opt.name)}</strong>
                ${pricePill}
              </div>
              <div class="shop-card-meta">
                <span class="shop-tag prio-${esc(opt.priority || 'core')}">${esc(opt.tag)}</span>
                <span class="shop-fit">${opt.fitScore}% fit · ${opt.totalCost}g</span>
              </div>
            </div>
          </div>
          <p class="shop-reason">${esc(opt.reason)}</p>
          ${compsHtml ? `<div class="shop-comps">${compsHtml}</div>` : ''}
        </div>
      `;
    })
    .join('');

  const myItemsHtml = (plan.myItems || []).length
    ? plan.myItems.slice(0, 6).map((id) => hudItemIcon(id, `Owned #${id}`, 22, 'owned-ic')).join('')
    : '<span class="shop-muted">No completed items yet</span>';

  const boot = plan.bootRec;
  const bootStatus = boot
    ? boot.owned
      ? '<span class="shop-boot-st owned">✓ Owned</span>'
      : boot.canAfford
        ? '<span class="shop-boot-st ready">READY</span>'
        : `<span class="shop-boot-st">-${boot.goldNeeded}g</span>`
    : '';

  const wardChip = snap.hasControlWard
    ? `<span class="shop-vis ok">${objSvg('ward', 11, 'hud-svg')} Control ✓</span>`
    : `<span class="shop-vis warn">${objSvg('ward', 11, 'hud-svg')} Grab 75g Ward</span>`;
  const farsightChip = snap.role === 'adc' && (snap.level || 0) >= 9 && (snap.gameTimeSec || 0) >= 840
    ? snap.hasFarsight
      ? `<span class="shop-vis ok">Farsight ✓</span>`
      : `<span class="shop-vis warn">Swap Blue Trinket</span>`
    : '';

  const statePill = plan.playerState === 'snowball'
    ? '<span class="shop-state snowball" title="Snowballing — prioritizing bounty protection & high-DPS capstones">SNOWBALL</span>'
    : plan.playerState === 'behind'
      ? '<span class="shop-state behind" title="Playing from behind — favoring defensive boots & cost-efficient pivots">BEHIND</span>'
      : '';

  return `
    <div class="shop-panel">
      <div class="shop-head">
        <div class="shop-head-left">
          <span class="mark">▲</span>
          <strong>LIVE ITEMIZATION</strong>
          <span class="shop-gold">${goldFmt}</span>
          ${statePill}
          ${modePill}
        </div>
        <div class="shop-danger">
          <span class="shop-danger-lbl">Danger</span>
          <div class="shop-split-bar" title="Gold & kill-weighted live enemy damage split">
            <div class="shop-split-ad" style="width:${adPct}%"></div>
            <div class="shop-split-ap" style="width:${apPct}%"></div>
          </div>
          <span class="shop-danger-pct"><b>${adPct}% AD</b> / ${apPct}% AP</span>
        </div>
        ${threatsHtml}
      </div>

      <div class="shop-grid">${cardsHtml}</div>

      <div class="shop-foot">
        <div class="shop-foot-sec">
          <span class="shop-foot-k">YOUR BUILD</span>
          <div class="shop-owned-row">${myItemsHtml}</div>
        </div>
        ${boot ? `
          <div class="shop-foot-sec boot">
            <span class="shop-foot-k">BOOTS</span>
            ${hudItemIcon(boot.itemId, boot.name, 22, 'boot-ic')}
            <strong>${esc(boot.name)}</strong>
            ${bootStatus}
            <span class="shop-boot-why">${esc(boot.reason)}</span>
          </div>
        ` : ''}
        <div class="shop-foot-sec vis">
          ${wardChip}
          ${farsightChip}
        </div>
      </div>
    </div>
  `;
}

function controlsHtml(unlocked) {
  if (!unlocked) return '';
  return `
    <div class="bar-controls">
      <span class="drag-hint" data-tauri-drag-region>Drag</span>
      <button data-hud-action="shop" class="hud-btn" type="button" title="Toggle Live Shop Advisor (Ctrl+Shift+I)">Shop</button>
      <button data-hud-action="lock" class="hud-btn" type="button" title="Lock click-through (Ctrl+Shift+O)">Lock</button>
      <button data-hud-action="hide" class="hud-btn" type="button" title="Hide (Ctrl+Shift+H)">✕</button>
    </div>
  `;
}

function brandHtml(snap) {
  return `
    <div class="bar-brand" data-tauri-drag-region>
      <span class="mark">▲</span>
      ${snap && snap.isMock ? '<span class="badge mock">PREVIEW</span>' : ''}
    </div>
  `;
}

function renderUnifiedBar(snap, unlocked, sepHtml) {
  const { econ, combat } = buildAtoms(snap);
  const all = [...econ, ...combat];
  return `
    <div id="bar" class="bar" data-tauri-drag-region>
      ${brandHtml(snap)}
      <div id="hud-strip" class="strip">${all.join(sepHtml)}</div>
      ${controlsHtml(unlocked)}
    </div>
  `;
}

function renderWaitingBar(unlocked) {
  return `
    <div id="bar" class="bar" data-tauri-drag-region>
      ${brandHtml(null)}
      <div id="hud-strip" class="strip">
        <span class="muted small">Waiting for League match (Ctrl+Shift+H hide · Ctrl+Shift+I shop · Ctrl+Shift+O move · Ctrl+Shift+P style)</span>
      </div>
      ${controlsHtml(unlocked)}
    </div>
  `;
}

/**
 * Live HUD Prototype Registry
 * Add or tweak entries here and hot-reload picks them up in ~50ms with zero Rust recompile.
 */
export const PROTOTYPES = {
  pill: {
    id: 'pill',
    name: 'Pill Bar',
    shortDesc: 'Single frosted glass bar across top-center',
    render(snap, { unlocked, shopOpen = false }) {
      if (!snap || !snap.active) return { mainHtml: renderWaitingBar(unlocked), subHtml: '', shopHtml: '' };
      const shopHtml = buildShopDrawer(snap, { shopOpen });
      return {
        mainHtml: renderUnifiedBar(snap, unlocked, '<span class="div"></span>'),
        subHtml: buildSubStrip(snap, { shopExpanded: Boolean(shopHtml) }),
        shopHtml,
      };
    },
  },

  ghost: {
    id: 'ghost',
    name: 'Ghost Minimal',
    shortDesc: 'Frameless floating typography with crisp drop shadow',
    render(snap, { unlocked, shopOpen = false }) {
      if (!snap || !snap.active) return { mainHtml: renderWaitingBar(unlocked), subHtml: '', shopHtml: '' };
      const shopHtml = buildShopDrawer(snap, { shopOpen });
      return {
        mainHtml: renderUnifiedBar(snap, unlocked, '<span class="ghost-dot">·</span>'),
        subHtml: buildSubStrip(snap, { shopExpanded: Boolean(shopHtml) }),
        shopHtml,
      };
    },
  },

  wings: {
    id: 'wings',
    name: 'Split Wings',
    shortDesc: 'Left economy pod + right tempo/focus pod, dead-center open',
    render(snap, { unlocked, shopOpen = false }) {
      if (!snap || !snap.active) return { mainHtml: renderWaitingBar(unlocked), subHtml: '', shopHtml: '' };
      const { econ, combat } = buildAtoms(snap, { compactOpp: true });
      const leftHtml = econ.join('<span class="div"></span>');
      const rightHtml = combat.join('<span class="div"></span>');
      const shopHtml = buildShopDrawer(snap, { shopOpen });
      return {
        mainHtml: `
          <div id="bar" class="wings-shell" data-tauri-drag-region>
            <div class="bar wing wing-left" data-tauri-drag-region>
              ${brandHtml(snap)}
              <div class="strip">${leftHtml}</div>
            </div>
            <div class="wings-gap" data-tauri-drag-region aria-hidden="true"></div>
            <div class="bar wing wing-right" data-tauri-drag-region>
              <div class="strip">${rightHtml}</div>
              ${controlsHtml(unlocked)}
            </div>
          </div>
        `,
        subHtml: buildSubStrip(snap, { shopExpanded: Boolean(shopHtml) }),
        shopHtml,
      };
    },
  },
};

export const PROTOTYPE_ORDER = ['pill', 'ghost', 'wings'];

export function getPrototype(id) {
  const key = String(id || 'pill').toLowerCase();
  return PROTOTYPES[key] || PROTOTYPES.pill;
}
