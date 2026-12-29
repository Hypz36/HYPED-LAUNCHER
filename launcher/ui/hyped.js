// SPDX-License-Identifier: GPL-3.0-or-later
// HYPED MODE, a tab of Performance and a line of the first page: how far the engine in use is taken for more frames.
// What each level changes, and the way back, are the program's (`hyped.rs`); this page only says and asks.
const HYPED = { view: null };

/** The mode as the program has it; null without an engine it could be of. */
async function hypedLook() {
  HYPED.view = nativeOn() || (S.boot?.chosen && toml()) ? await call('hyped_look').catch(() => null) : null;
  return HYPED.view;
}

async function hypedSet(level) {
  const got = await attempt('hyped_set', { level });
  if (got) {
    HYPED.view = got;
    // The options' pages read the file again.
    S.view = null;
    toast(say('saved'));
  }
  await draw();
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

PAGES_TOOLS.hyped = async () => {
  const v = await hypedLook();
  if (!v) return [head('hyped'), h('div', { class: 'stack' }, panel(null, null, h('p', { class: 'note', style: 'margin-bottom:12px' }, say('opt_no_engine')), btn(say('go_versions'), () => go('versions'), 'primary')))];
  const off = v.running || gameBusy();
  const about = (level) => say(level === 'max' && v.engine === 'native' ? 'hy_max_native_d' : `hy_${level}_d`);
  return [head('hyped'), h('div', { class: 'stack hy-page' },
    h('div', { class: 'hy-levels', role: 'radiogroup', 'aria-label': say('nav_hyped') }, v.levels.map((level) => h('button', {
      type: 'button', class: 'hy-level', role: 'radio', 'data-level': level, 'data-focus': `hyped-${level}`, 'aria-checked': String(v.level === level), disabled: off,
      onclick: () => v.level !== level && hypedSet(level),
    }, h('b', null, say(`hy_${level}`)), h('span', null, about(level))))),
    h('p', { class: 'note' }, v.running ? say('e_running') : say('hy_back')),
    v.level !== 'off' && v.touched > 0 && h('p', { class: 'note hy-touched' }, say('hy_touched', num(v.touched))),
    panel(null, null, optionRow(say('o_frame_generation'), say('hy_frames_d'), h('input', { type: 'checkbox', class: 'switch', checked: v.frames !== 'off', disabled: off, 'data-focus': 'hyped-frames', onchange: (e) => hypedFrames(e.target.checked) })),
      v.switches.length > 0 && optionRow(say('hy_test'), say('hy_test_d'), btn(say('hy_test_go'), hypedTest, '', { 'data-focus': 'hyped-test' }))),
    v.switches.length > 0 && h('details', { class: 'hy-what' }, h('summary', null, say('hy_what')), h('ul', null, v.switches.map((name) => h('li', { class: 'path' }, `${name}=1`)))))];
};

/** One line of the first page: the mode in force, and the way to it. */
function hypedKey() {
  const v = HYPED.view;
  if (!v) return null;
  return h('button', { type: 'button', class: `vs-hyped${v.level === 'off' ? '' : ' is-on'}`, 'data-focus': 'home-hyped', title: say('hyped_sub'), onclick: () => go('hyped') },
    icon('hyped'), h('span', null, say('nav_hyped')), h('b', null, say(`hy_${v.level}`)));
}
