// Part of the script that runs inside the YouTube Music page. See mod.rs.

// The mini player.

let mini = null;

const control = (name, label, command) => {
  const button = make('button', { type: 'button', title: label, className: name }, svg(icons[name]));
  button.setAttribute('aria-label', label);
  button.addEventListener('click', command);
  return button;
};

const buildMini = () => {
  const host = make('div', { id: 'rustube-mini' });
  const root = host.attachShadow({ mode: 'closed' });
  root.adoptedStyleSheets = [sheet(`
    :host { font: 400 13px/1.35 Roboto, "Segoe UI", sans-serif; color: #fff; user-select: none; }
    .backdrop { position: absolute; inset: -40px; background: #18181b center / cover; filter: blur(28px) brightness(.42) saturate(1.3); }
    .box { position: absolute; inset: 0; display: flex; align-items: center; gap: 14px; padding: 12px 14px 14px 12px; box-sizing: border-box; }
    .art { width: 84px; height: 84px; flex: none; border-radius: 8px; object-fit: cover; background: #2a2a2e; }
    .side { flex: 1; min-width: 0; }
    .title, .artist { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; padding-right: 26px; text-align: left; }
    .title { font-weight: 500; font-size: 15px; }
    .artist { color: rgba(255,255,255,.72); min-height: 1.35em; }
    .controls { display: flex; align-items: center; gap: 6px; margin: 5px 0 0 -8px; }
    button { width: 34px; height: 34px; padding: 6px; border: 0; border-radius: 50%; background: none; color: #fff; cursor: pointer; }
    button:hover { background: rgba(255,255,255,.16); }
    button:focus-visible { outline: 2px solid #fff; }
    button svg { display: block; width: 22px; height: 22px; }
    .toggle { background: #fff; color: #111; }
    .toggle:hover { background: #e4e4e7; }
    .toggle .play, .playing .toggle .pause { display: block; }
    .toggle .pause, .playing .toggle .play { display: none; }
    .like { margin-left: auto; }
    .like path { fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linejoin: round; }
    .like[aria-pressed='true'] path { fill: currentColor; }
    .like[aria-pressed='true'] { color: #ff8a50; }
    .expand { position: absolute; top: 6px; right: 6px; width: 28px; height: 28px; padding: 5px; }
    .expand svg { width: 18px; height: 18px; }
    .bar { position: absolute; left: 0; right: 0; bottom: 0; height: 12px; cursor: pointer; }
    .bar::before, .bar div { content: ""; position: absolute; left: 0; right: 0; bottom: 0; height: 3px; background: rgba(255,255,255,.22); }
    .bar div { background: #f0692f; transform-origin: left; transform: scaleX(0); }
    .bar:hover::before, .bar:hover div { height: 6px; }
  `)];
  const parts = {
    backdrop: make('div', { className: 'backdrop' }),
    art: make('img', { className: 'art', alt: '', draggable: false }),
    title: make('div', { className: 'title', dir: 'auto' }),
    artist: make('div', { className: 'artist', dir: 'auto' }),
    progress: make('div'),
    like: control('like', 'Like', () => rate('like')),
  };
  const toggle = control('play', 'Play or pause', commands.toggle);
  toggle.className = 'toggle';
  toggle.firstChild.setAttribute('class', 'play');
  const pauseIcon = svg(icons.pause);
  pauseIcon.setAttribute('class', 'pause');
  toggle.append(pauseIcon);
  const bar = make('div', { className: 'bar' }, parts.progress);
  bar.addEventListener('click', (event) => {
    const box = bar.getBoundingClientRect();
    seek(((event.clientX - box.left) / box.width) * songClock().length);
    drawProgress();
  });
  parts.box = make('div', { className: 'box' },
    parts.art,
    make('div', { className: 'side' }, parts.title, parts.artist,
      make('div', { className: 'controls' },
        control('previous', 'Previous', commands.previous),
        toggle,
        control('next', 'Next', commands.next),
        parts.like)),
    control('expand', 'Back to the full window (Ctrl+M)', () => post({ type: 'mini' })),
    bar);
  // Windows takes the mouse over when a drag starts, so wait until it is one.
  // Otherwise it would swallow the second click of a double-click.
  const free = (event) => !event.target.closest('button, .bar');
  let pressed = null;
  parts.box.addEventListener('mousedown', (event) => {
    if (event.button !== 0 || !free(event)) return;
    event.preventDefault();
    pressed = [event.screenX, event.screenY];
  });
  parts.box.addEventListener('mousemove', (event) => {
    if (!pressed) return;
    if (!(event.buttons & 1)) {
      pressed = null;
    } else if (Math.hypot(event.screenX - pressed[0], event.screenY - pressed[1]) > 4) {
      pressed = null;
      post({ type: 'drag' });
    }
  });
  parts.box.addEventListener('mouseup', () => { pressed = null; });
  parts.box.addEventListener('dblclick', (event) => { if (free(event)) post({ type: 'mini' }); });
  // One notch of the wheel is 100. A touchpad sends many small steps.
  let turned = 0;
  parts.box.addEventListener('wheel', (event) => {
    event.preventDefault();
    turned += event.deltaY;
    const steps = Math.trunc(turned / 25);
    if (!steps) return;
    turned -= steps * 25;
    const level = Math.max(0, Math.min(100, getVolume() - steps));
    setVolume(level);
    clearTimeout(mini.message);
    parts.artist.textContent = `Volume ${level}`;
    mini.message = setTimeout(() => { if (mini) { mini.message = 0; drawMini(); } }, 1200);
  }, { passive: false });
  root.append(parts.backdrop, parts.box);
  return { host, parts, art: '', message: 0 };
};

const drawProgress = () => {
  const { time, length } = songClock();
  mini.parts.progress.style.transform = `scaleX(${length > 0 ? Math.min(1, time / length) : 0})`;
};

const drawMini = () => {
  const { parts } = mini;
  const state = track();
  parts.title.textContent = state.title || 'Nothing playing';
  if (!mini.message) parts.artist.textContent = state.artist;
  parts.like.setAttribute('aria-pressed', String(state.like === 'like'));
  parts.box.classList.toggle('playing', state.playing);
  const cover = state.art;
  if (cover !== mini.art) {
    mini.art = cover;
    if (cover) parts.art.src = cover;
    else parts.art.removeAttribute('src');
    parts.backdrop.style.backgroundImage = cover ? `url(${JSON.stringify(cover)})` : '';
  }
  drawProgress();
};

// Only the window shrinks. The page keeps its full size, so it never lays
// itself out again, and the mini player covers the corner that is visible.
// `scale` is the monitor's scale; 0 turns the mini player off.
const setMini = (scale) => {
  if (scale && !mini) {
    mini = buildMini();
    document.body.append(mini.host);
  } else if (!scale && mini) {
    mini.host.remove();
    mini = null;
  }
  document.documentElement.classList.toggle('rustube-mini', Boolean(mini));
  if (mini) {
    // Undo Ctrl+plus/minus zoom, which would make it too big for the window.
    mini.host.style.zoom = String(scale / devicePixelRatio);
    drawMini();
  }
};
