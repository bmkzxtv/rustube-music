// Part of the script that runs inside the YouTube Music page. See mod.rs.

// YouTube changes its page now and then. This looks for everything Rustube Music
// relies on and tells the app what is gone, in words for the settings window.

const every = (object, names) => Boolean(object) && names.every((name) => typeof object[name] === 'function');
const inBar = (selector) => Boolean(document.querySelector(`ytmusic-player-bar ${selector}`));
const NEEDED = {
  'Play and pause': () => inBar('#play-pause-button'),
  'Next and previous': () => inBar('.next-button') && inBar('.previous-button'),
  'Volume, seeking and timed lyrics': () => every(player(), ['getCurrentTime', 'getDuration', 'getVolume', 'setVolume', 'getVideoData']),
  'Like and dislike': () => inBar('ytmusic-like-button-renderer'),
  'Shuffle and repeat': () => inBar('.shuffle') && inBar('.repeat'),
  'The queue on your phone': () => {
    const element = document.querySelector('#queue');
    return queueItems().length > 0 && every(element, ['dispatch']) && Boolean(element.queue && element.queue.store);
  },
  'Home, Library and search on your phone': () => every((document.querySelector('ytmusic-app') || {}).networkManager, ['fetch']),
  'The buttons at the top right': () => panelButton.isConnected,
  'The Now Playing screen': () => nowFits(),
  'Song names in Arabic': () => !namesFailed,
};
const missingParts = () => Object.keys(NEEDED).filter((name) => {
  try { return !NEEDED[name](); } catch { return true; }
});

// Only while a song is loaded, because before that the page is not finished.
// Something must be missing twice, half a minute apart, to count.
let suspects = [];
const checkHealth = () => {
  if (!track().title) {
    setTimeout(checkHealth, 30000);
    return;
  }
  const missing = missingParts();
  const gone = missing.filter((name) => suspects.includes(name));
  const again = missing.length > gone.length;
  suspects = missing;
  if (again) setTimeout(checkHealth, 30000);
  else post({ type: 'health', missing: gone });
};
