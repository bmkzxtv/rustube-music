// Part of the script that runs inside the YouTube Music page. See mod.rs.

// Tells the app what is playing.

const artwork = () => {
  const covers = (session && session.metadata && session.metadata.artwork) || [];
  return covers.length ? covers[covers.length - 1].src : '';
};

const videoId = () => {
  const p = player();
  const data = p && p.getVideoData && p.getVideoData();
  return (data && data.video_id) || '';
};

// A live stream has no length of its own.
const isLive = () => {
  const m = media();
  const p = player();
  const data = p && p.getVideoData && p.getVideoData();
  return Boolean(m && (m.duration === Infinity || (data && data.isLive === true)));
};

const likeStatus = () => {
  const buttons = document.querySelector('ytmusic-player-bar ytmusic-like-button-renderer');
  const status = buttons && buttons.getAttribute('like-status');
  return { LIKE: 'like', DISLIKE: 'dislike' }[status] || 'none';
};

const repeatMode = () => {
  const bar = document.querySelector('ytmusic-player-bar');
  return { ALL: 'all', ONE: 'one' }[bar && bar.getAttribute('repeat-mode')] || 'off';
};

const track = () => {
  const m = media();
  const info = (session && session.metadata) || {};
  const text = (value) => String(value || '').slice(0, 300);
  const live = isLive();
  return {
    playing: Boolean(m && !m.paused && !m.ended),
    title: text(info.title),
    artist: text(info.artist),
    album: text(info.album),
    art: artwork().slice(0, 500),
    id: videoId(),
    duration: live ? 0 : Math.round(songClock().length * 10) / 10,
    live,
    volume: getVolume(),
    like: likeStatus(),
    repeat: repeatMode(),
    names: info.title ? englishNames(videoId()) : null,
  };
};

let last = '';
let lastSong = '';
let lastLive = false;
let recheck = 0;
// The position is only sent along with a change. The app counts on from there.
const report = (force) => {
  const state = track();
  const key = JSON.stringify(state);
  if (key !== last || force === true) {
    last = key;
    post({ type: 'state', ...state, position: Math.round(songClock().time * 10) / 10 });
  }
  const song = `${state.title}|${state.artist}`;
  if (song !== lastSong) {
    lastSong = song;
    songChanged();
    lastLive = false;
    // The name can arrive a moment before the player's clock starts again.
    clearTimeout(recheck);
    recheck = setTimeout(() => { if (track().playing) report(true); }, 1500);
  }
  if (state.live !== lastLive) {
    lastLive = state.live;
    if (state.live && lyrics) showLyrics({ state: 'live' });
  }
  if (mini) drawMini();
};

// Between two tracks the player stops for a moment. Wait before reporting so
// that the app does not treat every track change as a pause.
let timer = 0;
let forced = false;
const soon = (ms, force = false) => {
  forced = forced || force;
  clearTimeout(timer);
  timer = setTimeout(() => {
    const now = forced;
    forced = false;
    report(now);
  }, ms);
};
for (const type of ['play', 'playing', 'loadedmetadata']) {
  document.addEventListener(type, () => soon(150, true), true);
}
for (const type of ['pause', 'ended', 'emptied']) {
  document.addEventListener(type, () => soon(700, true), true);
}
document.addEventListener('seeked', () => soon(150, true), true);
document.addEventListener('volumechange', () => { if (!fading) soon(200); }, true);

// The very last song has no next one to notice it by.
document.addEventListener('ended', () => {
  if (!stopAtEnd) return;
  setTimeout(() => {
    if (!stopAtEnd || track().playing) return;
    stopAtEnd = false;
    post({ type: 'stopped' });
  }, 3000);
}, true);

let checked = 0;
let playingId = '';
let left = Infinity;
document.addEventListener('timeupdate', (event) => {
  const m = event.target;
  const id = videoId();
  const { time, length } = songClock();
  // With joined songs, the next one can start before the end was noticed.
  const next = id !== playingId;
  const passed = next && left < 2;
  playingId = id;
  left = length > 5 ? length - time : Infinity;
  if (stopAtEnd && !m.paused && (left < 0.8 || passed)) {
    stopAtEnd = false;
    pause(m);
    post({ type: 'stopped' });
  }
  if (mini) drawProgress();
  if (now) drawSong();
  // Names and likes can change a little later than the song itself.
  if (!m.paused && (next || Date.now() - checked > 2000)) {
    checked = Date.now();
    report();
  }
}, true);
