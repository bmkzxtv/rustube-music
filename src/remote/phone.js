'use strict';
// The phone page. Text from YouTube only ever goes into textContent.

const $ = (id) => document.getElementById(id);
const SHAPES = {
  home: 'M12 3 3 10.5V21h6.5v-6.5h5V21H21V10.5z',
  explore: 'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm4.8 5.2-2.9 6.7-6.7 2.9 2.9-6.7zM12 10.8a1.2 1.2 0 1 0 0 2.4 1.2 1.2 0 0 0 0-2.4z',
  library: 'M4 5h2v14H4zM8 3h13v14H8zm8.2 2.6v5.1a2.2 2.2 0 1 0 1.4 2V7.8H20V5.6zM8 19h11v2H8z',
  search: 'M10.5 3a7.5 7.5 0 1 0 4.55 13.46l4.74 4.75 1.42-1.42-4.75-4.74A7.5 7.5 0 0 0 10.5 3zm0 2a5.5 5.5 0 1 1 0 11 5.5 5.5 0 0 1 0-11z',
  back: 'M20 11H7.8l5.6-5.6L12 4l-8 8 8 8 1.4-1.4L7.8 13H20z',
  down: 'M7.4 8.6 12 13.2l4.6-4.6L18 10l-6 6-6-6z',
  dots: 'M12 8a2 2 0 1 0 0-4 2 2 0 0 0 0 4zm0 2a2 2 0 1 0 0 4 2 2 0 0 0 0-4zm0 6a2 2 0 1 0 0 4 2 2 0 0 0 0-4z',
  close: 'M18.3 5.7 12 12l6.3 6.3-1.4 1.4L10.6 13.4 4.3 19.7l-1.4-1.4L9.2 12 2.9 5.7l1.4-1.4 6.3 6.3 6.3-6.3z',
  play: 'M7 4.5v15L20 12z',
  pause: 'M6.5 5h4v14h-4zM13.5 5h4v14h-4z',
  previous: 'M19 5v14L8.5 12zM4.5 5H7v14H4.5z',
  nextsong: 'M5 5v14l10.5-7zM17 5h2.5v14H17z',
  like: 'M2.5 10H6v11H2.5zM21.5 11.2c0-1.2-.95-2.2-2.15-2.2h-5.1l.95-4.1c.25-1.2-.5-2.4-1.75-2.4L8 9.2V21h9.3c.9 0 1.7-.6 2-1.45l2.05-6.6c.1-.3.15-1.4.15-1.75z',
  dislike: 'M21.5 14H18V3h3.5zM2.5 12.8c0 1.2.95 2.2 2.15 2.2h5.1l-.95 4.1c-.25 1.2.5 2.4 1.75 2.4L16 14.8V3H6.7c-.9 0-1.7.6-2 1.45l-2.05 6.6c-.1.3-.15 1.4-.15 1.75z',
  shuffle: 'M16.5 3.5 21 8l-4.5 4.5V9.2h-1.7l-2.3 3-1.5-2L13.8 6.8h2.7zM3 6.8h5l7 9h1.5v-3.3L21 17l-4.5 4.5v-3.3h-2.7l-7-9H3zM3 15.8h3.7l2.3-3 1.5 2-2.6 3.4H3z',
  repeat: 'M7 7h10v3l4.5-4L17 2v3H5v6h2zm10 10H7v-3l-4.5 4L7 22v-3h12v-6h-2z',
  quiet: 'M4 9v6h4l5 5V4L8 9z',
  loud: 'M3 9v6h4l5 5V4L7 9zM15 8.5v7a4 4 0 0 0 0-7zM15 4.2v2.1a6 6 0 0 1 0 11.4v2.1a8 8 0 0 0 0-15.6z',
  radio: 'M12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5zM7.8 7.8 6.3 6.3a8 8 0 0 0 0 11.4l1.5-1.5a6 6 0 0 1 0-8.4zm8.4 0a6 6 0 0 1 0 8.4l1.5 1.5a8 8 0 0 0 0-11.4z',
  next: 'M3 6h12v2H3zm0 5h12v2H3zm0 5h8v2H3zm14-3 5 3.5-5 3.5z',
  last: 'M3 6h12v2H3zm0 5h12v2H3zm0 5h8v2H3zm14-3h2v3h3v2h-3v3h-2v-3h-3v-2h3z',
  album: 'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 14.5a4.5 4.5 0 1 1 0-9 4.5 4.5 0 0 1 0 9zm0-5.7a1.2 1.2 0 1 0 0 2.4 1.2 1.2 0 0 0 0-2.4z',
  moon: 'M20.5 14.2A8.5 8.5 0 0 1 9.8 3.5a8.5 8.5 0 1 0 10.7 10.7z',
  sliders: 'M4 6h9v2H4zM17 6h3v2h-3zM13.5 4H16v6h-2.5zM4 16h3v2H4zM11 16h9v2h-9zM7.5 14H10v6H7.5zM4 11h16v2H4z',
  check: 'M9.2 18.4 3.4 12.6 5 11l4.2 4.2L19 5.4 20.6 7z',
  artist: 'M12 12a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9zm0 2c-4 0-8.5 2-8.5 5v2h17v-2c0-3-4.5-5-8.5-5z',
};
const icon = (name) => {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('aria-hidden', 'true');
  const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  path.setAttribute('d', SHAPES[name] || '');
  svg.append(path);
  return svg;
};
const el = (tag, props = {}, ...children) => {
  const element = Object.assign(document.createElement(tag), props);
  element.append(...children.filter((c) => c !== null && c !== undefined && c !== false));
  return element;
};
// Titles can be Arabic or English. Each keeps its own reading direction.
const label = (tag, text, className = '') => el(tag, { textContent: text, dir: 'auto', className });
// "حسين الجسمي • 293M plays": each part on its own, or the number ends up
// inside the name.
const parts = (text) => {
  const all = text.split(' • ');
  if (all.length < 2) return [text];
  return all.flatMap((part, i) => (i ? [' • ', el('bdi', { textContent: part })] : [el('bdi', { textContent: part })]));
};
const details = (tag, text, className = '') => el(tag, { dir: text.includes(' • ') ? 'ltr' : 'auto', className }, ...parts(text));
const buzz = () => navigator.vibrate && navigator.vibrate(10);
const wait = (ms) => new Promise((done) => setTimeout(done, ms));

for (const [id, name] of Object.entries({
  'mini-play': 'play', 'mini-next': 'nextsong', 'player-close': 'down', 'player-menu': 'dots', dislike: 'dislike', like: 'like',
  shuffle: 'shuffle', previous: 'previous', play: 'play', next: 'nextsong', repeat: 'repeat', quiet: 'quiet', loud: 'loud',
})) $(id).append(icon(name));
for (const id of ['title', 'artist', 'mini-title', 'mini-artist']) $(id).dir = 'auto';

/* ----------------------------------------------------------------- motion */

// Things only slide, scale and fade: phones draw that smoothly. Nothing moves
// for people who asked their phone for less motion, or while nobody looks.
const calm = matchMedia('(prefers-reduced-motion: reduce)');
const OUT = 'cubic-bezier(.2, .85, .25, 1)';
let atOnce = false; // the browser has already animated this step itself
// Answers true at the end, or false if something else came in between.
const animate = async (element, frames, ms, easing = OUT, fill = 'none') => {
  stop(element);
  if (calm.matches || atOnce || document.hidden || !element.animate) return true;
  const motion = element.motion = element.animate(frames, { duration: ms, easing, fill });
  return motion.finished.then(() => true, () => false);
};
// For things that go away. They stay at the end until somebody hides them.
const leave = (element, frames, ms, easing = 'cubic-bezier(.4, 0, .8, .5)') => animate(element, frames, ms, easing, 'forwards');
const stop = (element) => {
  if (element.motion) element.motion.cancel();
  element.motion = null;
};
const shiftOf = (element) => new DOMMatrixReadOnly(getComputedStyle(element).transform);
const across = (x) => ({ transform: `translateX(${x}${typeof x === 'number' ? 'px' : ''})` });
const down = (y) => ({ transform: `translateY(${y}${typeof y === 'number' ? 'px' : ''})` });
const REST = { transform: 'none' };
const pop = (element) => animate(element, [{ transform: 'scale(.8)' }, { transform: 'scale(1.18)', offset: 0.45 }, REST], 340, 'ease-out');

// A title that is too long moves once to its end and back.
const sweep = async (box) => {
  const text = box.firstElementChild, extra = box.scrollWidth - box.clientWidth;
  if (!text || extra < 4 || calm.matches) return;
  const there = across(getComputedStyle(box).direction === 'rtl' ? extra : -extra);
  box.classList.add('moving');
  await animate(text, [
    { ...REST, easing: 'ease-in-out' }, { ...there, offset: 0.42, easing: 'linear' },
    { ...there, offset: 0.6, easing: 'ease-in-out' }, REST,
  ], 2400 + extra * 30, 'linear');
  if (box.firstElementChild === text) box.classList.remove('moving');
};
// Goes to a place in a list as one long, soft movement. The list itself jumps
// there, and what is in it slides the rest of the way.
const glide = (scroller, content, top) => {
  const before = scroller.scrollTop - shiftOf(content).m42;
  stop(content);
  scroller.scrollTop = top;
  const far = scroller.clientHeight * 0.7;
  const moved = Math.max(-far, Math.min(far, scroller.scrollTop - before));
  if (Math.abs(moved) > 1) animate(content, [down(moved), REST], 620);
};
// Without this an iPhone does not show that a button is pressed.
document.addEventListener('touchstart', () => {}, { passive: true });

/* ------------------------------------------------------------- connection */

// The key came with the QR code, after the #. It is kept for next time.
let key = location.hash.slice(1);
try {
  if (key) localStorage.setItem('key', key);
  else key = localStorage.getItem('key') || '';
} catch { /* private browsing: the address still has it */ }

// When phone control was turned off and on, the browser may still use a
// connection that nobody answers any more. So every question has a time limit.
const request = (path, body, seconds) => {
  const stop = new AbortController();
  const limit = setTimeout(() => stop.abort(), seconds * 1000);
  return fetch(path, { method: 'POST', headers: { 'X-Rustube-Key': key }, body: JSON.stringify(body), signal: stop.signal }).finally(() => clearTimeout(limit));
};
// While the phone sleeps its connection can die, and then a tap goes nowhere. So
// it is sent again. Its number tells the PC that it is the same tap.
let playTap = null;
const send = async (wish) => {
  const tap = { ...wish, n: Math.floor(Math.random() * 2 ** 50) };
  if (wish.do === 'playing') playTap = tap;
  for (const seconds of [2, 3, 5]) {
    try {
      return (await request('/api/do', tap, seconds)).ok;
    } catch {
      if (wish.do === 'playing' && playTap !== tap) return true; // changed their mind
      await wait(250);
    }
  }
  toast('Your PC did not answer');
  lookAgain();
  return false;
};
// Shows how things really are, not what a tap should have done.
const lookAgain = () => {
  version = 0;
  if (polling) polling.abort();
};
const askPc = async (question) => {
  const answer = await request('/api/ask', question, 22);
  if (!answer.ok) throw new Error(String(answer.status));
  return answer.json();
};

const notice = (title, text = '') => {
  $('notice').hidden = !title;
  $('notice-title').textContent = title || '';
  $('notice-text').textContent = text;
};
let toastTimer = 0;
const toast = (text) => {
  $('toast').textContent = text;
  $('toast').classList.add('on');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => $('toast').classList.remove('on'), 2200);
};

/* ----------------------------------------------------- where the person is */

// The phone's own back button and gesture work: each page, the open player and
// the open menu are steps in the browser's history.
const ROOTS = [
  { id: 'home', name: 'Home', icon: 'home', ask: { kind: 'page', id: 'FEmusic_home' } },
  { id: 'explore', name: 'Explore', icon: 'explore', ask: { kind: 'page', id: 'FEmusic_explore' } },
  { id: 'library', name: 'Library', icon: 'library', ask: { kind: 'page', id: 'FEmusic_library_landing' } },
];
const views = new Map();
let count = 0;
let here = { view: 'home', root: 'home', player: false, menu: false };
let arrived = null;

const goTo = (change) => {
  here = { ...here, player: false, menu: false, ...change, depth: (here.depth || 0) + 1 };
  history.pushState(here, '');
  showPlace('forward');
};
// Two taps in a row still go back only one step.
let returning = null;
const goBack = () => {
  returning = returning || new Promise((done) => {
    const finish = arrived = () => { arrived = null; returning = null; done(); };
    history.back();
    setTimeout(() => { if (arrived === finish) finish(); }, 1000); // there was nowhere to go
  });
  return returning;
};
window.addEventListener('popstate', (event) => {
  const depth = here.depth || 0;
  here = event.state || { view: 'home', root: 'home', player: false, menu: false };
  atOnce = Boolean(event.hasUAVisualTransition);
  showPlace((here.depth || 0) > depth ? 'forward' : 'back');
  atOnce = false;
  if (arrived) arrived();
});

let shown = null; // the page on show
const slidePages = async (from, to, way) => {
  from.inert = true;
  const forward = way === 'forward';
  const [top, below] = forward ? [to, from] : [from, to];
  if (way === 'fade') {
    from.style.zIndex = '';
    to.style.zIndex = '1';
    await animate(to, [{ opacity: 0 }, { opacity: 1 }], 170, 'ease');
  } else {
    top.style.zIndex = '1';
    below.style.zIndex = '';
    const far = { ...across('-28%'), opacity: 0.45 }, near = { ...REST, opacity: 1 };
    if (forward) leave(from, [near, far], 340, OUT);
    else leave(from, [REST, across('100%')], 300, OUT);
    await animate(to, forward ? [across('100%'), REST] : [far, near], forward ? 340 : 300);
  }
  if (shown.element === from) return; // back already
  stop(from);
  from.hidden = true;
};

const showPlace = (way = '') => {
  let view = views.get(here.view);
  if (!view) { // dropped long ago, or the page was reloaded
    const root = ROOTS.find((r) => r.id === here.view);
    if (here.view === 'search') view = makeSearch();
    else view = root ? makeRoot(root) : makePage(here.view, here.ask || ROOTS[0].ask, here.hint || {});
  }
  if (view !== shown) {
    const from = shown;
    shown = view;
    if (from) from.scroll = from.element.scrollTop;
    for (const other of views.values()) if (other !== view && other !== from) { stop(other.element); other.element.hidden = true; }
    const { element } = view;
    const wasHidden = element.hidden;
    stop(element);
    element.hidden = element.inert = false;
    if (wasHidden) element.scrollTop = view.scroll || 0;
    if (from) {
      const tab = (v) => ROOTS.some((r) => views.get(r.id) === v);
      const before = atOnce;
      if (playerOpen) atOnce = true; // the player covers it
      slidePages(from.element, element, tab(from) && tab(view) ? 'fade' : way || 'fade');
      atOnce = before; // the player and the sheet below may be part of the same step
    }
  }
  for (const button of $('tabs').children) {
    if (button.dataset.root === here.root) button.setAttribute('aria-current', 'page');
    else button.removeAttribute('aria-current');
  }
  setPlayer(here.player);
  if (!here.menu) setSheet(false);
  markNow();
};

const keep = (id, view) => {
  views.set(id, view);
  view.element.hidden = true;
  $('views').append(view.element);
  // Keep the newest pages. Older ones are asked for again when needed.
  const old = [...views.keys()].filter((k) => k !== id && k !== here.view && !ROOTS.some((r) => r.id === k) && k !== 'search');
  while (old.length > 20) { const k = old.shift(); views.get(k).element.remove(); views.delete(k); }
  return view;
};

for (const root of ROOTS) {
  const button = el('button', { onclick: () => {
    if (here.view !== root.id) return goTo({ view: root.id, root: root.id, ask: null });
    const { element, load } = views.get(root.id);
    if (element.scrollTop > 10) element.scrollTo({ top: 0, behavior: 'smooth' });
    else load();
  } }, icon(root.icon), root.name);
  button.dataset.root = root.id;
  $('tabs').append(button);
}

const openPage = async (open, hint = {}) => {
  if (here.menu) await goBack();
  if (here.player) await goBack();
  const ask = open.q ? { kind: 'search', q: open.q, params: open.params } : { kind: 'page', id: open.id, params: open.params || '' };
  const view = `page${count += 1}`;
  goTo({ view, ask, hint: { title: hint.title || '' } });
};

/* ------------------------------------------------------------------ items */

const play = async (music, item) => {
  buzz();
  if (item && music.v) {
    // Show it at once. The PC confirms a moment later.
    player = { ...player, title: item.title, artist: item.sub || '', art: item.art || '', id: music.v, position: 0, duration: 0, playing: true };
    base = performance.now();
    draw();
  } else if (item) toast(`Starting ${item.title}`);
  if (!await send({ do: 'play', ...music })) toast('Could not start it');
};
const choose = (item) => (item.play ? play(item.play, item) : item.open && openPage(item.open, item));

const thumb = (item, size = '') => {
  const box = el('span', { className: `thumb ${item.shape === 'round' ? 'circle' : ''} ${size}` });
  if (item.art) {
    const img = el('img', { alt: '', draggable: false, loading: 'lazy', decoding: 'async', referrerPolicy: 'no-referrer' });
    img.onerror = () => img.remove();
    img.src = item.art;
    box.append(img);
  }
  return box;
};
const mark = (item) => item.explicit && el('span', { className: 'mark', textContent: 'E', title: 'Explicit' });
const subtitle = (item, className) => {
  if (!item.sub && !item.explicit) return null;
  const small = details('small', item.sub || '', className);
  if (item.explicit) small.prepend(mark(item));
  return small;
};
const note = (element, item) => { if (item.play && item.play.v) element.dataset.song = item.play.v; return element; };

const makeCard = (item) => {
  const card = el('button', { className: `card ${{ wide: 'wide', round: 'circle' }[item.shape] || ''}`, onclick: () => choose(item) },
    thumb(item), label('b', item.title, 'two'), subtitle(item, 'two'));
  holdForMenu(card, item);
  return note(card, item);
};
const makeRow = (item) => {
  const go = el('button', { className: 'go', onclick: () => choose(item) },
    item.art ? thumb(item) : item.number && el('span', { className: 'number', textContent: item.number }),
    el('span', { className: 'text' }, label('b', item.title), subtitle(item, '')));
  if (item.length) go.append(el('small', { textContent: item.length }));
  const row = el('div', { className: 'row' }, go);
  if (hasMenu(item)) row.append(el('button', { className: 'round dots', ariaLabel: `More for ${item.title}`, onclick: () => openMenu(item) }, icon('dots')));
  holdForMenu(go, item);
  return note(row, item);
};
const makeTile = (item) => {
  const tile = label('button', item.title, 'tile one');
  if (item.color) tile.style.setProperty('--stripe', item.color);
  tile.onclick = () => choose(item);
  return tile;
};
const makeActions = (actions, item) => {
  const box = el('div', { className: 'actions' });
  for (const action of actions) box.append(el('button', { onclick: () => play(action.play, action.play.v ? null : item) }, icon(action.icon || 'play'), action.label));
  return box;
};

const makeSection = (section) => {
  const block = el('section', { className: 'block' });
  if (section.title) {
    const header = el('header', {}, el('span', { className: 'text' }, section.over && label('small', section.over), label('h2', section.title)));
    if (section.open) header.append(el('button', { className: 'all', textContent: 'More', onclick: () => openPage(section.open, section) }));
    block.append(header);
  }
  const make = { cards: makeCard, grid: makeCard, tiles: makeTile, tilerow: makeTile }[section.kind] || makeRow;
  if (section.kind === 'text') {
    block.append(label('p', section.text, 'prose'));
  } else if (section.kind === 'top') {
    const [first, ...rest] = section.items;
    block.append(el('div', { className: 'top' }, makeRow(first), section.actions.length > 0 && makeActions(section.actions, first), ...rest.map(makeRow)));
  } else {
    const box = el('div', { className: { cards: 'slide', columns: 'columns', grid: 'grid', tiles: 'tiles', tilerow: 'tilerow' }[section.kind] || 'list' });
    box.append(...section.items.map(make));
    if (section.kind === 'columns') box.style.gridTemplateRows = `repeat(${Math.min(4, section.items.length)}, auto)`;
    if (section.kind === 'tilerow') box.style.gridTemplateRows = `repeat(${Math.min(4, Math.ceil(section.items.length / 2))}, auto)`;
    block.append(box);
    if (section.kind === 'list' || section.kind === 'grid') block.box = box;
  }
  return block;
};

/* ------------------------------------------------------------------ pages */

const bones = () => {
  const block = el('div', { className: 'block' });
  const slide = el('div', { className: 'slide' });
  for (let i = 0; i < 4; i += 1) slide.append(el('div', { className: 'card' }, el('span', { className: 'thumb bone' })));
  block.append(slide);
  const rows = el('div', { className: 'list' });
  for (let i = 0; i < 6; i += 1) rows.append(el('div', { className: 'row' }, el('div', { className: 'go' }, el('span', { className: 'thumb bone' }), el('span', { className: 'text' }))));
  return [block, rows];
};
const failed = (retry, why) => el('div', { className: 'message' },
  el('p', { textContent: why === '409' ? 'Rustube Music is waiting for you to finish signing in on your PC.' : 'This page did not load. Rustube Music on your PC may still be starting, or signed out.' }),
  el('button', { textContent: 'Try again', onclick: retry }));

// Fills `body` with what `ask` finds, and with more when the end comes close.
const fill = async (body, ask, scroller, onPage) => {
  const turn = body.turn = {};
  body.replaceChildren(...bones());
  let page;
  try {
    page = await askPc(ask);
  } catch (error) {
    if (body.turn === turn) body.replaceChildren(failed(() => fill(body, ask, scroller, onPage), error.message));
    return;
  }
  if (body.turn !== turn) return;
  const parts = [];
  if (page.chips.length) {
    parts.push(el('div', { className: 'chips' }, ...page.chips.map((chip) => {
      const button = label('button', chip.label);
      button.setAttribute('aria-pressed', String(chip.on));
      button.onclick = () => fill(body, chip.open.q ? { kind: 'search', q: chip.open.q, params: chip.open.params } : { kind: 'page', id: chip.open.id, params: chip.open.params }, scroller, onPage);
      return button;
    })));
  }
  const { header } = page;
  if (header && (header.art || header.actions.length)) {
    const hero = el('div', { className: 'hero' }, header.art && thumb({ art: header.art, shape: header.round ? 'round' : 'square' }), label('h1', header.title));
    if (header.by) {
      const by = label('button', header.by, 'by one');
      if (header.byOpen) by.onclick = () => openPage(header.byOpen, { title: header.by });
      hero.append(by);
    }
    for (const text of [header.sub, header.more]) if (text) hero.append(details('p', text));
    // An own playlist has no play button in YouTube's answer, but its id is enough.
    const actions = header.actions.slice();
    if (!actions.length || !['play', 'shuffle'].includes(actions[0].icon)) {
      const id = String(ask.id || '').replace(/^VL/, '');
      if (/^VL/.test(ask.id || '')) actions.unshift({ icon: 'play', label: 'Play', play: { v: '', p: id } }, { icon: 'shuffle', label: 'Shuffle', play: { v: '', p: id, x: 'wAEB8gECKAE%3D' } });
    }
    if (actions.length) hero.append(makeActions(actions, { title: header.title }));
    parts.push(hero);
  }
  let last = null;
  const add = (sections) => sections.map((s) => { const block = makeSection(s); if (block.box) last = { ...s, box: block.box }; return block; });
  parts.push(...add(page.sections));
  if (!page.sections.length) parts.push(el('div', { className: 'message' }, el('p', { textContent: page.note || 'Nothing here yet.' })));
  body.replaceChildren(...parts);
  if (onPage) onPage(page);
  markNow();

  let token = page.next;
  if (!token) return;
  const end = el('div');
  end.style.height = '1px';
  body.append(end);
  let busy = false;
  const watcher = new IntersectionObserver(async (seen) => {
    if (!seen.some((s) => s.isIntersecting) || busy) return;
    if (body.turn !== turn || !end.isConnected) return watcher.disconnect();
    busy = true;
    try {
      const more = await askPc({ kind: 'more', token });
      if (body.turn !== turn) return;
      if (more.items.length && last) last.box.append(...more.items.map({ grid: makeCard }[last.kind] || makeRow));
      else if (more.items.length) end.before(...add([{ kind: 'list', title: '', items: more.items }]));
      end.before(...add(more.sections));
      markNow();
      token = more.next;
    } catch { token = ''; }
    busy = false;
    watcher.unobserve(end);
    if (token) watcher.observe(end); // looks again, in case the end is still in sight
  }, { root: scroller, rootMargin: '900px' });
  watcher.observe(end);
};

const searchButton = () => el('button', { className: 'round', ariaLabel: 'Search', onclick: () => goTo({ view: 'search', ask: null }) }, icon('search'));

const makeRoot = (root) => {
  const body = el('div');
  const element = el('section', { className: 'view' }, el('div', { className: 'bar' }, el('h1', { textContent: root.name }), searchButton()), body);
  const load = () => fill(body, root.ask, element);
  load();
  return keep(root.id, { element, load });
};
const makePage = (id, ask, hint) => {
  const title = label('h1', hint.title || '', 'one');
  const bar = el('div', { className: 'bar small' }, el('button', { className: 'round back', ariaLabel: 'Back', onclick: () => history.back() }, icon('back')), title, searchButton());
  const body = el('div');
  const element = el('section', { className: 'view' }, bar, body);
  let hero = false;
  const past = () => bar.classList.toggle('past', !hero || element.scrollTop > 200);
  element.addEventListener('scroll', past, { passive: true });
  const load = () => fill(body, ask, element, (page) => {
    if (page.header) title.textContent = page.header.title;
    hero = Boolean(page.header && page.header.art);
    past();
  });
  past();
  load();
  return keep(id, { element, load });
};

const RECENT = 'searches';
const recent = () => { try { return JSON.parse(localStorage.getItem(RECENT)) || []; } catch { return []; } };
const makeSearch = () => {
  const input = el('input', { type: 'search', placeholder: 'Songs, albums, artists', autocomplete: 'off', enterKeyHint: 'search', ariaLabel: 'Search YouTube Music', dir: 'auto' });
  input.setAttribute('autocorrect', 'off');
  const clear = el('button', { className: 'round', type: 'button', ariaLabel: 'Clear', hidden: true }, icon('close'));
  const form = el('form', { className: 'searchbox' }, input, clear);
  const body = el('div');
  const element = el('section', { className: 'view' }, el('div', { className: 'bar' }, el('button', { className: 'round back', ariaLabel: 'Back', onclick: () => history.back() }, icon('back')), form), body);
  const search = (text) => {
    const q = text.trim();
    if (!q) return;
    input.value = q;
    input.blur();
    clear.hidden = false;
    try { localStorage.setItem(RECENT, JSON.stringify([q, ...recent().filter((r) => r !== q)].slice(0, 12))); } catch { /* not kept then */ }
    fill(body, { kind: 'search', q }, element);
  };
  const word = (text, name) => {
    const button = el('button', { className: 'go', onclick: () => search(text) }, icon(name), label('span', text, 'text one'));
    return el('div', { className: 'row' }, button);
  };
  const idle = () => { body.turn = {}; body.replaceChildren(...recent().map((r) => word(r, 'search'))); };
  let timer = 0;
  input.oninput = () => {
    clear.hidden = !input.value;
    clearTimeout(timer);
    const q = input.value.trim();
    if (!q) return idle();
    timer = setTimeout(async () => {
      const turn = body.turn = {};
      const found = await askPc({ kind: 'suggest', q }).catch(() => null);
      if (found && body.turn === turn) body.replaceChildren(...found.words.map((w) => word(w, 'search')), ...found.items.map(makeRow));
    }, 220);
  };
  form.onsubmit = (event) => { event.preventDefault(); clearTimeout(timer); search(input.value); };
  clear.onclick = () => { input.value = ''; clear.hidden = true; idle(); input.focus(); };
  idle();
  const view = keep('search', { element, load: idle });
  setTimeout(() => input.focus({ preventScroll: true }), 60); // the page is still sliding in
  return view;
};

/* ------------------------------------------------------------------- menu */

let sheetOpen = false;
const setSheet = async (open) => {
  if (!open && !sheetOpen) return;
  sheetOpen = open;
  const back = $('sheet'), box = $('sheet-box');
  back.hidden = false;
  back.inert = !open;
  if (open) {
    animate(back, [{ opacity: 0 }, { opacity: 1 }], 200, 'ease');
    animate(box, [down('100%'), REST], 320);
    return;
  }
  leave(back, [{ opacity: 1 }, { opacity: 0 }], 200, 'ease-in');
  await leave(box, [REST, down('100%')], 200);
  if (sheetOpen) return; // the next menu is open already
  back.hidden = true;
  stop(back);
  stop(box);
};
const hasMenu = (item) => Boolean((item.menu && item.menu.length) || item.also);
const openSheet = (head) => {
  buzz();
  const box = $('sheet-box');
  box.replaceChildren(el('div', { className: 'head' }, ...head));
  let used = false;
  here = { ...here, menu: true };
  history.pushState(here, '');
  setSheet(true);
  box.scrollTop = 0;
  return (name, text, action) => {
    const button = el('button', { className: 'do', onclick: async () => {
      if (used) return;
      used = true;
      await goBack();
      action();
    } }, icon(name), text);
    box.append(button);
    return button;
  };
};
// One of several, with a tick at the one in use.
const openChoices = (title, now, choices) => {
  const add = openSheet([el('b', { textContent: title })]);
  for (const [value, name, action] of choices) add(value === now ? 'check' : '', name, action).setAttribute('aria-pressed', String(value === now));
};
const openMenu = (item) => {
  const add = openSheet([thumb(item), el('span', { className: 'text' }, label('b', item.title), item.sub && details('small', item.sub))]);
  if (item.also) add('play', 'Play', () => play(item.also, item));
  for (const entry of item.menu || []) {
    if (entry.queue) {
      add(entry.icon, entry.label, async () => toast(await send({ do: 'enqueue', ...entry.queue }) ? (entry.queue.next ? 'Plays next' : 'Added to the queue') : 'Could not add it'));
    } else if (entry.play) add(entry.icon, entry.label, () => play(entry.play, { title: item.title }));
    else if (entry.open) add(entry.icon, entry.label, () => openPage(entry.open));
    else if (entry.action) add(entry.icon, entry.label, entry.action);
  }
};
$('sheet').onclick = (event) => { if (event.target === $('sheet')) history.back(); };
// Holding a finger on a card opens the same menu.
const holdForMenu = (element, item) => {
  if (!hasMenu(item)) return;
  let timer = 0, held = false, x = 0, y = 0;
  const stop = () => clearTimeout(timer);
  element.addEventListener('pointerdown', (e) => {
    [held, x, y] = [false, e.clientX, e.clientY];
    stop();
    timer = setTimeout(() => { held = true; openMenu(item); }, 480);
  });
  // An iPhone does not say how far a finger moved, only where it is.
  element.addEventListener('pointermove', (e) => { if (Math.hypot(e.clientX - x, e.clientY - y) > 10) stop(); });
  for (const type of ['pointerup', 'pointercancel', 'pointerleave']) element.addEventListener(type, stop);
  element.addEventListener('click', (e) => { if (held) { e.stopImmediatePropagation(); e.preventDefault(); held = false; } }, true);
  element.addEventListener('contextmenu', (e) => e.preventDefault());
};

/* ----------------------------------------------------------------- player */

let player = {}, base = 0, version = 0, dragging = null, queue = [], queueKey = '', panel = null;
// The sleep timer, the equaliser and how far this song's lyrics were moved.
let extras = { sleep: { choice: 'off' }, equaliser: { on: false, presets: [] }, timing: 0 };

const clock = (s) => {
  s = Math.max(0, Math.floor(s || 0));
  const h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60;
  return `${h ? `${h}:${String(m).padStart(2, '0')}` : m}:${String(s % 60).padStart(2, '0')}`;
};
const position = () => {
  const at = (player.position || 0) + (player.playing ? (performance.now() - base) / 1000 : 0);
  return Math.min(at, player.duration || at);
};
const paint = (input) => input.style.setProperty('--at', `${(input.value - input.min) / (input.max - input.min) * 100}%`);
// The new sign grows out of the middle while the old one fades.
const setIcon = (id, name) => {
  const button = $(id);
  if (button.dataset.icon === name) return;
  const first = !button.dataset.icon;
  button.dataset.icon = name;
  const old = [...button.children], fresh = icon(name);
  if (first) return button.replaceChildren(fresh);
  button.append(fresh);
  animate(fresh, [{ transform: 'scale(.4) rotate(-25deg)', opacity: 0 }, { transform: 'none', opacity: 1 }], 240);
  for (const sign of old) leave(sign, [{ transform: 'none', opacity: 1 }, { transform: 'scale(.4)', opacity: 0 }], 150, 'ease-out').then(() => sign.remove());
};
// Says whether it is new. Only a title that changed may move.
const setText = (id, text) => {
  if ($(id).dataset.text === text) return false;
  const first = $(id).dataset.text === undefined;
  $(id).dataset.text = text;
  stop($(id));
  $(id).classList.remove('moving');
  $(id).replaceChildren(el('span', { textContent: text }));
  if (!first) animate($(id), [{ transform: 'translateY(9px)', opacity: 0 }, { transform: 'none', opacity: 1 }], 380);
  return true;
};
let sweeping = 0;
const sweepTitle = (after) => {
  clearTimeout(sweeping);
  sweeping = setTimeout(() => { if (playerOpen) sweep($('title')); }, after);
};

const drawTime = () => {
  const done = player.duration ? position() / player.duration : 0;
  $('mini-line').style.transform = `scaleX(${done})`;
  if (dragging !== 'seek') {
    $('seek').value = done * 1000;
    paint($('seek'));
    $('at').textContent = clock(position());
  }
  followLyrics();
};

/* Covers. #cover shows this song. While they change, #beside holds the other one. */

const large = (url) => String(url || '').replace(/=w\d+-h\d+/, '=w544-h544').replace(/=s\d+(?=-|$)/, '=s544');
// The same picture in another size has the same name.
const nameOf = (url) => { const video = /\/vi(?:_webp)?\/([^/]+)\//.exec(url); return video ? video[1] : url.replace(/=[^/]*$/, ''); };
const setShape = (img) => {
  const box = img.closest('.sleeve');
  const { naturalWidth: w, naturalHeight: h, src } = img;
  if (!box) return;
  // YouTube's 4:3 pictures are wide ones with black bars above and below.
  const barred = /ytimg\.com/.test(src) && Math.abs(w / h - 4 / 3) < 0.02;
  box.style.setProperty('--shape', String(barred ? 16 / 9 : Math.max(0.5, Math.min(2, w / h || 1))));
};
const makePicture = (url) => {
  const img = el('img', { alt: '', draggable: false, referrerPolicy: 'no-referrer', hidden: !url });
  const asked = performance.now();
  img.onload = () => {
    setShape(img);
    if (performance.now() - asked > 150) animate(img, [{ opacity: 0 }, { opacity: 1 }], 220, 'ease');
  };
  if (url) img.src = url;
  return img;
};
const isReady = (img) => (img.hidden ? wait(0) : Promise.race([img.decode().catch(() => {}), wait(900)]));
const putPicture = (box, img) => { box.replaceChildren(img); setShape(img); };

// The next cover pushes this one out, starting where the finger left them.
const span = () => $('stage').clientWidth + 24;
const slideCover = async (way, img, from = 0) => {
  const side = way === 'next' ? 1 : -1;
  const old = $('cover').firstElementChild;
  stop($('cover'));
  stop($('beside'));
  $('cover').style.transform = '';
  putPicture($('cover'), img);
  if (old) putPicture($('beside'), old);
  $('beside').hidden = false;
  animate($('cover'), [across(from + side * span()), REST], 400);
  if (await leave($('beside'), [across(from), across(-side * span())], 400, OUT)) hideBeside();
};
const hideBeside = () => {
  stop($('beside'));
  $('beside').style.transform = '';
  $('beside').hidden = true;
};

let shownArt = null, glowing = null, wayTo = 'next';
const drawGlow = async (art) => {
  if (glowing === art) return;
  glowing = art;
  const layer = el('div');
  if (art) {
    layer.style.backgroundImage = `url(${JSON.stringify(art)})`;
    await isReady(makePicture(art)); // from here on it is in the browser's cache
    if (glowing !== art) return;
  }
  const old = [...$('glow').children];
  $('glow').append(layer);
  if (playerOpen) await animate(layer, [{ opacity: 0 }, { opacity: 1 }], 700, 'ease');
  for (const other of old) other.remove();
};
const showSmallCover = (art) => {
  $('mini-art').hidden = !art;
  if (art) $('mini-art').src = art;
};
const drawArt = async () => {
  const { art = '' } = player;
  if (art === shownArt) return;
  const same = shownArt !== null && nameOf(art) === nameOf(shownArt);
  const seen = shownArt !== null && playerOpen && !panel;
  shownArt = art;
  if (!same) {
    showSmallCover(art);
    drawGlow(art);
  }
  const img = makePicture(art), way = wayTo;
  if (seen || same) await isReady(img);
  if (shownArt !== art) return; // yet another song
  if (seen && !same) slideCover(way, img);
  else putPicture($('cover'), img);
};
$('mini-art').referrerPolicy = 'no-referrer';
$('mini-art').onload = () => animate($('mini-art'), [{ opacity: 0 }, { opacity: 1 }], 240, 'ease');

const draw = () => {
  const { title = '', artist = '' } = player;
  $('mini').hidden = !title;
  if (setText('title', title || 'Nothing playing')) sweepTitle(1800);
  setText('artist', artist);
  setText('mini-title', title);
  setText('mini-artist', artist);
  $('length').textContent = player.live ? 'Live' : clock(player.duration);
  $('seek').disabled = !player.duration;
  setIcon('play', player.playing ? 'pause' : 'play');
  setIcon('mini-play', player.playing ? 'pause' : 'play');
  $('cover').classList.toggle('paused', !player.playing);
  $('like').setAttribute('aria-pressed', String(player.like === 'like'));
  $('dislike').setAttribute('aria-pressed', String(player.like === 'dislike'));
  $('repeat').dataset.mode = player.repeat || 'off';
  $('repeat').setAttribute('aria-label', { all: 'Repeat: all', one: 'Repeat: this song' }[player.repeat] || 'Repeat: off');
  drawArt();
  if (dragging !== 'volume') { $('volume').value = player.volume; paint($('volume')); }
  document.title = title || 'Rustube Music';
  markNow();
  drawTime();
};
const drawExtras = () => {
  const { choice, until } = extras.sleep;
  $('where').textContent = { off: 'Playing on your PC', end: 'Stops after this song' }[choice] || `Stops at ${until || 'the set time'}`;
  if (timingLabel) timingLabel.textContent = extras.timing ? `${extras.timing > 0 ? '+' : ''}${extras.timing} s` : 'In time';
};
const markNow = () => {
  const view = views.get(here.view);
  if (!view) return;
  for (const element of view.element.querySelectorAll('[data-song]')) element.classList.toggle('now', element.dataset.song === player.id);
};

const toggle = () => {
  buzz();
  // Show it at once. The PC confirms a moment later.
  player.position = position();
  player.playing = !player.playing;
  base = performance.now();
  draw();
  const asked = performance.now();
  send({ do: 'playing', to: player.playing });
  setTimeout(() => { if (heard < asked) lookAgain(); }, 9000);
};
const rate = (kind) => {
  buzz();
  player.like = player.like === kind ? 'none' : kind;
  draw();
  pop($(kind));
  send({ do: kind });
};
const skip = (way) => { buzz(); send({ do: way }); };

// The song before or after this one, if the phone knows the queue.
const neighbour = (way) => {
  const at = queue.findIndex((song) => song.now);
  if (at < 0 || queue[at].title !== player.title) return null;
  let index = at + (way === 'next' ? 1 : -1);
  if (player.repeat === 'all') index = (index + queue.length) % queue.length;
  return queue[index] ? { ...queue[index], index } : null;
};
const seconds = (text) => String(text || '').split(':').reduce((sum, part) => sum * 60 + (Number(part) || 0), 0);
// Pictures that may be needed in a moment. The browser keeps them.
const fetched = new Set();
const prepare = () => {
  if (!playerOpen) return;
  for (const way of ['next', 'previous']) {
    const art = large((neighbour(way) || {}).art);
    if (!art || fetched.has(art)) continue;
    fetched.add(art);
    makePicture(art);
  }
};
// Shows the other song at once. The PC needs a moment, and until then its news
// is still about the song before.
let ahead = null;
const goAhead = (song, way, img, from) => {
  ahead = { passed: new Set([...(ahead ? ahead.passed : []), player.title]), until: performance.now() + 4000 };
  const mine = ahead;
  setTimeout(() => { if (ahead === mine) { ahead = null; lookAgain(); } }, 4000);
  queue = queue.map((other, index) => ({ ...other, now: index === song.index }));
  const art = large(song.art);
  player = { ...player, title: song.title, artist: song.artist, art, id: '', like: 'none', live: false, duration: seconds(song.length), position: 0, playing: true };
  base = performance.now();
  if (playerOpen && !panel) {
    shownArt = art;
    showSmallCover(art);
    drawGlow(art);
    slideCover(way, img || makePicture(art), from);
  }
  draw();
  drawQueue(false);
  prepare();
};
const settle = (news) => {
  if (ahead && ahead.passed.has(news.title) && performance.now() < ahead.until) return { ...player, volume: news.volume, repeat: news.repeat };
  ahead = null;
  return news;
};
const next = (img, from = 0) => {
  const song = neighbour('next');
  skip('next');
  if (song) goAhead(song, 'next', img, from);
  return Boolean(song);
};
$('play').onclick = $('mini-play').onclick = toggle;
$('next').onclick = $('mini-next').onclick = () => next();
// Deep into a song this starts it again, so wait for what the PC says.
$('previous').onclick = () => skip('previous');
$('shuffle').onclick = () => { skip('shuffle'); toast('Queue shuffled'); };
$('repeat').onclick = () => skip('repeat');
$('like').onclick = () => rate('like');
$('dislike').onclick = () => rate('dislike');
$('mini-open').onclick = () => { here = { ...here, player: true }; history.pushState(here, ''); showPlace(); };

let playerOpen = false;
const setPlayer = async (open) => {
  if (open === playerOpen) return;
  playerOpen = open;
  const box = $('player');
  const from = box.hidden ? innerHeight : shiftOf(box).m42;
  stop(box);
  box.style.transform = '';
  box.hidden = false;
  box.inert = !open;
  if (open) {
    box.classList.remove('held');
    animate(box, [down(from), REST], 380);
    askQueue();
    sweepTitle(1800);
    return;
  }
  box.classList.add('held');
  await leave(box, [down(from), down('100%')], 260, from > 0 ? OUT : undefined);
  if (playerOpen) return; // opened again meanwhile
  box.hidden = true;
  stop(box);
  showPanel(null);
};
$('player-close').onclick = () => history.back();
$('player-menu').onclick = () => {
  const item = { title: player.title || 'Nothing playing', sub: player.artist, art: player.art, menu: [] };
  if (player.id) item.menu.push({ icon: 'radio', label: 'Start radio', play: { v: player.id, p: `RDAMVM${player.id}`, x: 'wAEB' } });
  if (player.title) item.menu.push({ icon: 'artist', label: `Find ${player.artist || player.title}`, open: { q: player.artist || player.title } });
  const { sleep, equaliser } = extras;
  const now = equaliser.on ? equaliser.name || 'own settings' : 'off';
  item.menu.push({ icon: 'moon', label: sleep.choice === 'off' ? 'Sleep timer' : `Sleep timer: ${$('where').textContent.toLowerCase()}`, action: chooseSleep });
  item.menu.push({ icon: 'sliders', label: `Equaliser: ${now}`, action: chooseSound });
  openMenu(item);
};
const chooseSleep = () => openChoices('Sleep timer', extras.sleep.choice, [
  ['off', 'Off'], ['15', '15 minutes'], ['30', '30 minutes'], ['60', '1 hour'], ['120', '2 hours'], ['end', 'End of this song'],
].map(([to, name]) => [to, name, () => send({ do: 'sleep', to })]));
const chooseSound = () => {
  const { on, name, presets } = extras.equaliser;
  openChoices('Equaliser', on ? name : '', [['', 'Off'], ...presets.map((p) => [p, p])].map(([to, text]) => [to, text, () => send({ do: 'equaliser', to })]));
};

const cover = $('cover');
// Sideways changes the song, down closes the player, a tap plays or pauses. The
// top row can be pulled down too.
let finger = null;
const grab = (e, sideways) => {
  if (finger) return; // a second finger changes nothing
  finger = { id: e.pointerId, x: e.clientX, y: e.clientY, by: 0, axis: '', sideways, speed: 0, at: e.timeStamp };
};
const drag = (e) => {
  if (!finger || e.pointerId !== finger.id) return;
  const x = e.clientX - finger.x, y = e.clientY - finger.y;
  if (!finger.axis) {
    if (Math.hypot(x, y) < 9) return;
    finger.axis = finger.sideways && Math.abs(x) > Math.abs(y) ? 'x' : 'y';
    e.currentTarget.setPointerCapture(e.pointerId);
    hideBeside();
    stop(cover);
    stop($('player'));
    if (finger.axis === 'y') $('player').classList.add('held');
  }
  const by = finger.axis === 'x' ? x : Math.max(0, y);
  const time = Math.max(1, e.timeStamp - finger.at);
  finger.speed = finger.speed * 0.4 + ((by - finger.by) / time) * 0.6;
  [finger.by, finger.at] = [by, e.timeStamp];
  if (finger.axis === 'y') {
    $('player').style.transform = down(by).transform;
    return;
  }
  // The other cover comes along. At an end of the queue there is none.
  const way = by < 0 ? 'next' : 'previous';
  if (finger.way !== way) {
    finger.way = way;
    finger.song = neighbour(way);
    if (finger.song) putPicture($('beside'), makePicture(large(finger.song.art)));
    $('beside').hidden = !finger.song;
  }
  const to = finger.song ? by : by * 0.4;
  cover.style.transform = across(to).transform;
  $('beside').style.transform = across(to + (way === 'next' ? 1 : -1) * span()).transform;
};
const release = (e) => {
  if (!finger || e.pointerId !== finger.id) return;
  const { axis, by, way, song } = finger;
  const speed = e.timeStamp - finger.at > 90 ? 0 : finger.speed;
  const canceled = e.type === 'pointercancel';
  const sideways = finger.sideways;
  finger = null;
  if (!axis) {
    if (sideways && !canceled) toggle();
  } else if (axis === 'y') {
    if (!canceled && (by > 90 || (by > 60 && speed > 0.5))) goBack();
    else {
      $('player').style.transform = '';
      animate($('player'), [down(by), REST], 320).then((done) => { if (done) $('player').classList.remove('held'); });
    }
  } else {
    const far = Math.abs(by) > 60 || (Math.abs(by) > 30 && Math.abs(speed) > 0.5);
    const back = speed * by < 0 && Math.abs(speed) > 0.3; // changed their mind
    if (far && !back && !canceled && song) {
      const img = $('beside').firstElementChild;
      if (way === 'next') next(img, by);
      else {
        buzz();
        send({ do: 'queue', index: song.index });
        goAhead(song, way, img, by);
      }
      return;
    }
    if (far && !back && !canceled) skip(way);
    const at = song ? by : by * 0.4;
    cover.style.transform = '';
    animate(cover, [across(at), REST], 320);
    if (song) leave($('beside'), [across(at + (way === 'next' ? 1 : -1) * span()), across((way === 'next' ? 1 : -1) * span())], 320, OUT).then((done) => { if (done) hideBeside(); });
  }
};
for (const [area, sideways] of [[cover, true], [document.querySelector('#player > header'), false]]) {
  area.addEventListener('pointerdown', (e) => grab(e, sideways));
  area.addEventListener('pointermove', drag);
  area.addEventListener('pointerup', release);
  area.addEventListener('pointercancel', release);
}
cover.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggle(); } });

const jump = (to) => {
  player.position = to;
  base = performance.now();
  drawTime();
  send({ do: 'seek', to });
};
$('seek').oninput = () => { dragging = 'seek'; paint($('seek')); $('at').textContent = clock($('seek').value / 1000 * player.duration); };
$('seek').onchange = () => { dragging = null; jump($('seek').value / 1000 * (player.duration || 0)); };
let volumeTimer = 0, volumeDone = 0;
$('volume').oninput = () => {
  clearTimeout(volumeDone);
  dragging = 'volume';
  paint($('volume'));
  // At most twelve times a second while sliding, and always the last value.
  volumeTimer = volumeTimer || setTimeout(() => { volumeTimer = 0; send({ do: 'volume', to: Number($('volume').value) }); }, 80);
};
// The PC still reports the old volume for a moment.
$('volume').onchange = () => { clearTimeout(volumeDone); volumeDone = setTimeout(() => { if (dragging === 'volume') dragging = null; }, 500); };
for (const id of ['seek', 'volume']) $(id).addEventListener('pointercancel', () => { if (dragging === id) { dragging = null; draw(); } });

/* ------------------------------------------- up next, lyrics and related */

let lines = null, line = -1, touched = 0, timingLabel = null, findNow = false, queueWait = 0;
const askQueue = () => {
  send({ do: 'lists' });
  clearTimeout(queueWait);
  queueWait = setTimeout(() => { queueWait = 0; if (!queue.length) drawQueue(false); }, 2500);
};
const showPanel = (name) => {
  panel = name;
  lines = timingLabel = null;
  $('panel').hidden = !name;
  $('player').classList.toggle('listing', Boolean(name));
  for (const tab of $('panel-tabs').children) tab.setAttribute('aria-selected', String(tab.dataset.panel === name));
  $('panel').turn = {};
  $('panel').replaceChildren();
  $('panel').scrollTop = 0;
  if (name) animate($('panel'), [{ opacity: 0 }, { opacity: 1 }], 220, 'ease');
  if (name === 'queue') { findNow = true; askQueue(); drawQueue(true); }
  if (name === 'lyrics') loadLyrics();
  if (name === 'related') loadRelated();
};
for (const tab of $('panel-tabs').children) tab.onclick = () => showPanel(panel === tab.dataset.panel ? null : tab.dataset.panel);

const drawQueue = (find) => {
  if (panel !== 'queue') return;
  const rows = queue.map((song, index) => {
    const row = makeRow({ title: song.title, sub: song.artist, art: song.art, length: song.length, shape: 'square' });
    row.querySelector('.go').onclick = () => { buzz(); send({ do: 'queue', index }); };
    if (song.now) { row.classList.add('now'); row.setAttribute('aria-current', 'true'); }
    return row;
  });
  $('panel').replaceChildren(...(rows.length ? rows : [el('div', { className: 'message' }, el('p', { textContent: queueWait ? 'Looking at the queue…' : 'The queue is empty. Play something to fill it.' }))]));
  const now = $('panel').querySelector('.now');
  if (find && now) $('panel').scrollTop = Math.max(0, now.offsetTop - $('panel').offsetTop - 70);
};
const loadRelated = () => {
  if (!player.id) return $('panel').replaceChildren(el('div', { className: 'message' }, el('p', { textContent: 'Play a song to see what goes with it.' })));
  fill($('panel'), { kind: 'related', v: player.id }, $('panel'));
};
const loadLyrics = async () => {
  const turn = $('panel').turn = {};
  const say = (text) => $('panel').replaceChildren(el('div', { className: 'message' }, el('p', { textContent: text })));
  lines = timingLabel = null;
  say('Looking for lyrics…');
  let found;
  try { found = await askPc({ kind: 'lyrics' }); } catch { found = { state: 'offline' }; }
  if ($('panel').turn !== turn || panel !== 'lyrics') return;
  if (found.state === 'synced') {
    const rtl = /[\u0590-\u08ff]/.test(found.lines.map(([, text]) => text).join(''));
    const box = el('div', { className: 'lines' });
    lines = found.lines.map(([seconds, text]) => {
      const pause = !/[^\s♪]/.test(text);
      const button = el('button', { textContent: pause ? '♪' : text, dir: pause ? (rtl ? 'rtl' : 'ltr') : 'auto', onclick: () => { touched = 0; jump(Math.max(0, seconds - extras.timing)); } });
      box.append(button);
      return { seconds, button };
    });
    line = -2;
    timingLabel = el('span');
    const move = (name, hint, by) => el('button', { textContent: name, ariaLabel: hint, onclick: () => {
      extras.timing = Math.round((extras.timing + by) * 10) / 10;
      drawExtras();
      followLyrics();
      send({ do: 'timing', id: player.id, to: extras.timing });
    } });
    $('panel').replaceChildren(box, el('div', { className: 'timing' },
      move('Earlier', 'Show each line half a second earlier', 0.5), timingLabel, move('Later', 'Show each line half a second later', -0.5)));
    drawExtras();
    followLyrics();
  } else if (found.state === 'plain') {
    const box = el('div', { className: 'plain' });
    for (const text of String(found.plain).split('\n')) box.append(label('p', text));
    $('panel').replaceChildren(box, el('p', { className: 'credit', textContent: found.source || 'Lyrics from LRCLIB, without timing' }));
  } else {
    say({ instrumental: 'This one is instrumental.', offline: 'The lyrics did not load. Close and open them to try again.' }[found.state] || 'No lyrics found for this song.');
  }
};
const followLyrics = () => {
  if (!lines || panel !== 'lyrics') return;
  const now = position() + extras.timing + 0.15;
  let index = -1;
  while (index + 1 < lines.length && lines[index + 1].seconds <= now) index += 1;
  if (index === line) return;
  const fresh = line === -2; // they have only just come
  if (lines[line]) lines[line].button.classList.remove('on');
  line = index;
  if (!lines[index]) return;
  const { button } = lines[index];
  button.classList.add('on');
  if (Date.now() - touched > 3500) {
    const top = button.offsetTop - $('panel').clientHeight * 0.36;
    if (fresh) $('panel').scrollTop = top;
    else glide($('panel'), button.parentElement, top);
  }
};
$('panel').addEventListener('touchmove', () => {
  touched = Date.now();
  if (lines && lines[0]) stop(lines[0].button.parentElement);
}, { passive: true });

/* --------------------------------------------------------- the PC's state */

let polling = null;
let heard = 0; // when the PC last sent news
const listen = async () => {
  if (!key) return notice('Scan the QR code', 'Open Rustube Music on your PC, press the sliders button, choose Phone, then Show code, and scan it with your camera.');
  let song = null;
  for (;;) {
    polling = new AbortController();
    // The first question is answered at once. Later ones wait for news.
    const limit = setTimeout(() => polling.abort(), version ? 35000 : 4000);
    try {
      const answer = await fetch(`/api/state?v=${version}`, { headers: { 'X-Rustube-Key': key }, cache: 'no-store', signal: polling.signal });
      if (answer.status === 401) return notice('This phone needs a new code', 'The pairing was reset. Scan the QR code in Rustube Music’s settings again.');
      if (!answer.ok) throw new Error(answer.status);
      const news = await answer.json();
      const first = version === 0;
      version = news.version;
      const [before, after] = [neighbour('previous'), neighbour('next')];
      const was = ahead;
      player = settle(news.player);
      wayTo = before && before.title === player.title && !(after && after.title === player.title) ? 'previous' : 'next';
      extras = { ...extras, ...news.extras };
      heard = performance.now();
      if (!was || !ahead) base = heard;
      notice('');
      if (first && !views.size) showPlace();
      draw();
      drawExtras();
      const next = JSON.stringify(news.lists.queue);
      if (next !== queueKey) { queueKey = next; queue = news.lists.queue; drawQueue(findNow); findNow = false; prepare(); }
      // Another song may mean another queue, and does mean other lyrics.
      const current = `${player.title}|${player.artist}`;
      if (current !== song) {
        song = current;
        if (playerOpen) setTimeout(askQueue, 600); // who comes next?
        if (panel === 'lyrics') loadLyrics();
      }
    } catch (error) {
      version = 0;
      if (error.name !== 'AbortError') {
        notice('Rustube Music is out of reach', 'Check that it is open on your PC with phone control on, and that this phone is on the same Wi-Fi.');
        await wait(2500);
      }
    }
    clearTimeout(limit);
  }
};
// A phone that wakes up may still wait on a connection that died meanwhile.
document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'visible' && polling) polling.abort(); });

// Start on Home, whatever was open when the page was last used.
history.replaceState(here, '');
setInterval(() => { if (player.playing && document.visibilityState === 'visible') drawTime(); }, 250);
listen();
