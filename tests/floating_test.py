"""The Floating look in Chromium.

    python tests/floating_test.py [folder for screenshots]

The page below has the outer parts of YouTube Music with the names and rules
they had on the live page in December 2026.
"""
import base64, json, pathlib, re, struct, sys
from io import BytesIO
from PIL import Image
from playwright.sync_api import sync_playwright
ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
mod = (ROOT / "src/page/mod.rs").read_text(encoding="utf8")
parts = [(ROOT / "src/page" / n).read_text(encoding="utf8") for n in re.findall(r'include_str!\("(\w+\.js)"\)', mod) if n != "probe.js"]
SCRIPT = "(() => {\n'use strict';\n" + "".join(parts) + "})();"


def key(name, title, own=""):
    return f'<yt-icon-button class="{name} style-scope ytmusic-player-bar" {own} title="{title}"><svg viewBox="0 0 24 24" width="24" height="24" style="fill:currentColor"><path d="M7 5v14l11-7z"/></svg></yt-icon-button>'


def entry(name, slim, active=""):
    return f'<ytmusic-guide-entry-renderer class="style-scope ytmusic-guide-section-renderer" is-primary {active} {"is-collapsed" if slim else ""}><tp-yt-paper-item id="item" class="style-scope ytmusic-guide-entry-renderer"><yt-icon class="guide-icon style-scope ytmusic-guide-entry-renderer"></yt-icon><div class="title-column style-scope ytmusic-guide-entry-renderer"><div class="title style-scope ytmusic-guide-entry-renderer">{name}</div></div></tp-yt-paper-item></ytmusic-guide-entry-renderer>'


def menu(slim):
    names = entry("Home", slim, "active") + entry("Explore", slim) + entry("Library", slim)
    return f'<ytmusic-guide-renderer class="style-scope ytmusic-app" {"is-collapsed" if slim else ""}><div id="sections" class="style-scope ytmusic-guide-renderer"><ytmusic-guide-section-renderer class="style-scope ytmusic-guide-renderer" {"is-collapsed" if slim else ""}>{names}</ytmusic-guide-section-renderer></div></ytmusic-guide-renderer>'


PAGE = """<!doctype html><title>x</title><style>
html { --ytmusic-nav-bar-height: 64px; --ytmusic-player-bar-height: 72px; --ytmusic-scrollbar-width: 12px; font-size: 10px; }
body { margin: 0; background: #030303; color: #fff; font: 14px Roboto, sans-serif; }
yt-icon-button, ytmusic-app, ytmusic-app-layout, ytmusic-player-page, tp-yt-paper-slider, tp-yt-paper-progress, ytmusic-search-box, ytmusic-carousel { display: block; }
ytmusic-app { --ytmusic-guide-width: 72px; --ytmusic-content-width: min(calc(100vw - 200px - var(--ytmusic-guide-width) - var(--ytmusic-scrollbar-width)), 1478px); }
ytmusic-app:not([guide-collapsed]) { --ytmusic-guide-width: 240px; }
@media (max-width: 935px) { ytmusic-app, ytmusic-app:not([guide-collapsed]) { --ytmusic-guide-width: 72px; } }
@media (max-width: 615px) { ytmusic-app, ytmusic-app:not([guide-collapsed]) { --ytmusic-guide-width: 0px; } ytmusic-app #mini-guide.ytmusic-app { display: none; } }
#nav-bar-background.ytmusic-app-layout, ytmusic-app-layout > [slot="nav-bar"] { position: fixed; top: 0; left: 0; height: var(--ytmusic-nav-bar-height); z-index: 5; }
#nav-bar-background.ytmusic-app-layout { right: 0; background: #030303; }
ytmusic-nav-bar { display: flex; width: calc(100vw - var(--ytmusic-scrollbar-width)); align-items: center; }
.left-content.ytmusic-nav-bar { display: flex; align-items: center; width: var(--ytmusic-guide-width); height: 100%; }
#guide-button.ytmusic-nav-bar { width: 40px; height: 40px; margin-left: 16px; } ytmusic-logo.ytmusic-nav-bar { padding: 20px 12px; }
.center-content.ytmusic-nav-bar { display: flex; position: absolute; width: min(100vw - 400px, 1478px); height: 64px; left: 50%; transform: translateX(-50%); }
ytmusic-search-box.ytmusic-nav-bar { position: relative; width: 100%; max-width: 480px; --ytmusic-search-box-height: 40px; }
.search-box.ytmusic-search-box { display: flex; height: 40px; border: 1px solid #555; background: #2a2a2a; }
input.ytmusic-search-box { flex: 1; min-width: 0; border: 0; background: none; color: #fff; }
.right-content.ytmusic-nav-bar { display: flex; align-items: center; position: absolute; right: 100px; }
.avatar { width: 32px; height: 32px; border-radius: 50%; border: 0; background: #7a5; flex: none; }
#mini-guide.ytmusic-app { position: fixed; z-index: 4; top: 0; left: 0; height: 100%; box-sizing: border-box; }
#guide-wrapper.ytmusic-app { position: fixed; z-index: 4; height: 100%; left: 0; top: 0; background: #030303; width: var(--ytmusic-guide-width); border-right: 1px solid #333; box-sizing: border-box; }
#guide-spacer.ytmusic-app, #mini-guide-spacer.ytmusic-app { margin-top: var(--ytmusic-nav-bar-height); }
ytmusic-app[guide-collapsed] #guide-wrapper.ytmusic-app { display: none; }
@media (max-width: 935px) { ytmusic-app #guide-wrapper.ytmusic-app { display: none; } }
ytmusic-guide-renderer { display: inline-block; width: 240px; box-sizing: border-box; padding-top: 8px; } ytmusic-guide-renderer[is-collapsed] { width: 72px; }
ytmusic-guide-section-renderer { display: inline-block; box-sizing: border-box; padding: 0 8px; width: 100%; }
ytmusic-guide-entry-renderer { display: inline-block; width: 100%; font-size: 20px; } yt-icon { display: inline-block; width: 24px; height: 24px; background: #fff; border-radius: 6px; margin-right: 20px; }
tp-yt-paper-item { display: flex; align-items: center; min-height: 48px; padding: 0 16px; }
ytmusic-guide-entry-renderer[is-collapsed] tp-yt-paper-item { display: block; padding: 12px 0; text-align: center; } ytmusic-guide-entry-renderer[is-collapsed] yt-icon { margin: 0 0 5px; }
#content.ytmusic-app { position: relative; margin-left: 0; padding: 80px 0 112px; margin-bottom: var(--ytmusic-player-bar-height); }
.background-gradient { position: relative; padding-left: var(--ytmusic-guide-width); background: linear-gradient(rgba(0,0,0,.6), #030303); }
section { width: var(--ytmusic-content-width); margin: 0 auto 40px; } h2 { font-size: 24px; margin: 0 0 14px; } .shelf { display: flex; gap: 24px; overflow: hidden; } .shelf i { flex: none; width: 170px; height: 170px; border-radius: 14px; }
ytmusic-player-page { position: fixed; z-index: 2; top: var(--ytmusic-nav-bar-height); left: var(--ytmusic-guide-width); width: calc(100vw - var(--ytmusic-guide-width)); height: calc(100vh - var(--ytmusic-nav-bar-height) - var(--ytmusic-player-bar-height)); transform: translate3d(0, 100vh, 0); background: #030303; }
ytmusic-app-layout[player-page-open] > ytmusic-player-page { transform: none; }
#player-bar-background.ytmusic-app-layout, ytmusic-app-layout > [slot="player-bar"] { position: fixed; bottom: 0; left: 0; height: var(--ytmusic-player-bar-height); z-index: 4; }
ytmusic-player-bar { display: grid; width: 100%; grid-template-columns: 0fr 1fr 0fr; grid-template-areas: "start middle end"; background-color: #212121; color: #aaa; }
.left-controls.ytmusic-player-bar { grid-area: start; } .middle-controls.ytmusic-player-bar { grid-area: middle; justify-content: center; min-width: 0; } .right-controls.ytmusic-player-bar { grid-area: end; position: relative; }
:is(.left-controls, .left-controls-buttons, .middle-controls, .middle-controls-buttons, .right-controls, .right-controls-buttons).ytmusic-player-bar { display: flex; align-items: center; }
yt-icon-button.ytmusic-player-bar { width: 36px; height: 36px; margin: 4px; display: grid; place-items: center; } .play-pause-button.ytmusic-player-bar { width: 52px; height: 52px; }
.thumbnail-image-wrapper.ytmusic-player-bar { height: 40px; position: relative; } .image.ytmusic-player-bar { height: 40px; }
.content-info-wrapper.ytmusic-player-bar { display: flex; flex-direction: column; overflow: hidden; margin: 0 8px 0 16px; } .content-info-wrapper.ytmusic-player-bar > * { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.time-info.ytmusic-player-bar { white-space: nowrap; margin: 0 16px 0 8px; } .volume-slider.ytmusic-player-bar { width: 100px; height: 32px; opacity: 0; pointer-events: none; }
.thumbs, ytmusic-menu-renderer { display: block; width: 74px; height: 36px; } ytmusic-menu-renderer { width: 36px; } ytmusic-player-expanding-menu { position: absolute; }
@media (max-width: 1149px) { .repeat.ytmusic-player-bar, .shuffle.ytmusic-player-bar, .volume.ytmusic-player-bar, .volume-slider.ytmusic-player-bar { display: none; } } @media (min-width: 1150px) { .expand-button.ytmusic-player-bar { display: none; } }
@media (max-width: 935px) { .image.ytmusic-player-bar, .thumbnail-image-wrapper.ytmusic-player-bar, .thumbs.ytmusic-player-bar, .time-info.ytmusic-player-bar { display: none; } }
#progress-bar.ytmusic-player-bar { position: absolute; top: 1px; left: -16px; width: 100%; height: 32px; transform: translateY(-50%); }
tp-yt-paper-slider { display: flex; align-items: center; } #progress-bar.ytmusic-player-bar { display: block; }
#sliderContainer { position: relative; width: 100%; height: 32px; margin-left: var(--paper-slider-container-margin, calc(15px + var(--paper-slider-height, 2px) / 2)); margin-right: var(--paper-slider-container-margin, calc(15px + var(--paper-slider-height, 2px) / 2)); }
.bar-container { position: absolute; inset: 0; overflow: hidden; } .ring > .bar-container { left: var(--paper-slider-bar-container-ring-left, 7px); } #sliderBar { padding: 15px 0; } #progressContainer { position: relative; height: var(--paper-slider-height, 2px); background: var(--paper-slider-container-color, #555); }
#primaryProgress { position: absolute; inset: 0; background: var(--paper-slider-active-color, #f03); transform: scaleX(.37); transform-origin: left; } #sliderKnob { position: absolute; top: 0; left: calc(37% - 16px); width: 32px; height: 32px; }
#hover-time-info.ytmusic-player-bar { display: block; position: absolute; }
</style><ytmusic-app class="style-scope"><ytmusic-app-layout id="layout" class="style-scope ytmusic-app" player-visible>
<div id="nav-bar-background" class="style-scope ytmusic-app-layout"></div>
<ytmusic-nav-bar slot="nav-bar" class="style-scope ytmusic-app">
  <div id="left-content" class="left-content style-scope ytmusic-nav-bar"><yt-icon-button id="guide-button" class="style-scope ytmusic-nav-bar">&#9776;</yt-icon-button><ytmusic-logo class="style-scope ytmusic-nav-bar"><a href="#"><picture>YouTube Music</picture></a></ytmusic-logo></div>
  <div class="center-content style-scope ytmusic-nav-bar"><ytmusic-search-box class="style-scope ytmusic-nav-bar"><div class="search-container style-scope ytmusic-search-box"><div class="search-box style-scope ytmusic-search-box"><input id="input" class="style-scope ytmusic-search-box" placeholder="Search songs, albums, artists, podcasts"></div></div></ytmusic-search-box></div>
  <div id="right-content" class="right-content style-scope ytmusic-nav-bar"><ytmusic-cast-button><a href="#">cast</a></ytmusic-cast-button><button class="avatar" aria-label="Account"></button></div>
</ytmusic-nav-bar>
<div id="mini-guide-background" class="style-scope ytmusic-app-layout"></div>
<div id="guide-wrapper" class="style-scope ytmusic-app"><div id="guide-spacer" class="style-scope ytmusic-app"></div>__WIDE__</div>
<div id="mini-guide" class="style-scope ytmusic-app" style="display: none"><div id="mini-guide-spacer" class="style-scope ytmusic-app"></div>__SLIM__</div>
<div id="content" class="style-scope ytmusic-app"><div class="background-gradient style-scope ytmusic-browse-response"></div></div>
<ytmusic-player-page slot="player-page" class="style-scope ytmusic-app"></ytmusic-player-page>
<div id="player-bar-background" class="style-scope ytmusic-app-layout"></div>
<ytmusic-player-bar slot="player-bar" class="style-scope ytmusic-app" repeat-mode="NONE">
  <div id="left-controls" class="left-controls style-scope ytmusic-player-bar"><div class="left-controls-buttons style-scope ytmusic-player-bar">__LEFT__</div><span class="time-info style-scope ytmusic-player-bar">1:24 / 3:48</span></div>
  <div class="middle-controls style-scope ytmusic-player-bar"><div class="thumbnail-image-wrapper style-scope ytmusic-player-bar"><img class="image style-scope ytmusic-player-bar" src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='90'%3E%3Crect width='160' height='90' fill='%231d45b8'/%3E%3Ccircle cx='90' cy='40' r='24' fill='%23f7c831'/%3E%3C/svg%3E"></div>
    <div class="content-info-wrapper style-scope ytmusic-player-bar"><div class="title style-scope ytmusic-player-bar">&#1605;&#1608;&#1580; &#1607;&#1575;&#1583;&#1610; and a long name behind it</div><div class="byline style-scope ytmusic-player-bar">&#1601;&#1585;&#1602;&#1577; &#1575;&#1604;&#1587;&#1575;&#1581;&#1604; &bull; Album &bull; 2012</div></div>
    <div class="middle-controls-buttons style-scope ytmusic-player-bar"><ytmusic-like-button-renderer class="thumbs style-scope ytmusic-player-bar"></ytmusic-like-button-renderer><ytmusic-menu-renderer class="menu style-scope ytmusic-player-bar"></ytmusic-menu-renderer></div></div>
  <div id="right-controls" class="right-controls style-scope ytmusic-player-bar"><tp-yt-paper-slider id="volume-slider" class="volume-slider style-scope ytmusic-player-bar"><div id="sliderContainer"><div class="bar-container"><tp-yt-paper-progress id="sliderBar"><div id="progressContainer" class="loud"></div></tp-yt-paper-progress></div></div></tp-yt-paper-slider><div class="right-controls-buttons style-scope ytmusic-player-bar">__RIGHT__</div><ytmusic-player-expanding-menu class="style-scope ytmusic-player-bar"></ytmusic-player-expanding-menu>__UP__</div>
  <span id="hover-time-info" class="style-scope ytmusic-player-bar">0:00</span>
  <tp-yt-paper-slider id="progress-bar" class="style-scope ytmusic-player-bar"><div id="sliderContainer" class="ring"><div class="bar-container"><tp-yt-paper-progress id="sliderBar"><div id="progressContainer"><div id="primaryProgress"></div></div></tp-yt-paper-progress></div><div id="sliderKnob"></div></div></tp-yt-paper-slider>
</ytmusic-player-bar>
</ytmusic-app-layout></ytmusic-app><ytmusic-player-queue><ytmusic-player-queue-item selected></ytmusic-player-queue-item></ytmusic-player-queue><video id="v"></video>
<script>
const colours = ['#1d45b8', '#431530', '#8fd19e', '#e8e6e1', '#0e4a4f', '#e2572b', '#6f9fc4', '#d9a441'];
const add = (parent, tag, text = '', name = '') => { const e = document.createElement(tag); e.textContent = text; e.className = name; parent.append(e); return e; };
for (let k = 0; k < 8; k++) { const box = add(document.querySelector('.background-gradient'), 'section'); add(box, 'h2', k ? 'Quick picks' : 'Listen again'); const shelf = add(box, 'div', '', 'shelf'); for (let i = 0; i < 14; i++) add(shelf, 'i').style.background = colours[(i + k) % 8]; }
document.getElementById('guide-button').addEventListener('click', () => {
  const slim = document.querySelector('ytmusic-app').toggleAttribute('guide-collapsed');
  document.getElementById('mini-guide').style.display = slim ? '' : 'none'; // as YouTube does it
});
// The listener's playlists, in the shape that YouTube's own service answers.
const covers = colours.map((c, i) => 'data:image/svg+xml,' + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><rect width="4" height="4" fill="${c}"/><rect width="2" height="2" fill="${colours[(i + 3) % 8]}"/><rect x="2" y="2" width="2" height="2" fill="${colours[(i + 5) % 8]}"/></svg>`));
const runs = (...parts) => ({ runs: parts.map((text) => ({ text })) });
window.names = NAMES;
const card = ([id, name], i) => ({ musicTwoRowItemRenderer: { title: runs(name), subtitle: runs('F', ' • ', `${i + 3} tracks`),
  thumbnailRenderer: { musicThumbnailRenderer: { thumbnail: { thumbnails: [{ url: 'https://lh3.googleusercontent.com/' + i + '=w226-h226' }] } } }, navigationEndpoint: { browseEndpoint: { browseId: 'VL' + id, extra: 'kept' } },
  thumbnailOverlay: { musicItemThumbnailOverlayRenderer: { content: { musicPlayButtonRenderer: { playNavigationEndpoint: { watchPlaylistEndpoint: { playlistId: id, params: 'P' } } } } } } } });
const grid = (names, from, token) => ({ gridRenderer: { items: names.map((n, i) => card(n, i + from)), ...(token && { continuations: [{ nextContinuationData: { continuation: token } }] }) } });
window.asked = [];
window.signedIn = true;
window.broken = false;
document.querySelector('ytmusic-app').networkManager = { fetch: async (address, body) => {
  asked.push(body);
  if (broken) throw new Error('503');
  if (!signedIn) return { contents: { singleColumnBrowseResultsRenderer: { tabs: [{ tabRenderer: { content: { sectionListRenderer: { contents: [{ itemSectionRenderer: { contents: [{ messageRenderer: { text: runs('Sign in') } }] } }] } } } }] } } };
  if (body.continuation) return { continuationContents: { gridContinuation: grid(names.slice(8), 8).gridRenderer } };
  const first = grid(names.slice(0, 8), 0, 'MORE');
  first.gridRenderer.items.unshift({ musicTwoRowItemRenderer: { title: runs('New playlist'), navigationEndpoint: { createPlaylistEndpoint: {} } } });
  return { contents: { singleColumnBrowseResultsRenderer: { tabs: [{ tabRenderer: { content: { sectionListRenderer: { contents: [first] } } } }] } } };
} };
document.querySelector('ytmusic-guide-renderer').data = { items: [{ guideSectionRenderer: { items: [] } }, { guideSectionRenderer: { items: ['LM', 'PL5', 'PL2'].map((id) => ({ guideEntryRenderer: { navigationEndpoint: { browseEndpoint: { browseId: 'VL' + id } } } })) } }] };
window.went = [];
document.addEventListener('yt-navigate', (event) => {
  const { browseEndpoint, watchPlaylistEndpoint } = event.detail.endpoint;
  went.push(event.detail.endpoint);
  if (browseEndpoint) history.pushState({}, '', '/playlist?list=' + browseEndpoint.browseId.slice(2));
  if (watchPlaylistEndpoint) document.querySelector('ytmusic-player-queue-item').data = { navigationEndpoint: { watchEndpoint: watchPlaylistEndpoint } };
});
</script>"""
NAMES = [["LM", "Liked Music"], ["PL1", "Songs 2024"], ["PL2", "صباح"], ["PL3", "NIGHT DRIVE 1987 ※ SYNTHWAVE"], ["PL4", "قديمة"], ["PL5", "Run"], ["PL6", "سفر"], ["PL7", "Cooking"],
         ["PL8", "هدوء"], ["PL9", "Songs 2 new"], ["PL10", "أغاني المساء"], ["PL11", "SONGS 3"], ["PL12", "مطر"]]
PAGE = (PAGE.replace("NAMES", json.dumps(NAMES, ensure_ascii=False)).replace("__WIDE__", menu(False)).replace("__SLIM__", menu(True))
        .replace("__LEFT__", key("previous-button", "Previous") + key("play-pause-button", "Play", 'id="play-pause-button"') + key("next-button", "Next"))
        .replace("__RIGHT__", key("volume", "Mute") + key("captions", "Captions") + key("repeat", "Repeat off") + key("shuffle", "Shuffle") + key("expand-button", "More player controls"))
        .replace("__UP__", key("toggle-player-page-button", "Open player page")))


def cover(i):
    """Four colours, as YouTube makes a playlist's cover from four songs."""
    some = ["#1d45b8", "#431530", "#8fd19e", "#e8e6e1", "#0e4a4f", "#e2572b", "#6f9fc4", "#d9a441"]
    im = Image.new("RGB", (160, 160), some[i % 8])
    for k, at in enumerate([(80, 0), (0, 80), (80, 80)]):
        im.paste(some[(i + 3 * k + 2) % 8], (*at, at[0] + 80, at[1] + 80))
    out = BytesIO()
    im.save(out, "PNG")
    return out.getvalue()


def picture():
    """A small BMP like the one the app makes."""
    w, h = 64, 40
    rows = b"".join(bytes((110 + y, 60 + x // 3, 40 + x)) for y in range(h) for x in range(w))
    head = b"BM" + struct.pack("<IIIIII", 54 + len(rows), 0, 54, 40, w, h) + struct.pack("<HH", 1, 24) + bytes(24)
    return "data:image/bmp;base64," + base64.b64encode(head + rows).decode()


FLOATING = {"frameless": True, "buttons": True, "maximized": False, "panel": False, "look": "floating", "scale": 1, "accent": "#f7c831", "tint": "#101c4e",
            "picture": picture(), "beside": 0}
BLACK = {**FLOATING, "look": "black", "picture": None}
FONT = [{"range": r, "data": base64.b64encode((ROOT / f"assets/rubik/rubik-{n}-wght-normal.woff2").read_bytes()).decode()}
        for n, r in [("latin", "U+20-7E,U+A0-FF,U+2013-2026"), ("arabic", "U+600-6FF")]]
WIDTHS = [2560, 1920, 1600, 1280, 1150, 1149, 1001, 1000, 936, 935, 904, 861, 860, 800, 700, 616, 615, 560, 480, 420]


def main():
    passed = 0

    def check(name, ok, detail=""):
        nonlocal passed
        assert ok, f"FAILED: {name} {detail}"
        passed += 1
        print("ok -", name)

    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 1280, "height": 800})
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.add_init_script("window.sent = []; window.ipc = { postMessage: (m) => sent.push(JSON.parse(m)) };")
        page.add_init_script("const open = Element.prototype.attachShadow; Element.prototype.attachShadow = function () { return this.inside = open.call(this, { mode: 'open' }); };")
        page.add_init_script("Object.defineProperties(HTMLMediaElement.prototype, { duration: { get: () => 228 }, currentTime: { get: () => 84 }, currentSrc: { get: () => 'x' } });")
        page.add_init_script(SCRIPT)
        page.route("https://lh3.googleusercontent.com/*", lambda r: r.fulfill(body=cover(int(re.search(r"com/(\d+)", r.request.url)[1])), content_type="image/png"))
        page.route("https://music.youtube.com/**", lambda r: r.fulfill(body=PAGE, content_type="text/html; charset=utf-8", headers={"content-security-policy": "require-trusted-types-for 'script'; font-src 'none'"}))
        page.goto("https://music.youtube.com/")
        tell = lambda name, data: page.evaluate(f"window.__rustube({json.dumps(name)}, {json.dumps(data)})")
        look = lambda f: tell("frame", f)
        sent = lambda kind: [{k: v for k, v in m.items() if k != "type"} for m in page.evaluate("sent") if m["type"] == kind]
        style = lambda selector, name: page.evaluate(f"getComputedStyle(document.querySelector({json.dumps(selector)})).getPropertyValue('{name}')")
        box = lambda selector: page.evaluate(f"(() => {{ const b = document.querySelector({json.dumps(selector)}).getBoundingClientRect(); return [b.left, b.top, b.right, b.bottom].map(Math.round); }})()")
        shot = lambda name: OUT and page.screenshot(path=OUT / f"look-{name}.png")
        colour = lambda x, y: Image.open(BytesIO(page.screenshot())).convert("RGB").getpixel((x, y))
        width = lambda w: page.set_viewport_size({"width": w, "height": 800})

        page.wait_for_timeout(500)
        tell("font", FONT)
        look(FLOATING)
        page.wait_for_timeout(700)
        shot("1280")
        check("the bar still works as the title bar", sent("bar")[-1] == {"ready": True} and page.is_visible("#rustube-window"))
        check("the menu is slim, with names under the icons", page.evaluate("document.querySelector('ytmusic-app').hasAttribute('guide-collapsed')") and box("#mini-guide") == [10, 52, 94, 790], box("#mini-guide"))
        check("the app's name leads home", style("ytmusic-logo a", "display") == "block" and page.evaluate("getComputedStyle(document.querySelector('ytmusic-logo a'), '::after').content") == '"Rustube Music"' and page.is_hidden("ytmusic-logo picture"))
        search = box("ytmusic-search-box")
        check("the search is in the middle of the window", abs((search[0] + search[2]) / 2 - 640) <= 1 and search[2] - search[0] == 420, search)
        bar = box("ytmusic-player-bar")
        check("the player floats above the page", bar[3] == 778 and bar[3] - bar[1] == 76 and style("ytmusic-player-bar", "border-top-left-radius") == "24px" and bar[2] - bar[0] == 860, bar)
        check("in the middle of the card", abs((bar[0] + bar[2]) / 2 - (104 + 1270) / 2) <= 1, bar)
        play = box("#play-pause-button")
        check("one button in the cover's colour", style("#play-pause-button", "background-color") == "rgb(247, 200, 49)" and abs((play[0] + play[2]) / 2 - (bar[0] + bar[2]) / 2) <= 2, (play, bar))
        line = box("#progress-bar #progressContainer")
        check("the time line lies under the buttons", line[1] >= play[3] and line[3] < bar[3] - 8 and abs((line[0] + line[2]) / 2 - (play[0] + play[2]) / 2) <= 1 and line[2] - line[0] <= 312, (line, play))
        font = page.evaluate("[document.fonts.check('14px Rubik', 'a'), document.fonts.check('14px Rubik', 'م'), getComputedStyle(document.querySelector('h2')).fontFamily]")
        check("the typeface is there, for Arabic too", font[:2] == [True, True] and font[2].startswith("Rubik"), font)

        quiet = "['.shuffle', '.repeat', '.captions', '.middle-controls-buttons', '.volume-slider'].map((s) => Number(getComputedStyle(document.querySelector('ytmusic-player-bar ' + s)).opacity))"
        page.mouse.move(600, 300)
        page.wait_for_timeout(450)
        check("what one rarely needs is hidden", page.evaluate(quiet) == [0, 0, 0, 0, 0], page.evaluate(quiet))
        page.mouse.move(bar[0] + 30, bar[1] + 30)
        page.wait_for_timeout(450)
        shot("1280-mouse")
        check("until the mouse is on the player", all(v > 0.7 for v in page.evaluate(quiet)[:4]) and page.evaluate(quiet)[4] == 0, page.evaluate(quiet))
        page.hover(".volume")
        page.wait_for_timeout(450)
        check("the volume's line takes the place of the time", page.evaluate(quiet)[4] == 1 and style(".time-info", "opacity") == "0")
        page.mouse.move(600, 300)
        page.evaluate("document.querySelector('ytmusic-player-bar').setAttribute('shuffle-on', ''); document.querySelector('ytmusic-player-bar').setAttribute('repeat-mode', 'ALL'); 0")
        page.wait_for_timeout(450)
        check("shuffle and repeat stay while they are on", page.evaluate(quiet)[:2] == [1, 1] and style(".shuffle", "color") == style(".repeat", "color") == "rgb(247, 200, 49)")
        page.evaluate("document.querySelector('ytmusic-player-bar').removeAttribute('shuffle-on'); document.querySelector('ytmusic-player-bar').setAttribute('repeat-mode', 'NONE'); 0")
        page.mouse.move(line[0] + (line[2] - line[0]) * 0.5, line[1] + 1)
        tip = box("#rustube-time")
        check("the time under the mouse is right", page.text_content("#rustube-time") == "1:54" and abs((tip[0] + tip[2]) / 2 - (line[0] + line[2]) / 2) <= 1 and page.is_hidden("#hover-time-info"), (page.text_content("#rustube-time"), tip, line))
        page.mouse.move(600, 300)
        check("and goes with it", page.is_hidden("#rustube-time"))
        page.click("#rustube-mini-button")
        check("the mini player has a button", sent("mini") == [{}])

        # The keyboard and the side panel.
        page.keyboard.press("Escape")
        check("Escape does nothing without the panel", sent("panel") == [])
        look({**FLOATING, "panel": True})
        page.focus("ytmusic-search-box input")
        page.keyboard.press("Escape")
        check("nor while typing", sent("panel") == [])
        page.evaluate("document.activeElement.blur(); const box = document.createElement('ytmusic-popup-container'), menu = document.createElement('tp-yt-iron-dropdown'); menu.style.cssText = 'position:fixed;display:block;width:9px;height:9px'; box.append(menu); document.body.append(box); 0")
        page.keyboard.press("Escape")
        check("nor while a menu of YouTube's is open", sent("panel") == [])
        page.evaluate("document.querySelector('ytmusic-popup-container tp-yt-iron-dropdown').style.display = 'none'; 0")
        page.keyboard.press("Escape")
        check("then it closes the panel", sent("panel") == [{}], sent("panel"))
        page.click("#rustube-panel")
        page.focus("#rustube-panel")
        page.keyboard.press("Enter")
        check("the app knows whether the panel was opened by mouse or keyboard", sent("panel")[1:] == [{"keys": False}, {"keys": True}], sent("panel"))
        page.evaluate("document.querySelector('ytmusic-popup-container').remove(); document.activeElement.blur(); 0")
        look(FLOATING)

        # The playlists under Library.
        strip = lambda script: page.evaluate(f"(() => {{ const root = document.querySelector('#rustube-playlists').inside, all = [...root.querySelectorAll('.item')]; {script} }})()")
        names = lambda: strip("return all.map((b) => b.querySelector('.name').textContent);")
        page.wait_for_timeout(300)
        shot("1280-playlists")
        check("the playlists are there, all of them, in the order of the wide menu", names()[:4] == ["Liked Music", "Run", "صباح", "Songs 2024"] and sorted(names()) == sorted(n for _, n in NAMES), names())
        check("with their covers in a small size", strip("return all.slice(0, 6).every((b) => b.querySelector('img').naturalWidth === 160 && /=w160-h160$/.test(b.querySelector('img').src));"))
        lines = strip("return all.map((b) => [b.querySelector('.name').textContent, b.querySelector('.name').scrollHeight <= b.querySelector('.name').clientHeight ? b.querySelector('.name').clientHeight / 15 : 'cut']);")
        check("names have one line or two", all(n != 'cut' or 'SYNTH' in name for name, n in lines) and ['Songs 2024', 1] in lines and ['Liked Music', 1] in lines, lines)
        rows = strip("const s = root.querySelector('.scroll'); return [s.scrollHeight > s.clientHeight, s.classList.contains('down'), s.classList.contains('up'), s.offsetWidth - s.clientWidth, Math.round(s.getBoundingClientRect().bottom)];")
        check("they scroll without a bar and fade out below", rows == [True, True, False, 0, 790], rows)
        three = box("#mini-guide ytmusic-guide-renderer")
        page.mouse.move(52, 600), page.mouse.wheel(0, 3000)
        page.wait_for_timeout(400)
        shot("1280-playlists-end")
        rows = strip("const s = root.querySelector('.scroll'); return [s.classList.contains('down'), s.classList.contains('up'), Math.round(all[all.length - 1].getBoundingClientRect().bottom) <= 790];")
        check("the last one is fully visible, and the three pages stay", rows == [False, True, True] and box("#mini-guide ytmusic-guide-renderer") == three and page.evaluate("scrollY") == 0, rows)
        page.mouse.move(600, 300)
        strip("root.querySelector('.scroll').scrollTop = 0;")
        page.wait_for_timeout(150)
        at = strip("const b = all[3].getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height - 14];")
        page.mouse.move(*at)
        page.wait_for_timeout(700)
        shot("1280-playlists-mouse")
        tip = strip("const t = root.querySelector('.tip'), b = t.getBoundingClientRect(); return [t.hidden, t.innerText, b.left > 94, document.elementFromPoint(b.left + 20, b.top + 10)?.id !== 'rustube-front'];")
        check("the mouse shows the whole name and how many songs", tip[0] is False and tip[1].split("\n") == ["Songs 2024", "F • 4 tracks"] and tip[2], tip)
        page.mouse.click(*at)
        page.wait_for_timeout(450)
        went = page.evaluate("went")
        check("a click opens the playlist the way YouTube does", went == [{"browseEndpoint": {"browseId": "VLPL1", "extra": "kept"}}], went)
        marks = lambda kind: strip(f"return all.filter((b) => b.classList.contains('{kind}')).map((b) => b.playlist.id);")
        check("and marks it like Home", marks("open") == ["PL1"] and marks("plays") == [] and strip("return getComputedStyle(all[3]).backgroundColor;") == style("ytmusic-guide-entry-renderer[active] tp-yt-paper-item", "background-color"), (marks("open"), marks("plays")))
        play = strip("const b = all[1].querySelector('.play').getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2];")
        page.mouse.move(*play)
        page.wait_for_timeout(300)
        page.mouse.click(*play)
        page.wait_for_timeout(1700)
        check("its play button starts it", page.evaluate("went.at(-1)") == {"watchPlaylistEndpoint": {"playlistId": "PL5", "params": "P"}} and marks("plays") == ["PL5"], page.evaluate("went.at(-1)"))
        shot("1280-playlists-plays")
        count = lambda: page.evaluate("asked.length")
        before = count()
        page.evaluate("history.pushState({}, '', '/library'); 0")
        page.wait_for_timeout(1800)
        check("nothing is asked twice within seconds", count() == before)
        page.evaluate("const now = Date.now; Date.now = () => now() + 20000; window.names.unshift(['PLnew', 'جديد']); history.pushState({}, '', '/'); 0")
        page.wait_for_timeout(2000)
        check("after the Library a new playlist shows up by itself", "جديد" in names() and len(names()) == len(NAMES) + 1, names())
        page.evaluate("broken = true; const then = Date.now; Date.now = () => then() + 30 * 60000; 0")
        page.wait_for_timeout(1900)
        check("if YouTube does not answer, the old ones stay", len(names()) == len(NAMES) + 1 and page.evaluate("asked.length") > before + 2)
        page.evaluate("broken = false; signedIn = false; const later = Date.now; Date.now = () => later() + 30 * 60000; 0")
        page.wait_for_timeout(1900)
        check("signed out there is no strip", page.is_hidden("#rustube-playlists") and box("#mini-guide") == [10, 52, 94, 790])
        page.reload()
        page.wait_for_timeout(500)
        tell("font", FONT)
        look(FLOATING)
        page.wait_for_timeout(900)

        gap = page.evaluate("document.querySelector('#rustube-window').getBoundingClientRect().left - document.querySelector('.avatar').getBoundingClientRect().right")
        check("the picture of the account is well away from Minimise", 16 <= gap <= 24, gap)

        # Every part of both bars has its own place, at any width.
        places = """() => {
          const bad = [];
          const seen = (e) => { const s = getComputedStyle(e), b = e.getBoundingClientRect(); return s.visibility !== 'hidden' && s.display !== 'none' && b.width > 1 && b.height > 1; };
          const test = (bar, selector, apart) => {
            const outer = bar.getBoundingClientRect();
            const boxes = [...document.querySelectorAll(selector)].filter(seen).map((e) => [e.id || e.className.replace(/style-scope|ytmusic-player-bar|ytmusic-nav-bar/g, '').trim(), e.getBoundingClientRect()]);
            for (const [name, b] of boxes) if (b.left < outer.left - 0.5 || b.right > outer.right + 0.5 || b.top < outer.top || b.bottom > outer.bottom + 0.5) bad.push(name + ' leaves ' + bar.localName);
            boxes.forEach(([n, a], i) => boxes.slice(i + 1).forEach(([m, b]) => { if (a.left < b.right - 0.5 && b.left < a.right - 0.5 && a.top < b.bottom - 0.5 && b.top < a.bottom - 0.5) bad.push(n + ' on ' + m); }));
          };
          test(document.querySelector('ytmusic-player-bar'), '.thumbnail-image-wrapper, .content-info-wrapper, .left-controls-buttons, .shuffle, .repeat, .captions, .volume, .time-info, #rustube-lyrics-button, #rustube-mini-button, .toggle-player-page-button, #progress-bar #progressContainer');
          test(document.querySelector('ytmusic-nav-bar'), '#guide-button, ytmusic-logo, ytmusic-search-box, .right-content > *, #rustube-window');
          return bad; }"""
        problems = []
        for w in WIDTHS:
            width(w)
            problems += [(w, b) for b in page.evaluate(places)]
            if w in (2560, 904, 700, 480):
                shot(str(w))
        check("nothing touches or leaves its bar at any width", problems == [], problems[:8])
        titles = []
        page.mouse.move(300, 300)
        for w in WIDTHS:
            width(w)
            titles.append((w, page.evaluate("document.querySelector('.content-info-wrapper').clientWidth")))
        check("there is always room for the title", all(t >= 60 for _, t in titles), titles)
        # Signed out, a wider button takes the place of the account's picture.
        page.evaluate("Object.assign(document.querySelector('.avatar').style, { width: '86px', borderRadius: '18px', marginLeft: '8px' }); 0")
        problems = []
        for w in (560, 521, 520, 480, 440, 420):
            width(w)
            problems += [(w, b) for b in page.evaluate(places)]
        check("nor when signed out in a very small window", problems == [] and box("ytmusic-search-box")[2] - box("ytmusic-search-box")[0] >= 44, problems[:6])
        page.evaluate("document.querySelector('.avatar').removeAttribute('style'); 0")
        width(1280)

        page.evaluate("scrollTo(0, 600); 0")
        page.wait_for_timeout(200)
        shot("1280-scrolled")
        check("the page has no wide scroll bar", page.evaluate("innerWidth - document.documentElement.clientWidth") == 0)
        strip = [colour(x, y) for x, y in [(700, 47), (99, 400), (1275, 60), (700, 795)]]
        check("a scrolled page stays inside the card", all(b > r and b > g for r, g, b in strip) and "shape" in style("#rustube-front", "clip-path"), strip)
        inside, edge = sum(colour(1262, 72)), sum(colour(1268, 54))
        check("the card's corner is round", edge > inside * 1.2, (edge, inside))
        thumb = box("#rustube-scroll div")
        check("its slim bar shows the place", 60 < thumb[1] < 700 and thumb[2] == 1278, thumb)
        page.mouse.move(1275, thumb[1] + 30), page.mouse.down(), page.mouse.move(1275, thumb[1] + 130)
        moved = page.evaluate("scrollY")
        page.mouse.up()
        page.mouse.move(1275, 200)
        check("and can be dragged", moved > 700 and abs(box("#rustube-scroll div")[1] - thumb[1] - 100) <= 2 and page.evaluate("scrollY") == moved, moved)
        page.mouse.click(1275, 60)
        check("or clicked", page.evaluate("scrollY") == 0)

        look({**FLOATING, "beside": 376, "buttons": False, "panel": True})
        check("the picture goes on behind the panel", style("#rustube-backdrop", "background-size").endswith("1656px 800px"), style("#rustube-backdrop", "background-size"))
        check("the open panel's button is marked", style("#rustube-panel", "background-color") == "rgba(255, 255, 255, 0.16)")
        look(FLOATING)

        page.evaluate("document.querySelector('ytmusic-app-layout').setAttribute('player-page-open', ''); 0")
        page.wait_for_timeout(100)
        shot("player-page")
        check("the player page fills the card, under the player", box("ytmusic-player-page")[:2] == [104, 52] and box("ytmusic-player-page")[3] == 790 and page.is_hidden("#rustube-scroll") and style("ytmusic-player-page", "padding-bottom") == "98px", box("ytmusic-player-page"))
        page.evaluate("document.querySelector('ytmusic-app-layout').removeAttribute('player-page-open'); 0")

        look({**FLOATING, "frameless": False})
        tell("mini", {"scale": 1, "width": 380, "height": 112, "square": False})
        page.wait_for_timeout(500)
        shown = page.evaluate("[...document.body.children].filter((e) => { const s = getComputedStyle(e); return s.visibility !== 'hidden' && s.display !== 'none' && e.getBoundingClientRect().width; }).map((e) => e.id)")
        check("the mini player has the window to itself", shown == ["rustube-mini"], shown)
        tell("mini", {"scale": 0})
        look(FLOATING)
        page.wait_for_timeout(700)
        check("and everything is back after it", page.is_visible("#rustube-playlists") and box("ytmusic-player-bar") == bar and page.query_selector("#rustube-veil") is None)

        page.click("#guide-button")
        page.wait_for_timeout(600)
        shot("1280-wide-menu")
        check("and hides the covers", page.is_hidden("#rustube-playlists"))
        check("the menu button brings the wide menu", box("#guide-wrapper") == [10, 52, 240, 790] and box("ytmusic-player-bar")[0] > 250, box("#guide-wrapper"))
        page.reload()
        page.wait_for_timeout(500)
        look(FLOATING)
        page.wait_for_timeout(100)
        slim = lambda: page.evaluate("document.querySelector('ytmusic-app').hasAttribute('guide-collapsed')")
        check("which is kept", not slim())
        width(904)
        page.wait_for_timeout(700)
        check("beside the panel in half a screen it goes slim, not over the page", slim() and box("#mini-guide") == [10, 52, 94, 790], box("#mini-guide"))
        page.click("#guide-button")
        page.wait_for_timeout(500)
        opened = not slim()
        page.click("#guide-button")
        page.wait_for_timeout(500)
        width(1280)
        page.wait_for_timeout(700)
        check("it can still be opened there, and comes back with the room", opened and not slim())
        page.click("#guide-button")
        page.wait_for_timeout(600)
        page.reload()
        page.wait_for_timeout(500)
        look(FLOATING)
        check("like the slim one", page.evaluate("document.querySelector('ytmusic-app').hasAttribute('guide-collapsed')"))

        check("nothing is blurred while drawing", page.evaluate("[...document.querySelectorAll('*')].filter((e) => { const s = getComputedStyle(e); return s.backdropFilter !== 'none' || s.filter.includes('blur'); }).length") == 0)
        look(BLACK)
        page.wait_for_timeout(100)
        left = page.evaluate("['#rustube-backdrop', '#rustube-front', '#rustube-scroll', '#rustube-mini-button', '#rustube-time'].filter((s) => document.querySelector(s))")
        left += page.evaluate("document.querySelector('#rustube-playlists') ? ['playlists'] : []")
        check("the other look has no trace of it", left == [] and page.evaluate("document.querySelector('.right-content').contains(document.querySelector('#rustube-lyrics-button'))") and style("ytmusic-player-bar", "border-top-left-radius") == "0px" and page.is_visible("ytmusic-logo picture"), left)
        look(FLOATING)
        check("and back", page.evaluate("document.querySelector('.right-controls-buttons').contains(document.querySelector('#rustube-lyrics-button'))") and style("ytmusic-player-bar", "border-top-left-radius") == "24px")
        page.evaluate("document.querySelector('.right-controls-buttons').remove(); 0")
        page.wait_for_timeout(1700)
        check("if YouTube renames the player's parts, the lyrics button moves up", page.evaluate("document.querySelector('.right-content').contains(document.querySelector('#rustube-lyrics-button'))"))
        check("no script errors", errors == [], errors)
        browser.close()

        # Edges between two pixels look grey and soft. The browser really runs at these
        # scales here: Playwright's own scale factor rounds places in another way.
        def scaled(scale, width, height):
            browser = p.chromium.launch(args=[f"--force-device-scale-factor={scale}", f"--window-size={round(width / scale)},{round(height / scale)}", "--hide-scrollbars"])
            page = browser.new_context(no_viewport=True).new_page()
            page.add_init_script("const shadow = Element.prototype.attachShadow; Element.prototype.attachShadow = function (o) { return shadow.call(this, { ...o, mode: 'open' }); };")
            page.add_init_script("window.ipc = { postMessage() {} };")
            page.add_init_script(SCRIPT)
            page.route("https://music.youtube.com/**", lambda r: r.fulfill(body=PAGE, content_type="text/html; charset=utf-8"))
            page.route("https://lh3.googleusercontent.com/**", lambda r: r.fulfill(body=cover(1), content_type="image/png"))
            page.goto("https://music.youtube.com/")
            page.wait_for_timeout(300)
            page.evaluate(f"window.__rustube('frame', {json.dumps({**FLOATING, 'scale': scale, 'picture': None, 'tint': '#101010'})})")
            # YouTube's icons fill a 24 grid; a frame in that grid shows whether it is met.
            page.evaluate("""() => { for (const e of document.querySelectorAll('ytmusic-player-bar yt-icon-button')) {
              if (getComputedStyle(e).display === 'none') continue;
              const size = getComputedStyle(e).getPropertyValue('--yt-icon-button-icon-width');
              e.style.display = 'grid'; e.style.placeItems = 'center';
              e.innerHTML = `<div style="width:${size};height:${size}"><svg class="drawn" viewBox="0 0 24 24" style="display:block" fill="currentColor"><path d="M4 4h16v2H4zM4 18h16v2H4zM4 6h2v12H4zM18 6h2v12h-2z"/></svg></div>`;
            } }""")
            page.wait_for_timeout(500)
            return browser, page

        def edges(page, scale):
            """The icons with more shades than their own and what is behind them, and how many were seen."""
            picture = Image.open(BytesIO(page.screenshot())).convert("L")
            boxes = page.evaluate("() => [...document.querySelectorAll('ytmusic-player-bar .drawn'), ...document.querySelector('#rustube-window').shadowRoot.querySelectorAll('.minimize svg, .maximize svg')].map((e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom]; }).filter((r) => r[2] > r[0])")
            soft, seen = [], 0
            for box in boxes:
                # The play button's icon is larger and meets the grid at 150% only.
                if box[2] - box[0] > 30 and scale != 1.5:
                    continue
                shades = picture.crop([round(v * scale) for v in box]).getcolors()
                low, high = min(c for _, c in shades), max(c for _, c in shades)
                seen += high - low > 60
                between = [(n, c) for n, c in shades if n >= 8 and low + 20 < c < high - 20]
                if between:
                    soft.append((box, between))
            return soft, seen

        for scale in (1, 1.5, 2):
            browser, page = scaled(scale, 3840, 2088)
            soft, seen = edges(page, scale)
            check(f"icons and the window's signs have sharp edges at {scale * 100:.0f}%", soft == [] and seen >= 6, (soft, seen))
            browser.close()
        between = []
        for width_ in (2202, 1918, 1665, 1356, 1050):
            browser, page = scaled(1.5, width_, 1201)
            between += [(width_, *c) for c in edges(page, 1.5)[0]]
            browser.close()
        check("in windows of any width", between == [], between[:5])

        browser, page = scaled(1.5, 1920, 1080)
        whole = page.evaluate("[...document.querySelectorAll('ytmusic-player-bar .rustube-button svg, #rustube-panel svg')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.width * 100) / 100, Math.round(r.height * 100) / 100]; })")
        check("the app's icons have the size they are drawn for", len(whole) == 3 and all(s == [24, 24] for s in whole), whole)
        source = "document.querySelector('ytmusic-player-bar img.image').currentSrc"
        page.evaluate("document.querySelector('ytmusic-player-bar img.image').src = 'https://lh3.googleusercontent.com/1=w60-h60-l90-rj'; 0")
        page.wait_for_timeout(300)
        check("the small cover comes in a larger size", page.evaluate(source).endswith("/1=w208-h208-l90-rj"), page.evaluate(source))
        page.evaluate("document.querySelector('ytmusic-player-bar img.image').src = 'https://lh3.googleusercontent.com/2/other.jpg'; 0")
        page.wait_for_timeout(300)
        check("and a picture without sizes stays as it is", page.evaluate(source).endswith("/2/other.jpg"), page.evaluate(source))
        browser.close()

        browser = p.chromium.launch()
        # A WebView2 from before 2025 lacks two things that the look uses.
        page = browser.new_page(viewport={"width": 1280, "height": 800})
        page.add_init_script("const take = CSSStyleSheet.prototype.replaceSync; CSSStyleSheet.prototype.replaceSync = function (css) { return take.call(this, css.replaceAll('shape(', 'unknown(').replaceAll('animation-timeline', 'x-unknown')); };")
        page.add_init_script("window.ipc = { postMessage() {} };")
        page.add_init_script(SCRIPT)
        page.route("**/*", lambda r: r.fulfill(body=PAGE, content_type="text/html; charset=utf-8"))
        page.goto("https://music.youtube.com/")
        page.wait_for_timeout(400)
        look(FLOATING)
        page.wait_for_timeout(500)
        shot("old-webview")
        clear = colour(217, 207) == (0x1d, 0x45, 0xb8)
        check("an older WebView2 shows the page too", clear and "polygon" in style("#rustube-front", "clip-path") and page.is_hidden("#rustube-scroll"), (colour(217, 207), style("#rustube-front", "clip-path")[:40]))
        browser.close()
    print(f"{passed} checks passed")


if __name__ == "__main__":
    main()
