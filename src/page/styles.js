// Part of the script that runs inside the YouTube Music page. See mod.rs.

const sheet = (css) => {
  const s = new CSSStyleSheet();
  s.replaceSync(css);
  return s;
};

const pageStyle = sheet(`
  /* Rows that scroll sideways have arrows or drag; the bar under them is clutter. */
  ytmusic-chip-cloud-renderer, ytmusic-chip-cloud-renderer *,
  ytmusic-carousel, ytmusic-carousel * { scrollbar-width: none !important; }
  ytmusic-chip-cloud-renderer *::-webkit-scrollbar:horizontal,
  ytmusic-carousel *::-webkit-scrollbar:horizontal { display: none !important; }

  /* Arabic letters reach further up and down than the lines YouTube cuts names at.
     Boxes that are cut this way do not get narrower by themselves, hence the width. */
  ytmusic-two-row-item-renderer :is(.title-group, .subtitle),
  ytmusic-responsive-list-item-renderer :is(.flex-columns, .title-column, .secondary-flex-columns, yt-formatted-string),
  :is(ytmusic-navigation-button-renderer, ytmusic-multi-row-list-item-renderer, ytmusic-card-shelf-renderer, ytmusic-carousel-shelf-basic-header-renderer, ytmusic-shelf-renderer h2) yt-formatted-string,
  ytmusic-player-queue-item :is(.song-title, .byline), ytmusic-responsive-header-renderer .title,
  yt-formatted-string[ellipsis-truncate-styling] > :is(a, span).yt-formatted-string:last-child { overflow: clip !important; overflow-clip-margin: 3px; min-width: 0; }
  :is(ytmusic-carousel-shelf-basic-header-renderer, ytmusic-responsive-header-renderer, ytmusic-card-shelf-renderer) .title.title, ytmusic-shelf-renderer h2 yt-formatted-string { overflow-clip-margin: 9px; }
  ytmusic-carousel #items.ytmusic-carousel { padding-bottom: 3px; }
  /* Each name reads in its own direction and keeps its beginning if it is too long,
     but starts where all the others do. */
  yt-formatted-string, yt-formatted-string[ellipsis-truncate-styling] > :is(a, span) { unicode-bidi: plaintext; text-align: -webkit-match-parent; }
  yt-formatted-string > a { text-align: -webkit-match-parent; }
  ytmusic-immersive-header-renderer .monthly-listener { text-align: -webkit-match-parent !important; }

  .rustube-button {
    width: 40px; height: 40px; margin: 0 8px 0 0; padding: 8px; flex: none;
    border: 0; border-radius: 50%; background: none; color: #fff; cursor: pointer;
  }
  .rustube-button:hover { background: rgba(255, 255, 255, .12); }
  .rustube-button:focus-visible { outline: 2px solid #fff; }
  .rustube-button[aria-pressed='true'] { color: var(--rustube-accent, #ff9a62); }
  .rustube-button svg { display: block; width: 24px; height: 24px; }

  /* The cover's colour on small details. */
  ytmusic-player-bar #progress-bar.ytmusic-player-bar.ytmusic-player-bar { --paper-slider-active-color: var(--rustube-accent, #ff9a62); --paper-slider-knob-color: var(--rustube-accent, #ff9a62); --paper-slider-knob-start-color: var(--rustube-accent, #ff9a62); --paper-slider-knob-start-border-color: var(--rustube-accent, #ff9a62); }

  /* Room for the window's three buttons at the right end of the top bar. */
  html.rustube-buttons ytmusic-nav-bar { padding-right: calc(146px * var(--rustube-zoom, 1)) !important; }
  html.rustube-buttons ytmusic-nav-bar .right-content.right-content { padding-right: 0 !important; right: calc(146px * var(--rustube-zoom, 1)) !important; }
  @media (min-width: 936px) {
    html.rustube-buttons ytmusic-nav-bar[is-search-page] ytmusic-search-box { max-width: max(180px, min(480px, calc(100vw - 720px))) !important; }
  }
  @media (max-width: 640px) {
    html.rustube-buttons ytmusic-nav-bar ytmusic-logo, html.rustube-buttons ytmusic-nav-bar ytmusic-cast-button, html.rustube-buttons.rustube-black #rustube-lyrics-button { display: none !important; }
    html.rustube-buttons ytmusic-nav-bar .left-content.left-content { width: auto !important; }
  }
  #rustube-window { zoom: var(--rustube-zoom, 1); }
  #rustube-edge { display: none; position: fixed; top: 0; left: 0; right: 0; height: 5px; z-index: 2147483001; cursor: ns-resize; }
  html.rustube-frameless:not(.rustube-maximized) #rustube-edge { display: block; }

  /* Black frame: the bars around the page. Everything inside is left alone. */
  html.rustube-black #guide-wrapper.ytmusic-app, html.rustube-black #mini-guide-background.ytmusic-app-layout,
  html.rustube-black #nav-bar-background.ytmusic-app-layout, html.rustube-black #player-bar-background.ytmusic-app-layout,
  html.rustube-black ytmusic-player-bar { background: #000 !important; }

  #rustube-note { position: fixed; left: 50%; bottom: 112px; z-index: 2147483000; transform: translateX(-50%); padding: 10px 18px; border-radius: 20px; background: #33333c; color: #fff; font: 500 14px/20px Rubik, "Segoe UI", sans-serif; pointer-events: none; }

  /* Covers the page while the window grows back from the mini player. */
  #rustube-veil { position: fixed; inset: 0; z-index: 2147483646; background: #0b0b0d; pointer-events: none; }

  html.rustube-mini, html.rustube-mini body { overflow: hidden !important; background: #101012 !important; }
  html.rustube-mini #rustube-backdrop { display: none; }
  html.rustube-mini body > * { visibility: hidden !important; }
  html.rustube-mini ytmusic-app { content-visibility: hidden; }
  #rustube-mini { position: fixed; top: 0; left: 0; overflow: hidden; z-index: 2147483647; }
  html:not(.rustube-mini) #rustube-mini { display: none; }
  html.rustube-mini body > #rustube-mini { visibility: visible !important; }
`);
const addStyle = () => {
  const all = document.adoptedStyleSheets, floating = frame.look === 'floating';
  if (all.includes(pageStyle) && all.includes(floatingStyle) === floating) return;
  document.adoptedStyleSheets = [...all.filter((s) => ![pageStyle, floatingStyle, nowStyle].includes(s)), pageStyle, ...(floating ? [floatingStyle] : []), nowStyle];
};

// The page forbids building elements from HTML text, so build them one by one.
const svg = (d, box = '0 0 24 24') => {
  const ns = 'http://www.w3.org/2000/svg';
  const root = document.createElementNS(ns, 'svg');
  root.setAttribute('viewBox', box);
  root.setAttribute('aria-hidden', 'true');
  const path = document.createElementNS(ns, 'path');
  path.setAttribute('d', d);
  if (box === '0 0 24 24') path.setAttribute('fill', 'currentColor');
  root.append(path);
  return root;
};
// The same as lines with round ends, like YouTube's own icons. Lines are two units
// wide and begin at even places, so that they are sharp at 100, 150 and 200%.
const drawn = (d) => {
  const root = svg(d);
  for (const [name, value] of Object.entries({ fill: 'none', stroke: 'currentColor', 'stroke-width': 2, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' })) root.firstChild.setAttribute(name, value);
  return root;
};
const make = (tag, properties = {}, ...children) => {
  const element = Object.assign(document.createElement(tag), properties);
  element.append(...children);
  return element;
};

// Things only slide, scale and fade, and every movement ends. The window keeps
// drawing behind a game, so something that never stops would cost it frames.
const calm = matchMedia('(prefers-reduced-motion: reduce)');
const OUT = 'cubic-bezier(.2, .85, .25, 1)';
const stop = (element) => {
  if (element.motion) element.motion.cancel();
  element.motion = null;
};
// Answers true at the end, or false if something else came in between.
const animate = async (element, frames, ms, easing = OUT, fill = 'none') => {
  stop(element);
  if (calm.matches || document.hidden) return true;
  const motion = element.motion = element.animate(frames, { duration: ms, easing, fill });
  return motion.finished.then(() => true, () => false);
};
const FADE_IN = [{ opacity: 0 }, { opacity: 1 }];
// Goes to a place in a list as one long, soft movement. The list itself jumps
// there, and what is in it slides the rest of the way.
const glide = (scroller, content, top) => {
  const before = scroller.scrollTop - new DOMMatrixReadOnly(getComputedStyle(content).transform).m42;
  stop(content);
  scroller.scrollTop = top;
  const far = scroller.clientHeight * 0.7;
  const moved = Math.max(-far, Math.min(far, scroller.scrollTop - before));
  if (Math.abs(moved) > 1) animate(content, [{ transform: `translateY(${moved}px)` }, { transform: 'none' }], 620);
};
// A title that is too long moves once to its end and back.
const sweep = async (box) => {
  const text = box.firstElementChild, extra = box.scrollWidth - box.clientWidth;
  if (!text || extra < 4 || calm.matches || box.classList.contains('moving')) return;
  const there = { transform: `translateX(${getComputedStyle(box).direction === 'rtl' ? extra : -extra}px)` };
  const start = { transform: 'none', easing: 'ease-in-out' };
  box.classList.add('moving');
  await animate(text, [start, { ...there, offset: 0.42 }, { ...there, offset: 0.6, easing: 'ease-in-out' }, { transform: 'none' }], 2400 + extra * 30, 'linear');
  if (box.firstElementChild === text) box.classList.remove('moving');
};
// Puts a layer over the ones in the box, once its picture is there.
const blend = async (box, layer, picture, ms) => {
  box.newest = layer;
  if (picture) {
    const img = make('img', { src: picture });
    await Promise.race([img.decode().catch(() => {}), new Promise((done) => setTimeout(done, 900))]);
    if (box.newest !== layer) return;
  }
  const old = [...box.children];
  box.append(layer);
  if (old.length) await animate(layer, FADE_IN, ms, 'ease');
  for (const other of old) other.remove();
};
const icons = {
  menu: 'M3 7h9M18 7h3M3 17h3M12 17h9M18 7a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM12 17a3 3 0 1 1-6 0 3 3 0 0 1 6 0z',
  play: 'M7 4.5v15L20 12z',
  pause: 'M6.5 5h4v14h-4zM13.5 5h4v14h-4z',
  next: 'M5 5v14l10.5-7zM17 5h2.5v14H17z',
  previous: 'M19 5v14L8.5 12zM4.5 5H7v14H4.5z',
  lyrics: 'M3 5h18M3 11h9M3 17h6M18 17.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM18 17.5V10l3 1.5',
  close: 'M6.4 5 12 10.6 17.6 5 19 6.4 13.4 12l5.6 5.6L17.6 19 12 13.4 6.4 19 5 17.6 10.6 12 5 6.4z',
  like: 'M2.5 10H6v11H2.5zM21.5 11.2c0-1.2-.95-2.2-2.15-2.2h-5.1l.95-4.1c.25-1.2-.5-2.4-1.75-2.4L8 9.2V21h9.3c.9 0 1.7-.6 2-1.45l2.05-6.6c.1-.3.15-1.4.15-1.75z',
  mini: 'M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM13 13h4v2h-4z',
  expand: 'M14 4h6v6h-2V7.4l-4.3 4.3-1.4-1.4L16.6 6H14zM10 20H4v-6h2v2.6l4.3-4.3 1.4 1.4L7.4 18H10z',
};
