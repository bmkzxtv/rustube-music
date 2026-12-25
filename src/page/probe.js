// Only added when debug logging is on (see log.rs). It writes frame
// timings and element names to the log. It never logs text from the page.
(() => {
  'use strict';
  if (location.hostname !== '__PLAYER_HOST__') return;
  const log = (text) => window.ipc.postMessage(JSON.stringify({ type: 'log', text: String(text).slice(0, 3000) }));
  window.addEventListener('error', (e) => log(`error ${e.message} ${e.filename}:${e.lineno}`));
  document.addEventListener('volumechange', (e) => {
    const player = document.getElementById('movie_player') || {};
    const sliders = [...document.querySelectorAll('#volume-slider, #expand-volume-slider')].map((x) => `${name(x)}=${x.value}`);
    log(`volume media=${e.target.volume.toFixed(2)} player=${player.getVolume && player.getVolume()} muted=${player.isMuted && player.isMuted()} ${sliders.join(' ')}`);
  }, true);
  const long = [];
  try {
    new PerformanceObserver((l) => l.getEntries().forEach((e) => long.push(Math.round(e.duration)))).observe({ type: 'longtask', buffered: true });
  } catch { /* not supported */ }
  let gaps = [];
  let previous = 0;
  const frame = (t) => {
    if (previous) gaps.push(t - previous);
    previous = t;
    // Measuring keeps the graphics card busy, so stop after three minutes.
    if (t < 180000) requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
  const reports = setInterval(() => {
    if (performance.now() > 180000) clearInterval(reports);
    if (document.visibilityState !== 'visible' || gaps.length < 10) { gaps = []; previous = 0; return; }
    const s = gaps.slice().sort((a, b) => a - b);
    const at = (p) => s[Math.min(s.length - 1, Math.floor(s.length * p))].toFixed(1);
    log(`frames n=${s.length} median=${at(.5)}ms p95=${at(.95)}ms p99=${at(.99)}ms worst=${at(1)}ms long=[${long.splice(0)}] size=${innerWidth}x${innerHeight}@${devicePixelRatio}`);
    gaps = [];
  }, 4000);
  // The browser's clock next to the player's, to see joined songs.
  let clocks = 0;
  document.addEventListener('timeupdate', (e) => {
    if (Date.now() - clocks < 15000) return;
    clocks = Date.now();
    const p = document.getElementById('movie_player') || {};
    const bar = document.querySelector('ytmusic-player-bar #progress-bar') || {};
    const n = (x) => (Number.isFinite(x) ? x.toFixed(3) : x);
    log(`clock media=${n(e.target.currentTime)}/${n(e.target.duration)} player=${n(p.getCurrentTime && p.getCurrentTime())}/${n(p.getDuration && p.getDuration())} bar=${bar.value}/${bar.max} live=${p.getVideoData && p.getVideoData().isLive}`);
  }, true);
  const name = (e) => `${e.localName}${e.id ? '#' + e.id : ''}${typeof e.className === 'string' && e.className ? '.' + e.className.trim().split(/\s+/).slice(0, 3).join('.') : ''}`;
  setTimeout(() => {
    const nav = performance.getEntriesByType('navigation')[0] || {};
    const paint = performance.getEntriesByType('paint').map((p) => `${p.name}=${Math.round(p.startTime)}`);
    log(`load response=${Math.round(nav.responseStart)}..${Math.round(nav.responseEnd)} interactive=${Math.round(nav.domInteractive)} sw=${Math.round(nav.workerStart)} dcl=${Math.round(nav.domContentLoadedEventEnd)} load=${Math.round(nav.loadEventEnd)} ${paint.join(' ')}`);
    const right = document.querySelector('ytmusic-nav-bar .right-content, ytmusic-nav-bar #right-content');
    const guide = document.querySelector('ytmusic-nav-bar [aria-pressed]');
    log(`guide ${guide ? name(guide.parentElement) + '>' + name(guide) + ' ' + guide.getAttribute('aria-pressed') : 'none'}`);
    log(`navbar right=${right ? name(right) : 'none'} children=${right ? [...right.children].map(name).join(' ') : ''}`);
    const bar = document.querySelector('ytmusic-player-bar');
    log(`bar play=${Boolean(bar && bar.querySelector('#play-pause-button'))} next=${Boolean(bar && bar.querySelector('.next-button'))} previous=${Boolean(bar && bar.querySelector('.previous-button'))} api=${Boolean((document.getElementById('movie_player') || {}).setVolume)} slider=${Boolean(document.getElementById('volume-slider'))}`);
    const n = (q) => document.querySelectorAll(q).length;
    const like = document.querySelector('ytmusic-player-bar ytmusic-like-button-renderer');
    log(`remote like=${like ? like.getAttribute('like-status') : 'none'} button=${n('ytmusic-player-bar ytmusic-like-button-renderer #button-shape-like button')} shuffle=${n('ytmusic-player-bar .shuffle')} queue=${n('ytmusic-player-queue ytmusic-player-queue-item')} twins=${n('ytmusic-player-queue #counterpart-renderer ytmusic-player-queue-item')} titled=${n('ytmusic-player-queue-item .song-title')} byline=${n('ytmusic-player-queue-item .byline')} plays=${n('ytmusic-player-queue-item ytmusic-play-button-renderer')} selected=${n('ytmusic-player-queue-item[selected]')} guide=${n('ytmusic-guide-entry-renderer')} guideplays=${n('ytmusic-guide-entry-renderer ytmusic-play-button-renderer')} guidetitles=${n('ytmusic-guide-entry-renderer .title')}`);
    const sideways = [...document.querySelectorAll('*')].filter((e) => e.scrollWidth > e.clientWidth + 2 && /auto|scroll/.test(getComputedStyle(e).overflowX));
    log(`sideways ${sideways.slice(0, 12).map((e) => `${name(e.parentElement)}>${name(e)} bar=${e.offsetHeight - e.clientHeight}`).join(' | ')}`);
  }, 9000);
})();
