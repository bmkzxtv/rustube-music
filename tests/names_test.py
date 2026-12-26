"""Arabic names for songs, on a small YouTube that answers in the language it is asked in.

    python tests/names_test.py
"""
import gzip, json, pathlib, re
from io import BytesIO
from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent
MOD = (ROOT / "src/page/mod.rs").read_text(encoding="utf8")
PARTS = [f for f in re.findall(r'include_str!\("(\w+\.js)"\)', MOD) if f != "probe.js"]
SCRIPT = "(() => {\n'use strict';\n" + "".join((ROOT / "src/page" / f).read_text(encoding="utf8") for f in PARTS) + "})();"
SONGS = {"kol": {"en": ["Kol Leila", "Oumaima Taleb"], "ar": ["كل ليلة", "أميمة طالب"]}, "queen": {"en": ["Bohemian Rhapsody", "Queen"], "ar": ["Bohemian Rhapsody", "Queen"]}}

# As YouTube's page starts: its settings, the first page in the document, and an app
# that asks for whatever is missing, packed with gzip.
PAGE = """<!doctype html><html dir="ltr"><head><script>
var ytcfg = { d: function () { return ytcfg.data_ || (ytcfg.data_ = {}); }, get: function (k, o) { return k in ytcfg.d() ? ytcfg.d()[k] : o; }, set: function () { var a = arguments; if (a.length > 1) ytcfg.d()[a[0]] = a[1]; else for (var k in a[0]) ytcfg.d()[k] = a[0][k]; } };
ytcfg.set({ HL: 'en', INNERTUBE_CONTEXT: { client: { clientName: 'WEB_REMIX', hl: 'en' } } });</script>
<script>window.ytcfg = window.ytcfg || {}; ytcfg.msgs = {}; ytcfg.set('ONE', 1);
ytcfg.set({ YTMUSIC_INITIAL_DATA: [{ path: '/guide', data: { names: ['Home'] } }, { path: '/browse', data: { names: ['Kol Leila', 'Bohemian Rhapsody'] } }] });</script></head>
<body><nav></nav><h1></h1><ytmusic-app><div id="movie_player"><video></video></div></ytmusic-app><script>
const cache = new Map(), app = document.querySelector('ytmusic-app');
app.networkManager = {
  clearCache: () => cache.clear(),
  async fetch(path, body) {
    const key = path + JSON.stringify(body);
    if (!cache.has(key)) {
      const early = ytcfg.get('YTMUSIC_INITIAL_DATA').find((d) => d.path === path);
      if (early && performance.now() < 1500) cache.set(key, early.data);
      else {
        const text = JSON.stringify({ context: ytcfg.get('INNERTUBE_CONTEXT'), ...body });
        const packed = await new Response(new Blob([text]).stream().pipeThrough(new CompressionStream('gzip'))).arrayBuffer();
        const answer = await fetch(new Request('/youtubei/v1' + path + '?prettyPrint=false', { method: 'POST', body: packed, headers: { 'content-type': 'application/json', 'content-encoding': 'gzip', 'x-visitor': 'v1' } }));
        cache.set(key, await answer.json());
      }
    }
    return cache.get(key);
  },
};
const draw = async (again) => { document.querySelector('nav').textContent = (await app.networkManager.fetch('/guide', { again })).names; document.querySelector('h1').textContent = (await app.networkManager.fetch('/browse', { browseId: 'home', ...(again && { again }) })).names.join(' | '); };
app.handleSignalActionSoftReloadPage = () => { window.refreshed = (window.refreshed || 0) + 1; draw(true); };
let id = '';
Object.assign(document.getElementById('movie_player'), { getVideoData: () => ({ video_id: id }), getVolume: () => 50, isMuted: () => false });
const play = (video, title, artist) => { id = video; navigator.mediaSession.metadata = new MediaMetadata({ title, artist }); document.querySelector('video').dispatchEvent(new Event('playing')); };
draw();
</script></body></html>"""


# A row of a list, with the parts of YouTube's own style that cut long names.
ROW = """<style>
  #rows { position: fixed; left: 20px; top: 200px; width: 220px; background: #000; color: #fff; font: 14px/1.2 sans-serif; }
  .flex-columns { display: flex; overflow: hidden; margin: 20px 0; } .title-column { display: flex; flex: 1; overflow: hidden; }
  yt-formatted-string { display: block; overflow: hidden; text-overflow: ellipsis; white-space: pre; }
</style><div id="rows">%s</div>""" % "".join(
    f'<ytmusic-responsive-list-item-renderer><div class="flex-columns"><div class="title-column"><yt-formatted-string ellipsis-truncate-styling class="title">{name}</yt-formatted-string></div></div></ytmusic-responsive-list-item-renderer>'
    for name in ("رجع حبيبي", "40 ألف مرة", "أول الكلام ثم كلام طويل جدا لا يكفيه المكان في هذا السطر", "First words and then many more that do not fit"))


def main():
    passed = 0

    def check(name, ok, detail=""):
        nonlocal passed
        assert ok, f"FAILED: {name} {detail}"
        passed += 1
        print("ok -", name)

    with sync_playwright() as p:
        browser = p.chromium.launch()
        context = browser.new_context()
        page = context.new_page()
        errors, asked, broken = [], [], set()
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.add_init_script("window.sent = []; window.ipc = { postMessage: (m) => sent.push(JSON.parse(m)) }; Object.defineProperties(HTMLMediaElement.prototype, { duration: { get: () => 238 }, currentSrc: { get: () => 'x' } });")
        page.add_init_script(SCRIPT)

        def answer(route):
            request = route.request
            path = re.search(r"/v1/([\w/]+)", request.url)[1]
            packed = request.headers.get("content-encoding") == "gzip"
            raw = request.post_data_buffer
            body = json.loads(gzip.decompress(raw) if packed else raw)
            language = body["context"]["client"]["hl"]
            asked.append((path, language, packed, request.headers.get("x-visitor")))
            if path in broken:
                return route.abort()
            if path == "music/get_queue":
                title, artist = SONGS[body["videoIds"][0]][language]
                run = lambda text: {"runs": [{"text": text}]}
                song = {"playlistPanelVideoRenderer": {"title": run(title), "shortBylineText": run(artist)}}
                return route.fulfill(json={"queueDatas": [{"content": {"playlistPanelVideoWrapperRenderer": {"primaryRenderer": song}}}]})
            if path == "guide":
                return route.fulfill(json={"names": [{"en": "Home", "ar": "الصفحة الرئيسية"}[language]]})
            route.fulfill(json={"names": [SONGS[k][language][0] for k in SONGS]})

        page.route("https://music.youtube.com/**", lambda r: r.fulfill(body=PAGE, content_type="text/html; charset=utf-8"))
        page.route("https://music.youtube.com/youtubei/**", answer)
        tell = lambda name, data: page.evaluate(f"window.__rustube({json.dumps(name)}, {json.dumps(data)})")
        state = lambda: [m for m in page.evaluate("sent") if m["type"] == "state"][-1]
        shown = lambda: [page.text_content("nav"), page.text_content("h1")]

        def start():
            asked.clear()
            page.goto("https://music.youtube.com/")
            page.wait_for_timeout(400)

        start()
        tell("names", False)
        check("without the switch nothing changes", shown() == ["Home", "Kol Leila | Bohemian Rhapsody"] and asked == [], (shown(), asked))
        page.evaluate("play('kol', 'Kol Leila', 'Oumaima Taleb')")
        page.wait_for_timeout(400)
        check("and a song has one name", state()["title"] == "Kol Leila" and state()["names"] is None and asked == [], state())

        tell("names", True)
        page.wait_for_timeout(300)
        check("YouTube holds on to its first page for a while", shown()[1] == "Kol Leila | Bohemian Rhapsody" and asked == [], shown())
        page.wait_for_timeout(2400)
        check("the switch shows the open page again, in Arabic", shown()[1] == "كل ليلة | Bohemian Rhapsody" and page.evaluate("refreshed") == 2, shown())
        check("the menu stays in English", shown()[0] == "Home" and ("guide", "en", True, "v1") in asked, asked)
        check("the page keeps its direction and language", page.evaluate("[document.documentElement.dir, ytcfg.get('HL')]") == ["ltr", "en"])
        check("a request keeps the rest of it", ("browse", "ar", False, "v1") in asked, asked)
        tell("names", True)
        page.wait_for_timeout(2200)
        check("saying it twice does nothing", page.evaluate("refreshed") == 2)

        # From the first moment on, at the next start.
        start()
        check("the next start is in Arabic at once", shown() == ["Home", "كل ليلة | Bohemian Rhapsody"] and [a[:2] for a in asked] == [("browse", "ar")], (shown(), asked))
        tell("names", True)
        check("without drawing it twice", page.evaluate("window.refreshed") is None)
        check("the page's other settings arrive", page.evaluate("[ytcfg.get('ONE'), ytcfg.get('INNERTUBE_CONTEXT').client.hl]") == [1, "en"])

        # Lyrics are looked for under the English name.
        asked.clear()
        page.evaluate("play('kol', 'كل ليلة', 'أميمة طالب')")
        page.wait_for_timeout(700)
        check("the app gets both names of a song", state()["title"] == "كل ليلة" and state()["names"] == {"title": "Kol Leila", "artist": "Oumaima Taleb"}, state())
        page.evaluate("document.querySelector('video').dispatchEvent(new Event('playing'))")
        page.wait_for_timeout(400)
        check("asking for them once", [a[:2] for a in asked] == [("music/get_queue", "en")], asked)
        broken.add("music/get_queue")
        page.evaluate("play('queen', 'Bohemian Rhapsody', 'Queen')")
        page.wait_for_timeout(700)
        check("without an answer it goes by the name it has", state()["title"] == "Bohemian Rhapsody" and state()["names"] is None, state())
        broken.clear()

        check("a request that it cannot read goes out as it is", page.evaluate("fetch(new Request('/youtubei/v1/search', { method: 'POST', body: '{\"context\":{\"client\":{\"hl\":\"en\"}},\"q\":1}', headers: { 'content-encoding': 'zip' } })).then((r) => r.json()).then((d) => d.names[0])") == "كل ليلة"
              and page.evaluate("fetch('/youtubei/v1/search', { method: 'POST', body: '{\"context\":{\"client\":{\"hl\":\"en\"}}}' }).then((r) => r.json()).then((d) => d.names[0])") == "Kol Leila")
        tell("names", False)
        page.wait_for_timeout(500)
        check("and back to English", shown()[1] == "Kol Leila | Bohemian Rhapsody", shown())
        start()
        check("also at the next start", shown()[1] == "Kol Leila | Bohemian Rhapsody" and asked == [], (shown(), asked))

        # What the names look like in YouTube's lists.
        page.evaluate("(html) => { const box = document.createElement('div'); box.innerHTML = html; document.body.append(box); }", ROW)

        def ink(style=""):
            """Where each row is not black: left, top, right, bottom."""
            page.evaluate("(css) => { (window.extra = window.extra || document.head.appendChild(document.createElement('style'))).textContent = css; }", style)
            found = []
            for n in range(4):
                box = page.evaluate(f"(() => {{ const b = document.querySelectorAll('#rows .title')[{n}].getBoundingClientRect(); return [b.left, b.top, b.width]; }})()")
                clip = {"x": 0, "y": box[1] - 10, "width": 400, "height": 38}
                found.append(Image.open(BytesIO(page.screenshot(clip=clip))).convert("L").crop((20, 0, 240, 38)).point(lambda v: 255 if v > 60 else 0).getbbox())
            return found
        now, whole = ink(), ink("#rows * { overflow: visible !important; }")
        check("no part of an Arabic letter is cut", now[0] == whole[0] and now[1] == whole[1], (now, whole))
        check("names start at the left", now[0][0] <= 3 and now[1][0] <= 3 and now[0][2] < 120, now)
        widths = page.evaluate("[...document.querySelectorAll('#rows .title')].map((e) => e.clientWidth)")
        check("long ones end with dots at the edge", widths[2:] == [220, 220] and page.evaluate("[...document.querySelectorAll('#rows .title')].map((e) => e.scrollWidth > e.clientWidth)")[3], widths)
        first = page.evaluate("(() => { const t = document.querySelectorAll('#rows .title')[2], r = document.createRange(); r.setStart(t.firstChild, 0); r.setEnd(t.firstChild, 3); const a = r.getBoundingClientRect(), b = t.getBoundingClientRect(); return [a.left - b.left, b.right - a.right]; })()")
        check("and keep their beginning, in Arabic too", first[0] > 100 and abs(first[1]) < 2, first)
        number = page.evaluate("(() => { const t = document.querySelectorAll('#rows .title')[1].firstChild, at = (a, b) => { const r = document.createRange(); r.setStart(t, a); r.setEnd(t, b); return r.getBoundingClientRect().left; }; return [at(0, 2), at(3, 6)]; })()")
        check("a number before Arabic words is read first", number[0] > number[1], number)
        check("no script errors", errors == [], errors)
        browser.close()
    print(f"{passed} checks passed")


if __name__ == "__main__":
    main()
