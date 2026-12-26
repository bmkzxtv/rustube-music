// Part of the script that runs inside the YouTube Music page. See mod.rs.

// The mini player. It has two shapes: a strip with a small cover beside the name
// and the buttons, and a square that is all cover, with the rest under the mouse.

let mini = null;

const control = (name, label, command) => {
  const button = make('button', { type: 'button', title: label, className: name }, svg(icons[name]));
  button.setAttribute('aria-label', label);
  button.addEventListener('click', command);
  return button;
};

const buildMini = (square) => {
  const host = make('div', { id: 'rustube-mini' });
  const root = host.attachShadow({ mode: 'closed' });
  root.adoptedStyleSheets = [sheet(`
    :host { font: 400 13px/1.35 Rubik, "Segoe UI", sans-serif; color: #fff; user-select: none; }
    .backdrop { position: absolute; inset: -40px; background: #18181b; }
    .backdrop div { position: absolute; inset: 0; background: #18181b center / cover; filter: blur(28px) brightness(.42) saturate(1.3); }
    .box { position: absolute; inset: 0; display: flex; align-items: center; gap: 14px; padding: 12px 14px 14px 12px; box-sizing: border-box; }
    .art { position: relative; width: 84px; height: 84px; flex: none; overflow: hidden; border-radius: 8px; background: #2a2a2e; }
    .art img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
    .side { flex: 1; min-width: 0; }
    /* Only the sides are cut. Arabic letters reach far below their line. */
    .title, .artist { overflow: clip visible; white-space: nowrap; text-overflow: ellipsis; margin-right: 26px; text-align: left; }
    .moving { text-overflow: clip; }
    .moving span { display: inline-block; }
    .title { font-weight: 500; font-size: 15px; }
    .artist { color: rgba(255,255,255,.72); min-height: 1.35em; }
    .controls { display: flex; align-items: center; gap: 6px; margin: 5px 0 0 -8px; }
    button { width: 34px; height: 34px; padding: 5px; border: 0; border-radius: 50%; background: none; color: #fff; cursor: pointer; transition: scale .28s cubic-bezier(.3, 1.6, .5, 1); }
    button:active { scale: .86; }
    button:hover { background: rgba(255,255,255,.16); }
    button:focus-visible { outline: 2px solid #fff; }
    button svg { display: block; width: 24px; height: 24px; }
    .toggle { display: grid; place-items: center; background: #fff; color: #111; }
    .toggle svg { grid-area: 1 / 1; transition: opacity .16s, transform .26s cubic-bezier(.2, .85, .25, 1); }
    .toggle:hover { background: #e4e4e7; }
    .toggle .pause, .playing .toggle .play { opacity: 0; transform: scale(.4) rotate(-25deg); }
    .toggle .play, .playing .toggle .pause { opacity: 1; transform: none; }
    .like { margin-left: auto; }
    .like path { fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linejoin: round; }
    .like[aria-pressed='true'] path { fill: currentColor; }
    .like[aria-pressed='true'] { color: var(--rustube-accent, #ff9a62); }
    .expand { position: absolute; top: 6px; right: 6px; width: 28px; height: 28px; padding: 5px; }
    .expand svg { width: 18px; height: 18px; }
    .bar { position: absolute; left: 0; right: 0; bottom: 0; height: 12px; cursor: pointer; }
    .bar::before, .bar div { content: ""; position: absolute; left: 0; right: 0; bottom: 0; height: 3px; background: rgba(255,255,255,.22); }
    .bar div { background: var(--rustube-accent, #ff9a62); transform-origin: left; transform: scaleX(0); }
    .bar:hover::before, .bar:hover div { height: 6px; }

    .square { display: block; padding: 0; }
    .square .art { position: absolute; inset: 0; width: auto; height: auto; border-radius: 0; }
    .square .side { position: absolute; inset: 0; display: flex; flex-direction: column; justify-content: flex-end; padding: 0 14px 18px; background: linear-gradient(rgba(0, 0, 0, .5), rgba(0, 0, 0, .58) 50%, rgba(0, 0, 0, .82)); }
    .square :is(.side, .expand) { opacity: 0; transition: opacity .18s; }
    /* While nothing plays there is no cover either. */
    .square:is(:hover, :focus-within, .bare) :is(.side, .expand) { opacity: 1; }
    .square :is(.title, .artist) { margin-right: 40px; }
    .square .controls { position: absolute; inset: 0; justify-content: center; gap: 14px; margin: 0; }
    .square .controls button { width: 40px; height: 40px; padding: 8px; }
    .square .controls .toggle { width: 52px; height: 52px; padding: 11px; }
    .square .toggle svg { width: 30px; height: 30px; }
    .square .controls .like { position: absolute; right: 8px; bottom: 16px; margin: 0; }
    .square .expand { top: 8px; right: 8px; width: 32px; height: 32px; padding: 6px; }
    .square .expand svg { width: 20px; height: 20px; }
    .square .bar::before { background: rgba(0, 0, 0, .35); }
    @media (prefers-reduced-motion: reduce) { * { transition: none !important; } }
  `)];
  const parts = {
    backdrop: make('div', { className: 'backdrop' }),
    art: make('div', { className: 'art' }),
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
  parts.side = make('div', { className: 'side' }, parts.title, parts.artist,
      make('div', { className: 'controls' },
        control('previous', 'Previous', commands.previous),
        toggle,
        control('next', 'Next', commands.next),
        parts.like));
  parts.side.addEventListener('mouseenter', () => sweep(parts.title));
  parts.box = make('div', { className: square ? 'box square' : 'box' }, parts.art, parts.side,
    control('expand', 'Back to the full window (Ctrl+M)', () => post({ type: 'mini' })),
    bar);
  parts.box.addEventListener('mousedown', (event) => { if (event.button === 0) event.preventDefault(); });
  dragBy(parts.box, (event) => !event.target.closest('button, .bar'), () => post({ type: 'mini' }));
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
  root.append(...(square ? [] : [parts.backdrop]), parts.box);
  return { host, parts, square, art: null, title: '', message: 0, sweeping: 0 };
};

const drawProgress = () => {
  const { time, length } = songClock();
  mini.parts.progress.style.transform = `scaleX(${length > 0 ? Math.min(1, time / length) : 0})`;
};

const drawMini = () => {
  const { parts } = mini;
  const state = track();
  const title = state.title || 'Nothing playing';
  if (title !== mini.title) {
    if (mini.title) animate(parts.title, [{ transform: 'translateY(7px)', opacity: 0 }, { transform: 'none', opacity: 1 }], 320);
    mini.title = title;
    parts.title.classList.remove('moving');
    parts.title.replaceChildren(make('span', { textContent: title }));
    clearTimeout(mini.sweeping);
    mini.sweeping = setTimeout(() => { if (mini) sweep(mini.parts.title); }, 1800);
  }
  if (!mini.message) parts.artist.textContent = state.artist;
  parts.like.setAttribute('aria-pressed', String(state.like === 'like'));
  parts.box.classList.toggle('playing', state.playing);
  parts.box.classList.toggle('bare', !state.art);
  const cover = state.art;
  if (cover !== mini.art) {
    mini.art = cover;
    const layer = make('div');
    if (cover) layer.style.backgroundImage = `url(${JSON.stringify(cover)})`;
    if (!mini.square) blend(parts.backdrop, layer, cover, 500);
    blend(parts.art, cover ? make('img', { src: cover, alt: '', draggable: false }) : make('div'), cover, 350);
  }
  drawProgress();
};

// Only the window shrinks. The page keeps its full size, so it never lays
// itself out again, and the mini player covers the corner that is visible.
// `scale` is the monitor's scale; 0 turns the mini player off.
const setMini = ({ scale, width, height, square }) => {
  if (scale && !mini) {
    mini = buildMini(square);
    Object.assign(mini.host.style, { width: `${width}px`, height: `${height}px` });
    document.body.append(mini.host);
    if (square) animate(mini.parts.art, [{ transform: 'scale(1.06)', opacity: 0 }, { transform: 'none', opacity: 1 }], 380);
    else {
      animate(mini.parts.art, [{ transform: 'scale(.8)', opacity: 0 }, { transform: 'none', opacity: 1 }], 380);
      animate(mini.parts.side, [{ transform: 'translateX(14px)', opacity: 0 }, { transform: 'none', opacity: 1 }], 380);
    }
  } else if (!scale && mini) {
    clearTimeout(mini.sweeping);
    mini.host.remove();
    mini = null;
    const veil = make('div', { id: 'rustube-veil' });
    document.body.append(veil);
    animate(veil, [{ opacity: 1 }, { opacity: 1, offset: 0.25 }, { opacity: 0 }], 420, 'ease-out', 'forwards').then(() => veil.remove());
  }
  document.documentElement.classList.toggle('rustube-mini', Boolean(mini));
  if (mini) {
    // Undo Ctrl+plus/minus zoom, which would make it too big for the window.
    mini.host.style.zoom = String(scale / devicePixelRatio);
    drawMini();
  }
};
