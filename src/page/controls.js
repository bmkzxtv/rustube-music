// Part of the script that runs inside the YouTube Music page. See mod.rs.

const post = (message) => window.ipc.postMessage(JSON.stringify(message));

// The page registers handlers for the keyboard's media keys. Remember them so
// the app's buttons do exactly what the media keys do.
const handlers = Object.create(null);
const session = navigator.mediaSession;
if (session && session.setActionHandler) {
  const register = session.setActionHandler.bind(session);
  session.setActionHandler = (action, handler) => {
    register(action, handler);
    handlers[action] = handler;
  };
}

const media = () => {
  const all = Array.from(document.querySelectorAll('video, audio'));
  return all.find((m) => !m.paused && !m.ended) || all.find((m) => m.currentSrc) || null;
};

const click = (selector) => {
  const bar = document.querySelector('ytmusic-player-bar');
  const found = bar && bar.querySelector(selector);
  if (!found) return false;
  (found.querySelector('button') || found).click(); // it may only wrap the button
  return true;
};

const run = (action, fallback) => {
  if (typeof handlers[action] === 'function') handlers[action]({ action });
  else fallback();
};

const pause = (m) => run('pause', () => m.pause());

const isPlaying = () => {
  const m = media();
  return Boolean(m && !m.paused && !m.ended);
};
// Looks whether it worked. If not, it asks YouTube's player directly, and then
// presses the page's own button. That button switches, so it must not be pressed
// while a song is still loading, or it would stop it.
let asked = 0;
let waiting = null; // what was asked for and has not been checked yet
// For everything that starts a song: an earlier pause must not stop it.
const forgetPlaying = () => { asked += 1; waiting = null; };
const setPlaying = (wanted) => {
  // YouTube lets a song fade out before it stops. Until then it still plays, so a
  // quick second tap must not count as done.
  if (isPlaying() === wanted && waiting !== !wanted) {
    report(true); // whoever asked did not know
    return;
  }
  forgetPlaying();
  const mine = asked;
  waiting = wanted;
  const m = media();
  if (!m) click('#play-pause-button');
  else if (wanted) run('play', () => m.play().catch(() => {}));
  else {
    // Once it has stopped, whatever starts next was meant to.
    m.addEventListener('pause', () => { if (mine === asked) forgetPlaying(); }, { once: true });
    pause(m);
  }
  const failed = () => mine === asked && isPlaying() !== wanted;
  const done = () => { if (mine === asked) waiting = null; };
  setTimeout(() => {
    if (!failed()) {
      done();
      return;
    }
    post({ type: 'log', text: `asked again to ${wanted ? 'play' : 'pause'}` });
    const p = player();
    const name = wanted ? 'playVideo' : 'pauseVideo';
    if (p && typeof p[name] === 'function') p[name]();
    setTimeout(() => {
      const loading = p && typeof p.getPlayerState === 'function' && p.getPlayerState() === 3;
      if (failed() && !loading) click('#play-pause-button');
      done();
      setTimeout(() => report(true), 700);
    }, 1500);
  }, 1200);
};

// The player's own volume is used, so its slider and memory stay correct.
const player = () => document.getElementById('movie_player');
const getVolume = () => {
  const p = player();
  const m = media();
  if (p && p.getVolume) return Math.round(p.getVolume());
  return m ? Math.round(m.volume * 100) : 100;
};
const setVolume = (wanted) => {
  const level = Math.max(0, Math.min(100, Math.round(wanted)));
  const p = player();
  const m = media();
  if (p && p.setVolume) {
    if (level > 0 && p.isMuted && p.isMuted()) p.unMute();
    p.setVolume(level);
    for (const id of ['volume-slider', 'expand-volume-slider']) {
      const slider = document.getElementById(id);
      if (slider) slider.value = level;
    }
  } else if (m) {
    m.volume = level / 100;
  }
};

// YouTube joins songs without a gap by adding the next one to the same media
// element. That element's time and length then cover all of them. The player
// knows where the song itself is.
const songClock = () => {
  const m = media();
  if (!m) return { time: 0, length: 0 };
  const p = player();
  const ask = (name) => {
    const value = p && typeof p[name] === 'function' ? p[name]() : null;
    return Number.isFinite(value) && value >= 0 ? value : null;
  };
  const time = ask('getCurrentTime');
  const length = ask('getDuration');
  if (time !== null && length) return { time, length };
  return { time: m.currentTime, length: Number.isFinite(m.duration) ? m.duration : 0 };
};

const seek = (seconds) => {
  const { length } = songClock();
  if (!length) return;
  const seekTime = Math.max(0, Math.min(length - 0.5, seconds));
  const p = player();
  if (typeof handlers.seekto === 'function') handlers.seekto({ action: 'seekto', seekTime });
  else if (p && p.seekTo) p.seekTo(seekTime, true);
  else media().currentTime = seekTime;
};

let stopAtEnd = false;
let fading = 0;
