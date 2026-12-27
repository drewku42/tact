import { invoke, listen } from './bridge.js';
import { getPrototype } from './prototypes.js';

const hudEl = document.getElementById('hud');
const mainEl = document.getElementById('hud-main');
const subEl = document.getElementById('sub-strip');
const shopEl = document.getElementById('shop-drawer');
const toastEl = document.getElementById('proto-toast');

let currentSnap = null;
let currentMode = {
  clickThrough: true,
  opacity: 0.78,
  layout: 'pill',
  shopOpen: false,
};
let toastTimer = null;

function flashToast(text) {
  if (!toastEl || !text) return;
  toastEl.textContent = text;
  toastEl.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    toastEl.hidden = true;
  }, 1700);
}

function render() {
  const proto = getPrototype(currentMode.layout);
  const unlocked = !currentMode.clickThrough;

  hudEl.classList.toggle('unlocked', unlocked);
  hudEl.classList.toggle('locked', !unlocked);
  hudEl.classList.remove('layout-pill', 'layout-ghost', 'layout-wings');
  hudEl.classList.add(`layout-${proto.id}`);

  const { mainHtml, subHtml, shopHtml } = proto.render(currentSnap, {
    unlocked,
    shopOpen: Boolean(currentMode.shopOpen),
  });
  mainEl.innerHTML = mainHtml;

  if (subHtml) {
    subEl.innerHTML = subHtml;
    subEl.hidden = false;
  } else {
    subEl.innerHTML = '';
    subEl.hidden = true;
  }

  if (shopEl) {
    if (shopHtml) {
      shopEl.innerHTML = shopHtml;
      shopEl.hidden = false;
      hudEl.classList.add('shop-expanded');
    } else {
      shopEl.innerHTML = '';
      shopEl.hidden = true;
      hudEl.classList.remove('shop-expanded');
    }
  }
}

function applyMode(mode = {}) {
  if (typeof mode.clickThrough === 'boolean') {
    currentMode.clickThrough = mode.clickThrough;
  }
  if (typeof mode.opacity === 'number' && Number.isFinite(mode.opacity)) {
    currentMode.opacity = Math.max(0.45, Math.min(0.96, mode.opacity));
    document.documentElement.style.setProperty('--hud-alpha', String(currentMode.opacity));
  }
  if (typeof mode.layout === 'string' && mode.layout.trim()) {
    currentMode.layout = mode.layout.trim().toLowerCase();
  }
  if (typeof mode.shopOpen === 'boolean') {
    currentMode.shopOpen = mode.shopOpen;
  }
  render();
  if (mode.switched) {
    const p = getPrototype(currentMode.layout);
    flashToast(`HUD: ${p.name} · Ctrl+Shift+P to switch`);
  } else if (mode.shopToggled) {
    flashToast(currentMode.shopOpen ? 'Live Shop Advisor: OPEN · Ctrl+Shift+I' : 'Live Shop Advisor: COMPACT');
  }
}

function renderHud(snap) {
  currentSnap = snap;
  render();
}

hudEl.addEventListener('click', (ev) => {
  const btn = ev.target.closest('[data-hud-action]');
  if (!btn) return;
  const action = btn.dataset.hudAction;
  if (action === 'lock') {
    invoke('toggle_overlay_click_through').catch(() => {});
  } else if (action === 'hide') {
    invoke('set_overlay_visible', { visible: false, mock: false }).catch(() => {});
  } else if (action === 'shop') {
    invoke('toggle_overlay_shop').catch(() => {
      currentMode.shopOpen = !currentMode.shopOpen;
      render();
    });
  }
});

// Storybook / browser preview bridge (allows visual testing outside Tauri without modifying production IPC)
window.addEventListener('message', (ev) => {
  const msg = ev.data;
  if (!msg || typeof msg !== 'object') return;
  if (msg.type === 'tact-storybook-state') {
    if ('hud' in msg) currentSnap = msg.hud;
    if (msg.mode) {
      applyMode(msg.mode);
    } else {
      render();
    }
  }
});

async function boot() {
  listen('live-hud', renderHud);
  listen('overlay-mode', applyMode);
  const st = await invoke('get_overlay_state').catch(() => null);
  if (st) {
    currentSnap = st.hud || null;
    applyMode(st);
  } else {
    render();
  }
}

boot();
