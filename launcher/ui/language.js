// SPDX-License-Identifier: GPL-3.0-or-later
// The window's words in the player's language, and no other. English and Spanish are in i18n.js; each of the rest is a
// file of its own in lang/, read when it is chosen. (All eleven at every start were 1.5 MB of script.)
'use strict';
window.SUSPECT_LOCALES = {};
window.NATIVE_WORDS = {};

const languageFiles = new Map();
/** Adds a script of lang/ to the page, once. False when it could not be read: the words stay in English. */
function languageFile(name) {
  let file = languageFiles.get(name);
  if (!file) {
    file = new Promise((done) => {
      const script = document.createElement('script');
      script.src = `lang/${name}.js`;
      script.onload = () => done(true);
      script.onerror = () => { languageFiles.delete(name); done(false); };
      document.head.append(script);
    });
    languageFiles.set(name, file);
  }
  return file;
}
/** Kept once all that is said in that language is there: the window's words and those of SUSPECT NATIVE's options. */
const needLanguage = (code) => Promise.all([
  // (Boost's own words, which come for every language at once, are no sign of the file.)
  code !== 'en' && code !== 'es' && !window.SUSPECT_LOCALES[code]?.nav_play && languageFile(code),
  !window.NATIVE_WORDS[code] && languageFile(`native-${code}`),
]);
