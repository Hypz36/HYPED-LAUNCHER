// Decorative only: the mark is on screen while the launcher loads, and the launcher's own intro follows in its window.
// The native window has no title bar and grants no commands to this page: the title is the signal.
requestAnimationFrame(() => requestAnimationFrame(() => { document.title = 'HYPED-ready'; }));
setTimeout(() => { document.title = 'HYPED-ready'; }, 400);
