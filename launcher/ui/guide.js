// SPDX-License-Identifier: GPL-3.0-or-later
// The way to the first game, for who opens the launcher for the first time: what is needed, where the game is, an engine,
// and what the first start is like. Four steps over the first page; each one does its part there and says when it is done.
// It comes by itself while something is missing, until it is finished or skipped, and is on the first page ever after.
'use strict';

/** The step in sight, 0 without the guide. */
const GUIDE = { step: 0, asked: false };
const GUIDE_STEPS = 4;

const engineThere = () => (S.engines ? Object.keys(ENGINES).some((k) => !engineBar(k)) : !!S.boot.chosen);
/** Whether a step has nothing left to do. The first and the last are to be read. */
const guideDone = (n) => (n === 2 ? S.boot.game_ok : n === 3 ? engineThere() : n < GUIDE.step);

/** At the start, once: only who lacks the game's folder or an engine is taken through it. */
function guideOffer() {
  if (GUIDE.asked) return;
  GUIDE.asked = true;
  if (!cfg().guide_seen && !working() && !(S.boot.game_ok && engineThere())) GUIDE.step = 1;
}
async function guideOpen() {
  GUIDE.step = 1;
  await (S.page === 'play' ? draw() : go('play'));
  $('guide-title')?.focus({ preventScroll: true });
}
async function guideEnd() {
  GUIDE.step = 0;
  if (!cfg().guide_seen) await save((c) => { c.guide_seen = true; });
  await draw();
}
async function guideTo(n) {
  GUIDE.step = Math.min(GUIDE_STEPS, Math.max(1, n));
  await draw();
  $('guide-title')?.focus({ preventScroll: true });
}

/** The folder of the game, dropped on the window while its step is in sight. True when it was for the guide. */
async function guideDropped(paths) {
  if (S.page !== 'play' || GUIDE.step !== 2) return false;
  await setGame(paths[0]);
  return true;
}

/** An engine, got and put in use from here. */
async function guideGet(which) {
  if (which === 'native') await nativeUpdate(); else await getEngine();
  if (!engineBar(which) && S.engines && S.engines.active !== which) await pickEngine(which);
}
function guideEngine(which) {
  const bar = S.engines ? engineBar(which) : S.boot.chosen ? '' : 'no_engine';
  const inUse = S.engines ? S.engines.active === which : true;
  const got = !bar;
  const canGet = bar === 'no_engine' && (which === 'classic' || !!nativeOffer());
  const action = got ? (inUse ? h('span', { class: 'tag on' }, say('v_in_use')) : btn(say('v_use'), () => pickEngine(which), '', { disabled: releaseBusy() || gameBusy() }))
    : canGet && btn(say('v_install'), () => guideGet(which), 'primary', { disabled: releaseBusy() || gameBusy(), 'data-focus': `guide-${which}` });
  return optionRow(ENGINES[which], [say(`gd_${which}`), !got && !canGet && h('span', { class: 'warn-t gd-why' }, whyText(bar))], action || h('span', { class: 'tag' }, say(bar === 'no_engine' ? 'v_not_installed' : 'eng_no')));
}

const GUIDE_PAGES = {
  1: () => {
    const said = (code) => { const c = S.checks.find((x) => x.code === code); return c && checkLine(c); };
    const line = (text) => h('li', { class: 'info-c' }, icon('info'), h('span', null, text));
    const card = said('gpu') || S.checks.filter((c) => NATIVE_CARD.includes(c.code)).map(checkLine)[0];
    return [h('ul', { class: 'checks gd-list' }, line(say('gd_need_game')), card, said('disk'), line(say('gd_need_net')), line(say('gd_need_time')))];
  },
  2: () => [
    h('p', null, say('gd_game')),
    h('div', { class: 'gd-folder', 'aria-hidden': 'true', dir: 'ltr' }, h('span', null, say('gd_game_yours')), h('b', null, 'game_scarlett_master.exe'), h('i', null, '…')),
    S.boot.game_ok ? h('ul', { class: 'checks gd-list' }, h('li', { class: 'ok-c' }, icon('ok'), h('span', null, say('c_folder_ok'), h('bdi', { class: 'path gd-path', dir: 'ltr' }, cfg().game_dir)))) : null,
    h('div', { class: 'row-flex' }, btn(say('choose_game'), chooseGame, S.boot.game_ok ? '' : 'primary', { 'data-focus': 'guide-game' }), h('span', { class: 'note' }, say('gd_game_drop'))),
    h('p', { class: 'note' }, say('gd_game_note'))],
  3: () => {
    const nvidia = !S.engines || ['', 'no_engine'].includes(engineBar('classic'));
    const order = !S.engines ? ['classic'] : nvidia ? ['classic', 'native'] : ['native', 'classic'];
    return [h('p', null, say('gd_engine')), h('div', { class: 'gd-engines' }, order.map(guideEngine)), S.down && downPanel(), S.updateError && !S.down && h('p', { class: 'warn-t' }, errorText(S.updateError))];
  },
  4: () => {
    const missing = [!S.boot.game_ok && [2, say('c_folder')], !engineThere() && [3, whyText('no_engine')]].filter(Boolean);
    return [h('ul', { class: 'checks gd-list' }, missing.map(([n, text]) => h('li', { class: 'warn-c' }, icon('warn'), h('span', null, text, ' ', btn(say(`gd_s${n}`), () => guideTo(n), 'quiet')))),
      [HYPED.view?.small ? ['hy_low_hint', 'hyped'] : ['gd_first_mode', 'hyped'], ['gd_first_wait', 'info'], ['gd_first_menu', 'info']].map(([k, drawing]) => h('li', { class: 'info-c' }, icon(drawing), h('span', null, say(k)))))];
  },
};

/** The guide itself, over the first page. */
function guidePanel() {
  const n = GUIDE.step;
  if (!n || working()) return null;
  const last = n === GUIDE_STEPS;
  return h('section', { class: 'guide', id: 'guide', 'aria-labelledby': 'guide-title' },
    h('div', { class: 'gd-side' }, h('h2', null, say('gd_title')),
      h('ol', null, Array.from({ length: GUIDE_STEPS }, (_, i) => i + 1).map((k) => h('li', null, h('button', { type: 'button', 'data-step': String(k), 'data-focus': `guide-step-${k}`, 'aria-current': k === n ? 'step' : null, onclick: () => guideTo(k) },
        h('b', null, num(k)), h('span', null, say(`gd_s${k}`)), guideDone(k) && icon('ok')))))),
    h('div', { class: 'gd-main' }, h('div', { class: 'gd-page' }, h('h3', { id: 'guide-title', tabindex: '-1' }, say(`gd_s${n}`)), GUIDE_PAGES[n]()),
      h('div', { class: 'gd-foot' }, !last && btn(say('gd_skip'), guideEnd, 'quiet', { 'data-focus': 'guide-skip' }), h('span', { class: 'gap' }), n > 1 && btn(say('gd_back'), () => guideTo(n - 1), '', { 'data-focus': 'guide-back' }),
        last ? btn(say('gd_done'), guideEnd, 'primary', { 'data-focus': 'guide-next' }) : btn(say('gd_next'), () => guideTo(n + 1), guideDone(n) || n === 1 ? 'primary' : '', { 'data-focus': 'guide-next' }))));
}
