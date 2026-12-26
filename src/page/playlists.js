// Part of the script that runs inside the YouTube Music page. See mod.rs.

// The listener's playlists in the slim menu of the Floating look, under Library.
// YouTube's slim menu has only its three pages. The covers come from the list
// that the Library shows; see browse.js. Without playlists there is no strip.

const strip = { items: [], asked: 0, tries: 0, drawn: '' };

// Playlists are pages whose name starts with VL.
const readPlaylists = (answer) => {
  const grid = inside(answer, 'gridRenderer') || inside(answer, 'gridContinuation') || {};
  const items = list(grid.items).map((entry) => entry && entry.musicTwoRowItemRenderer).filter(Boolean).map((card) => {
    const open = card.navigationEndpoint, id = open?.browseEndpoint?.browseId || '';
    const button = inside(card.thumbnailOverlay, 'musicPlayButtonRenderer');
    return /^VL./.test(id) && {
      id: id.slice(2), open, play: button?.playNavigationEndpoint || { watchPlaylistEndpoint: { playlistId: id.slice(2) } },
      name: words(card.title, 200), about: words(card.subtitle, 200), art: picture(card.thumbnailRenderer, 160),
    };
  }).filter((item) => item && item.name);
  return { items, next: tokenOf(grid) };
};

// The wide menu has them in the listener's own order, pinned ones first.
const inMenuOrder = (items) => {
  const menu = document.querySelector('ytmusic-guide-renderer');
  const order = [];
  const collect = (value, depth) => {
    if (!value || typeof value !== 'object' || depth > 12) return;
    const id = value.browseEndpoint?.browseId;
    if (/^VL./.test(id || '')) order.push(id.slice(2));
    else for (const part of Object.values(value)) collect(part, depth + 1);
  };
  try { collect(menu && (menu.data || menu.guideSections || menu.sections), 0); } catch { /* then as the Library has them */ }
  const place = (item) => { const at = order.indexOf(item.id); return at < 0 ? order.length : at; };
  return items.map((item, i) => [place(item), i, item]).sort((a, b) => a[0] - b[0] || a[1] - b[1]).map((entry) => entry[2]);
};

const goTo = (endpoint) => document.dispatchEvent(new CustomEvent('yt-navigate', { detail: { endpoint } }));

const loadPlaylists = async () => {
  strip.asked = Date.now();
  try {
    const first = readPlaylists(await service('/browse', { browseId: 'FEmusic_liked_playlists' }));
    const { items } = first;
    for (let { next } = first, page = 0; next && page < 4; page += 1) {
      const more = readPlaylists(await service('/browse', { continuation: next }));
      items.push(...more.items);
      next = more.next;
    }
    strip.items = inMenuOrder(items.filter((item, i) => items.findIndex((other) => other.id === item.id) === i));
    strip.tries = 0;
    drawPlaylists();
  } catch (error) {
    // What was there stays. At the start, try again a few times.
    if (!strip.items.length && (strip.tries += 1) < 4) strip.asked = Date.now() - AGAIN + 15000;
    post({ type: 'log', text: `playlists: ${String(error && error.message ? error.message : error).slice(0, 120)}` });
  }
};
const AGAIN = 20 * 60 * 1000;

// Which one is open as a page, and which one plays.
const openPlaylist = () => {
  if (document.querySelector('ytmusic-app-layout[player-page-open]')) return '';
  const { pathname, searchParams } = new URL(location.href);
  return pathname === '/playlist' ? searchParams.get('list') || '' : (/^\/browse\/VL(.+)/.exec(pathname) || [])[1] || '';
};
const playingPlaylist = () => {
  const now = queueItems().find((item) => item.hasAttribute('selected'));
  return now?.data?.navigationEndpoint?.watchEndpoint?.playlistId || '';
};

const buildStrip = () => {
  const host = make('div', { id: 'rustube-playlists' });
  const root = host.attachShadow({ mode: 'closed' });
  root.adoptedStyleSheets = [sheet(`
    :host { position: relative; display: flex; flex: 1; flex-direction: column; min-height: 0; color: #fff; font: 400 12px/16px var(--rb-font, Roboto), "Segoe UI", sans-serif; user-select: none; }
    :host(.empty) { display: none; }
    .line { flex: none; height: 1px; margin: 4px 18px 0; background: rgba(255, 255, 255, .18); }
    .scroll { flex: 1; min-height: 0; padding: 10px 8px; box-sizing: border-box; overflow-y: auto; scrollbar-width: none; overscroll-behavior: contain; --up: 0px; --down: 0px;
      mask-image: linear-gradient(transparent, #000 var(--up), #000 calc(100% - var(--down)), transparent calc(100% - var(--down) / 8)); }
    .scroll.up { --up: 26px; }
    .scroll.down { --down: 64px; }
    .item { position: relative; margin-bottom: 6px; border-radius: 12px; }
    .item:hover { background: rgba(255, 255, 255, .08); }
    .item.open { background: rgba(255, 255, 255, .14); }
    button { padding: 0; border: 0; background: none; color: inherit; font: inherit; cursor: pointer; }
    button:focus-visible { outline: 2px solid #fff; outline-offset: -2px; }
    .go { display: block; width: 100%; padding: 8px 0 7px; border-radius: 12px; }
    .cover { display: block; width: 48px; height: 48px; margin: 0 auto 6px; border-radius: 10px; background: rgba(255, 255, 255, .12); object-fit: cover; transition: scale .18s cubic-bezier(.2, .85, .25, 1); }
    .item:hover .cover { scale: 1.06; }
    .name { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; overflow: clip; overflow-clip-margin: 3px; font-size: 11.5px; line-height: 15px; text-align: center; overflow-wrap: anywhere; text-wrap: balance; }
    .item.open .name { font-weight: 500; }
    .item.plays .name { color: var(--rustube-accent); font-weight: 500; }
    .play { position: absolute; top: 17px; left: 50%; width: 30px; height: 30px; margin-left: -15px; border-radius: 50%; background: var(--rustube-accent); color: #000; opacity: 0; scale: .7; transition: opacity .14s, scale .18s cubic-bezier(.3, 1.6, .5, 1); }
    .play svg { display: block; width: 20px; height: 20px; margin: auto; }
    .item:hover .play, .play:focus-visible { opacity: 1; scale: 1; }
    .play:active { scale: .9; }
    .tip { position: fixed; z-index: 9; left: 0; top: 0; max-width: 320px; padding: 8px 12px; border-radius: 12px; background: #33333c; box-shadow: 0 8px 24px rgba(0, 0, 0, .45); font-size: 13px; line-height: 18px; pointer-events: none; transform: translateY(-50%); }
    .tip[hidden] { display: none; }
    .tip b { display: block; font-weight: 500; }
    .tip span { color: #c6c6cc; }
    @media (prefers-reduced-motion: reduce) { * { transition: none !important; } }
  `)];
  const scroll = make('div', { className: 'scroll' });
  const tip = make('div', { className: 'tip', hidden: true });
  scroll.setAttribute('role', 'list');
  scroll.setAttribute('aria-label', 'Your playlists');
  const fade = () => {
    scroll.classList.toggle('up', scroll.scrollTop > 2);
    scroll.classList.toggle('down', scroll.scrollTop + scroll.clientHeight < scroll.scrollHeight - 2);
  };
  let waiting = 0;
  const hideTip = () => { clearTimeout(waiting); tip.hidden = true; };
  scroll.addEventListener('scroll', () => { fade(); hideTip(); }, { passive: true });
  new ResizeObserver(fade).observe(scroll);
  scroll.addEventListener('mouseover', (event) => {
    const box = event.target.closest('.item');
    hideTip();
    if (!box) return;
    waiting = setTimeout(() => {
      const { right, top, height } = box.getBoundingClientRect(), { name, about } = box.playlist;
      tip.replaceChildren(make('b', { textContent: name, dir: 'auto' }), ...(about ? [make('span', { textContent: about, dir: 'auto' })] : []));
      tip.style.left = `${right + 16}px`;
      tip.style.top = `${top + height / 2}px`;
      tip.hidden = false;
    }, 350);
  });
  scroll.addEventListener('mouseleave', hideTip);
  scroll.addEventListener('mousedown', hideTip);
  root.append(make('div', { className: 'line' }), scroll, tip);
  return { host, scroll, fade };
};

const markPlaylists = () => {
  if (!strip.view) return;
  const open = openPlaylist(), plays = playingPlaylist();
  for (const box of strip.view.scroll.children) {
    const { id } = box.playlist;
    box.classList.toggle('open', id === open);
    box.classList.toggle('plays', id === plays);
    if (id === open) box.firstChild.setAttribute('aria-current', 'page');
    else box.firstChild.removeAttribute('aria-current');
  }
};

const drawPlaylists = () => {
  if (!strip.view) return;
  const { scroll, host, fade } = strip.view;
  const key = JSON.stringify(strip.items.map(({ id, name, art, about }) => [id, name, art, about]));
  if (key !== strip.drawn) {
    strip.drawn = key;
    scroll.replaceChildren(...strip.items.map((playlist) => {
      const blank = () => make('span', { className: 'cover' });
      const cover = playlist.art ? make('img', { className: 'cover', src: playlist.art, alt: '', loading: 'lazy', draggable: false }) : blank();
      cover.addEventListener('error', () => cover.replaceWith(blank()));
      const go = make('button', { type: 'button', className: 'go' }, cover,
        make('span', { className: 'name', textContent: playlist.name, dir: 'auto' }));
      go.addEventListener('click', () => { goTo(playlist.open); setTimeout(markPlaylists, 300); });
      const play = make('button', { type: 'button', className: 'play' }, svg(icons.play));
      play.setAttribute('aria-label', `Play ${playlist.name}`);
      play.addEventListener('click', () => { forgetPlaying(); goTo(playlist.play); setTimeout(markPlaylists, 1500); });
      const box = make('div', { className: 'item' }, go, play);
      box.setAttribute('role', 'listitem');
      box.playlist = playlist;
      return box;
    }));
    animate(scroll, FADE_IN, 260);
  }
  host.classList.toggle('empty', !strip.items.length);
  markPlaylists();
  fade();
};

// Called again and again, because YouTube may build its menu anew.
const placePlaylists = (floating) => {
  const menu = floating && document.querySelector('ytmusic-app #mini-guide');
  if (!menu) {
    if (strip.view && !floating) strip.view.host.remove();
    return;
  }
  if (!strip.view) {
    strip.view = buildStrip();
    drawPlaylists();
  }
  if (strip.view.host.parentNode !== menu) menu.append(strip.view.host);
  // Nobody sees it while the wide menu is open.
  if (menu.offsetWidth && Date.now() - strip.asked > AGAIN) loadPlaylists();
  markPlaylists();
};

// A new playlist, a new name or a new cover: all of that happens in the Library
// or on the playlist's own page.
let cameFrom = '';
if (window.navigation) {
  navigation.addEventListener('currententrychange', () => {
    const at = location.pathname;
    const changed = at !== cameFrom && [at, cameFrom].some((path) => path.startsWith('/library'));
    cameFrom = at;
    if (!strip.view || !strip.view.host.isConnected) return;
    setTimeout(markPlaylists, 60);
    if (changed && Date.now() - strip.asked > 10000) setTimeout(loadPlaylists, 1500);
  });
}
