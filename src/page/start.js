// Part of the script that runs inside the YouTube Music page. See mod.rs.

// Everything the app can ask the page to do.
const commands = {
  toggle: () => setPlaying(!isPlaying()),
  'set-playing': (on) => setPlaying(Boolean(on)),
  next: () => { forgetPlaying(); run('nexttrack', () => click('.next-button')); },
  previous: () => { forgetPlaying(); run('previoustrack', () => click('.previous-button')); },

  volume: (step) => setVolume(getVolume() + step),
  'set-volume': (level) => setVolume(level),
  seek: (seconds) => seek(seconds),

  // Sleep timer: turn the sound down over six seconds, then pause.
  fade() {
    const m = media();
    if (!m || m.paused || fading) return;
    const volume = m.volume;
    const start = performance.now();
    fading = setInterval(() => {
      const left = 1 - (performance.now() - start) / 6000;
      if (left > 0 && !m.paused) {
        m.volume = volume * left;
        return;
      }
      clearInterval(fading);
      if (!m.paused) pause(m);
      // `fading` stays set until then, so that nobody is told of the low volume.
      setTimeout(() => { m.volume = volume; fading = 0; }, 400);
    }, 60);
  },
  'stop-at-end': (on) => { stopAtEnd = Boolean(on); },
  mini: (data) => setMini(data),
  names: (on) => setArabic(on === true),
  'toggle-lyrics': () => { if (!mini) toggleLyrics(); },
  lyrics: (data) => (['missing', 'offline'].includes(data.state) ? showOwnLyrics(data) : showLyrics(data)),
  timing: ({ id, seconds }) => { if (lyrics && id === videoId()) moveLyrics(seconds); },
  eq: (settings) => setEqualiser(settings),
  frame: (data) => applyFrame(data),
  font: (files) => useFont(files),
  ...remoteCommands,
  ...browseCommands,
};

Object.defineProperty(window, '__rustube', {
  value: (name, argument) => {
    if (Object.prototype.hasOwnProperty.call(commands, name)) commands[name](argument);
  },
});

// Typing, YouTube's menus and its dialogs have the first right to the Escape key.
const escapeIsNeeded = (event) => {
  const at = event.composedPath()[0];
  return /^(input|textarea)$/i.test(at.localName) || at.isContentEditable
    || [...document.querySelectorAll('ytmusic-popup-container :is(tp-yt-iron-dropdown, tp-yt-paper-dialog)')].some((e) => e.offsetWidth);
};

window.addEventListener('keydown', (event) => {
  if (event.ctrlKey && !event.altKey && !event.shiftKey && event.code === 'KeyM') {
    event.preventDefault();
    event.stopImmediatePropagation();
    if (!event.repeat) post({ type: 'mini' });
  } else if (event.ctrlKey && !event.altKey && !event.shiftKey && event.code === 'KeyL') {
    event.preventDefault();
    event.stopImmediatePropagation();
    if (!event.repeat && !mini) toggleLyrics();
  } else if (event.code === 'Escape' && mini) {
    event.preventDefault();
    post({ type: 'mini' });
  } else if (event.code === 'Escape' && now && !escapeIsNeeded(event)) {
    event.preventDefault();
    event.stopImmediatePropagation();
    closeNow();
  } else if (event.code === 'Escape' && frame.panel && !escapeIsNeeded(event)) {
    post({ type: 'panel' });
  }
}, true);

const ready = () => {
  addStyle();
  post({ type: 'ready' });
  // The page builds its top bar late and may rebuild it.
  let soon = 60;
  const look = () => {
    if (checkBar() || (soon -= 1) < 0) setInterval(() => {
      if (document.visibilityState !== 'visible' || mini) return;
      addStyle();
      checkBar();
    }, 1500);
    else setTimeout(look, 150);
  };
  look();
  handOverTiming();
  report();
  setTimeout(checkHealth, 30000);
};
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', ready);
else ready();
