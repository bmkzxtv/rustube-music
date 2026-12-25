"""YouTube's top bar as the window's title bar, in the Black frame look, in Chromium.
The Floating look has a test of its own.

    python tests/frame_test.py [folder for screenshots]

The page below has the outer parts of YouTube Music with the rules that place
them, as they were on the live page in December 2026.
"""
import json, pathlib, re, sys
from playwright.sync_api import sync_playwright
ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
mod = (ROOT / "src/page/mod.rs").read_text(encoding="utf8")
parts = [(ROOT / "src/page" / n).read_text(encoding="utf8") for n in re.findall(r'include_str!\("(\w+\.js)"\)', mod) if n != "probe.js"]
SCRIPT = "(() => {\n'use strict';\n" + "".join(parts).replace("__MINI_WIDTH__", "380").replace("__MINI_HEIGHT__", "112") + "})();"

PAGE = """<!doctype html><title>x</title><style>
html { --ytmusic-guide-width: 240px; --ytmusic-nav-bar-height: 64px; --ytmusic-search-width: 480px; }
body { margin: 0; background: #030303; color: #fff; font: 14px Roboto, sans-serif; }
#nav-bar-background.ytmusic-app-layout, ytmusic-app-layout > [slot="nav-bar"] { position: fixed; top: 0; left: 0; height: 64px; z-index: 5; }
#nav-bar-background.ytmusic-app-layout { right: 0; background: #030303; opacity: 0; }
ytmusic-app-layout.content-scrolled #nav-bar-background.ytmusic-app-layout { opacity: 1; }
ytmusic-nav-bar { display: flex; height: 64px; box-sizing: border-box; padding: 0; align-items: center; justify-content: flex-start; right: 0; }
.center-content.ytmusic-nav-bar { box-sizing: border-box; display: flex; width: 100%; height: 64px; padding: 8px 0 8px 100px; position: relative; justify-content: flex-start; align-items: center; flex-shrink: 1; }
.left-content.ytmusic-nav-bar, .right-content.ytmusic-nav-bar { z-index: 1; }
.left-content.ytmusic-nav-bar { padding-left: 16px; display: flex; align-items: center; width: var(--ytmusic-guide-width); flex-shrink: 0; height: 100%; box-sizing: border-box; }
ytmusic-search-box.ytmusic-nav-bar { display: block; width: 100%; max-width: 480px; height: 41px; border-radius: 8px; background: #2a2a2a; }
.right-content.ytmusic-nav-bar { display: flex; align-items: center; justify-content: flex-end; padding-right: 100px; flex-shrink: 0; }
ytmusic-nav-bar[is-search-page] .center-content.ytmusic-nav-bar { position: absolute; width: min(480px, 100vw - 112px - 240px - 15px); left: max(296px, 50% - 316px); padding-left: 0; }
ytmusic-nav-bar[is-search-page] .right-content.ytmusic-nav-bar { position: absolute; right: 68px; padding-right: 0; }
@media (min-width: 1578px) {
  ytmusic-nav-bar:not([is-search-page]) .center-content.ytmusic-nav-bar { position: absolute; width: min(100vw - 400px, 1478px); left: 50%; margin-left: 120px; transform: translateX(-50%); padding-left: 0; }
  ytmusic-nav-bar .right-content.ytmusic-nav-bar { position: absolute; right: 100px; padding-right: 0; }
}
@media (max-width: 1149px) { .right-content.ytmusic-nav-bar { padding-right: 56px; } ytmusic-nav-bar .center-content.ytmusic-nav-bar { padding-left: 56px; } }
@media (max-width: 935px) {
  html { --ytmusic-guide-width: 72px; }
  ytmusic-search-box.ytmusic-nav-bar { width: 40px; }
  ytmusic-nav-bar .center-content.ytmusic-nav-bar, ytmusic-nav-bar[is-search-page] .center-content.ytmusic-nav-bar { position: static; justify-content: flex-end; transform: none; margin: 0; padding-left: 0; }
  ytmusic-nav-bar .right-content.ytmusic-nav-bar, ytmusic-nav-bar[is-search-page] .right-content.ytmusic-nav-bar { position: static; padding-right: 50px; }
}
#guide-wrapper.ytmusic-app { position: fixed; z-index: 4; top: 0; left: 0; bottom: 0; width: var(--ytmusic-guide-width); box-sizing: border-box; padding: 76px 12px; background: #030303; }
ytmusic-player-bar { position: fixed; z-index: 4; left: 0; right: 0; bottom: 0; height: 72px; background: #212121; }
#player-bar-background.ytmusic-app-layout { position: fixed; z-index: 4; left: 0; right: 0; bottom: 0; height: 72px; background: #212121; }
#progress-bar { position: absolute; left: 0; top: -1px; width: 38%; height: 3px; background: var(--paper-slider-active-color, #f03); }
#content { padding: 80px 40px 300px calc(var(--ytmusic-guide-width) + 60px); }
.background-gradient { position: absolute; inset: 0; height: 1500px; background: linear-gradient(rgba(0,0,0,.6), #030303); z-index: -1; }
.shelf { display: flex; gap: 20px; overflow: hidden; margin: 14px 0 34px; } .shelf i { flex: none; width: 150px; height: 150px; border-radius: 4px; }
.row { display: flex; gap: 14px; align-items: center; height: 60px; } .row i { width: 46px; height: 46px; border-radius: 3px; } h2 { font-size: 24px; margin: 0; }
.right-content a { width: 40px; height: 32px; margin-right: 8px; } .avatar { width: 32px; height: 32px; border-radius: 50%; background: #7a5; flex: none; }
</style><ytmusic-app class="style-scope"><ytmusic-app-layout id="layout" class="style-scope ytmusic-app">
<div id="nav-bar-background" class="style-scope ytmusic-app-layout"></div>
<ytmusic-nav-bar slot="nav-bar" class="style-scope ytmusic-app">
  <div id="left-content" class="left-content style-scope ytmusic-nav-bar"><yt-icon-button>&#9776;</yt-icon-button><ytmusic-logo style="margin-left:14px">Music</ytmusic-logo></div>
  <div class="center-content style-scope ytmusic-nav-bar"><ytmusic-search-box class="style-scope ytmusic-nav-bar"></ytmusic-search-box></div>
  <div id="right-content" class="right-content style-scope ytmusic-nav-bar"><ytmusic-cast-button><a href="#">cast</a></ytmusic-cast-button><button class="avatar" aria-label="Account"></button></div>
</ytmusic-nav-bar>
<div id="guide-wrapper" class="style-scope ytmusic-app"><p>Home</p><p>Explore</p><p>Library</p></div>
<div id="content"><div class="background-gradient style-scope ytmusic-browse-response"></div></div>
<div id="player-bar-background" class="style-scope ytmusic-app-layout"></div>
<ytmusic-player-bar class="style-scope ytmusic-app"><div id="progress-bar" class="style-scope ytmusic-player-bar"></div></ytmusic-player-bar>
</ytmusic-app-layout></ytmusic-app>
<script>
const colours = ['#1d45b8', '#431530', '#8fd19e', '#e8e6e1', '#0e4a4f', '#e2572b', '#6f9fc4', '#d9a441'];
const add = (parent, tag, text = '', name = '') => { const e = document.createElement(tag); e.textContent = text; e.className = name; parent.append(e); return e; };
for (let k = 0; k < 6; k++) {
  const content = document.getElementById('content');
  add(content, 'h2', k ? 'Quick picks' : 'Listen again');
  if (k % 2) for (let i = 0; i < 6; i++) { const row = add(content, 'div', '', 'row'); add(row, 'i').style.background = colours[(i + k) % 8]; add(row, 'span', 'Song ' + i); }
  else { const shelf = add(content, 'div', '', 'shelf'); for (let i = 0; i < 9; i++) add(shelf, 'i').style.background = colours[(i + k) % 8]; }
}
addEventListener('scroll', () => document.getElementById('layout').classList.toggle('content-scrolled', scrollY > 0));
</script>"""


BLACK = {"frameless": True, "buttons": True, "maximized": False, "panel": False, "look": "black", "scale": 1, "accent": "#ffc65c", "tint": "#1c2c5e",
         "picture": None, "beside": 0}


def main():
    passed = 0

    def check(name, ok, detail=""):
        nonlocal passed
        assert ok, f"FAILED: {name} {detail}"
        passed += 1
        print("ok -", name)

    with sync_playwright() as p:
        page = p.chromium.launch().new_page(viewport={"width": 1180, "height": 780})
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.add_init_script("window.sent = []; window.ipc = { postMessage: (m) => sent.push(JSON.parse(m)) };")
        # The window's buttons live in a closed part of the page. The test looks inside.
        page.add_init_script("const open = Element.prototype.attachShadow; Element.prototype.attachShadow = function () { return this.inside = open.call(this, { mode: 'open' }); };")
        page.add_init_script(SCRIPT)
        page.route("**/*", lambda r: r.fulfill(body=PAGE, content_type="text/html; charset=utf-8", headers={"content-security-policy": "require-trusted-types-for 'script'"}))
        page.goto("https://music.youtube.com/")
        look = lambda f: page.evaluate(f"window.__rustube('frame', {json.dumps(f)})")
        sent = lambda kind: [{k: v for k, v in m.items() if k != "type"} for m in page.evaluate("sent") if m["type"] == kind]
        clear = lambda: page.evaluate("sent.length = 0; 0")
        style = lambda selector, name: page.evaluate(f"getComputedStyle(document.querySelector('{selector}')).getPropertyValue('{name}')")
        shot = lambda name: OUT and page.screenshot(path=OUT / f"frame-{name}.png")

        page.wait_for_timeout(700)
        check("the app hears that the bar can be used", sent("bar") == [{"ready": True}], sent("bar"))
        check("until it answers there are no window buttons", page.is_hidden("#rustube-window") and page.is_hidden("#rustube-edge"))
        look(BLACK)
        shot("black")
        check("then there are", page.is_visible("#rustube-window"))

        overlaps = """() => {
          const own = document.querySelector('#rustube-window').getBoundingClientRect();
          const boxes = [...document.querySelectorAll('ytmusic-search-box, .right-content > *, .left-content > *')].map((e) => [e.id || e.className || e.localName, e.getBoundingClientRect()]).filter(([, b]) => b.width);
          const hit = (a, b) => a.left < b.right - 0.5 && b.left < a.right - 0.5;
          const bad = boxes.filter(([, b]) => hit(b, own) || b.right > innerWidth || b.left < 0).map(([n, b]) => n + ' ' + Math.round(b.left) + '-' + Math.round(b.right));
          boxes.forEach(([n, a], i) => boxes.slice(i + 1).forEach(([m, b]) => { if (hit(a, b)) bad.push(n + ' on ' + m); }));
          return bad; }"""
        problems = []
        for search in [False, True]:
            page.evaluate(f"document.querySelector('ytmusic-nav-bar').toggleAttribute('is-search-page', {json.dumps(search)}); 0")
            for width in [2560, 1920, 1700, 1578, 1577, 1400, 1180, 1149, 1024, 980, 936, 935, 824, 700, 600, 500, 420]:
                page.set_viewport_size({"width": width, "height": 780})
                problems += [(width, search, b) for b in page.evaluate(overlaps)]
        check("nothing in the bar touches the window's buttons at any width", problems == [], problems[:6])
        page.evaluate("document.querySelector('ytmusic-nav-bar').removeAttribute('is-search-page'); 0")
        page.set_viewport_size({"width": 1180, "height": 780})
        plain = page.evaluate("(() => { document.documentElement.classList.remove('rustube-buttons'); const x = getComputedStyle(document.querySelector('ytmusic-nav-bar')).paddingRight; document.documentElement.classList.add('rustube-buttons'); return x; })()")
        check("without them YouTube's own spacing is back", plain == "0px", plain)

        clear()
        for x, act in [(1180 - 115, "minimize"), (1180 - 69, "maximize"), (1180 - 23, "close")]:
            page.mouse.click(x, 20)
            check(f"{act} works", sent("window")[-1:] == [{"act": act}], sent("window"))
        clear()
        page.mouse.dblclick(600, 5 + 4)
        check("a double-click on the empty bar maximises", sent("window") == [{"act": "maximize"}] and sent("drag") == [], sent("window"))
        page.mouse.move(280, 32), page.mouse.down(), page.mouse.move(283, 32)
        check("a small tremble is no drag", sent("drag") == [])
        page.mouse.move(300, 40), page.mouse.move(340, 60), page.mouse.up()
        check("the empty bar drags the window", sent("drag") == [{}])
        page.mouse.click(280, 32, button="right")
        check("a right-click opens the window's menu", sent("window")[-1] == {"act": "menu"})
        clear()
        for selector in ["ytmusic-search-box", ".avatar", "yt-icon-button", "#rustube-lyrics-button", "ytmusic-logo"]:
            box = page.locator(selector).bounding_box()
            x, y = box["x"] + box["width"] / 2, box["y"] + box["height"] / 2
            page.mouse.move(x, y), page.mouse.down(), page.mouse.move(x + 30, y + 10), page.mouse.up()
        page.mouse.move(600, 400), page.mouse.down(), page.mouse.move(650, 440), page.mouse.up(), page.mouse.dblclick(620, 420)
        check("used parts and the page below do not", sent("drag") == [] and sent("window") == [], sent("window"))
        page.mouse.move(500, 2), page.mouse.down(), page.mouse.up()
        check("the upper edge resizes the window", sent("window") == [{"act": "size-top"}] and style("#rustube-edge", "cursor") == "ns-resize")
        look({**BLACK, "maximized": True})
        check("not when it is maximised", page.is_hidden("#rustube-edge") and page.evaluate("document.querySelector('#rustube-window').inside.querySelector('.maximize').title") == "Restore")

        clear()
        page.click("#rustube-panel")
        check("the button asks for the panel", sent("panel") == [{"keys": False}])
        look({**BLACK, "buttons": False, "panel": True, "beside": 376})
        check("with the panel open, its window buttons are used", page.is_hidden("#rustube-window") and page.get_attribute("#rustube-panel", "aria-pressed") == "true" and style("ytmusic-nav-bar", "padding-right") == "0px")
        page.mouse.move(280, 32), page.mouse.down(), page.mouse.move(320, 50), page.mouse.up()
        check("and the bar still drags", sent("drag") == [{}])

        look(BLACK)
        check("black bars around an untouched page", style("ytmusic-player-bar", "background-color") == style("#guide-wrapper", "background-color") == "rgb(0, 0, 0)" and style("body", "background-color") == "rgb(3, 3, 3)")
        check("the cover's colour on the progress line", style("#progress-bar", "background-color") == "rgb(255, 198, 92)")
        check("no trace of the other look", page.query_selector("#rustube-backdrop") is None and page.query_selector("#rustube-front") is None)

        clear()
        page.evaluate("window.bar = document.querySelector('ytmusic-nav-bar'); bar.remove(); 0")
        page.wait_for_timeout(1800)
        check("without a bar the app brings the title bar back", sent("bar") == [{"ready": False}], sent("bar"))
        look({**BLACK, "frameless": False})
        check("then nothing of it is left", page.is_hidden("#rustube-window") and page.is_hidden("#rustube-edge"))
        page.evaluate("document.querySelector('ytmusic-app-layout').prepend(bar); 0")
        page.wait_for_timeout(1800)
        check("and hears when it can be used again", sent("bar")[-1] == {"ready": True})
        page.mouse.move(280, 32), page.mouse.down(), page.mouse.move(320, 50), page.mouse.up()
        check("a normal title bar is left to Windows", sent("drag") == [])
        page.evaluate("bar.style.display = 'none'; 0")
        page.wait_for_timeout(1800)
        check("a hidden bar counts as gone", sent("bar")[-1] == {"ready": False})
        check("no script errors", errors == [], errors)
    print(f"{passed} checks passed")


main()
