// Part of the script that runs inside the YouTube Music page. See mod.rs.

// Names of songs in Arabic, while the page itself stays as it is. YouTube has them
// in many languages, and each request says which one it wants. This changes that for
// the requests that bring names. The menu, the messages and the direction of the
// page depend on others. Songs from elsewhere keep their own names.

const NAMES = 'rustube-arabic-names';
const WITH_NAMES = /\/youtubei\/v1\/(browse|search|next|player|music\/get_queue|music\/get_search_suggestions)(\?|$)/;
const plainFetch = window.fetch.bind(window);
let arabic = false;
let namesFailed = false;
let pagesAsked = 0;
// The app sends this too, but only after YouTube has made its first requests.
try { arabic = localStorage.getItem(NAMES) === '1'; } catch { /* then it is set later */ }

const inArabic = async (request) => {
  try {
    const packed = request.headers.get('content-encoding') === 'gzip';
    const { body } = request.clone();
    const data = await new Response(packed ? body.pipeThrough(new DecompressionStream('gzip')) : body).json();
    data.context.client.hl = 'ar';
    const headers = new Headers(request.headers);
    headers.delete('content-encoding');
    return new Request(request, { headers, body: JSON.stringify(data) });
  } catch {
    namesFailed = true;
    return request; // then the names are in the page's language
  }
};
window.fetch = (...parts) => {
  const [request] = parts;
  if (/\/youtubei\/v1\/(browse|search)\?/.test(request && request.url)) pagesAsked += 1;
  if (!arabic || parts.length > 1 || !(request instanceof Request) || !WITH_NAMES.test(request.url)) return plainFetch(...parts);
  return inArabic(request).then((changed) => plainFetch(changed));
};

// The first page comes along with the document, in the page's language. Without it
// YouTube asks for that page again, as it does for any other.
const withoutFirstPage = () => {
  let config;
  Object.defineProperty(window, 'ytcfg', {
    configurable: true,
    get: () => config,
    set: (value) => {
      if (value === config) return;
      config = value;
      const set = value && value.set;
      if (typeof set !== 'function') return;
      value.set = function (first, ...rest) {
        const pages = first && first.YTMUSIC_INITIAL_DATA;
        if (!Array.isArray(pages)) return set.call(this, first, ...rest);
        return set.call(this, { ...first, YTMUSIC_INITIAL_DATA: pages.filter((page) => page.path === '/guide') }, ...rest);
      };
    },
  });
};
if (arabic) {
  try { withoutFirstPage(); } catch { /* then the first page is in the page's language */ }
}

// ----------------------------------------------------------- the English names
// Libraries of lyrics know most songs by these, so the app gets both. They are
// empty while they are on their way, and null if there is nothing to add.
const english = new Map();
const NOT_YET = { title: '', artist: '' };
const askForEnglish = async (id) => {
  const context = JSON.parse(JSON.stringify(window.ytcfg.get('INNERTUBE_CONTEXT')));
  context.client.hl = 'en';
  const answer = await plainFetch('/youtubei/v1/music/get_queue?prettyPrint=false', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ context, videoIds: [id] }),
    signal: AbortSignal.timeout(5000),
  });
  const song = inside(await answer.json(), 'playlistPanelVideoRenderer');
  const names = { title: words(song.title, 300), artist: words(song.shortBylineText, 300) };
  return names.title ? names : null;
};
const englishNames = (id) => {
  if (!arabic || !id) return null;
  if (!english.has(id)) {
    english.set(id, NOT_YET);
    if (english.size > 60) english.delete(english.keys().next().value);
    askForEnglish(id).catch(() => null).then((names) => {
      english.set(id, names);
      report();
    });
  }
  return english.get(id);
};

// ------------------------------------------------------------- the app's switch
// Shows the open page again, with the names as they are wanted now. The song goes
// on, and what is in the queue keeps its names. YouTube holds on to the page that
// came with the document for ten seconds, so right after the start this can take a
// few tries.
const openAgain = (tries = 6) => {
  const app = document.querySelector('ytmusic-app');
  const before = pagesAsked;
  try {
    app.networkManager.clearCache();
    app.handleSignalActionSoftReloadPage();
  } catch { /* the names change with the next page */ }
  if (tries > 1 && performance.now() < 40000) setTimeout(() => { if (pagesAsked === before) openAgain(tries - 1); }, 2000);
};

const setArabic = (on) => {
  if (on === arabic) return;
  arabic = on;
  try {
    if (on) localStorage.setItem(NAMES, '1');
    else localStorage.removeItem(NAMES);
  } catch { /* the app says it again at the next start */ }
  openAgain();
};
