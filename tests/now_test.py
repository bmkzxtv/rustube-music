"""The Now Playing screen in Chromium, in both looks.

    python tests/now_test.py [folder for screenshots]

YouTube's player page and its rules below are as they were in December 2026.
"""
import json, pathlib, re, sys
from io import BytesIO
from PIL import Image, ImageChops
from playwright.sync_api import sync_playwright
from floating_test import BLACK, FLOATING, FONT, PAGE, SCRIPT, cover

OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
SONGS = [["موج هادي", "فرقة الساحل", "3:48"], ["Long Way Home", "The Late Lanes", "4:05"], ["Palm Shade", "Low Tide", "3:12"], ["Paper Boats", "Mira Hale", "2:57"], ["سوالف بحر", "نورة السالم", "5:21"],
         ["Slow Radio", "Ten Past Nine", "3:36"], ["Blue Hour", "Harbour Street", "4:18"], ["نقش قديم", "ليالي الطين", "3:03"], ["A very long name that does not fit in one line of the list", "Somebody", "1:02:33"]]
WORDS = ["يا موج هادي خلّك قريب", "الليل طوّل والشراع ساكن", "كل نجمة فوق تعرف دربنا", "ونرجع للديرة مع أول ضيّ", "يا بحر سولف لي شوي", "باقي من السهر سالفة", "والقمر ساهر معانا"] * 3

RULES = """
ytmusic-player-page:not([video-mode]):not([player-fullscreened]) #main-panel.ytmusic-player-page { padding: 0 104px; } ytmusic-player-page:not([player-fullscreened]) #player.ytmusic-player-page { width: 100%; max-width: 800px; }
.center-content.ytmusic-nav-bar { position: relative; left: 0; width: auto; flex: 1; transform: none; } .right-content.ytmusic-nav-bar { position: static; flex: none; }
.content.ytmusic-player-page { display: flex; padding: 32px 56px 0; box-sizing: border-box; height: 100%; }
ytmusic-nav-bar { box-sizing: border-box; }
ytmusic-app-layout > ytmusic-player-page { transition: transform .3s cubic-bezier(.2, 0, .6, 1); will-change: transform; }
@media (max-width: 935px) { .content.ytmusic-player-page { flex-direction: column; overflow-y: auto; } #main-panel.ytmusic-player-page { height: 56.25vw; flex-shrink: 0; } .side-panel.ytmusic-player-page { flex: 1 0 auto; min-height: 300px; } }
#main-panel.ytmusic-player-page { display: flex; flex-direction: column; } @media (min-width: 936px) { #main-panel.ytmusic-player-page { flex: 1; margin: 0 0 32px; } .side-panel.ytmusic-player-page { margin: 0 0 0 56px; } }
.av.ytmusic-player-page { display: flex; justify-content: center; padding-bottom: 32px; } ytmusic-player-page:not([has-av-switcher]) .av { display: none; }
#player.ytmusic-player-page { flex: 1; } ytmusic-player-page[has-av-switcher] #player.ytmusic-player-page { flex: 0 0 auto; margin: auto 0; }
ytmusic-player-page[player-page-open] #player.ytmusic-player-page { animation: grow .6s; } @keyframes grow { 0%, 50% { transform: translate3d(20%, 20%, 0) scale(.8); opacity: 0; } 100% { transform: none; } }
.side-panel.ytmusic-player-page { display: flex; flex-direction: column; width: 36%; max-width: 800px; }
.scroller.ytmusic-player-page { overflow: hidden scroll; }
ytmusic-player { display: inline-block; position: relative; background: #000; } #song-image.ytmusic-player { padding-top: 100%; } #song-video.ytmusic-player { padding-top: 56.25%; }
ytmusic-player:not([video-mode]) #song-video.ytmusic-player, ytmusic-player[video-mode] #song-image.ytmusic-player { display: none; }
#thumbnail.ytmusic-player, .player-wrapper.ytmusic-player, .song-media-controls.ytmusic-player { position: absolute; inset: 0; } .song-media-controls.ytmusic-player { z-index: 1; opacity: 0; }
#movie_player { position: relative; width: 100%; height: 100%; } .html5-video-container { position: relative; } #movie_player video { position: absolute; width: 365px; height: 205px; background: #2a6; }
yt-img-shadow { display: inline-block; } img.yt-img-shadow { display: block; max-width: 100%; }
tp-yt-paper-tabs { display: flex; height: 48px; } tp-yt-paper-tab { display: inline-flex; align-items: center; padding: 0 12px; }
ytmusic-tab-renderer { display: block; flex: 1; height: 100%; } ytmusic-player-queue { display: block; } ytmusic-queue-header-renderer { display: flex; margin: 16px 0; height: 38px; }
ytmusic-player-queue-item { display: flex; align-items: center; height: var(--ytmusic-list-item-height, 56px); padding: 0 8px; position: relative; border-bottom: 1px solid #333; --ytmusic-player-queue-item-thumbnail-size: 32px; }
ytmusic-player-queue-item[selected] { background-color: rgba(255, 255, 255, .1); }
.left-items.ytmusic-player-queue-item { flex: none; position: relative; border-radius: 2px; overflow: hidden; width: var(--ytmusic-player-queue-item-thumbnail-size); height: var(--ytmusic-player-queue-item-thumbnail-size); margin: 0 16px 0 0; }
.thumbnail.ytmusic-player-queue-item { position: absolute; width: 100%; height: 100%; } .song-info.ytmusic-player-queue-item { display: flex; flex-direction: column; flex: 1; min-width: 1px; }
.song-title.ytmusic-player-queue-item, .byline.ytmusic-player-queue-item { font-size: 14px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; } .song-title.ytmusic-player-queue-item { margin: 0 0 4px; }
.byline-wrapper.ytmusic-player-queue-item { display: flex; } .duration.ytmusic-player-queue-item { padding-left: 8px; }
.byline.ytmusic-player-bar { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .byline a { color: inherit; text-decoration: none; } .byline-wrapper.ytmusic-player-bar { display: flex; }
.thumbs.ytmusic-player-bar button, .menu.ytmusic-player-bar button { width: 36px; height: 36px; padding: 6px; border: 0; background: none; color: #fff; } .thumbs.ytmusic-player-bar { margin: 0 8px; }
ytmusic-app-layout > [slot="player-bar"] { will-change: transform; transform: translateZ(0); transition: transform .3s, height .3s, background-color .3s; animation: slide-up .3s ease-out both; } @keyframes slide-up { 0% { transform: translateY(100%); opacity: 0; } 100% { transform: translateY(0); } }
"""
THUMB = '<svg viewBox="0 0 24 24"><path fill="none" stroke="currentColor" stroke-width="1.7" d="M7 11v9H4v-9zM7 11l4-8a2.500 2.500 0 0 1 2.500 2.500V9H19a2 2 0 0 1 2 2.300l-1.200 7a2 2 0 0 1-2 1.700H7"/></svg>'
PLAYER_PAGE = """<ytmusic-player-page id="player-page" slot="player-page" class="style-scope ytmusic-app"><div class="content style-scope ytmusic-player-page">
<div id="main-panel" class="style-scope ytmusic-player-page"><div id="av-id" class="av style-scope ytmusic-player-page"><ytmusic-av-toggle><div class="av-toggle style-scope ytmusic-av-toggle"><button>Song</button><button>Video</button></div></ytmusic-av-toggle></div>
<ytmusic-player id="player" class="style-scope ytmusic-player-page" player-ui-state="PLAYER_PAGE_OPEN">
<div id="song-image" class="style-scope ytmusic-player"><yt-img-shadow id="thumbnail" class="thumbnail style-scope ytmusic-player"><img id="img" class="style-scope yt-img-shadow" src="https://lh3.googleusercontent.com/0=w544-h544-l90-rj"></yt-img-shadow></div>
<div id="song-video" class="style-scope ytmusic-player"><div class="player-wrapper style-scope ytmusic-player"><div id="movie_player"><div class="html5-video-container"></div></div></div></div>
<div id="song-media-window" class="song-media-controls style-scope ytmusic-player"></div></ytmusic-player></div>
<div id="side-panel" class="side-panel style-scope ytmusic-player-page"><tp-yt-paper-tabs class="tab-header-container style-scope ytmusic-player-page">__TABS__</tp-yt-paper-tabs>
<ytmusic-tab-renderer id="tab-renderer" class="scroller scroller-on-hover style-scope ytmusic-player-page"><div><ytmusic-queue-header-renderer>Playing from Mix</ytmusic-queue-header-renderer><ytmusic-player-queue id="queue" class="style-scope ytmusic-tab-renderer"><div id="contents" class="style-scope ytmusic-player-queue">__SONGS__</div></ytmusic-player-queue><p id="about" hidden></p></div></ytmusic-tab-renderer>
</div></div></ytmusic-player-page>"""


def row(i, now):
    title, artist, length = SONGS[i % len(SONGS)]
    return f"""<ytmusic-player-queue-item class="style-scope ytmusic-player-queue" {"selected" if now else ""}><div class="left-items style-scope ytmusic-player-queue-item"><yt-img-shadow class="thumbnail style-scope ytmusic-player-queue-item"><img id="img" class="style-scope yt-img-shadow" src="https://lh3.googleusercontent.com/{i % 9}=w60-h60-l90-rj"></yt-img-shadow></div>
<div class="song-info style-scope ytmusic-player-queue-item"><yt-formatted-string class="song-title style-scope ytmusic-player-queue-item">{title}</yt-formatted-string><div class="byline-wrapper style-scope ytmusic-player-queue-item"><yt-formatted-string class="byline style-scope ytmusic-player-queue-item">{artist}</yt-formatted-string></div></div><yt-formatted-string class="duration style-scope ytmusic-player-queue-item">{length}</yt-formatted-string></ytmusic-player-queue-item>"""


def build(songs=30, at=3):
    page = PAGE.replace('<ytmusic-player-page slot="player-page" class="style-scope ytmusic-app"></ytmusic-player-page>', PLAYER_PAGE)
    page = page.replace("<ytmusic-player-queue><ytmusic-player-queue-item selected></ytmusic-player-queue-item></ytmusic-player-queue>", "")
    page = page.replace("</style><ytmusic-app ", RULES + "</style><ytmusic-app ")
    page = page.replace("__TABS__", "".join(f'<tp-yt-paper-tab class="tab-header style-scope ytmusic-player-page" aria-disabled="false"><div class="tab-content">{n}</div></tp-yt-paper-tab>' for n in ["Up next", "Lyrics", "Comments", "Related"]))
    page = page.replace("__SONGS__", "".join(row(i, i == at) for i in range(songs)))
    title, rest = page.split('<div class="title style-scope ytmusic-player-bar">', 1)
    page = title + '<div class="title style-scope ytmusic-player-bar">موج هادي</div><span class="byline-wrapper style-scope ytmusic-player-bar"><div class="subtitle style-scope ytmusic-player-bar"><span class="subtitle style-scope ytmusic-player-bar"><yt-formatted-string class="byline style-scope ytmusic-player-bar"><a href="#artist">فرقة الساحل</a><span> • </span><a href="#album">Album</a><span> • </span><span>2012</span></yt-formatted-string></span></div></span></div>' + rest.split("2012</div></div>", 1)[1]
    page = page.replace('<ytmusic-like-button-renderer class="thumbs style-scope ytmusic-player-bar"></ytmusic-like-button-renderer><ytmusic-menu-renderer class="menu style-scope ytmusic-player-bar"></ytmusic-menu-renderer>',
                        f'<ytmusic-like-button-renderer class="thumbs style-scope ytmusic-player-bar" like-status="LIKE"><div class="like-button-wrapper"><yt-button-shape class="like"><button>{THUMB}</button></yt-button-shape></div><yt-button-shape class="dislike"><button>{THUMB}</button></yt-button-shape></ytmusic-like-button-renderer><ytmusic-menu-renderer class="menu style-scope ytmusic-player-bar"><button>…</button></ytmusic-menu-renderer>')
    return page + """<script>
const layout = document.querySelector('ytmusic-app-layout'), page = document.querySelector('ytmusic-player-page');
page.tabs = [null, 'MPLYx', null, 'MPTRx'].map((browseId) => ({ tabRenderer: browseId ? { endpoint: { browseEndpoint: { browseId } } } : {} }));
const film = document.getElementById('v'), stage = document.getElementById('movie_player');
document.querySelector('.html5-video-container').append(film);
// The player measures its place when the window changes, like the real one.
addEventListener('resize', () => { film.style.width = stage.clientWidth + 'px'; film.style.height = stage.clientHeight + 'px'; });
const turn = () => { for (const e of [layout, page]) e.toggleAttribute('player-page-open'); };
document.querySelector('.toggle-player-page-button').addEventListener('click', (e) => { e.stopPropagation(); turn(); });
document.querySelector('ytmusic-player-bar').addEventListener('click', (e) => { if (!e.target.closest('a, button, yt-icon-button, tp-yt-paper-slider')) turn(); });
window.tabs = [];
const all = [...document.querySelectorAll('tp-yt-paper-tab')];
const choose = (t) => { for (const o of all) o.classList.toggle('iron-selected', o === t); document.querySelector('ytmusic-player-queue').hidden = t !== all[0]; const p = document.getElementById('about'); p.hidden = t === all[0]; p.textContent = t.textContent; };
for (const t of all) t.addEventListener('click', () => { tabs.push(t.textContent); choose(t); });
choose(all[0]);
const song = (title, artist) => navigator.mediaSession.metadata = new MediaMetadata({ title, artist, artwork: [{ src: 'https://lh3.googleusercontent.com/0=w544-h544', sizes: '544x544' }] });
song('موج هادي', 'فرقة الساحل');
</script>"""


SIZES = [(2560, 1400), (1920, 1040), (1600, 900), (1280, 800), (1180, 780), (1000, 700), (904, 780), (861, 700), (860, 700), (700, 800), (560, 800), (520, 700), (420, 620), (420, 480), (1200, 560)]


def main():
    passed = 0

    def check(name, ok, detail=""):
        nonlocal passed
        assert ok, f"FAILED: {name} {detail}"
        passed += 1
        print("ok -", name)

    with sync_playwright() as p:
        browser = p.chromium.launch()

        def open_page(html, look, size=(1280, 800)):
            page = browser.new_page(viewport={"width": size[0], "height": size[1]})
            page.errors = []
            page.on("pageerror", lambda e: page.errors.append(str(e)))
            page.add_init_script("window.sent = []; window.ipc = { postMessage: (m) => sent.push(JSON.parse(m)) };")
            page.add_init_script("const open = Element.prototype.attachShadow; Element.prototype.attachShadow = function () { return this.inside = open.call(this, { mode: 'open' }); };")
            page.add_init_script("window.at = 84; Object.defineProperties(HTMLMediaElement.prototype, { duration: { get: () => 228 }, currentTime: { get: () => at, set: (v) => { at = v; } }, currentSrc: { get: () => 'x' } });")
            page.add_init_script(SCRIPT)
            page.route("https://lh3.googleusercontent.com/*", lambda r: r.fulfill(body=cover(int(re.search(r"com/(\d+)", r.request.url)[1])), content_type="image/png"))
            page.route("https://music.youtube.com/**", lambda r: r.fulfill(body=html, content_type="text/html; charset=utf-8", headers={"content-security-policy": "require-trusted-types-for 'script'; font-src 'none'"}))
            page.goto("https://music.youtube.com/")
            page.wait_for_timeout(500)
            tell(page, "font", FONT)
            tell(page, "frame", look)
            page.wait_for_timeout(500)
            return page

        tell = lambda page, name, data=None: page.evaluate(f"window.__rustube({json.dumps(name)}, {json.dumps(data)})")
        sent = lambda page, kind: [{k: v for k, v in m.items() if k != "type"} for m in page.evaluate("sent") if m["type"] == kind]
        ours = lambda page, script: page.evaluate(f"(() => {{ const root = document.querySelector('#rustube-now')?.inside, all = root ? [...root.querySelectorAll('.tabs button')] : []; {script} }})()")
        box = lambda page, selector: page.evaluate(f"(() => {{ const b = document.querySelector({json.dumps(selector)}).getBoundingClientRect(); return [b.left, b.top, b.right, b.bottom].map(Math.round); }})()")
        style = lambda page, selector, name: page.evaluate(f"getComputedStyle(document.querySelector({json.dumps(selector)})).getPropertyValue('{name}')")
        is_open = lambda page: page.evaluate("document.documentElement.classList.contains('rustube-now')")
        tab = lambda page: ours(page, "return all.find((b) => b.getAttribute('aria-selected') === 'true')?.textContent;")
        colour = lambda page, x, y: Image.open(BytesIO(page.screenshot())).convert("RGB").getpixel((x, y))
        shot = lambda page, name: OUT and page.screenshot(path=OUT / f"now-{name}.png")
        synced = {"state": "synced", "lines": [[68 + i * 8, line] for i, line in enumerate(WORDS)], "timing": 0}

        html = build()
        page = open_page(html, BLACK)
        before = {s: box(page, s) for s in ["ytmusic-player-bar", "ytmusic-nav-bar", "#play-pause-button", ".content-info-wrapper"]}
        page.mouse.click(*[(a + b) / 2 for a, b in [(before[".content-info-wrapper"][0], before[".content-info-wrapper"][2]), (before[".content-info-wrapper"][1], before[".content-info-wrapper"][1] + 10)]])
        page.wait_for_timeout(700)
        check("a click on the song in the player opens the screen, with the lyrics", is_open(page) and tab(page) == "Lyrics" and sent(page, "lyrics") == [{"open": True}], (is_open(page), tab(page)))
        tell(page, "lyrics", synced)
        page.wait_for_timeout(700)
        shot(page, "black-lyrics")
        art = box(page, "#player")
        check("the cover is large, square and round at the corners", art == box(page, "#song-image img") and art[2] - art[0] == art[3] - art[1] == 440 and art[0] == 88 and style(page, "#player", "border-top-left-radius") == "16px", art)
        name = box(page, ".content-info-wrapper")
        check("the name lies under it", name[0] == art[0] and name[1] == art[3] + 22 and style(page, "ytmusic-player-bar .title", "font-size") == "32px", (name, art))
        check("with the artist and the album, not the year", page.evaluate("document.querySelector('ytmusic-player-bar .byline').innerText.trim()") == "فرقة الساحل • Album", page.evaluate("document.querySelector('ytmusic-player-bar .byline').innerText"))
        play, line = box(page, "#play-pause-button"), box(page, "#progress-bar #progressContainer")
        check("the buttons are in the middle, under the time line", (play[0] + play[2]) / 2 == 640 and line[3] < play[1] and abs((line[0] + line[2]) / 2 - 640) <= 1 and line[2] - line[0] > 900, (play, line))
        near = page.evaluate("document.querySelector('#rustube-window').getBoundingClientRect().left - document.querySelector('#rustube-panel').getBoundingClientRect().right")
        check("the controls' button stands beside the window's", 0 <= near <= 24, near)
        check("the page is black, up to the window's corners", all(colour(page, x, y) == (0, 0, 0) for x, y in [(2, 2), (640, 30), (2, 797), (1277, 797), (600, 400)]))
        now_line = ours(page, "const l = root.querySelector('.line.now'), b = l.getBoundingClientRect(), s = getComputedStyle(l); return [l.textContent, s.opacity, s.fontSize, s.direction, Math.round(b.right), Math.round(b.top)];")
        check("the line that is sung is bright, Arabic on the right", now_line[0] == WORDS[2] and now_line[1] == "1" and now_line[3] == "rtl" and now_line[4] == 1192 and 160 < now_line[5] < 420, now_line)
        check("the others are not", float(ours(page, "return getComputedStyle(root.querySelectorAll('.line')[5]).opacity;")) == 0.4)
        times = ours(page, "return ['.passed', '.length'].map((s) => root.querySelector(s).textContent);")
        check("the times stand at the ends of the line", times == ["1:24", "3:48"], times)
        ours(page, "[...root.querySelectorAll('.timing button')][0].click();")
        check("Earlier moves the lyrics, and the app keeps it", sent(page, "timing") == [{"id": "", "seconds": 0.5}] and ours(page, "return root.querySelector('.shift').textContent;") == "+0.5 s", sent(page, "timing"))
        page.mouse.click(name[0] + 40, name[1] + 20)
        check("a click on the name does not close it", is_open(page))
        page.mouse.move(600, 640)
        page.wait_for_timeout(250)
        rare = "['.dislike', '.menu'].map((s) => Number(getComputedStyle(document.querySelector('ytmusic-player-bar .middle-controls ' + s)).opacity))"
        hidden = page.evaluate(rare)
        page.mouse.move(name[0] + 40, name[1] + 20)
        page.wait_for_timeout(300)
        check("like is there, dislike and the menu come with the mouse", hidden == [0, 0] and page.evaluate(rare) == [1, 1] and style(page, ".like button", "color") == "rgb(247, 200, 49)" and box(page, ".like button")[2] == art[2], (hidden, page.evaluate(rare), box(page, ".like button"), art))
        page.mouse.move(line[0] + (line[2] - line[0]) / 2, line[1] + 1)
        tip = box(page, "#rustube-time")
        check("the time under the mouse is shown over the line", page.text_content("#rustube-time") == "1:54" and abs((tip[0] + tip[2]) / 2 - 640) <= 1 and tip[3] < line[1], (tip, line))
        page.mouse.move(600, 640)

        # The songs that follow.
        page.evaluate("document.querySelector('#rustube-now').inside.querySelectorAll('.tabs button')[1].click(); 0")
        page.wait_for_timeout(500)
        shot(page, "black-next")
        check("the other tab has the songs that follow", tab(page) == "Next songs" and sent(page, "lyrics")[-1] == {"open": False} and page.is_visible("#side-panel"))
        first = "(() => { const top = document.querySelector('#tab-renderer').getBoundingClientRect().top; return [...document.querySelectorAll('ytmusic-player-queue-item')].findIndex((i) => i.getBoundingClientRect().top >= top - 1); })()"
        check("beginning with the next one", page.evaluate(first) == 4, page.evaluate(first))
        side, item = box(page, "#side-panel"), box(page, "ytmusic-player-queue-item:nth-child(5) .left-items")
        check("in rows with a larger cover", item[2] - item[0] == 52 and item[0] == 616 and page.evaluate("document.querySelector('ytmusic-player-queue-item').offsetHeight") == 68, (item, side))
        check("that is loaded in a larger size", page.evaluate("document.querySelector('ytmusic-player-queue-item img').currentSrc").endswith("=w120-h120-l90-rj") and page.evaluate("document.querySelector('#song-image img').currentSrc").endswith("=w1200-h1200-l90-rj"))
        page.evaluate("document.querySelector('ytmusic-player-queue-item img').src = 'https://lh3.googleusercontent.com/7=w60-h60-l90-rj'; 0")
        page.wait_for_timeout(100)
        check("also when YouTube uses the row for another song", page.evaluate("document.querySelector('ytmusic-player-queue-item img').currentSrc").endswith("/7=w120-h120-l90-rj"))
        page.evaluate("window.rows = [...document.querySelectorAll('ytmusic-player-queue-item')]; rows[3].removeAttribute('selected'); rows[4].setAttribute('selected', ''); 0")
        page.wait_for_timeout(1100)
        check("the list follows as soon as another song is chosen", page.evaluate(first) == 5, page.evaluate(first))
        page.evaluate("song('Long Way Home', 'The Late Lanes'); document.getElementById('v').dispatchEvent(new Event('playing', { bubbles: true })); 0")
        page.wait_for_timeout(2600)
        check("and stays there when it plays", page.evaluate(first) == 5, page.evaluate(first))
        page.mouse.move(900, 400), page.mouse.wheel(0, -1000)
        page.wait_for_timeout(200)
        check("what was played before lies above it", page.evaluate(first) == 0, page.evaluate(first))
        page.evaluate("rows[4].removeAttribute('selected'); rows[29].setAttribute('selected', ''); 0")
        ours(page, "all[0].click(); all[1].click();")
        check("after the last song there is nothing to follow", page.evaluate("document.documentElement.style.getPropertyValue('--np-rest')") == "")
        page.evaluate("rows[29].removeAttribute('selected'); rows[27].setAttribute('selected', ''); 0")
        ours(page, "all[0].click(); all[1].click();")
        page.wait_for_timeout(100)
        check("a short rest of the list comes up all the way too", page.evaluate(first) == 28, page.evaluate(first))

        # YouTube's other pages about the song.
        names = ours(page, "return all.map((b) => [b.textContent, getComputedStyle(b).opacity]);")
        check("two tabs are seen", [n for n, o in names if o == "1"] == ["Lyrics", "Next songs"] and len(names) == 4, names)
        tabs_at = ours(page, "const b = root.querySelector('.tabs').getBoundingClientRect(); return [b.left + 10, b.top + 20];")
        page.mouse.move(*tabs_at)
        page.wait_for_timeout(250)
        check("YouTube's others come with the mouse", ours(page, "return all.map((b) => getComputedStyle(b).opacity);") == ["1"] * 4)
        ours(page, "all[3].click();")
        page.mouse.move(600, 640)
        page.wait_for_timeout(300)
        check("and open", tab(page) == "Related" and page.evaluate("tabs.at(-1)") == "Related" and page.is_visible("#about") and ours(page, "return getComputedStyle(all[3]).opacity;") == "1")
        ours(page, "all[1].click();")
        check("the songs come back", page.evaluate("tabs.at(-1)") == "Up next" and page.is_visible("ytmusic-player-queue"))

        # Closing.
        page.keyboard.press("Escape")
        page.wait_for_timeout(60)
        check("Escape closes it", not is_open(page) and page.evaluate("document.documentElement.classList.contains('rustube-leaving')"))
        check("while it slides away the page keeps its shape", box(page, "#main-panel")[2] - box(page, "#main-panel")[0] == 440)
        page.wait_for_timeout(700)
        after = {s: box(page, s) for s in before}
        check("and everything is back in its place", after == before and page.query_selector("#rustube-now") is None and not page.evaluate("document.documentElement.classList.contains('rustube-leaving')") and page.query_selector("#rustube-mini-button") is None, (before, after))
        page.evaluate("document.querySelector('.toggle-player-page-button').click(); 0")
        page.wait_for_timeout(500)
        check("it opens again with the tab that was used last", tab(page) == "Next songs")
        page.keyboard.press("Control+l")
        check("Ctrl+L goes to the lyrics", tab(page) == "Lyrics" and is_open(page))
        page.keyboard.press("Control+l")
        page.wait_for_timeout(500)
        check("and a second time closes it", not is_open(page))
        page.keyboard.press("Control+l")
        page.wait_for_timeout(500)
        check("a third time opens it with them", is_open(page) and tab(page) == "Lyrics")
        ours(page, "root.querySelector('.down').click();")
        page.wait_for_timeout(500)
        check("the arrow closes it too", not is_open(page))
        page.click("#rustube-lyrics-button")
        page.wait_for_timeout(500)
        check("so does the button in the bar open it", is_open(page) and page.get_attribute("#rustube-lyrics-button", "aria-pressed") == "true")
        page.evaluate("layout.setAttribute('player-fullscreened', ''); 0")
        page.wait_for_timeout(50)
        full = is_open(page)
        page.evaluate("layout.removeAttribute('player-fullscreened'); 0")
        page.wait_for_timeout(50)
        check("a full-screen video has YouTube's own page", not full and is_open(page))

        # A menu of YouTube's has the first right to Escape. The empty top still moves the window.
        page.evaluate("window.popup = document.createElement('ytmusic-popup-container'), menu = document.createElement('tp-yt-iron-dropdown'); menu.style.cssText = 'position:fixed;display:block;width:9px;height:9px'; popup.append(menu); document.body.append(popup); 0")
        page.keyboard.press("Escape")
        check("Escape first closes a menu", is_open(page))
        page.evaluate("popup.remove(); 0")
        page.mouse.move(500, 20), page.mouse.down(), page.mouse.move(530, 26), page.mouse.up()
        check("the window can be dragged by the top", sent(page, "drag") == [{}], sent(page, "drag"))
        page.mouse.dblclick(500, 20)
        check("and maximised", sent(page, "window")[-1] == {"act": "maximize"})
        page.click("#rustube-panel")
        check("the controls' button works", sent(page, "panel") == [{"keys": False}] and sent(page, "bar")[-1] == {"ready": True}, sent(page, "bar"))
        page.click("#rustube-mini-button")
        check("so does the mini player's", sent(page, "mini") == [{}])
        tell(page, "mini", {"scale": 1, "width": 380, "height": 112, "square": False})
        page.wait_for_timeout(100)
        shown = page.evaluate("[...document.body.children].filter((e) => { const s = getComputedStyle(e); return s.visibility !== 'hidden' && s.display !== 'none' && e.getBoundingClientRect().width; }).map((e) => e.id)")
        check("which has the window to itself", shown == ["rustube-mini"], shown)
        tell(page, "mini", {"scale": 0})
        page.wait_for_timeout(600)
        check("and the screen is still there after it", is_open(page) and ours(page, "return root.host.getBoundingClientRect().width;") == 1280)
        check("no script errors", page.errors == [], page.errors)
        page.close()

        # The Floating look, a video, and names of any length.
        page = open_page(html, FLOATING)
        bar = box(page, "ytmusic-player-bar")
        page.click("#rustube-lyrics-button")
        page.wait_for_timeout(600)
        tell(page, "lyrics", {"state": "synced", "lines": [[68 + i * 8, t] for i, t in enumerate(["Amber lights keep counting us home", "Nobody asks how far it is", "We left the map in the glovebox", "And the city folds up small behind", "One more song before the turn"] * 3)]})
        page.wait_for_timeout(700)
        shot(page, "floating-lyrics")
        check("the whole screen has the cover's colour", all(b > r and b > g for r, g, b in [colour(page, x, y) for x, y in [(3, 3), (640, 30), (3, 796), (1276, 796)]]) and page.is_visible("#rustube-mini-button") and page.is_hidden("#rustube-lyrics-button"))
        check("with nothing of the bars", page.evaluate("[['#mini-guide', 50, 300], ['ytmusic-search-box', 640, 26]].every(([s, x, y]) => !document.elementFromPoint(x, y).closest(s))"))
        page.evaluate("document.querySelector('ytmusic-player').setAttribute('video-mode', ''); page.setAttribute('video-mode', ''); 0")
        page.wait_for_timeout(200)
        shot(page, "floating-video")
        art, film = box(page, "#player"), box(page, "#v")
        check("a video has its own shape and fills it", film == art and abs((art[2] - art[0]) * 9 / 16 - (art[3] - art[1])) <= 1 and art[2] - art[0] > 560, (art, film))
        check("the lyrics still have room", ours(page, "return root.querySelector('.words').getBoundingClientRect().width;") > 400)
        page.evaluate("document.querySelector('ytmusic-player').removeAttribute('video-mode'); page.removeAttribute('video-mode'); page.setAttribute('has-av-switcher', ''); 0")
        page.hover("#main-panel")
        page.wait_for_timeout(300)
        check("songs with a video have the switch on the cover", style(page, ".av", "opacity") == "1" and box(page, ".av-toggle")[1] > box(page, "#player")[1])
        label = "document.querySelector('ytmusic-player-bar .title').textContent = {}; document.getElementById('v').dispatchEvent(new Event('timeupdate', {{ bubbles: true }})); 0"
        page.evaluate(label.format("'A name that is a good deal longer than most'"))
        check("long names are written smaller", style(page, "ytmusic-player-bar .title", "font-size") == "22px", style(page, "ytmusic-player-bar .title", "font-size"))
        page.evaluate(label.format("'Short'"))
        check("and short ones large again", style(page, "ytmusic-player-bar .title", "font-size") == "32px")
        page.keyboard.press("Escape")
        page.wait_for_timeout(900)
        check("the floating player is back afterwards", box(page, "ytmusic-player-bar") == bar and page.is_visible("#rustube-lyrics-button"), (box(page, "ytmusic-player-bar"), bar))

        # Nothing lies on anything else, at any size.
        apart = """() => { const bad = [], root = document.querySelector('#rustube-now').inside, at = (e) => e.getBoundingClientRect();
          const seen = (e) => { const s = getComputedStyle(e), b = at(e); return s.visibility !== 'hidden' && s.display !== 'none' && b.width > 1 && b.height > 1; };
          const parts = [...['#player', '.content-info-wrapper', '.like button', '#play-pause-button', '.previous-button', '.next-button', '.shuffle', '.repeat', '.volume', '.volume-slider', '#rustube-mini-button', '#progress-bar #progressContainer', '#rustube-panel', '#rustube-window'].map((s) => [s, document.querySelector(s)]),
            ...['.down', '.tabs', '.timing', '.words', '.passed', '.length'].map((s) => [s, root.querySelector(s)])].filter(([, e]) => e && seen(e)).map(([n, e]) => [n, at(e)]);
          for (const [n, b] of parts) if (b.left < -0.5 || b.top < -0.5 || b.right > innerWidth + 0.5 || b.bottom > innerHeight + 0.5) bad.push(n + ' leaves the window');
          parts.forEach(([n, a], i) => parts.slice(i + 1).forEach(([m, b]) => { if (a.left < b.right - 0.5 && b.left < a.right - 0.5 && a.top < b.bottom - 0.5 && b.top < a.bottom - 0.5) bad.push(n + ' on ' + m); }));
          if (at(root.querySelector('.words')).height < 90) bad.push('no room for the lyrics');
          return bad; }"""
        page.keyboard.press("Control+l")
        page.wait_for_timeout(500)
        tell(page, "lyrics", synced)
        problems = []
        for video in (False, True):
            page.evaluate(f"for (const e of [page, document.querySelector('ytmusic-player')]) e.toggleAttribute('video-mode', {json.dumps(video)}); 0")
            for w, h in SIZES:
                page.set_viewport_size({"width": w, "height": h})
                page.wait_for_timeout(60)
                problems += [(w, h, video, b) for b in page.evaluate(apart)]
                if not video and w in (2560, 904, 560, 420) or video and w == 700:
                    shot(page, f"{w}x{h}{'-video' if video else ''}")
        check("nothing touches or leaves the window at any size", problems == [], problems[:10])
        check("nothing is blurred while drawing", page.evaluate("[...document.querySelectorAll('*')].filter((e) => { const s = getComputedStyle(e); return s.backdropFilter !== 'none' || s.filter.includes('blur'); }).length") == 0)
        check("no script errors in the other look", page.errors == [], page.errors)
        page.close()

        # Arabic letters reach far below their line, and nothing may cut them.
        deep = "قلبي يحييج بي"
        def cut(page, name):
            """Whether the picture changes when nothing is cut any more."""
            before = Image.open(BytesIO(page.screenshot())).convert("L")
            page.evaluate(f"window.one = {name}; one.style.setProperty('overflow', 'visible', 'important'); 0")
            after = Image.open(BytesIO(page.screenshot())).convert("L")
            page.evaluate("one.style.removeProperty('overflow'); 0")
            return ImageChops.difference(before, after).point(lambda v: 255 if v > 24 else 0).getbbox()
        cuts = []
        for look in (BLACK, FLOATING):
            page = open_page(build(at=0).replace("موج هادي", deep).replace("فرقة الساحل", deep).replace("Long Way Home", deep).replace("صباح", "قلبي").replace("\\u0635\\u0628\\u0627\\u062d", "قلبي"), look)
            page.wait_for_timeout(600)
            places = [f"document.querySelector('ytmusic-player-bar {s}')" for s in (".title", ".byline")]
            if look is FLOATING:
                cuts += [(p_, cut(page, p_)) for p_ in [*places, "[...document.querySelector('#rustube-playlists').inside.querySelectorAll('.name')].find((e) => e.textContent === 'قلبي')"]]
            page.click("#rustube-lyrics-button")
            page.wait_for_timeout(700)
            cuts += [(p_, cut(page, p_)) for p_ in places]
            ours(page, "all[1].click();")
            page.wait_for_timeout(400)
            cuts += [(p_, cut(page, p_)) for p_ in ["document.querySelectorAll('ytmusic-player-queue-item .song-title')[1]"]]
            for size in ({"width": 380, "height": 112, "square": False}, {"width": 260, "height": 260, "square": True}):
                tell(page, "mini", {"scale": 1, **size})
                page.mouse.move(60, 60)
                page.wait_for_timeout(900)
                cuts += [(p_, cut(page, p_)) for p_ in [f"document.querySelector('#rustube-mini').inside.querySelector('{s}')" for s in (".title", ".artist")]]
                tell(page, "mini", {"scale": 0})
                page.wait_for_timeout(500)
            page.close()
        check("no letter is cut anywhere", len(cuts) == 17 and [c for c in cuts if c[1]] == [], [c for c in cuts if c[1]] or len(cuts))

        # Without a song there is nothing to show, and YouTube may change its page.
        page = open_page(html.replace(" player-visible", ""), BLACK)
        page.keyboard.press("Control+l")
        page.wait_for_timeout(200)
        check("without a song it says so", not is_open(page) and page.text_content("#rustube-note") == "Play a song first.")
        page.wait_for_timeout(2700)
        check("for a moment", page.query_selector("#rustube-note") is None)
        page.close()
        page = open_page(html.replace('id="side-panel"', 'id="other"'), FLOATING)
        page.click("#rustube-lyrics-button")
        page.wait_for_timeout(500)
        check("if YouTube renames a part, its page opens as it is", not is_open(page) and box(page, "ytmusic-player-page") == [104, 52, 1280, 790] and box(page, "ytmusic-player-bar") == bar, box(page, "ytmusic-player-page"))
        check("without script errors", page.errors == [], page.errors)
        browser.close()
    print(f"{passed} checks passed")


if __name__ == "__main__":
    main()
