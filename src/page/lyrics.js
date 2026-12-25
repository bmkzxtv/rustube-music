// Part of the script that runs inside the YouTube Music page. See mod.rs.

// Lyrics that follow the song. The app finds them; this file only shows them.

let lyrics = null; // the open view, or null

// Before version 0.5 the page itself kept how far each song's lyrics were moved.
const handOverTiming = () => {
  const old = 'rustune-lyrics-shift';
  try {
    for (const [id, seconds] of Object.entries(JSON.parse(localStorage.getItem(old)) || {})) {
      post({ type: 'timing', id, seconds: Number(seconds) || 0 });
    }
    localStorage.removeItem(old);
  } catch { /* nothing to hand over */ }
};

const buildLyrics = () => {
  const host = make('div', { id: 'rustube-lyrics' });
  const root = host.attachShadow({ mode: 'closed' });
  root.adoptedStyleSheets = [sheet(`
    :host { font-family: var(--rb-font, "YouTube Sans"), Roboto, "Segoe UI", sans-serif; color: #fff; overflow: hidden; }
    /* Not on :host, where the page's own "background: transparent" wins. */
    .view { position: absolute; inset: 0; background: #0b0b0d; }
    .backdrop { position: absolute; inset: -80px; }
    .backdrop div { position: absolute; inset: 0; background: center / cover; filter: blur(60px) brightness(.34) saturate(1.4); }
    .scroll { position: absolute; inset: 56px 0 var(--rb-tail, 0px); overflow-y: auto; scrollbar-width: none; mask-image: linear-gradient(transparent, #000 14%, #000 82%, transparent); }
    .lines { box-sizing: border-box; max-width: 860px; margin: 0 auto; padding: 34vh 40px 44vh; }
    .line { display: block; width: 100%; margin: 0; padding: 9px 0; border: 0; background: none; color: inherit; font: inherit;
      font-size: clamp(22px, 2.7vw, 36px); font-weight: 700; line-height: 1.3; text-align: start; opacity: .34; cursor: pointer;
      transform: scale(.93); transform-origin: left center; transition: opacity .35s, transform .62s cubic-bezier(.2, .85, .25, 1); }
    .line:dir(rtl) { transform-origin: right center; }
    .line:hover { opacity: .7; }
    .line.now { opacity: 1; transform: none; }
    .line:focus-visible { outline: 2px solid #fff; outline-offset: 4px; }
    .plain .line { font-size: 20px; font-weight: 500; opacity: .92; cursor: default; padding: 4px 0; transform: none; }
    .plain .lines { padding-top: 34px; }
    .message { position: absolute; inset: 0; display: grid; place-content: center; padding: 40px; text-align: center; font-size: 20px; line-height: 1.5; }
    .message:empty { display: none; }
    .tools { position: absolute; top: 16px; right: 20px; display: flex; align-items: center; gap: 4px; }
    .tools button { height: 36px; min-width: 36px; padding: 0 12px; border: 0; border-radius: 18px; background: rgba(255,255,255,.1); color: #fff; font: 500 14px var(--rb-font, Roboto), "Segoe UI", sans-serif; cursor: pointer; }
    .tools button:hover { background: rgba(255,255,255,.2); }
    .tools button:focus-visible { outline: 2px solid #fff; }
    .tools .close { padding: 0 7px; }
    .tools svg { display: block; width: 22px; height: 22px; }
    .shift { min-width: 52px; text-align: center; font: 14px var(--rb-font, Roboto), "Segoe UI", sans-serif; opacity: .8; }
    .timing { display: none; align-items: center; gap: 4px; margin-right: 8px; }
    .synced .timing { display: flex; }
    .source { position: absolute; bottom: calc(12px + var(--rb-tail, 0px)); left: 20px; font: 13px var(--rb-font, Roboto), "Segoe UI", sans-serif; opacity: .55; }
    @media (prefers-reduced-motion: reduce) { .line { transition: none; } }
  `)];
  const button = (label, title, action, ...content) => {
    const b = make('button', { type: 'button', title }, ...(content.length ? content : [label]));
    b.setAttribute('aria-label', title);
    b.addEventListener('click', action);
    return b;
  };
  const view = {
    host,
    backdrop: make('div', { className: 'backdrop' }),
    scroll: make('div', { className: 'scroll' }),
    lines: make('div', { className: 'lines' }),
    message: make('div', { className: 'message' }),
    shift: make('span', { className: 'shift' }),
    source: make('div', { className: 'source' }),
    box: make('div', { className: 'view' }),
    times: [],
    offset: 0,
    current: -1,
    touched: 0,
    timer: 0,
  };
  const nudge = (seconds) => {
    moveLyrics(Math.round((view.offset + seconds) * 10) / 10);
    post({ type: 'timing', id: videoId(), seconds: view.offset });
  };
  const close = button('', 'Close lyrics (Esc)', () => toggleLyrics(false), svg(icons.close));
  close.className = 'close';
  view.scroll.append(view.lines);
  view.box.append(view.backdrop, view.scroll, view.message, view.source,
    make('div', { className: 'tools' },
      make('div', { className: 'timing' },
        button('Earlier', 'Show each line half a second earlier', () => nudge(0.5)),
        view.shift,
        button('Later', 'Show each line half a second later', () => nudge(-0.5))),
      close));
  // Stop following for a moment when the person scrolls by hand.
  for (const type of ['wheel', 'touchmove']) {
    view.scroll.addEventListener(type, () => { view.touched = Date.now(); stop(view.lines); }, { passive: true });
  }
  root.append(view.box);
  return view;
};

// Positive shows the lines earlier.
const moveLyrics = (seconds) => {
  lyrics.offset = seconds;
  lyrics.shift.textContent = seconds ? `${seconds > 0 ? '+' : ''}${seconds} s` : 'In time';
  followLyrics();
};

const drawBackdrop = () => {
  const cover = artwork();
  const layer = make('div');
  if (cover) layer.style.backgroundImage = `url(${JSON.stringify(cover)})`;
  blend(lyrics.backdrop, layer, cover, 700);
};

const showMessage = (text) => {
  lyrics.box.className = 'view';
  lyrics.lines.replaceChildren();
  lyrics.times = [];
  lyrics.source.textContent = '';
  lyrics.message.textContent = text;
};

// `data` is { state, lines: [[seconds, text]], plain, timing } from the app.
const showLyrics = (data) => {
  if (!lyrics) return;
  // A pause has no direction of its own, so it follows the rest of the song.
  const words = data.plain || (data.lines || []).map(([, text]) => text).join('');
  const side = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefc]/.test(words) ? 'rtl' : 'ltr';
  const line = (text, seconds) => {
    const pause = !/[^\s♪]/.test(text);
    const element = make('button', { type: 'button', className: 'line', dir: pause ? side : 'auto' });
    // Without timing, an empty line only separates two verses.
    element.textContent = pause ? (seconds === undefined ? '\u00a0' : '♪') : text;
    if (seconds === undefined) element.tabIndex = -1;
    else element.addEventListener('click', () => { lyrics.touched = 0; seek(seconds - lyrics.offset); });
    return element;
  };
  if (data.state === 'synced') {
    lyrics.box.className = 'view synced';
    lyrics.message.textContent = '';
    lyrics.times = data.lines.map(([seconds]) => seconds);
    lyrics.lines.replaceChildren(...data.lines.map(([seconds, text]) => line(text, seconds)));
    lyrics.current = -2;
    lyrics.scroll.scrollTop = 0;
    moveLyrics(Number(data.timing) || 0);
  } else if (data.state === 'plain') {
    showMessage('');
    lyrics.box.className = 'view plain';
    lyrics.lines.replaceChildren(...data.plain.split('\n').map((text) => line(text)));
    lyrics.scroll.scrollTop = 0;
  } else {
    showMessage({
      loading: 'Looking for lyrics…',
      instrumental: 'This one is instrumental.',
      live: 'This is a live stream, so there are no lyrics to follow.',
      missing: 'No lyrics found for this song.',
      offline: 'Could not reach the lyrics service. Close and open lyrics to try again.',
      idle: 'Play a song to see its lyrics.',
    }[data.state] || '');
  }
  if (data.state === 'synced' || data.state === 'plain') {
    lyrics.source.textContent = data.source || (data.state === 'plain' ? 'Lyrics from LRCLIB, without timing' : 'Lyrics from LRCLIB');
  }
};

// LRCLIB has none or is down. YouTube Music may have them, without timing.
const showOwnLyrics = async (data) => {
  const id = videoId();
  const own = await ownLyrics(id).catch(() => null);
  if (videoId() === id) showLyrics(own ? { state: 'plain', plain: own.text, source: own.source } : data);
};

const followLyrics = () => {
  if (!lyrics || !lyrics.times.length) return;
  clearTimeout(lyrics.timer);
  const m = media();
  if (!m) return;
  const now = songClock().time + lyrics.offset + 0.15;
  let index = -1;
  while (index + 1 < lyrics.times.length && lyrics.times[index + 1] <= now) index += 1;
  if (index !== lyrics.current) {
    const lines = lyrics.lines.children;
    const fresh = lyrics.current === -2; // they have only just come
    if (lines[lyrics.current]) lines[lyrics.current].classList.remove('now');
    lyrics.current = index;
    if (lines[index]) lines[index].classList.add('now');
    if (Date.now() - lyrics.touched > 4000) {
      const top = lines[Math.max(index, 0)].offsetTop - lyrics.scroll.clientHeight * 0.38;
      if (fresh) lyrics.scroll.scrollTop = top;
      else glide(lyrics.scroll, lyrics.lines, top);
    }
  }
  // Wake exactly when the next line starts.
  const next = lyrics.times[index + 1];
  if (next !== undefined && !m.paused) {
    lyrics.timer = setTimeout(followLyrics, Math.min(1000, ((next - now) * 1000) / (m.playbackRate || 1) + 10));
  }
};
for (const type of ['timeupdate', 'seeked', 'playing']) {
  document.addEventListener(type, () => { if (lyrics && document.visibilityState === 'visible') followLyrics(); }, true);
}

const toggleLyrics = (on = !lyrics) => {
  if (on === Boolean(lyrics)) return;
  if (on) {
    lyrics = buildLyrics();
    document.body.append(lyrics.host);
    animate(lyrics.host, FADE_IN, 220, 'ease');
    animate(lyrics.scroll, [{ transform: 'translateY(26px)' }, { transform: 'none' }], 420);
    drawBackdrop();
    const { title, live } = track();
    showLyrics({ state: live ? 'live' : title ? 'loading' : 'idle' });
  } else {
    clearTimeout(lyrics.timer);
    const { host } = lyrics;
    lyrics = null;
    host.style.pointerEvents = 'none';
    animate(host, [{ opacity: 1 }, { opacity: 0 }], 160, 'ease-in', 'forwards').then(() => host.remove());
  }
  lyricsButton.setAttribute('aria-pressed', String(on));
  post({ type: 'lyrics', open: on });
};

const songChanged = () => {
  if (!lyrics) return;
  drawBackdrop();
  showLyrics({ state: lastSong === '|' ? 'idle' : 'loading' });
};
