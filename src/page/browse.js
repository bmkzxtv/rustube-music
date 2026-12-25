// Part of the script that runs inside the YouTube Music page. See mod.rs.

// Home, Explore, Library, search, albums, artists and playlists for the phone.
// The page's own data service answers, signed in as the person is. This file
// only turns its answers into something small: titles, pictures and where a tap
// leads. It reads; it never changes the account.

const service = async (address, body) => {
  for (let tries = 0; tries < 40; tries += 1) {
    const app = document.querySelector('ytmusic-app');
    if (app && app.networkManager) return app.networkManager.fetch(address, body);
    await new Promise((done) => setTimeout(done, 200)); // the page is still starting
  }
  throw new Error('The player is still loading');
};

// YouTube writes text as a list of parts, each with its own link.
const words = (text, most = 400) => (text && Array.isArray(text.runs) ? text.runs.map((r) => r.text).join('') : (text && text.simpleText) || '').slice(0, most);
const only = (object) => (object && typeof object === 'object' ? object[Object.keys(object)[0]] : undefined);
const list = (value) => (Array.isArray(value) ? value : []);

// The first thing called `key` anywhere inside.
const inside = (object, key) => {
  if (!object || typeof object !== 'object') return undefined;
  if (!Array.isArray(object) && object[key] !== undefined) return object[key];
  for (const value of Object.values(object)) {
    const found = inside(value, key);
    if (found !== undefined) return found;
  }
  return undefined;
};

const picture = (holder, size) => {
  const all = list(inside(holder, 'thumbnails')).filter((t) => /^https:/.test(t.url || ''));
  if (!all.length) return '';
  const { url } = all[all.length - 1];
  // Google's picture servers make any size that the address asks for.
  return url.replace(/=w\d+-h\d+/, `=w${size}-h${size}`).replace(/=s\d+(?=-|$)/, `=s${size}`);
};

// Where a tap leads: `open` shows a page, `play` starts music.
const target = (endpoint) => {
  if (!endpoint) return null;
  if (endpoint.commandExecutorCommand) {
    return list(endpoint.commandExecutorCommand.commands).map(target).find(Boolean) || null;
  }
  const { browseEndpoint: page, searchEndpoint: search, watchEndpoint: song, watchPlaylistEndpoint: all } = endpoint;
  if (page && page.browseId) return { open: { id: page.browseId, params: page.params || '' } };
  if (search && search.query) return { open: { q: search.query, params: search.params || '' } };
  if (song && (song.videoId || song.playlistId)) {
    return { play: { v: song.videoId || '', p: song.playlistId || '', x: song.params || '', s: song.playlistSetVideoId || '' } };
  }
  if (all && all.playlistId) return { play: { v: '', p: all.playlistId, x: all.params || '', s: '' } };
  return null;
};

const ICONS = {
  MIX: 'radio', MUSIC_SHUFFLE: 'shuffle', ALBUM: 'album', ARTIST: 'artist',
  QUEUE_PLAY_NEXT: 'next', ADD_TO_REMOTE_QUEUE: 'last',
};
const menuOf = (holder) => {
  const menu = [];
  for (const entry of list(holder && holder.menu && holder.menu.menuRenderer && holder.menu.menuRenderer.items)) {
    const item = entry.menuNavigationItemRenderer || entry.menuServiceItemRenderer;
    const icon = item && item.icon && ICONS[item.icon.iconType];
    if (!icon) continue;
    const label = words(item.text);
    const queue = item.serviceEndpoint && item.serviceEndpoint.queueAddEndpoint;
    if (queue && queue.queueTarget) {
      const { videoId, playlistId } = queue.queueTarget;
      if (videoId || playlistId) menu.push({ icon, label, queue: { v: videoId || '', p: videoId ? '' : playlistId, next: icon === 'next' } });
    } else {
      const to = target(item.navigationEndpoint);
      if (to) menu.push({ icon, label, ...to });
    }
  }
  return menu;
};
const explicit = (holder) => list(holder.badges || holder.subtitleBadges)
  .some((b) => /EXPLICIT/.test((b.musicInlineBadgeRenderer?.icon?.iconType) || ''));
const overlayOf = (holder) => {
  const button = inside(holder, 'musicPlayButtonRenderer');
  return target(button && button.playNavigationEndpoint);
};

// One card or row.
const readItem = (entry) => {
  const card = entry.musicTwoRowItemRenderer;
  if (card) {
    const main = target(card.navigationEndpoint);
    if (!main) return null;
    return {
      title: words(card.title),
      sub: words(card.subtitle),
      art: picture(card.thumbnailRenderer, 320),
      shape: /CIRCLE/.test(inside(card.thumbnailRenderer, 'thumbnailCrop') || '') ? 'round' : /16_9/.test(card.aspectRatio || '') ? 'wide' : 'square',
      explicit: explicit(card),
      ...main,
      also: main.play ? undefined : (overlayOf(card.thumbnailOverlay) || {}).play,
      menu: menuOf(card),
    };
  }
  const row = entry.musicResponsiveListItemRenderer;
  if (row) {
    const texts = list(row.flexColumns).map((c) => words(only(c)?.text));
    const main = target(row.navigationEndpoint) || overlayOf(row.overlay)
      || target(inside(list(row.flexColumns)[0], 'navigationEndpoint'));
    if (!texts[0]) return null;
    return {
      title: texts[0],
      sub: texts.slice(1).filter(Boolean).join(' • '),
      art: picture(row.thumbnail, 160),
      shape: /CIRCLE/.test(inside(row.thumbnail, 'thumbnailCrop') || '') ? 'round' : 'square',
      number: words(row.index),
      length: words(only(list(row.fixedColumns)[0] || {})?.text),
      explicit: explicit(row),
      ...main,
      menu: menuOf(row),
    };
  }
  const tile = entry.musicNavigationButtonRenderer;
  if (tile) {
    const to = target(tile.clickCommand);
    const color = tile.solid && Number(tile.solid.leftStripeColor);
    return to && { title: words(tile.buttonText), shape: 'tile', color: color ? `#${(color % 0x1000000).toString(16).padStart(6, '0')}` : '', ...to };
  }
  return null;
};
// YouTube may change the shape of one thing. The rest should still show.
const safely = (read, ...from) => {
  try {
    return read(...from);
  } catch (error) {
    post({ type: 'log', text: `could not read ${read.name}: ${error.message}` });
    return null;
  }
};
const readItems = (entries) => list(entries).map((entry) => safely(readItem, entry)).filter(Boolean);

const tokenOf = (holder) => {
  const old = list(holder && holder.continuations)[0];
  if (old && only(old) && only(old).continuation) return only(old).continuation;
  const last = list(holder && (holder.contents || holder.items || holder.continuationItems)).slice(-1)[0];
  const more = last && last.continuationItemRenderer && last.continuationItemRenderer.continuationEndpoint;
  return (more && more.continuationCommand && more.continuationCommand.token) || '';
};

const readHeader = (holder) => {
  const editable = holder.musicEditablePlaylistDetailHeaderRenderer;
  if (editable) return readHeader(editable.header || {});
  const header = only(holder);
  if (!header || !header.title) return null;
  const round = Boolean(holder.musicVisualHeaderRenderer || holder.musicImmersiveHeaderRenderer);
  const actions = [];
  const add = (icon, label, to) => {
    if (to && to.play && !actions.some((a) => a.icon === icon)) actions.push({ icon, label, play: to.play });
  };
  for (const button of list(header.buttons)) {
    if (button.musicPlayButtonRenderer) add('play', 'Play', target(button.musicPlayButtonRenderer.playNavigationEndpoint));
    for (const entry of menuOf({ menu: button })) if (entry.play) add(entry.icon, entry.label, entry);
  }
  for (const [key, icon] of [['playButton', 'shuffle'], ['startRadioButton', 'radio']]) {
    const button = header[key] && header[key].buttonRenderer;
    if (button) add(icon, words(button.text), target(button.navigationEndpoint));
  }
  for (const entry of menuOf(header)) if (entry.play) add(entry.icon, entry.label, entry);
  return {
    title: words(header.title),
    by: words(header.straplineTextOne),
    byOpen: (target(inside(header.straplineTextOne, 'navigationEndpoint')) || {}).open,
    sub: words(header.subtitle),
    more: words(header.secondSubtitle) || words(header.monthlyListenerCount),
    art: picture(header.foregroundThumbnail || header.thumbnail, 640),
    round,
    actions,
  };
};

const readChips = (holder) => {
  const cloud = holder && inside(holder, 'chipCloudRenderer');
  return list(cloud && cloud.chips).map((c) => c.chipCloudChipRenderer).filter(Boolean).map((c) => ({
    label: words(c.text),
    on: c.isSelected === true,
    ...(target(c.isSelected ? c.onDeselectedCommand : c.navigationEndpoint) || {}),
  })).filter((c) => c.label && c.open);
};

// The blocks of a page, in order.
const readSections = (contents, page) => {
  for (const block of list(contents)) safely(readBlock, block, page);
};
const readBlock = (block, page) => {
  const loose = (item) => {
    // Search results come one by one. Together they are one list.
    const last = page.sections[page.sections.length - 1];
    if (last && last.loose) last.items.push(item);
    else page.sections.push({ kind: 'list', title: '', loose: true, items: [item] });
  };
  const shelf = only(block);
  if (!shelf) return;
  if (block.itemSectionRenderer) {
    readSections(shelf.contents, page);
  } else if (block.musicCarouselShelfRenderer) {
    const header = only(shelf.header) || {};
    const items = readItems(shelf.contents);
    const rows = items[0] && list(shelf.contents)[0].musicResponsiveListItemRenderer;
    const more = target(header.moreContentButton?.buttonRenderer?.navigationEndpoint)
      || target(inside(header.title, 'navigationEndpoint'));
    if (items.length) {
      page.sections.push({
        kind: items[0].shape === 'tile' ? 'tilerow' : rows ? 'columns' : 'cards',
        title: words(header.title), over: words(header.strapline), items, ...(more && more.open ? { open: more.open } : {}),
      });
    }
  } else if (block.musicShelfRenderer || block.musicPlaylistShelfRenderer) {
    const items = readItems(shelf.contents);
    const more = target(shelf.bottomEndpoint) || target(inside(shelf.title, 'navigationEndpoint'));
    if (items.length) page.sections.push({ kind: 'list', title: words(shelf.title), items, ...(more && more.open ? { open: more.open } : {}) });
    page.next = page.next || tokenOf(shelf);
  } else if (block.gridRenderer) {
    const items = readItems(shelf.items);
    if (items.length) page.sections.push({ kind: items[0].shape === 'tile' ? 'tiles' : 'grid', title: words((only(shelf.header) || {}).title), items });
    page.next = page.next || tokenOf(shelf);
  } else if (block.musicCardShelfRenderer) {
    const main = target(inside(shelf.title, 'navigationEndpoint')) || target(shelf.onTap);
    const actions = list(shelf.buttons).map((b) => b.buttonRenderer).filter(Boolean)
      .map((b) => ({ icon: ICONS[b.icon && b.icon.iconType] || 'play', label: words(b.text), ...target(b.command || b.navigationEndpoint) })).filter((b) => b.play);
    if (main) {
      const top = { title: words(shelf.title), sub: words(shelf.subtitle), art: picture(shelf.thumbnail, 320), shape: main.open && /^UC/.test(main.open.id || '') ? 'round' : 'square', ...main, menu: menuOf(shelf) };
      page.sections.push({ kind: 'top', title: words((only(shelf.header) || {}).title), items: [top, ...readItems(shelf.contents)], actions });
    }
  } else if (block.musicDescriptionShelfRenderer) {
    page.sections.push({ kind: 'text', title: words(shelf.header), text: words(shelf.description, 4000) });
  } else if (block.messageRenderer) {
    page.note = words(shelf.text);
  } else if (block.musicResponsiveHeaderRenderer || block.musicEditablePlaylistDetailHeaderRenderer) {
    page.header = readHeader(block);
  } else {
    const item = readItem(block);
    if (item) loose(item);
  }
};

const readPage = (answer) => {
  const page = { header: null, chips: [], sections: [], next: '', note: '' };
  const root = answer.contents || {};
  const two = root.twoColumnBrowseResultsRenderer;
  const one = two || root.singleColumnBrowseResultsRenderer || root.tabbedSearchResultsRenderer;
  if (answer.header) page.header = safely(readHeader, answer.header);
  const tabs = list(one && one.tabs).map((t) => t.tabRenderer).filter((t) => t && t.content);
  const tab = tabs.find((t) => t.selected) || tabs[0];
  const parts = [tab && tab.content && tab.content.sectionListRenderer, two && two.secondaryContents && two.secondaryContents.sectionListRenderer, root.sectionListRenderer];
  for (const part of parts.filter(Boolean)) {
    page.chips.push(...readChips(part.header));
    readSections(part.contents, page);
    page.next = page.next || tokenOf(part);
  }
  return page;
};

// The rest of a long page.
const readMore = (answer) => {
  const page = { sections: [], items: [], next: '' };
  const old = only(answer.continuationContents);
  if (answer.continuationContents && answer.continuationContents.sectionListContinuation) {
    readSections(old.contents, page);
    page.next = page.next || tokenOf(old);
  } else if (old) {
    page.items = readItems(old.contents || old.items);
    page.next = tokenOf(old);
  } else {
    for (const action of list(answer.onResponseReceivedActions)) {
      const added = action.appendContinuationItemsAction;
      if (!added) continue;
      page.items.push(...readItems(added.continuationItems));
      page.next = tokenOf(added);
    }
  }
  return page;
};

// YouTube Music's own lyrics and related pages belong to a song's "next" page.
const songTab = async (videoId, kind) => {
  const answer = await service('/next', { videoId });
  const tabs = inside(answer, 'watchNextTabbedResultsRenderer');
  const tab = list(tabs && tabs.tabs).map((t) => t.tabRenderer && t.tabRenderer.endpoint && t.tabRenderer.endpoint.browseEndpoint)
    .find((e) => String(e?.browseId).startsWith(kind));
  return tab ? service('/browse', { browseId: tab.browseId }) : null;
};
const ownLyrics = async (videoId) => {
  if (!videoId) return null;
  const shelf = inside(await songTab(videoId, 'MPLY'), 'musicDescriptionShelfRenderer');
  const text = words(shelf && shelf.description, 20000).replace(/\r/g, '').trim();
  return text ? { text, source: words(shelf.footer) } : null;
};

const ask = {
  page: async ({ id, params }) => readPage(await service('/browse', params ? { browseId: id, params } : { browseId: id })),
  more: async ({ token }) => readMore(await service('/browse', { continuation: token })),
  search: async ({ q, params }) => readPage(await service('/search', params ? { query: q, params } : { query: q })),
  suggest: async ({ q }) => {
    const answer = await service('/music/get_search_suggestions', { input: q });
    const found = list(answer.contents).flatMap((c) => list(only(c) && only(c).contents));
    return {
      words: found.map((c) => c.searchSuggestionRenderer).filter(Boolean).map((s) => words(s.suggestion)).filter(Boolean),
      items: readItems(found),
    };
  },
  related: async ({ v }) => {
    const answer = await songTab(v, 'MPTR');
    return answer ? readPage(answer) : { sections: [], chips: [], header: null, next: '', note: '' };
  },
  lyrics: async ({ v }) => ownLyrics(v),
};

// `n` is the number of the question, so that the answer finds the phone.
const answerAsk = async ({ n, kind, ...rest }) => {
  let data = null;
  try {
    if (Object.prototype.hasOwnProperty.call(ask, kind)) data = await ask[kind](rest);
  } catch (error) {
    post({ type: 'log', text: `ask ${kind}: ${String(error && error.message ? error.message : error).slice(0, 200)}` });
  }
  post({ type: 'answer', n, data });
};

// Starts a song, or a whole list, the way a click on the page does.
const playThis = ({ v, p, x, s }) => {
  const endpoint = v
    ? { watchEndpoint: { videoId: v, ...(p && { playlistId: p }), ...(x && { params: x }), ...(s && { playlistSetVideoId: s }) } }
    : { watchPlaylistEndpoint: { playlistId: p, ...(x && { params: x }) } };
  forgetPlaying();
  document.dispatchEvent(new CustomEvent('yt-navigate', { detail: { endpoint } }));
  setTimeout(sendLists, 2500);
};

const addToQueue = async ({ v, p, next }) => {
  const element = document.querySelector('#queue');
  const store = element && element.queue && element.queue.store && element.queue.store.store;
  if (!store) return;
  const { items, queueContextParams } = store.getState().queue;
  // Without a queue there is nothing to add to, so just play it.
  if (!items.length) {
    playThis({ v, p });
    return;
  }
  const answer = await service('/music/get_queue', {
    queueContextParams,
    queueInsertPosition: next ? 'INSERT_AFTER_CURRENT_VIDEO' : 'INSERT_AT_END',
    ...(v ? { videoIds: [v] } : { playlistId: p }),
  });
  const added = list(answer.queueDatas).map((d) => d.content).filter(Boolean);
  if (!added.length) return;
  // The queue may have changed while YouTube answered.
  const now = store.getState().queue;
  const current = now.items.findIndex((i) => (inside(i, 'playlistPanelVideoRenderer') || {}).selected);
  element.dispatch({
    type: 'ADD_ITEMS',
    payload: {
      nextQueueItemId: now.nextQueueItemId,
      index: next && current >= 0 ? current + 1 : now.items.length,
      items: added,
      shuffleEnabled: false,
      shouldAssignIds: true,
    },
  });
  setTimeout(sendLists, 400);
};

const browseCommands = {
  ask: answerAsk,
  'play-this': playThis,
  enqueue: (what) => addToQueue(what).catch(() => {}),
};
