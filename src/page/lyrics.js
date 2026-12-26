// Part of the script that runs inside the YouTube Music page. See mod.rs.

// Lyrics that follow the song, on the Now Playing screen. The app finds them; this
// file only shows them.

let lyrics = null; // while they show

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
  const button = (label, title, seconds) => {
    const b = make('button', { type: 'button', title, textContent: label });
    b.setAttribute('aria-label', title);
    b.addEventListener('click', () => {
      moveLyrics(Math.round((lyrics.offset + seconds) * 10) / 10);
      post({ type: 'timing', id: videoId(), seconds: lyrics.offset });
    });
    return b;
  };
  const view = {
    scroll: make('div', { className: 'scroll' }),
    lines: make('div', { className: 'lines' }),
    message: make('div', { className: 'message' }),
    shift: make('span', { className: 'shift' }),
    source: make('div', { className: 'source' }),
    times: [],
    offset: 0,
    current: -1,
    touched: 0,
    timer: 0,
  };
  view.scroll.append(view.lines);
  // Stop following for a moment when the person scrolls by hand.
  for (const type of ['wheel', 'touchmove']) {
    view.scroll.addEventListener(type, () => { view.touched = Date.now(); stop(view.lines); }, { passive: true });
  }
  now.words.replaceChildren(view.scroll, view.message);
  now.tools.replaceChildren(
    button('Earlier', 'Show each line half a second earlier', 0.5),
    view.shift,
    button('Later', 'Show each line half a second later', -0.5));
  return view;
};
// 'synced' shows the buttons for the timing, 'plain' has smaller lines.
const lyricsKind = (kind) => {
  now.head.classList.toggle('synced', kind === 'synced');
  now.words.classList.toggle('plain', kind === 'plain');
};

// Positive shows the lines earlier.
const moveLyrics = (seconds) => {
  lyrics.offset = seconds;
  lyrics.shift.textContent = `${seconds > 0 ? '+' : ''}${seconds.toFixed(1)} s`;
  followLyrics();
};

const showMessage = (text) => {
  lyricsKind('');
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
    lyricsKind('synced');
    lyrics.message.textContent = '';
    lyrics.times = data.lines.map(([seconds]) => seconds);
    lyrics.lines.replaceChildren(...data.lines.map(([seconds, text]) => line(text, seconds)));
    lyrics.current = -2;
    lyrics.scroll.scrollTop = 0;
    moveLyrics(Number(data.timing) || 0);
  } else if (data.state === 'plain') {
    showMessage('');
    lyricsKind('plain');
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
    lyrics.lines.append(lyrics.source);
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
  const time = songClock().time + lyrics.offset + 0.15;
  let index = -1;
  while (index + 1 < lyrics.times.length && lyrics.times[index + 1] <= time) index += 1;
  if (index !== lyrics.current) {
    const lines = lyrics.lines.children;
    const fresh = lyrics.current === -2; // they have only just come
    if (lines[lyrics.current]) lines[lyrics.current].classList.remove('now');
    lyrics.current = index;
    if (lines[index]) lines[index].classList.add('now');
    if (Date.now() - lyrics.touched > 4000) {
      const top = lines[Math.max(index, 0)].offsetTop - lyrics.scroll.clientHeight * 0.3;
      if (fresh) lyrics.scroll.scrollTop = top;
      else glide(lyrics.scroll, lyrics.lines, top);
    }
  }
  // Wake exactly when the next line starts.
  const next = lyrics.times[index + 1];
  if (next !== undefined && !m.paused) {
    lyrics.timer = setTimeout(followLyrics, Math.min(1000, ((next - time) * 1000) / (m.playbackRate || 1) + 10));
  }
};
for (const type of ['timeupdate', 'seeked', 'playing']) {
  document.addEventListener(type, () => { if (lyrics && document.visibilityState === 'visible') followLyrics(); }, true);
}

const openLyrics = () => {
  lyrics = buildLyrics();
  animate(lyrics.scroll, [{ opacity: 0, transform: 'translateY(18px)' }, { opacity: 1, transform: 'none' }], 420);
  const { title, live } = track();
  showLyrics({ state: live ? 'live' : title ? 'loading' : 'idle' });
  post({ type: 'lyrics', open: true });
};
const closeLyrics = () => {
  if (!lyrics) return;
  clearTimeout(lyrics.timer);
  lyricsKind('');
  lyrics = null;
  post({ type: 'lyrics', open: false });
};

const songChanged = () => {
  nowSongChanged();
  if (lyrics) showLyrics({ state: lastSong === '|' ? 'idle' : 'loading' });
};
