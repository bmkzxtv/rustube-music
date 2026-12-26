"""Runs the page script (src/page) in Chromium against a stand-in for the player page.

    pip install playwright && playwright install chromium
    python tests/bridge_test.py
"""
import io, json, math, pathlib, re, struct, wave
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent
PARTS = re.findall(r'include_str!\("(\w+)\.js"\)', (ROOT / "src/page/mod.rs").read_text(encoding="utf-8"))
SCRIPT = ("(() => {\n'use strict';\nif (location.hostname !== 'music.youtube.com' || window.__rustube) return;\n"
          + "".join((ROOT / f"src/page/{p}.js").read_text(encoding="utf-8") for p in PARTS if p != "probe")
          + "})();")


def tone(seconds=30, rate=8000):
    out = io.BytesIO()
    with wave.open(out, "wb") as w:
        w.setnchannels(1), w.setsampwidth(2), w.setframerate(rate)
        w.writeframes(b"".join(struct.pack("<h", int(3000 * math.sin(i / 5))) for i in range(seconds * rate)))
    return out.getvalue()


STRIP = '{"scale": 1, "width": 380, "height": 112, "square": false}'
SQUARE = '{"scale": 1, "width": 260, "height": 260, "square": true}'
PAGE = """<!doctype html><title>x</title><style>html, body, div, span { background: transparent; }</style><ytmusic-app>
<ytmusic-nav-bar><div class="right-content"><a>avatar</a></div></ytmusic-nav-bar>
<div id="movie_player"><video src="/tone.wav"></video></div><input id="volume-slider">
<ytmusic-app-layout player-visible><ytmusic-player-bar><div class="left-controls-buttons"><button class="previous-button"></button><button id="play-pause-button"></button>
<button class="next-button"></button></div><button class="shuffle"></button><div id="progress-bar"></div><div class="content-info-wrapper"><span class="title"></span></div><div class="middle-controls-buttons"></div>
<div class="right-controls-buttons"></div><button class="toggle-player-page-button"></button>
<ytmusic-like-button-renderer like-status="INDIFFERENT"><div id="button-shape-like"><button id="like"></button></div></ytmusic-like-button-renderer></ytmusic-player-bar>
<ytmusic-player-page><div id="main-panel"><div id="player"></div></div><div id="side-panel"><div id="tab-renderer"></div></div></ytmusic-player-page></ytmusic-app-layout>
<ytmusic-player-queue>
<ytmusic-player-queue-item selected><span class="song-title">Song 1</span><span class="byline">Artist</span><ytmusic-play-button-renderer id="q1"></ytmusic-play-button-renderer></ytmusic-player-queue-item>
<div id="counterpart-renderer"><ytmusic-player-queue-item><span class="song-title">Video twin</span></ytmusic-player-queue-item></div>
<ytmusic-player-queue-item><span class="song-title">Song 2</span><span class="byline">Artist</span><ytmusic-play-button-renderer id="q2"></ytmusic-play-button-renderer></ytmusic-player-queue-item>
</ytmusic-player-queue></ytmusic-app>
<script>
  window.calls = [];
  document.querySelector('ytmusic-app').networkManager = { fetch: () => Promise.reject(new Error('404')) };
  if (location.search.includes('quick')) { const wait = setTimeout; window.setTimeout = (f, ms, ...a) => wait(f, ms === 30000 ? 300 : ms, ...a); }
  let volume = 50;
  let n = 1;
  Object.assign(document.getElementById('movie_player'), {
    getVolume: () => volume, setVolume: (n) => { volume = n; calls.push('volume:' + n); },
    getVideoData: () => ({ video_id: 'abcdefghij' + (n % 10) }),
  });
  const v = document.querySelector('video');
  for (const b of document.querySelectorAll('button, ytmusic-play-button-renderer'))
    b.onclick = () => calls.push('click:' + (b.id || b.className));
  document.querySelector('.toggle-player-page-button').onclick = () => document.querySelector('ytmusic-app-layout').toggleAttribute('player-page-open');
  document.getElementById('like').onclick = () => document.querySelector('ytmusic-like-button-renderer').setAttribute('like-status', 'LIKE');
  const track = (n) => navigator.mediaSession.metadata = new MediaMetadata({title: n === 9 ? 'أغنية طويلة جدا لاختبار المشغل الصغير' : 'Song ' + n, artist: 'Artist', artwork: [{src: '/art.svg'}]});
  if (!location.search.includes('nohandlers')) {
    const on = (a, f) => navigator.mediaSession.setActionHandler(a, (d) => { calls.push(a + ':' + d.action); window.seekTo = d.seekTime; f(); });
    on('play', () => v.play()); on('pause', () => v.pause());
    on('previoustrack', () => track(--n));
    // Like the real player: stop, swap the source, start again.
    on('seekto', () => { v.currentTime = window.seekTo; });
    on('nexttrack', () => { v.pause(); track(++n); setTimeout(() => { v.src = '/tone.wav?' + n; v.play(); }, 250); });
  }
  track(1); window.track = track;
</script>"""


# Stands in for the page's data service. Only the parts that matter are filled in.
SERVICE = """() => {
  const runs = (...t) => ({ runs: t.map((x) => (typeof x === 'string' ? { text: x } : { text: x[0], navigationEndpoint: x[1] })) });
  const pic = (extra) => ({ musicThumbnailRenderer: { thumbnail: { thumbnails: [{ url: 'https://lh3.googleusercontent.com/s=w60-h60-l90' }, { url: 'https://lh3.googleusercontent.com/b=w226-h226-l90' }] }, ...extra } });
  const browse = (browseId, params) => ({ clickTrackingParams: 'x', browseEndpoint: { browseId, ...(params && { params }) } });
  const watch = (videoId, playlistId, more) => ({ watchEndpoint: { videoId, playlistId, ...more } });
  const overlay = (e) => ({ musicItemThumbnailOverlayRenderer: { content: { musicPlayButtonRenderer: { playNavigationEndpoint: e } } } });
  const nav = (iconType, text, e) => ({ menuNavigationItemRenderer: { text: runs(text), icon: { iconType }, navigationEndpoint: e } });
  const menu = { menuRenderer: { items: [nav('MUSIC_SHUFFLE', 'Shuffle play', { watchPlaylistEndpoint: { playlistId: 'OLAK5', params: 'S' } }),
    { menuServiceItemRenderer: { text: runs('Play next'), icon: { iconType: 'QUEUE_PLAY_NEXT' }, serviceEndpoint: { queueAddEndpoint: { queueTarget: { playlistId: 'OLAK5' } } } } },
    { toggleMenuServiceItemRenderer: { defaultText: runs('Like') } }, nav('ARTIST', 'Go to artist', browse('UC1')), nav('SHARE', 'Share', { shareEntityEndpoint: {} })] } };
  const row = (title, sub, extra) => ({ musicResponsiveListItemRenderer: { flexColumns: [title, ...sub].map((t) => ({ musicResponsiveListItemFlexColumnRenderer: { text: Array.isArray(t) ? runs(t) : runs(t) } })), ...extra } });
  const song = (extra) => row('Song', ['Artist', '5M plays'], { overlay: overlay(watch('aaaaaaaaaaa', 'OLAK5', { playlistSetVideoId: 'SET1' })), fixedColumns: [{ musicResponsiveListItemFixedColumnRenderer: { text: runs('3:33') } }], index: runs('1'), ...extra });
  const carousel = (title, contents, more) => ({ musicCarouselShelfRenderer: { header: { musicCarouselShelfBasicHeaderRenderer: { title: runs(title), ...more } }, contents } });
  const one = (contents, more, top) => ({ ...top, contents: { singleColumnBrowseResultsRenderer: { tabs: [{ tabRenderer: { selected: true, content: { sectionListRenderer: { contents, ...more } } } }] } } });
  const two = (head, contents, more) => ({ contents: { twoColumnBrowseResultsRenderer: { tabs: [{ tabRenderer: { content: { sectionListRenderer: { contents: [head] } } } }], secondaryContents: { sectionListRenderer: { contents, ...more } } } } });
  const chip = (label, e) => ({ chipCloudChipRenderer: { text: runs(label), isSelected: false, navigationEndpoint: e } });
  const description = { musicDescriptionShelfRenderer: { header: runs('About'), description: runs('la\\r\\n', 'la'), footer: runs('Source: X') } };
  const token = (t) => ({ continuations: [{ nextContinuationData: { continuation: t } }] });
  const pages = {
    FEmusic_home: one([
      carousel('Listen again', [
        { musicTwoRowItemRenderer: { title: runs('Video'), subtitle: runs('A'), aspectRatio: 'MUSIC_TWO_ROW_ITEM_THUMBNAIL_ASPECT_RATIO_RECTANGLE_16_9', thumbnailRenderer: pic(), navigationEndpoint: watch('vvvvvvvvvvv', 'RD1') } },
        { musicTwoRowItemRenderer: { title: runs('Album'), subtitle: runs('Album', ' • ', 'A'), thumbnailRenderer: pic(), navigationEndpoint: browse('MPREb_1'), menu, subtitleBadges: [{ musicInlineBadgeRenderer: { icon: { iconType: 'MUSIC_EXPLICIT_BADGE' } } }],
          thumbnailOverlay: overlay({ watchPlaylistEndpoint: { playlistId: 'OLAK5' } }) } },
        { musicTwoRowItemRenderer: { title: runs('Leads nowhere'), thumbnailRenderer: pic() } }]),
      carousel('Quick picks', [song({ thumbnail: pic() })]),
      { musicTastebuilderShelfRenderer: {} },
      carousel('Moods', [{ musicNavigationButtonRenderer: { buttonText: runs('Chill'), solid: { leftStripeColor: 0xffff8000 }, clickCommand: browse('FEmusic_moods', 'P') } }])],
      { header: { chipCloudRenderer: { chips: [chip('Relax', browse('FEmusic_home', 'R'))] } }, ...token('TOKEN1') }),
    MPREb_1: two({ musicResponsiveHeaderRenderer: { title: runs('ألبوم'), subtitle: runs('Album'), secondSubtitle: runs('7 songs'), straplineTextOne: runs(['Artist', browse('UC1')]), thumbnail: pic(),
      buttons: [{ musicPlayButtonRenderer: { playNavigationEndpoint: watch('aaaaaaaaaaa', 'OLAK5') } }, menu] } }, [{ musicShelfRenderer: { contents: [song()] } }]),
    VLPL1: two({ musicEditablePlaylistDetailHeaderRenderer: { header: { musicResponsiveHeaderRenderer: { title: runs('GYM'), thumbnail: pic(), buttons: [] } } } },
      [{ musicPlaylistShelfRenderer: { contents: [song(), { continuationItemRenderer: { continuationEndpoint: { continuationCommand: { token: 'TOKEN3' } } } }] } }]),
    UC1: one([{ musicShelfRenderer: { title: runs('Top songs'), contents: [song()], bottomEndpoint: browse('VLOLAK') } }, description], {}, { header: { musicVisualHeaderRenderer: { title: runs('Artist'), foregroundThumbnail: pic() } } }),
    MPLYt: { contents: { sectionListRenderer: { contents: [description] } } },
    ODD: one([null, {}, { musicShelfRenderer: { contents: [null, { musicTwoRowItemRenderer: { navigationEndpoint: browse('x'), title: { runs: [null] } } }, song({ badges: [{ musicInlineBadgeRenderer: {} }] })] } }]),
    MPTRt: { contents: { sectionListRenderer: { contents: [carousel('You might also like', [song()])] } } },
  };
  const go = (t, id) => ({ tabRenderer: { title: t, endpoint: browse(id) } });
  const panel = (id, selected) => ({ playlistPanelVideoRenderer: { videoId: id, selected } });
  const state = { queue: { items: [panel('x'), panel('y', true)], nextQueueItemId: 9, queueContextParams: 'Q' } };
  window.added = [];
  document.querySelector('ytmusic-app').networkManager = { fetch: async (address, body) => {
    if (address === '/browse' && body.continuation === 'TOKEN1') return { continuationContents: { sectionListContinuation: { contents: [carousel('Later', [song()])], ...token('TOKEN2') } } };
    if (address === '/browse' && body.continuation === 'TOKEN3') return { onResponseReceivedActions: [{ appendContinuationItemsAction: { continuationItems: [song()] } }] };
    if (address === '/browse' && pages[body.browseId]) return pages[body.browseId];
    if (address === '/search') return { contents: { tabbedSearchResultsRenderer: { tabs: [{ tabRenderer: { selected: true, content: { sectionListRenderer: { header: { chipCloudRenderer: { chips: [chip('Songs', { searchEndpoint: { query: body.query, params: 'SONGS' } })] } }, contents: [
      { musicCardShelfRenderer: { header: { musicCardShelfHeaderBasicRenderer: { title: runs('Top result') } }, title: runs(['Husain', browse('UC1')]), subtitle: runs('Artist'), thumbnail: pic(), contents: [song()], buttons: [{ buttonRenderer: { text: runs('Shuffle'), icon: { iconType: 'MUSIC_SHUFFLE' }, command: { watchPlaylistEndpoint: { playlistId: 'RDAO' } } } }] } },
      { itemSectionRenderer: { contents: [song()] } }, { itemSectionRenderer: { contents: [song()] } }] } } } }] } } };
    if (address === '/music/get_search_suggestions') return { contents: [{ searchSuggestionsSectionRenderer: { contents: [{ searchSuggestionRenderer: { suggestion: runs('husain', ' al jassmi') } }] } }] };
    if (address === '/next') return { contents: { singleColumnMusicWatchNextResultsRenderer: { tabbedRenderer: { watchNextTabbedResultsRenderer: { tabs: [{ tabRenderer: { title: 'Up next', content: {} } }, go('Lyrics', 'MPLYt'), go('Related', 'MPTRt')] } } } } };
    if (address === '/music/get_queue') return { queueDatas: [{ content: panel((body.videoIds || [body.playlistId])[0]) }] };
    throw new Error('404');
  } };
  const queue = document.createElement('div');
  queue.id = 'queue';
  queue.queue = { store: { store: { getState: () => state } } };
  queue.dispatch = ({ payload }) => { state.queue.items.splice(payload.index, 0, ...payload.items); added.push([payload.index, payload.items[0].playlistPanelVideoRenderer.videoId]); };
  document.body.append(queue);
}"""

ART = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="#357"/>
<circle cx="5" cy="5" r="3" fill="#fc6"/></svg>"""


def main():
    audio = tone()
    passed = 0

    def check(name, ok, detail=""):
        nonlocal passed
        assert ok, f"FAILED: {name} {detail}"
        passed += 1
        print("ok -", name)

    def serve(route):
        url = route.request.url
        if "tone.wav" in url:
            # Answer in parts, or the browser cannot jump to a later point.
            wanted = re.match(r"bytes=(\d+)-(\d*)", route.request.headers.get("range", "bytes=0-"))
            start, end = int(wanted[1]), int(wanted[2] or len(audio) - 1)
            route.fulfill(status=206, body=audio[start:end + 1], content_type="audio/wav", headers={
                "accept-ranges": "bytes", "content-range": f"bytes {start}-{end}/{len(audio)}"})
        elif "art.svg" in url:
            route.fulfill(body=ART, content_type="image/svg+xml")
        else:
            # The real page forbids building elements from text. So does this one.
            route.fulfill(body=PAGE, content_type="text/html; charset=utf-8",
                          headers={"content-security-policy": "require-trusted-types-for 'script'"})

    with sync_playwright() as p:
        browser = p.chromium.launch(args=["--autoplay-policy=no-user-gesture-required"])

        def open_page(url, size=(1000, 700)):
            page = browser.new_context(viewport={"width": size[0], "height": size[1]}).new_page()
            page.errors = []
            page.on("pageerror", lambda e: page.errors.append(str(e)))
            page.add_init_script("window.sent = []; window.ipc = { postMessage: (m) => sent.push(JSON.parse(m)) };")
            page.add_init_script(SCRIPT)
            page.route("**/*", serve)
            page.goto(url)
            return page

        def command(page, name, argument="undefined"):
            page.evaluate(f"window.__rustube && window.__rustube('{name}', {argument})")

        def sent(page, kind="state", wait=1000):
            page.wait_for_timeout(wait)
            found = [m for m in page.evaluate("sent") if m["type"] == kind]
            keep = ("playing", "title", "artist") if kind == "state" else [k for m in found for k in m if k != "type"]
            return [{k: m[k] for k in keep if k in m} for m in found]

        paused = "document.querySelector('video').paused"
        page = open_page("https://music.youtube.com/")
        check("says it is ready once", sent(page, "ready", 300) == [{}])
        check("reports paused after loading", sent(page)[-1]["playing"] is False)

        command(page, "toggle")
        states = sent(page)
        check("toggle plays through the page's own handler", page.evaluate("calls") == ["play:play"])
        check("reports playing with track name", states[-1] == {"playing": True, "title": "Song 1", "artist": "Artist"}, states)

        page.evaluate("calls.length = 0")
        command(page, "set-playing", "true")
        check("asking for what is already so changes nothing", page.evaluate("calls") == [] and len(sent(page, wait=300)) == len(states) + 1)
        command(page, "set-playing", "false")
        page.wait_for_timeout(1000)
        check("a phone can ask for a pause", page.evaluate("calls") == ["pause:pause"] and page.evaluate(paused), page.evaluate("calls"))
        # A page that ignores the first request
        page.evaluate("window.realPlay = HTMLMediaElement.prototype.play; HTMLMediaElement.prototype.play = () => Promise.reject(new Error('asleep')); document.getElementById('movie_player').playVideo = () => { calls.push('playVideo'); realPlay.call(document.querySelector('video')); }; 0")
        command(page, "set-playing", "true")
        page.wait_for_timeout(2500)
        check("playing is asked for again if nothing happened", "playVideo" in page.evaluate("calls") and not page.evaluate(paused), page.evaluate("calls"))
        command(page, "set-playing", "false")
        page.wait_for_timeout(600)
        # A page whose player does not help either: only its own button is left.
        # It switches, so it must stay alone while the player is still loading.
        page.evaluate("calls.length = 0; window.phase = 3; const p = document.getElementById('movie_player'); p.playVideo = () => calls.push('playVideo'); p.getPlayerState = () => phase; 0")
        command(page, "set-playing", "true")
        page.wait_for_timeout(3200)
        check("a song that is still loading is left alone", "click:play-pause-button" not in page.evaluate("calls"), page.evaluate("calls"))
        page.evaluate("calls.length = 0; phase = 2; 0")
        command(page, "set-playing", "true")
        page.wait_for_timeout(3200)
        check("the page's own button is the last way", page.evaluate("calls").count("click:play-pause-button") == 1, page.evaluate("calls"))
        page.evaluate("const q = document.getElementById('movie_player'); delete q.getPlayerState; delete q.playVideo; 0")
        page.evaluate("const s = document.querySelector('.shuffle'); const w = document.createElement('yt-icon-button'); w.className = 'shuffle'; s.replaceWith(w); s.className = 'inner'; w.append(s); calls.length = 0; 0")
        command(page, "shuffle")
        page.wait_for_timeout(200)
        check("presses the button inside a wrapper", page.evaluate("calls") == ["click:inner"], page.evaluate("calls"))
        page.evaluate("const i = document.querySelector('.inner'); i.className = 'shuffle'; i.parentNode.replaceWith(i); HTMLMediaElement.prototype.play = realPlay; 0")
        page.errors.clear()  # the made-up failure above
        states = sent(page)

        before = len(states)
        command(page, "next")
        new = sent(page, wait=3000)[before:]
        check("next track is reported", new and new[-1] == {"playing": True, "title": "Song 2", "artist": "Artist"}, new)
        check("the gap between tracks is not reported as a pause", all(m["playing"] for m in new), new)

        command(page, "previous")
        check("previous uses the page's handler", sent(page, wait=2500)[-1]["title"] == "Song 1")

        # YouTube fades a song out for most of a second before it stops.
        page.evaluate("const f = document.querySelector('video'); navigator.mediaSession.setActionHandler('pause', () => { calls.push('pause'); window.fade = setTimeout(() => f.pause(), 700); }); document.getElementById('movie_player').pauseVideo = () => { calls.push('pauseVideo'); f.pause(); }; 0")
        playing = lambda: not page.evaluate(paused)
        check("a song plays before the quick taps", playing())
        for gap in (750, 200):
            command(page, "set-playing", "false")
            page.wait_for_timeout(gap)
            page.evaluate("clearTimeout(window.fade); 0")
            command(page, "next")
            page.wait_for_timeout(3500)
            check(f"a song started {gap} ms after a pause keeps playing", playing())
        command(page, "set-playing", "false")
        page.wait_for_timeout(200)
        command(page, "set-playing", "true")
        page.evaluate("document.getElementById('movie_player').playVideo = () => { document.querySelector('video').play(); }; 0")
        page.wait_for_timeout(2500)
        check("pause and play in quick succession ends in playing", playing())
        page.evaluate("delete document.getElementById('movie_player').playVideo; delete document.getElementById('movie_player').pauseVideo; navigator.mediaSession.setActionHandler('pause', () => { calls.push('pause:pause'); document.querySelector('video').pause(); }); calls.length = 0; 0")
        sent(page)

        command(page, "volume", 4)
        command(page, "volume", -99)
        check("volume uses the player's own control and stays in range",
              page.evaluate("calls").count("volume:54") == 1 and "volume:0" in page.evaluate("calls")
              and page.evaluate("document.getElementById('volume-slider').value") == "0")

        page.click("#rustube-panel")
        check("the panel button sits in the top bar and works", sent(page, "panel", 100) == [{"keys": False}]
              and page.evaluate("document.querySelector('.right-content').firstElementChild.id") == "rustube-lyrics-button")
        page.evaluate("document.querySelector('#rustube-panel').remove()")
        page.wait_for_timeout(1800)
        check("the panel button comes back if the page rebuilds its bar", page.query_selector("#rustube-panel") is not None)

        # Mini player
        page.keyboard.press("Control+m")
        check("Ctrl+M asks for the mini player", len(sent(page, "mini", 100)) == 1)
        page.evaluate("track(9)")
        command(page, "mini", STRIP)
        page.wait_for_timeout(600)
        page.screenshot(path="/tmp/mini.png", clip={"x": 0, "y": 0, "width": 380, "height": 112})
        check("the page behind the mini player is hidden",
              page.evaluate("getComputedStyle(document.querySelector('ytmusic-app')).visibility") == "hidden")
        page.mouse.click(119, 76)  # previous
        page.mouse.click(159, 76)  # play or pause
        check("mini player buttons work", page.evaluate("calls")[-2:] == ["previoustrack:previoustrack", "pause:pause"], page.evaluate("calls"))
        page.mouse.click(190, 107)
        at = page.evaluate("document.querySelector('video').currentTime")
        check("clicking the bar jumps to that point", 13 < at < 17, at)
        page.mouse.move(250, 20), page.mouse.down(), page.mouse.move(252, 21), page.mouse.up()
        check("a click on the mini player is not a drag", sent(page, "drag", 100) == [])
        page.mouse.down(), page.mouse.move(252, 26), page.mouse.move(255, 40), page.mouse.up()
        check("dragging the mini player is passed on", len(sent(page, "drag", 100)) == 1)
        page.mouse.dblclick(250, 20)
        check("a double-click leaves it and never drags", len(sent(page, "mini", 100)) == 2 and len(sent(page, "drag", 0)) == 1)
        command(page, "set-volume", 50)
        page.mouse.wheel(0, 100), page.mouse.wheel(0, 100), page.mouse.wheel(0, -100)
        page.wait_for_timeout(200)
        check("the wheel changes the volume", page.evaluate("calls")[-1] == "volume:46", page.evaluate("calls")[-4:])
        page.screenshot(path="/tmp/mini-volume.png", clip={"x": 0, "y": 0, "width": 380, "height": 112})
        page.mouse.click(350, 76)
        page.wait_for_timeout(700)
        check("the heart button likes the song", [m for m in page.evaluate("sent") if m["type"] == "state"][-1]["like"] == "like")
        page.wait_for_timeout(700)
        page.screenshot(path="/tmp/mini-liked.png", clip={"x": 0, "y": 0, "width": 380, "height": 112})
        page.evaluate("document.querySelector('ytmusic-like-button-renderer').setAttribute('like-status', 'INDIFFERENT')")
        command(page, "repeat")  # looks at the player again
        page.wait_for_timeout(500)
        page.keyboard.press("Escape")
        page.mouse.click(360, 18)
        check("Escape and the corner button leave it", len(sent(page, "mini", 100)) == 4)
        page.evaluate("const o2 = Element.prototype.attachShadow; window.o2 = o2; Element.prototype.attachShadow = function () { return window.small = o2.call(this, { mode: 'open' }); }; 0")
        command(page, "mini", '{"scale": 0}')
        veil = page.evaluate("document.querySelector('#rustube-veil') !== null")
        page.wait_for_timeout(600)
        check("the page fades back in", veil and page.evaluate("document.querySelector('#rustube-veil') === null"))
        page.evaluate("track(9)")
        command(page, "mini", STRIP)
        page.wait_for_timeout(3000)
        slid = page.evaluate("[small.querySelector('.title').className, new DOMMatrix(getComputedStyle(small.querySelector('.title span')).transform).m41]")
        check("a long title slides to its end", slid[0] == "title moving" and abs(slid[1]) > 3, slid)
        for _ in range(60):
            if page.evaluate("small.querySelector('.title').className") == "title":
                break
            page.wait_for_timeout(100)
        check("and stops there: nothing moves for ever", page.evaluate("small.getAnimations().filter((a) => a.playState === 'running').length") == 0)
        page.evaluate("Element.prototype.attachShadow = o2; 0")
        command(page, "mini", '{"scale": 0}')
        check("leaving it shows the page again",
              page.evaluate("getComputedStyle(document.querySelector('ytmusic-app')).visibility") == "visible"
              and page.query_selector("#rustube-mini") is None)

        # The square one: only the cover, and the rest under the mouse
        page.set_viewport_size({"width": 260, "height": 260})
        page.mouse.move(400, 400)
        page.evaluate("Element.prototype.attachShadow = function () { return window.small = o2.call(this, { mode: 'open' }); }; track(1); 0")
        command(page, "mini", SQUARE)
        page.evaluate("Element.prototype.attachShadow = o2; 0")
        page.wait_for_timeout(600)
        page.screenshot(path="/tmp/square.png")
        small = lambda script: page.evaluate(f"(() => {{ const $ = (s) => small.querySelector(s), at = (s) => {{ const b = $(s).getBoundingClientRect(); return [b.left, b.top, b.right, b.bottom].map(Math.round); }}; return {script}; }})()")
        check("the square mini player is all cover", small("[at('.art img'), getComputedStyle($('.side')).opacity, getComputedStyle($('.expand')).opacity]") == [[0, 0, 260, 260], "0", "0"], small("[at('.art img'), getComputedStyle($('.side')).opacity]"))
        check("with the time line at its foot", small("at('.bar div')")[3] == 260 and small("getComputedStyle($('.bar')).opacity") == "1")
        page.mouse.move(60, 60)
        page.wait_for_timeout(300)
        page.screenshot(path="/tmp/square-mouse.png")
        check("the buttons come with the mouse, in the middle", small("[getComputedStyle($('.side')).opacity, at('.toggle')]") == ["1", [104, 104, 156, 156]], small("[getComputedStyle($('.side')).opacity, at('.toggle')]"))
        apart = small("""(() => { const all = ['.previous', '.toggle', '.next', '.like', '.expand', '.title', '.artist'].map((s) => [s, at(s)]), bad = [];
          all.forEach(([n, a], i) => all.slice(i + 1).forEach(([m, b]) => { if (a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]) bad.push(n + ' on ' + m); })); return bad; })()""")
        check("and nothing lies on anything else", apart == [], apart)
        before = len(page.evaluate("calls"))
        page.mouse.click(76, 130), page.mouse.click(184, 130)
        check("they work", page.evaluate("calls")[before:] == ["previoustrack:previoustrack", "nexttrack:nexttrack"], page.evaluate("calls")[before:])
        drags = len(sent(page, "drag", 100))
        page.mouse.move(60, 60), page.mouse.down(), page.mouse.move(70, 66), page.mouse.move(80, 70), page.mouse.up()
        check("the whole cover moves the window", len(sent(page, "drag", 100)) == drags + 1)
        asked = len(sent(page, "mini", 100))
        page.mouse.click(236, 24)
        check("and the corner brings the full window back", len(sent(page, "mini", 100)) == asked + 1)
        page.mouse.move(400, 400)
        page.evaluate("navigator.mediaSession.metadata = null; 0")
        page.wait_for_timeout(2400)
        command(page, "repeat")
        page.wait_for_timeout(500)
        check("without a song it says so", small("[$('.title').textContent, getComputedStyle($('.side')).opacity]") == ["Nothing playing", "1"], small("[$('.title').textContent, getComputedStyle($('.side')).opacity]"))
        command(page, "mini", '{"scale": 0}')
        page.set_viewport_size({"width": 1280, "height": 720})
        page.evaluate("track(9)")
        command(page, "seek", 10)
        command(page, "set-playing", "false")
        command(page, "repeat")
        page.wait_for_timeout(500)

        # What the phone page and Discord use
        full = [m for m in page.evaluate("sent") if m["type"] == "state"][-1]
        check("the state has everything the phone shows", full["id"].startswith("abcdefghij") and full["art"].endswith("/art.svg")
              and 29 < full["duration"] < 31 and full["position"] > 5 and full["like"] == "none", full)
        command(page, "set-volume", 35)
        command(page, "seek", 12)
        page.wait_for_timeout(600)
        full = [m for m in page.evaluate("sent") if m["type"] == "state"][-1]
        check("volume and position are reported after a change", full["volume"] == 35 and 11.5 < full["position"] < 13.5, full)
        command(page, "like")
        page.wait_for_timeout(700)
        check("likes are passed on", [m for m in page.evaluate("sent") if m["type"] == "state"][-1]["like"] == "like")
        command(page, "lists")
        lists = sent(page, "lists", 100)[-1]
        check("the queue is read without the hidden video twins",
              [s["title"] for s in lists["queue"]] == ["Song 1", "Song 2"] and lists["queue"][0]["now"], lists)
        command(page, "play-queue", 1), command(page, "play-queue", 99)
        check("songs in the queue start by number", page.evaluate("calls")[-1:] == ["click:q2"])
        command(page, "dislike"), command(page, "repeat")

        # Lyrics
        inside = "document.querySelector('#rustube-now')"
        page.evaluate("const o = Element.prototype.attachShadow; Element.prototype.attachShadow = function () { return window.shadow = o.call(this, { mode: 'open' }); }; 0")
        page.keyboard.press("Control+l")
        check("Ctrl+L opens lyrics and asks for them", sent(page, "lyrics", 100) == [{"open": True}] and page.evaluate(f"Boolean({inside})")
              and "Looking" in page.evaluate("shadow.querySelector('.message').textContent"))
        lines = [[i * 2, ("سطر " if i % 2 else "Line ") + str(i)] for i in range(15)]
        command(page, "lyrics", json.dumps({"state": "synced", "lines": lines}))
        command(page, "seek", 9)
        page.wait_for_timeout(900)
        now = "shadow.querySelector('.now') && shadow.querySelector('.now').textContent"
        check("the line being sung is marked", page.evaluate(now) == "Line 4", page.evaluate(now))
        page.screenshot(path="/tmp/lyrics.png")
        check("the lyrics begin under the tabs", page.evaluate("shadow.querySelector('.scroll').getBoundingClientRect().top >= shadow.querySelector('.head').getBoundingClientRect().bottom"))
        page.evaluate("[...shadow.querySelectorAll('.line')][7].click()")
        page.wait_for_timeout(150)
        check("the lines glide to their new place", page.evaluate("Math.abs(new DOMMatrix(getComputedStyle(shadow.querySelector('.lines')).transform).m42)") > 1)
        page.wait_for_timeout(700)
        check("and come to rest", page.evaluate("getComputedStyle(shadow.querySelector('.lines')).transform") == "none")
        check("clicking a line jumps to it", page.evaluate(now) == "سطر 7" and 13.5 < page.evaluate("document.querySelector('video').currentTime") < 15)
        page.evaluate("for (let i = 0; i < 4; i++) shadow.querySelector('.timing button').click()")
        page.wait_for_timeout(200)
        check("timing can be shifted", page.evaluate("shadow.querySelector('.shift').textContent") == "+2.0 s" and page.evaluate(now) == "Line 8", page.evaluate(now))
        video = page.evaluate("document.getElementById('movie_player').getVideoData().video_id")
        check("and is kept by the app", sent(page, "timing", 100)[-1] == {"id": video, "seconds": 2}, sent(page, "timing", 0))
        command(page, "timing", json.dumps({"id": "someoneelse", "seconds": -5}))
        check("a phone moves only the song it means", page.evaluate(now) == "Line 8")
        command(page, "timing", json.dumps({"id": video, "seconds": 0}))
        check("a phone can move them too", page.evaluate("shadow.querySelector('.shift').textContent") == "0.0 s" and page.evaluate(now) == "سطر 7", page.evaluate(now))
        command(page, "lyrics", json.dumps({"state": "synced", "lines": lines, "timing": 2}))
        check("lyrics open the way they were left", page.evaluate(now) == "Line 8", page.evaluate(now))
        command(page, "toggle")
        page.wait_for_timeout(2300)
        check("lines move on while playing", page.evaluate(now) in ("سطر 9", "Line 10"), page.evaluate(now))
        command(page, "toggle")
        command(page, "lyrics", json.dumps({"state": "plain", "plain": "<b>one</b>\ntwo"}))
        check("plain lyrics are shown as text", page.evaluate("[...shadow.querySelectorAll('.line')].map((l) => l.textContent)") == ["<b>one</b>", "two"])
        command(page, "lyrics", json.dumps({"state": "missing"}))
        check("missing lyrics are explained", "No lyrics" in page.evaluate("shadow.querySelector('.message').textContent"))
        page.keyboard.press("Escape")
        check("Escape closes lyrics", sent(page, "lyrics", 400)[-1] == {"open": False} and not page.evaluate(f"Boolean({inside})"))

        # Equaliser: compare how loud a 254 Hz tone comes out
        page.evaluate("""() => {
          const make = AudioContext.prototype.createMediaElementSource;
          AudioContext.prototype.createMediaElementSource = function (m) {
            window.ctx = this; window.made = (window.made || 0) + 1; return make.call(this, m); };
          const connect = AudioNode.prototype.connect;
          AudioNode.prototype.connect = function (to, ...rest) {
            if (to instanceof AudioDestinationNode && !window.meter) { window.meter = this.context.createAnalyser(); meter.fftSize = 8192; connect.call(this, meter); }
            return connect.call(this, to, ...rest); };
          window.loud = () => { const d = new Float32Array(meter.fftSize); meter.getFloatTimeDomainData(d); return 20 * Math.log10(Math.sqrt(d.reduce((a, x) => a + x * x, 0) / d.length)); };
        }""")
        command(page, "eq", json.dumps({"on": False, "gains": [0] * 10}))
        check("the sound path is untouched until the equaliser is used", page.evaluate("window.made") is None)
        command(page, "seek", 1), command(page, "toggle")
        measure = lambda gains, on=True: (command(page, "eq", json.dumps({"on": on, "gains": gains})), page.wait_for_timeout(900), page.evaluate("loud()"))[2]
        flat = measure([0] * 10)
        cut = measure([0, 0, 0, -12, 0, 0, 0, 0, 0, 0])
        boost = measure([0, 0, 0, 12, 0, 0, 0, 0, 0, 0])
        hill = measure([0, 0, 12, 12, 12, 0, 0, 0, 0, 0])
        off = measure([0, 0, 0, -12, 0, 0, 0, 0, 0, 0], on=False)
        check("a band turned down is quieter", -13 < cut - flat < -10.5, (flat, cut))
        check("a boost makes room for itself instead of distorting", abs(boost - flat) < 1.2, (flat, boost))
        check("so do neighbours that add up", -1.5 < hill - flat < 0.2, (flat, hill))
        check("turning it off restores the sound", abs(off - flat) < 0.3, (flat, off))
        check("the player is connected only once", page.evaluate("window.made") == 1 and sent(page, "eq-failed", 0) == [])
        command(page, "toggle")
        page.wait_for_timeout(2600)
        check("the sound path rests while paused", page.evaluate("ctx.state") == "suspended")

        # Sleep timer
        command(page, "toggle")
        page.wait_for_timeout(500)
        check("and wakes with the music", page.evaluate("ctx.state") == "running")
        command(page, "fade")
        page.wait_for_timeout(3000)
        check("fading lowers the volume while still playing",
              not page.evaluate(paused) and page.evaluate("document.querySelector('video').volume") < 0.7)
        page.wait_for_timeout(4000)
        check("then pauses and restores the volume",
              page.evaluate(paused) and page.evaluate("document.querySelector('video').volume") == 1)
        command(page, "stop-at-end", "true")
        page.evaluate("document.querySelector('video').currentTime = 28")
        command(page, "toggle")
        page.wait_for_timeout(2500)
        check("end of this song pauses before the next one", page.evaluate(paused) and len(sent(page, "stopped", 0)) == 1)

        count = len(sent(page, wait=2500))
        check("nothing is sent while nothing changes", len(sent(page, wait=2500)) == count)
        command(page, "constructor"), command(page, "__proto__")
        check("unknown commands do nothing", page.evaluate(paused))
        check("no script errors", page.errors == [], page.errors)

        page = open_page("https://music.youtube.com/?nohandlers")
        command(page, "next"), command(page, "previous"), command(page, "toggle")
        page.wait_for_timeout(500)
        check("falls back to the on-screen buttons", page.evaluate("calls") == ["click:next-button", "click:previous-button"])
        check("falls back to the media element", not page.evaluate(paused))

        # Home, albums, search and so on, in the shapes YouTube Music answers with
        page = open_page("https://music.youtube.com/")
        page.wait_for_timeout(400)
        page.evaluate(SERVICE)
        numbers = iter(range(1, 100))

        def look(kind, **rest):
            n = next(numbers)
            command(page, "ask", json.dumps({"n": n, "kind": kind, **rest}))
            page.wait_for_timeout(120)
            return next(m["data"] for m in page.evaluate("sent") if m["type"] == "answer" and m["n"] == n)

        home = look("page", id="FEmusic_home", params="")
        kinds = [(s["kind"], s["title"], len(s["items"])) for s in home["sections"]]
        check("home: chips, cards, quick picks and moods", kinds == [("cards", "Listen again", 2), ("columns", "Quick picks", 1), ("tilerow", "Moods", 1)]
              and home["chips"][0]["label"] == "Relax" and home["next"] == "TOKEN1", home)
        video, album = home["sections"][0]["items"]
        check("a video card plays, an album card opens", video["play"]["v"] == "vvvvvvvvvvv" and video["shape"] == "wide" and album["open"]["id"] == "MPREb_1"
              and album["also"]["p"] == "OLAK5" and album["art"].endswith("=w320-h320-l90") and album["explicit"], home["sections"][0])
        check("menus keep only what the phone can do", [m["icon"] for m in album["menu"]] == ["shuffle", "next", "artist"]
              and album["menu"][1]["queue"] == {"v": "", "p": "OLAK5", "next": True}, album["menu"])
        check("moods have their color", home["sections"][2]["items"][0]["color"] == "#ff8000", home["sections"][2])
        more = look("more", token="TOKEN1")
        check("home goes on", more["sections"][0]["title"] == "Later" and more["next"] == "TOKEN2", more)

        album = look("page", id="MPREb_1", params="")
        song = album["sections"][0]["items"][0]
        check("an album has a header with actions", album["header"]["title"] == "ألبوم" and album["header"]["byOpen"]["id"] == "UC1"
              and [a["icon"] for a in album["header"]["actions"]] == ["play", "shuffle"], album["header"])
        check("songs play inside their album", song["play"] == {"v": "aaaaaaaaaaa", "p": "OLAK5", "x": "", "s": "SET1"}
              and song["number"] == "1" and song["length"] == "3:33" and song["sub"] == "Artist • 5M plays", song)
        playlist = look("page", id="VLPL1", params="")
        check("an own playlist and the rest of a long one", playlist["header"]["title"] == "GYM" and playlist["next"] == "TOKEN3"
              and look("more", token="TOKEN3")["items"][0]["title"] == "Song", playlist)
        artist = look("page", id="UC1", params="")
        check("an artist page", artist["header"]["round"] and artist["sections"][0]["open"]["id"] == "VLOLAK" and artist["sections"][1]["kind"] == "text", artist)

        found = look("search", q="husain", params="")
        check("search: top result, then one list", [(s["kind"], len(s["items"])) for s in found["sections"]] == [("top", 2), ("list", 2)]
              and found["sections"][0]["items"][0]["shape"] == "round" and found["chips"][0]["open"] == {"q": "husain", "params": "SONGS"}, found)
        check("search suggestions", look("suggest", q="hus")["words"] == ["husain al jassmi"])
        check("related songs", look("related", v="aaaaaaaaaaa")["sections"][0]["title"] == "You might also like")
        check("YouTube Music's own lyrics", look("lyrics", v="aaaaaaaaaaa") == {"text": "la\nla", "source": "Source: X"})
        check("one odd entry does not empty the page", look("page", id="ODD", params="")["sections"][0]["items"][0]["title"] == "Song")
        check("a failed question is answered too", look("page", id="FEbroken", params="") is None)

        page.evaluate("document.addEventListener('yt-navigate', (e) => { window.went = e.detail.endpoint; }); 0")
        command(page, "play-this", json.dumps({"v": "aaaaaaaaaaa", "p": "OLAK5", "x": "", "s": "SET1"}))
        check("a song starts the way a click does", page.evaluate("went") == {"watchEndpoint": {"videoId": "aaaaaaaaaaa", "playlistId": "OLAK5", "playlistSetVideoId": "SET1"}})
        command(page, "play-this", json.dumps({"v": "", "p": "OLAK5", "x": "SHUFFLE", "s": ""}))
        check("a list can start shuffled", page.evaluate("went") == {"watchPlaylistEndpoint": {"playlistId": "OLAK5", "params": "SHUFFLE"}})
        command(page, "enqueue", json.dumps({"v": "bbbbbbbbbbb", "p": "", "next": True}))
        page.wait_for_timeout(100)
        command(page, "enqueue", json.dumps({"v": "", "p": "PL2", "next": False}))
        page.wait_for_timeout(100)
        check("play next goes behind the current song, the rest to the end", page.evaluate("added") == [[2, "bbbbbbbbbbb"], [3, "PL2"]], page.evaluate("added"))

        # LRCLIB has nothing: the PC shows YouTube Music's own lyrics
        page.evaluate("const o = Element.prototype.attachShadow; Element.prototype.attachShadow = function () { return window.shadow = o.call(this, { mode: 'open' }); }; 0")
        command(page, "toggle-lyrics")
        command(page, "lyrics", json.dumps({"state": "missing"}))
        page.wait_for_timeout(200)
        check("own lyrics fill the gap on the PC", "la" in page.evaluate("shadow.querySelector('.line').textContent") and page.evaluate("shadow.querySelector('.source').textContent") == "Source: X")
        check("no script errors with pages", page.errors == [], page.errors)

        # Joined songs: the media element holds more than the song that plays
        page = open_page("https://music.youtube.com/")
        page.wait_for_timeout(500)
        page.evaluate("""() => {
            const o = Element.prototype.attachShadow;
            Element.prototype.attachShadow = function () { return window.shadow = o.call(this, { mode: 'open' }); };
            const v = document.querySelector('video'), from = Date.now();
            window.starts = 0; window.song = { id: 'first', length: 12 };
            Object.defineProperty(v, 'duration', { get: () => 20 + (Date.now() - from) / 1000 });
            Object.assign(document.getElementById('movie_player'), {
                getCurrentTime: () => v.currentTime - window.starts, getDuration: () => window.song.length,
                getVideoData: () => ({ video_id: window.song.id, isLive: window.song.live === true }),
            });
            const go = (d) => { window.asked = d.seekTime; v.currentTime = window.starts + d.seekTime; };
            navigator.mediaSession.setActionHandler('seekto', go);
            window.join = (id, length) => { window.starts = v.currentTime; window.song = { id, length }; track(id); };
        }""")
        states = lambda: [m for m in page.evaluate("sent") if m["type"] == "state"]
        command(page, "toggle"), command(page, "toggle-lyrics")
        page.wait_for_timeout(5000)
        command(page, "stop-at-end", "true")
        page.evaluate("join('second', 15)")
        page.wait_for_timeout(2600)
        state = states()[-1]
        check("a joined song has its own length and position",
              state["id"] == "second" and state["duration"] == 15 and 0.5 < state["position"] < 3.5, state)
        check("skipping does not count as the end of a song", not page.evaluate(paused))
        count = len(states())
        page.wait_for_timeout(5000)
        check("the growing length is not reported again and again", len(states()) == count)
        command(page, "lyrics", json.dumps({"state": "synced", "lines": [[i, f"Line {i}"] for i in range(15)]}))
        command(page, "seek", 4.2)
        page.wait_for_timeout(300)
        check("jumping stays inside the joined song", page.evaluate("asked") == 4.2)
        check("lyrics follow the joined song", page.evaluate("shadow.querySelector('.now').textContent") == "Line 4")
        command(page, "lyrics", json.dumps({"state": "synced", "lines": [[0, "متى متى"], [2, ""], [4, "Hello"]]}))
        check("a pause sits on the side of an Arabic song",
              page.evaluate("[...shadow.querySelectorAll('.line')].map((l) => l.dir + l.textContent)") == ["autoمتى متى", "rtl♪", "autoHello"])
        command(page, "seek", 13.2)
        page.evaluate("join2 = () => join('third', 15); setTimeout(join2, 700)")
        page.wait_for_timeout(1300)
        check("end of this song works when the next one is joined on",
              page.evaluate(paused) and len(sent(page, "stopped", 0)) == 1)
        page.evaluate("window.song = { id: 'radio', length: 9000, live: true }; track('radio')")
        command(page, "toggle")
        page.wait_for_timeout(2600)
        check("a live stream has no length", states()[-1]["live"] and states()[-1]["duration"] == 0, states()[-1])
        check("and says so instead of looking for lyrics", "live stream" in page.evaluate("shadow.querySelector('.message').textContent"))
        check("no script errors with joined songs", page.errors == [], page.errors)

        # YouTube changes its page: say what is gone, but only if it stays gone
        page = open_page("https://music.youtube.com/?quick")
        page.wait_for_timeout(1500)
        check("missing parts are reported once", sent(page, "health", 0) == [{"missing": ["Volume, seeking and timed lyrics", "Shuffle and repeat", "The queue on your phone"]}], sent(page, "health", 0))
        page = open_page("https://music.youtube.com/?quick")
        page.evaluate(SERVICE)
        page.evaluate("const b = document.createElement('button'); b.className = 'repeat'; document.querySelector('ytmusic-player-bar').append(b)")
        page.evaluate("Object.assign(document.getElementById('movie_player'), { getCurrentTime: () => 1, getDuration: () => 30 }); 0")
        page.wait_for_timeout(1500)
        check("nothing is reported missing on a whole page", sent(page, "health", 0) == [{"missing": []}], sent(page, "health", 0))
        check("no script errors in the check", page.errors == [], page.errors)

        # Version 0.4 kept the timing of lyrics in the page
        page.evaluate("localStorage.setItem('rustune-lyrics-shift', JSON.stringify({ abcdefghijk: 1.5 }))")
        page.reload()
        page.wait_for_timeout(500)
        check("old timing moves to the app", sent(page, "timing", 0) == [{"id": "abcdefghijk", "seconds": 1.5}] and page.evaluate("localStorage.getItem('rustune-lyrics-shift')") is None)

        for url in ["https://accounts.google.com/", "https://example.com/"]:
            page = open_page(url)
            page.wait_for_timeout(300)
            check(f"does nothing on {url}", page.evaluate("[typeof window.__rustube, sent.length]") == ["undefined", 0])
        browser.close()
    print(f"{passed} checks passed")


if __name__ == "__main__":
    main()
