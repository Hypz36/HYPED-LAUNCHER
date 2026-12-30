// SPDX-License-Identifier: GPL-3.0-or-later
// HYPED MODE, the keys of the first page and a page of Performance: how far the engine in use is taken for more frames.
// What each level changes, and the way back, are the program's (`hyped.rs`); this page only says and asks.
const HYPED = { view: null };

/** The mode as the program has it; null without an engine it could be of. */
async function hypedLook() {
  HYPED.view = nativeOn() || (S.boot?.chosen && toml()) ? await call('hyped_look').catch(() => null) : null;
  hypedHeat();
  return HYPED.view;
}

/** The whole window takes the colour of the level in force (base.css). */
function hypedHeat() {
  document.documentElement.dataset.heat = HYPED.view?.level || 'off';
}

/** `lighter` is the level for 4 GB with its second step. */
async function hypedSet(level) {
  const got = await attempt('hyped_set', { level });
  if (!got) return draw();
  HYPED.view = got;
  // The options' pages read the file again.
  S.view = null;
  hypedHeat();
  // On the first page only the keys are drawn again: the word is the same one, and is seen to stretch.
  if (S.page === 'play' && $('heat')) $('heat').replaceChildren(...hypedKeys());
  else await draw();
  document.querySelector(`[data-focus="hyped-${level}"]`)?.focus({ preventScroll: true });
}

/** Frame generation, the same option as on NVIDIA's page: on is twice the frames, which every card that has it can do. */
async function hypedFrames(on) {
  const value = on ? '2x' : 'off';
  const done = nativeOn() ? await attempt('native_options_change', { changes: [{ key: 'frame_generation', value }] })
    : await attempt('settings_change', { changes: [{ id: 'graphics.fg_multiplier', value }] });
  if (done) S.view = null;
  await hypedLook();
  await draw();
}

/** Four runs in the order that cancels a card getting warmer: each side has every switch, off or on, so that what is
 *  chosen above does not count. */
async function hypedTest() {
  const side = (value) => Object.fromEntries(HYPED.view.switches.map((name) => [name, value]));
  const plan = { name: say('hy_test_name'), route: '', variants: [{ name: 'A', set: side(''), engine: '' }, { name: 'B', set: side('1'), engine: '' }], order: 'abba', cache: 'warm', skip_s: 60, length_s: 180 };
  if ((await attempt('bench_new', { plan, rounds: 1 })) !== undefined) await go('bench');
}

/** What a level does, in the words of the engine in use. */
const hypedAbout = (v, level) => `${say(level === 'max' && v.engine === 'native' ? 'hy_max_native_d' : `hy_${level}_d`)}${level === 'low' && !v.small ? ` ${say('hy_low_held')}` : ''}`;

/** The level for 4 GB: whether the last game stayed within the card, its second step, and what helps beside the options. */
function hypedLow(v, off) {
  if (v.level !== 'low') return null;
  // Only Classic's games leave their figures here, and only one played since says anything of this.
  const last = v.engine === 'classic' && S.latestSession?.id > v.since ? S.latestSession : null, m = last?.summary;
  const pct = m?.vram_budget_mb ? Math.round((100 * m.vram_peak_mb) / m.vram_budget_mb) : 0;
  const given = (v.engine === 'native' && S.boot.pc?.native_card || S.boot.pc?.card)?.budget_mb;
  return h('div', { class: 'hy-low' },
    pct > 0 && h('div', { class: 'm-memory' }, h('div', { class: 'spread note num' }, h('span', null, `${say('last_session')}: ${say('d_memory', num(m.vram_peak_mb), num(m.vram_budget_mb), pct)}`), stateText({ ok: 'ok', tight: 'warn', over: 'bad' }[last.vram_state] || '', say(`mem_${last.vram_state}`))), h('div', { class: `meter ${last.vram_state}` }, h('i', { style: `width:${Math.min(100, pct)}%` }))),
    optionRow(say('hy_low_more'), say('hy_low_more_d'), h('input', { type: 'checkbox', class: 'switch', checked: v.lighter, disabled: off, 'data-focus': 'hyped-lighter', onchange: (e) => hypedSet(e.target.checked ? 'lighter' : 'low') })),
    v.small && [h('h3', null, say('hy_low_tips')), h('ul', { class: 'hy-tips' }, given > 0 && h('li', null, say('hy_low_t1', gb(given))), h('li', null, say('hy_low_t2')), h('li', null, say('hy_low_t3')))]);
}

/** What the level in force changed on this PC, option by option, with the word before: Max FPS is not the same on every PC. */
function hypedChosen(v) {
  const native = v.engine === 'native', word = (id, w) => (native ? nativeWord(id, w) || say('opt_games') : wordOf(optionById(id) || { id }, w));
  return v.chosen?.length > 0 && h('details', { class: 'hy-what', open: true }, h('summary', null, say('hy_chosen')), h('dl', { class: 'hy-chosen' },
    v.chosen.map(([id, was, now]) => h('div', null, h('dt', null, native ? nativeOption(id)[0] : nameOf(id)), h('dd', null, h('s', null, word(id, was)), h('b', null, word(id, now)))))));
}

PAGES_TOOLS.hyped = async () => {
  const v = await hypedLook();
  if (v?.engine === 'classic' && v.chosen?.length) await loadView();
  if (!v) return [head('hyped'), h('div', { class: 'stack' }, panel(null, null, h('p', { class: 'note', style: 'margin-bottom:12px' }, say('opt_no_engine')), btn(say('go_versions'), () => go('versions'), 'primary')))];
  const off = v.running || gameBusy();
  return [head('hyped'), h('div', { class: 'stack hy-page' },
    h('div', { class: 'hy-levels', role: 'radiogroup', 'aria-label': say('nav_hyped') }, v.levels.map((level) => h('button', {
      type: 'button', class: 'hy-level', role: 'radio', 'data-level': level, 'data-focus': `hyped-${level}`, 'aria-checked': String(v.level === level), disabled: off,
      onclick: () => v.level !== level && hypedSet(level),
    }, h('b', null, say(`hy_${level}`)), h('span', null, hypedAbout(v, level))))),
    h('p', { class: 'note' }, v.running ? say('e_running') : say('hy_back')),
    v.level !== 'off' && v.touched > 0 && h('p', { class: 'note hy-touched' }, say('hy_touched', num(v.touched))),
    hypedLow(v, off),
    hypedChosen(v),
    panel(null, null, optionRow(say('o_frame_generation'), say(v.level === 'low' ? 'hy_low_frames' : 'hy_frames_d'), h('input', { type: 'checkbox', class: 'switch', checked: v.frames !== 'off', disabled: off, 'data-focus': 'hyped-frames', onchange: (e) => hypedFrames(e.target.checked) })),
      v.switches.length > 0 && optionRow(say('hy_test'), say('hy_test_d'), btn(say('hy_test_go'), hypedTest, '', { 'data-focus': 'hyped-test' }))),
    v.switches.length > 0 && h('details', { class: 'hy-what' }, h('summary', null, say('hy_what')), h('ul', null, v.switches.map((name) => h('li', { class: 'path' }, `${name}=1`)))))];
};

/** The levels on the first page, and what the one in force does. */
function hypedKeys() {
  const v = HYPED.view;
  // Without an engine there is nothing to heat: what comes first is said in its place.
  if (!v) return [h('p', { class: 'heat-first' }, playText())];
  const off = v.running || gameBusy();
  return [h('h2', null, say('nav_hyped')),
    h('div', { class: 'heat', role: 'radiogroup', 'aria-label': say('nav_hyped') }, v.levels.map((level) => h('button', {
      type: 'button', role: 'radio', 'data-level': level, 'data-focus': `hyped-${level}`, 'aria-checked': String(v.level === level), disabled: off,
      onclick: () => v.level !== level && hypedSet(level),
    }, h('span', null, say(`hy_${level}`))))),
    h('p', { class: 'heat-about' }, v.small && v.level !== 'low' ? say('hy_low_hint') : `${hypedAbout(v, v.level)} ${say('hy_back')}`)];
}
