// Part of the script that runs inside the YouTube Music page. See mod.rs.

// The buttons Rustube Music adds to YouTube's bars. The top bar also does the work
// of the window's title bar: minimise, maximise and close at its right end, and
// dragging the window by its empty parts.

const topButton = (id, icon, label, action) => {
  const button = make('button', { id, type: 'button', title: label, className: 'rustube-button' }, drawn(icon));
  button.setAttribute('aria-label', label);
  button.addEventListener('click', (event) => {
    event.stopPropagation();
    action(event);
  });
  return button;
};
const panelButton = topButton('rustube-panel', icons.menu, 'Rustube Music controls', (event) => post({ type: 'panel', keys: event.detail === 0 }));
const lyricsButton = topButton('rustube-lyrics-button', icons.lyrics, 'Lyrics (Ctrl+L)', () => toggleLyrics());
const miniButton = topButton('rustube-mini-button', icons.mini, 'Mini player (Ctrl+M)', () => post({ type: 'mini' }));

// What the app last said about the window: { frameless, buttons, maximized,
// panel, look, scale, beside, accent, tint, picture }.
let frame = {};

const askWindow = (act) => post({ type: 'window', act });

// The window's own three buttons lie above the page, not inside YouTube's bar, so
// they work whatever it does with the bar.
const windowButtons = (() => {
  const host = make('div', { id: 'rustube-window' });
  const root = host.attachShadow({ mode: 'closed' });
  root.adoptedStyleSheets = [sheet(`
    :host { position: fixed; top: 0; right: 0; z-index: 2147483000; display: none; }
    :host(.shown) { display: flex; }
    button { display: grid; place-items: center; width: 46px; height: var(--rb-button, 40px); padding: 0; border: 0; background: none; color: #fff; cursor: default; }
    button:hover { background: rgba(255, 255, 255, .1); }
    button:active { background: rgba(255, 255, 255, .06); }
    button:focus-visible { outline: 2px solid #fff; outline-offset: -3px; }
    .close:hover { background: #c42b1c; }
    .close:active { background: #b3271a; }
    svg { overflow: visible; fill: none; stroke: currentColor; }
  `)];
  const button = (name, label, act) => {
    const b = make('button', { type: 'button', className: name, title: label, tabIndex: -1 });
    b.setAttribute('aria-label', label);
    b.addEventListener('click', () => askWindow(act));
    root.append(b);
    return b;
  };
  const less = button('minimize', 'Minimise', 'minimize');
  const size = button('maximize', '', 'maximize');
  const away = button('close', 'Close', 'close');
  // Drawn in the monitor's own pixels, or their thin lines would be grey and soft.
  const sign = (scale, draw) => {
    const all = Math.round(10 * scale), line = Math.max(1, Math.round(scale)), half = line / 2;
    const root = svg(draw(all, half, Math.round(2 * scale)), `0 0 ${all} ${all}`);
    Object.assign(root.style, { width: `${all / scale}px`, height: `${all / scale}px`, strokeWidth: String(line) });
    return root;
  };
  // The middle of a button can lie between two pixels, so the signs are moved onto them.
  const settle = () => {
    for (const { firstElementChild: root } of [less, size, away]) {
      if (!root) continue;
      Object.assign(root.style, { position: 'relative', left: '0', top: '0' });
      const { left, top } = root.getBoundingClientRect(), ratio = devicePixelRatio;
      const off = (at) => `${(Math.round(at * ratio) - at * ratio) / (frame.scale || 1)}px`;
      Object.assign(root.style, { left: off(left), top: off(top) });
    }
  };
  return {
    host,
    draw() {
      const label = frame.maximized ? 'Restore' : 'Maximise';
      size.title = label;
      size.setAttribute('aria-label', label);
      const scale = frame.scale || 1;
      less.replaceChildren(sign(scale, (all, half) => `M0 ${Math.floor(all / 2) + (half % 1)}H${all}`));
      size.replaceChildren(sign(scale, frame.maximized
        ? (all, half, gap) => `M${half} ${gap + half}H${all - gap - half}V${all - half}H${half}ZM${gap + half} ${gap}V${half}H${all - half}V${all - gap - half}H${all - gap}`
        : (all, half) => `M${half} ${half}H${all - half}V${all - half}H${half}Z`));
      away.replaceChildren(sign(scale, (all, half) => `M${half} ${half}L${all - half} ${all - half}M${all - half} ${half}L${half} ${all - half}`));
      host.classList.toggle('shown', Boolean(frame.frameless && frame.buttons));
      settle();
    },
    settle,
  };
})();

// The window's upper edge is under the page, so the page has to offer it.
const topEdge = make('div', { id: 'rustube-edge' });
topEdge.addEventListener('mousedown', (event) => {
  if (event.button !== 0) return;
  event.preventDefault();
  askWindow('size-top');
});

const backdrop = make('div', { id: 'rustube-backdrop' });

// A little grain, always the same. Without it a dark and very wide gradient shows
// its steps as stripes.
let grainPicture = '';
const grain = () => {
  if (!grainPicture) {
    const size = 128;
    const canvas = Object.assign(document.createElement('canvas'), { width: size, height: size });
    const brush = canvas.getContext('2d'), dots = brush.createImageData(size, size);
    for (let i = 0; i < dots.data.length; i += 4) {
      dots.data.fill(255, i, i + 3);
      dots.data[i + 3] = Math.random() * 4;
    }
    brush.putImageData(dots, 0, 0);
    grainPicture = `url("${canvas.toDataURL()}")`;
  }
  return grainPicture;
};

// Ctrl+plus and minus make the whole page larger, but not the window's buttons.
const keepSize = () => {
  document.documentElement.style.setProperty('--rustube-zoom', String((frame.scale || 1) / devicePixelRatio));
  document.documentElement.style.setProperty('--rustube-dots', String(devicePixelRatio));
};
let lastRatio = devicePixelRatio;
window.addEventListener('resize', () => {
  keepSize();
  if (lastRatio === devicePixelRatio) return;
  lastRatio = devicePixelRatio;
  windowButtons.settle();
});

const applyFrame = (data) => {
  frame = data;
  const page = document.documentElement;
  const floating = data.look === 'floating';
  page.classList.toggle('rustube-frameless', Boolean(data.frameless));
  page.classList.toggle('rustube-buttons', Boolean(data.frameless && data.buttons));
  page.classList.toggle('rustube-floating', floating);
  page.classList.toggle('rustube-black', !floating);
  page.classList.toggle('rustube-maximized', Boolean(data.maximized));
  addStyle();
  const values = { accent: data.accent, tint: data.tint, right: `${data.beside || 0}px`, picture: data.picture ? `url("${data.picture}")` : 'none' };
  if (floating) values.grain = grain();
  for (const [name, value] of Object.entries(values)) page.style.setProperty(`--rustube-${name}`, value);
  keepSize();
  panelButton.setAttribute('aria-pressed', String(Boolean(data.panel)));
  windowButtons.draw();
  placeButtons();
};

const navBar = () => document.querySelector('ytmusic-nav-bar');
const placeButtons = () => {
  const floating = frame.look === 'floating';
  const bar = document.querySelector('ytmusic-nav-bar .right-content, ytmusic-nav-bar #right-content');
  const keys = (floating || now) && document.querySelector('ytmusic-player-bar .right-controls-buttons');
  if (bar && !bar.contains(panelButton)) bar.prepend(panelButton);
  if (keys) {
    if (!keys.contains(miniButton)) keys.append(miniButton);
    const player = keys.closest('ytmusic-player-bar');
    if (hoverTime.parentNode !== player) player.append(hoverTime);
  } else {
    miniButton.remove();
    hoverTime.remove();
  }
  if (keys && floating) {
    if (!keys.contains(lyricsButton)) miniButton.before(lyricsButton);
  } else if (bar && !bar.contains(lyricsButton)) bar.prepend(lyricsButton);
  if (!document.body) return;
  for (const part of [windowButtons.host, topEdge]) if (!part.isConnected) document.body.append(part);
  for (const part of [backdrop, front, scrollBar]) {
    if (floating !== part.isConnected) {
      if (floating) document.body.append(part);
      else part.remove();
    }
  }
  if (floating) setMenu();
  if (floating) sharpenCover();
  placePlaylists(floating);
  watchPage();
};

// Without a bar along the top there would be no place for the window's buttons and
// nothing to drag, so the app then brings the normal title bar back.
const barWorks = () => {
  const bar = navBar();
  if (!bar || !panelButton.isConnected) return false;
  const box = bar.getBoundingClientRect(), own = panelButton.getBoundingClientRect();
  return box.top < 3 && box.height > 39 && box.height < 121 && box.width > innerWidth * 0.9
    && own.width > 20 && own.left >= 0 && own.right <= innerWidth && own.bottom <= box.bottom + 1;
};
let barWorked = null;
const checkBar = () => {
  placeButtons();
  const works = barWorks();
  if (works !== barWorked) {
    barWorked = works;
    post({ type: 'bar', ready: works });
  }
  return works;
};

// Windows takes the mouse over when a drag starts, so wait until it is one.
// Otherwise it would swallow the second click of a double-click.
const dragBy = (element, free, onDouble) => {
  let pressed = null;
  element.addEventListener('mousedown', (event) => {
    pressed = null;
    if (event.button !== 0 || !free(event)) return;
    pressed = [event.screenX, event.screenY];
  });
  element.addEventListener('mousemove', (event) => {
    if (!pressed) return;
    if (!(event.buttons & 1)) {
      pressed = null;
    } else if (Math.hypot(event.screenX - pressed[0], event.screenY - pressed[1]) > 4) {
      pressed = null;
      post({ type: 'drag' });
    }
  });
  element.addEventListener('mouseup', () => { pressed = null; });
  element.addEventListener('dblclick', (event) => { if (free(event)) onDouble(); });
};
const USED = 'a, button, input, textarea, [role="button"], [role="link"], [role="combobox"], ytmusic-search-box, ytmusic-logo, yt-icon-button, ytmusic-cast-button, ytmusic-settings-button';
const onEmptyBar = (event) => {
  if (!frame.frameless) return false;
  const path = event.composedPath().filter((part) => part instanceof Element);
  return path.some((part) => part.localName === 'ytmusic-nav-bar') && !path.some((part) => part.matches(USED));
};
dragBy(window, onEmptyBar, () => askWindow('maximize'));
window.addEventListener('contextmenu', (event) => {
  if (!onEmptyBar(event)) return;
  event.preventDefault();
  askWindow('menu');
});
