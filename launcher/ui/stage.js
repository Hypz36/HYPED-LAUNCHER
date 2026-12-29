// SPDX-License-Identifier: GPL-3.0-or-later
// The window's own behaviour: its scale, the lists that stand for <select>, the tips, the sliders' lit part, words that
// go closer together where they do not fit, and the ways of resting. Presentation only: nothing here asks the program
// for anything. Nothing here draws by itself either: an open window that nobody touches costs no frames.
(() => {
  'use strict';
  const root = document.documentElement, ui = document.getElementById('ui'), main = document.getElementById('main');
  if (!ui || !main) return;
  const REF_W = 1280, REF_H = 800;
  const has = (c) => root.classList.contains(c);

  // ── scale: the design's pixels, as many as fit; what is left over is the pages' ──
  let s = 1, k = 1;
  function fit() {
    s = Math.min(innerWidth / REF_W, innerHeight / REF_H) || 1;
    root.style.setProperty('--s', s.toFixed(5));
    ui.style.width = `${innerWidth / s}px`;
    ui.style.height = `${innerHeight / s}px`;
    // Rectangles are the screen's and lengths inside the interface are the design's: `k` goes from one to the other.
    k = ui.getBoundingClientRect().width / (ui.offsetWidth || 1) || 1;
  }
  addEventListener('resize', fit);
  fit();

  // ── the ways of resting ──
  const quiet = matchMedia('(prefers-reduced-motion: reduce)'), sharp = matchMedia('(prefers-contrast: more), (forced-colors: active)');
  let calm = false, visible = document.visibilityState === 'visible', game = false, settle = 0;
  const still = () => calm || quiet.matches;
  function update() {
    root.classList.toggle('is-still', still());
    root.classList.toggle('is-contrast', sharp.matches);
  }
  const rest = () => root.classList.toggle('is-suspended', !visible || game);
  quiet.addEventListener('change', update);
  sharp.addEventListener('change', update);
  document.addEventListener('visibilitychange', () => { visible = document.visibilityState === 'visible'; rest(); });
  update();
  let pageNow = '';

  // ── what is under a dialog does not take the keyboard ──
  const under = () => {
    const on = !!ui.querySelector('#poweroff') || document.getElementById('modal')?.hidden === false;
    main.inert = on;
    for (const el of ui.querySelectorAll('.brand,.version,#nav,#music-key')) el.inert = on;
  };

  // ── tips: the element's own `title`, in the window's own form ──
  let tip = null, tipOf = null, tipWait = 0;
  function tipHide() {
    clearTimeout(tipWait);
    if (tipOf?.getAttribute('aria-describedby') === 'ui-tip') tipOf.removeAttribute('aria-describedby');
    tipOf = null;
    tip?.classList.remove('on');
  }
  function tipShow(el) {
    const text = el.dataset.tip;
    if (!text || !el.isConnected) return;
    if (!tip) { tip = document.createElement('div'); tip.className = 'ui-tip'; tip.id = 'ui-tip'; tip.setAttribute('role', 'tooltip'); ui.append(tip); }
    tip.textContent = text;
    const r = el.getBoundingClientRect(), w = tip.offsetWidth, h = tip.offsetHeight, room = ui.offsetWidth;
    let x = Math.max(12, Math.min(room - w - 12, (r.left + r.width / 2) / k - w / 2)), y = r.top / k - h - 10;
    if (y <= 8) y = r.bottom / k + 10;
    tip.style.left = `${x}px`;
    tip.style.top = `${y}px`;
    // The system's own tip was said to who cannot see it: this one is too, unless the element's name says the same.
    if (!el.hasAttribute('aria-describedby') && el.getAttribute('aria-label') !== text) el.setAttribute('aria-describedby', 'ui-tip');
    tip.classList.add('on');
  }
  /** The help of a row when its second line is where it was cut (pages.css): its tip is the whole of it. */
  const helpCut = (el) => (el && el.scrollHeight > el.clientHeight + 2 && getComputedStyle(el).webkitLineClamp !== 'none' ? el : null);
  function tipAsk(el, wait, whole) {
    if (whole) el.dataset.tip = el.textContent;
    else if (el.hasAttribute('title')) {
      // The window's own tip takes the place of the system's; the name stays for who cannot see it.
      if (!el.hasAttribute('aria-label') && !el.textContent.trim()) el.setAttribute('aria-label', el.title);
      el.dataset.tip = el.title;
      el.removeAttribute('title');
    }
    if (el === tipOf) return;
    tipHide();
    tipOf = el;
    // Not what the element already says in sight (a name kept for who cannot see it, hidden by the styles, is not in sight).
    if (el.dataset.tip && (whole || el.dataset.tip !== el.innerText.trim())) tipWait = setTimeout(() => tipShow(el), wait);
  }
  document.addEventListener('pointerover', (e) => {
    const help = helpCut(e.target.closest?.('.prefs .hint')), el = help || e.target.closest?.('[title],[data-tip]');
    if (el) tipAsk(el, 500, !!help); else tipHide();
  });
  document.addEventListener('focusin', (e) => {
    let el = e.target.closest?.('[title],[data-tip]'), help = null;
    // With the keyboard, a row's control says the help that is cut.
    if (!el) el = help = [...(e.target.closest?.('.prefs .opt')?.querySelectorAll('.hint') || [])].find(helpCut);
    if (el && e.target.matches(':focus-visible')) tipAsk(el, 0, !!help); else tipHide();
  });
  for (const name of ['pointerdown', 'keydown', 'wheel']) document.addEventListener(name, tipHide, { capture: true, passive: true });
  addEventListener('blur', tipHide);

  // ── lists: the <select> stays where it is and keeps its value and its events; this is what is seen ──
  const SVG = 'http://www.w3.org/2000/svg';
  function chevron() {
    const svg = document.createElementNS(SVG, 'svg'), path = document.createElementNS(SVG, 'path');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('aria-hidden', 'true');
    path.setAttribute('d', 'M8 4 16 12 8 20');
    svg.append(path);
    return svg;
  }
  const kept = new WeakMap();
  let list = null;
  function listClose(back) {
    if (!list) return;
    const { veil, pop, key } = list;
    list = null;
    veil.remove();
    pop.remove();
    key.setAttribute('aria-expanded', 'false');
    key.removeAttribute('aria-controls');
    if (back) key.focus({ preventScroll: true });
  }
  function listOpen(sel, key) {
    listClose(false);
    tipHide();
    const veil = document.createElement('div'), pop = document.createElement('div'), box = document.createElement('div');
    veil.className = 'sel-veil';
    pop.className = 'sel-pop';
    box.className = 'sel-list';
    box.id = 'sel-list';
    box.tabIndex = -1;
    box.setAttribute('role', 'listbox');
    box.setAttribute('aria-label', sel.getAttribute('aria-label') || sel.title || '');
    const rows = [...sel.options].map((o, i) => {
      const row = document.createElement('div'), text = document.createElement('span');
      row.className = 'sel-opt';
      row.id = `sel-opt-${i}`;
      row.setAttribute('role', 'option');
      row.setAttribute('aria-selected', String(i === sel.selectedIndex));
      if (o.disabled) row.setAttribute('aria-disabled', 'true');
      if (o.lang) row.lang = o.lang;
      text.dir = 'auto';
      text.textContent = o.textContent;
      row.append(text);
      row.addEventListener('click', () => choose(i));
      row.addEventListener('pointermove', () => mark(i, false));
      return row;
    });
    let at = Math.max(0, sel.selectedIndex), typed = '', typedAt = 0;
    const mark = (i, scroll = true) => {
      if (rows[i]?.hasAttribute('aria-disabled')) return;
      rows[at]?.removeAttribute('data-active');
      at = i;
      rows[at].setAttribute('data-active', '');
      box.setAttribute('aria-activedescendant', rows[at].id);
      if (scroll) rows[at].scrollIntoView({ block: 'nearest' });
    };
    const step = (from, by) => {
      for (let i = from + by; i >= 0 && i < rows.length; i += by) if (!rows[i].hasAttribute('aria-disabled')) return i;
      return at;
    };
    function choose(i) {
      if (rows[i].hasAttribute('aria-disabled')) return;
      const changed = sel.selectedIndex !== i;
      sel.selectedIndex = i;
      listClose(true);
      if (changed) sel.dispatchEvent(new Event('change', { bubbles: true }));
    }
    box.append(...rows);
    pop.append(box);
    box.addEventListener('keydown', (e) => {
      if (e.key === 'Tab') { listClose(true); return; }
      e.stopPropagation();
      if (e.key === 'Escape') { e.preventDefault(); listClose(true); return; }
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); choose(at); return; }
      const to = { ArrowDown: () => step(at, 1), ArrowUp: () => step(at, -1), Home: () => step(-1, 1), End: () => step(rows.length, -1), PageDown: () => step(Math.min(rows.length - 1, at + 7) - 1, 1), PageUp: () => step(Math.max(0, at - 7) + 1, -1) }[e.key];
      if (to) { e.preventDefault(); mark(to()); return; }
      if (e.key.length !== 1 || e.ctrlKey || e.altKey || e.metaKey) return;
      // Letters go to the next choice that starts with them, as in the system's own lists.
      typed = e.timeStamp - typedAt > 700 ? e.key : typed + e.key;
      typedAt = e.timeStamp;
      const want = typed.toLocaleLowerCase(), from = typed.length > 1 ? at : at + 1;
      for (let n = 0; n < rows.length; n++) {
        const i = (from + n) % rows.length;
        if (!rows[i].hasAttribute('aria-disabled') && rows[i].textContent.trim().toLocaleLowerCase().startsWith(want)) { mark(i); break; }
      }
    });
    veil.addEventListener('pointerdown', (e) => { e.preventDefault(); listClose(true); });
    ui.append(veil, pop);
    // Under the value it belongs to, its right edges together; above it when the window ends first.
    const r = key.getBoundingClientRect(), W = ui.offsetWidth, H = ui.offsetHeight;
    const width = Math.min(560, Math.max(220, pop.offsetWidth + 16, r.width / k));
    pop.style.width = `${width}px`;
    pop.style.left = `${Math.max(16, Math.min(W - width - 16, r.right / k - width))}px`;
    const above = r.top / k - 24, tall = pop.offsetHeight, page = key.closest('.g-inner'), foot = page?.querySelector('.g-foot');
    let below = H - r.bottom / k - 24;
    // It stops over the page's foot, so that its key stays in sight, or at its end, while there is room for a few choices.
    const clear = page ? (foot ? foot.getBoundingClientRect().top : page.getBoundingClientRect().bottom) / k - r.bottom / k - 12 : below;
    if (clear >= 220 || above >= 220) below = Math.min(below, clear);
    // A list that does not fit shows whole choices (40 each, 12 of its edges).
    const whole = (room) => Math.floor((Math.max(132, Math.min(440, room)) - 12) / 40) * 40 + 12;
    if (tall <= below || below >= above) { pop.style.top = `${r.bottom / k + 4}px`; pop.style.maxHeight = `${tall <= Math.min(440, below) ? tall : whole(below)}px`; }
    else { const high = tall <= Math.min(440, above) ? tall : whole(above); pop.style.maxHeight = `${high}px`; pop.style.top = `${Math.max(16, r.top / k - 4 - high)}px`; }
    list = { veil, pop, key };
    key.setAttribute('aria-expanded', 'true');
    key.setAttribute('aria-controls', 'sel-list');
    mark(at);
    box.focus({ preventScroll: true });
  }
  function listFor(sel) {
    if (kept.has(sel) || sel.multiple || sel.size > 1) return;
    const key = document.createElement('button'), text = document.createElement('span');
    key.type = 'button';
    key.className = 'sel';
    key.setAttribute('role', 'combobox');
    key.setAttribute('aria-haspopup', 'listbox');
    key.setAttribute('aria-expanded', 'false');
    text.dir = 'auto';
    key.append(text, chevron());
    const sync = () => {
      const now = sel.selectedOptions[0]?.textContent || '';
      if (text.textContent !== now) text.textContent = now;
      key.disabled = sel.disabled || !!sel.closest('fieldset:disabled');
      const name = sel.getAttribute('aria-label') || sel.title || '';
      key.setAttribute('aria-label', name ? `${name}: ${now}` : now);
      if (sel.dataset.focus) key.dataset.focus = sel.dataset.focus;
    };
    kept.set(sel, sync);
    sel.classList.add('is-kit');
    sel.tabIndex = -1;
    sel.setAttribute('aria-hidden', 'true');
    sel.addEventListener('focus', () => key.focus({ preventScroll: true }));
    key.addEventListener('click', () => listOpen(sel, key));
    key.addEventListener('keydown', (e) => {
      if (['ArrowDown', 'ArrowUp'].includes(e.key)) { e.preventDefault(); listOpen(sel, key); }
    });
    sel.after(key);
    sync();
    // The page gave the list the keyboard before it was dressed: it goes to what is seen.
    if (document.activeElement === sel) key.focus({ preventScroll: true });
  }
  // A value set by the page itself fires no event of its own: every value is read again after any change.
  const resync = () => { for (const sel of ui.querySelectorAll('select.is-kit')) kept.get(sel)?.(); };
  document.addEventListener('change', () => requestAnimationFrame(resync), true);
  document.addEventListener('click', () => requestAnimationFrame(resync), true);

  // ── sliders: the lit part of the track ──
  const filled = (el) => {
    const min = Number(el.min) || 0, max = el.max === '' ? 100 : Number(el.max);
    el.style.setProperty('--p', String(max > min ? Math.round(1000 * (Number(el.value) - min) / (max - min)) / 10 : 0));
  };
  document.addEventListener('input', (e) => { if (e.target.type === 'range') filled(e.target); }, true);

  // ── too many words for the bar: closer together first, and smaller if that is not enough ──
  function places() {
    const el = ui.querySelector('.places'), room = el?.parentNode;
    if (!el) return;
    el.classList.remove('is-tight', 'is-tighter');
    if (el.scrollWidth > room.clientWidth + 1) el.classList.add('is-tight');
    if (el.scrollWidth > room.clientWidth + 1) el.classList.add('is-tighter');
  }
  addEventListener('resize', places);
  document.fonts.ready.then(places);

  // ── whatever is drawn, by any page: its lists and sliders take the window's own form ──
  function dress(node) {
    if (node.nodeType !== 1) return;
    if (node.matches('select')) listFor(node); else for (const sel of node.querySelectorAll('select')) listFor(sel);
    if (node.matches('input[type=range]')) filled(node); else for (const el of node.querySelectorAll('input[type=range]')) filled(el);
    if (node.matches('.places')) places();
  }
  new MutationObserver((all) => {
    if (list && !list.key.isConnected) listClose(false);
    for (const m of all) for (const node of m.addedNodes) dress(node);
    under();
  }).observe(ui, { childList: true, subtree: true, attributes: true, attributeFilter: ['hidden'] });
  dress(ui);

  // ── the keyboard in the bar and in a part's places: the arrows go from one to the next; Enter opens it ──
  document.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const place = e.target.closest?.('.g-tabs button,.places button');
    if (!place) return;
    const all = [...place.parentNode.querySelectorAll('button')], down = place.closest('.g-tabs'), back = !down && root.dir === 'rtl';
    const by = { [down ? 'ArrowDown' : back ? 'ArrowLeft' : 'ArrowRight']: 1, [down ? 'ArrowUp' : back ? 'ArrowRight' : 'ArrowLeft']: -1 }[e.key];
    const to = by ? all[(all.indexOf(place) + by + all.length) % all.length] : e.key === 'Home' ? all[0] : e.key === 'End' ? all[all.length - 1] : null;
    if (!to) return;
    e.preventDefault();
    e.stopPropagation();
    to.focus();
  }, true);

  window.SuspectStage = Object.freeze({
    /** The page in sight. `open`: the game itself is running, and nothing moves under it. */
    page(page, open) {
      if (page !== pageNow) { pageNow = page; listClose(false); tipHide(); }
      game = !!open;
      rest();
    },
    /** The launcher's settings, when they are read or change. */
    apply(boot) { calm = !!boot?.config?.reduced_motion; update(); },
    /** The program's word on the window: in sight or minimized. */
    windowState(w) {
      clearTimeout(settle);
      // Restored, the state bounces for an instant: the last word is the good one.
      settle = setTimeout(() => { visible = w?.visible !== false && document.visibilityState === 'visible'; rest(); }, w?.visible === false ? 0 : 200);
    },
    /** For tests and measures. */
    info: () => ({ scale: s, page: pageNow, game, visible, still: still() }),
  });
})();
