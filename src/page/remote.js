// Part of the script that runs inside the YouTube Music page. See mod.rs.

// What the phone page can do beyond the basic controls. Everything goes through
// the buttons and lists that are already on the page. browse.js has the rest.

const textOf = (element, selector) => {
  const found = element.querySelector(selector);
  return found ? String(found.textContent).trim().replace(/\s+/g, ' ').slice(0, 120) : '';
};
const queueItems = () => Array.from(document.querySelectorAll('ytmusic-player-queue ytmusic-player-queue-item'))
  .filter((item) => !item.closest('#counterpart-renderer'));
const pressPlay = (item) => {
  const button = item && item.querySelector('ytmusic-play-button-renderer');
  if (button) { forgetPlaying(); button.click(); }
};

const sendLists = () => post({
  type: 'lists',
  queue: queueItems().slice(0, 200).map((item) => {
    const { thumbnail, lengthText } = item.data || {};
    return {
      title: textOf(item, '.song-title'),
      artist: textOf(item, '.byline'),
      art: picture({ thumbnail }, 160),
      length: words(lengthText),
      now: item.hasAttribute('selected'),
    };
  }),
});

const rate = (kind) => {
  const press = document.querySelector(`ytmusic-player-bar ytmusic-like-button-renderer #button-shape-${kind} button`)
    || document.querySelector(`ytmusic-player-bar ytmusic-like-button-renderer .${kind}`);
  if (press) press.click();
  setTimeout(report, 500);
};

const remoteCommands = {
  like: () => rate('like'),
  dislike: () => rate('dislike'),
  repeat: () => { click('.repeat'); setTimeout(report, 300); },
  shuffle: () => { click('.shuffle'); setTimeout(sendLists, 800); },
  lists: sendLists,
  'play-queue': (index) => { pressPlay(queueItems()[index]); setTimeout(sendLists, 1200); },
};
