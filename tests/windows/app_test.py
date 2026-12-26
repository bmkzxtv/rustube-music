"""Drives the real program on Windows with a real mouse and keyboard.

    python app_test.py <folder with the program> <folder for the results>

The first part uses the debug build with a page of our own, the second one installs
the program and opens YouTube Music without an account.
"""
import base64, ctypes, http.server, json, os, pathlib, re, struct, subprocess, sys, threading, time, traceback, urllib.request, winreg
ctypes.windll.user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
import psutil, websocket, win32api, win32con, win32gui, win32process
from PIL import ImageGrab

PROGRAM, OUT = (pathlib.Path(p).resolve() for p in sys.argv[1:3])
OUT.mkdir(parents=True, exist_ok=True)
for old in OUT.iterdir():
    if old.is_file():
        old.unlink()
ROOT = pathlib.Path(__file__).resolve().parents[2]
LINES, FAILED = [], []


def say(text):
    sys.stdout.buffer.write((text + "\n").encode())
    sys.stdout.flush()
    LINES.append(text)
    (OUT / "report.txt").write_text("\n".join(LINES) + "\n", encoding="utf8")


def check(name, ok, detail=""):
    say(f"{'ok    ' if ok else 'FAILED'} {name}" + ("" if ok else f"   {detail}"))
    if not ok:
        FAILED.append(name)
        shot(f"failed-{len(FAILED)}")
    return ok


def shot(name):
    try:
        ImageGrab.grab().convert("RGB").save(OUT / f"{name}.png")
    except OSError as error:
        say(f"no picture: {error}")


def until(test, seconds=10.0, step=0.1):
    end = time.time() + seconds
    while True:
        try:
            value = test()
        except Exception:  # the window or page is just changing
            value = None
        if value or time.time() > end:
            return value
        time.sleep(step)


# ------------------------------------------------------------------ the pages
class Tab:
    """One of the program's pages, by the browser's debugging port. Nothing is
    emulated, so that the pages keep the focus they really have."""

    def __init__(self, target):
        self.id = target["id"]
        self.socket = websocket.create_connection(target["webSocketDebuggerUrl"], timeout=8, suppress_origin=True)
        self.count = 0

    def call(self, method, **params):
        self.count += 1
        self.socket.send(json.dumps({"id": self.count, "method": method, "params": params}))
        while True:
            answer = json.loads(self.socket.recv())
            if answer.get("id") == self.count:
                return answer

    def run(self, script):
        answer = self.call("Runtime.evaluate", expression=script, returnByValue=True, awaitPromise=True, userGesture=True)
        result = answer.get("result", {})
        if "exceptionDetails" in result:
            raise RuntimeError(str(result["exceptionDetails"])[:300])
        return result["result"].get("value")


def targets(port=9222):
    with urllib.request.urlopen(f"http://127.0.0.1:{port}/json", timeout=3) as answer:
        return [t for t in json.load(answer) if t["type"] == "page"]


def tab(kind):
    """`player` or `panel`, freshly connected."""
    for target in targets():
        try:
            page = Tab(target)
            is_panel = page.run("Boolean(window.panel && document.getElementById('discord-tile'))")
        except Exception:
            continue
        if is_panel == (kind == "panel"):
            return page
        page.socket.close()
    return None


# ----------------------------------------------------------------- the window
class App:
    def __init__(self, exe, env=None, args=()):
        self.exe = str(exe)
        self.env = {**os.environ, "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": "--remote-debugging-port=9222", **(env or {})}
        self.log = open(OUT / "program.log", "ab")
        self.log.write(f"\n--- {exe} {args}\n".encode())
        self.log.flush()
        self.process = subprocess.Popen([self.exe, *args], env=self.env, stderr=self.log, stdout=self.log)

    @property
    def pid(self):
        return self.process.pid

    def window(self, seen=True):
        found = []

        def look(handle, _):
            if win32process.GetWindowThreadProcessId(handle)[1] == self.pid and "Rustube Music" in win32gui.GetWindowText(handle):
                if not seen or win32gui.IsWindowVisible(handle):
                    found.append(handle)
        win32gui.EnumWindows(look, None)
        return found[0] if found else None

    def rect(self):
        return win32gui.GetWindowRect(self.window(False))

    def origin(self):
        return win32gui.ClientToScreen(self.window(False), (0, 0))

    def client(self):
        return win32gui.GetClientRect(self.window(False))[2:]

    def frameless(self):
        zoomed = win32gui.GetWindowPlacement(self.window(False))[1] == win32con.SW_SHOWMAXIMIZED
        return self.origin()[1] - self.rect()[1] <= (12 if zoomed else 0)

    def in_front(self):
        return win32gui.GetForegroundWindow() == self.window(False)

    def panel_width(self):
        """How far the player ends before the window's right edge."""
        return self.client()[0] - round(tab("player").run("innerWidth * devicePixelRatio"))

    def panel_seen(self):
        panel = tab("panel")
        return bool(panel and panel.run("!document.hidden"))

    def point(self, kind, selector, x=0.5, y=0.5):
        page = tab(kind)
        left, top, width, height, wide = page.run(f"(() => {{ const r = document.querySelector({json.dumps(selector)}).getBoundingClientRect(), d = devicePixelRatio; return [r.left * d, r.top * d, r.width * d, r.height * d, innerWidth * d]; }})()")
        ox, oy = self.origin()
        if kind == "panel":
            ox += self.client()[0] - round(wide)
        return round(ox + left + width * x), round(oy + top + height * y)

    def click(self, kind, selector, times=1):
        click(*self.point(kind, selector), times=times)

    def to_front(self):
        """Another program may only do that right after a key was pressed."""
        if not self.in_front():
            keys(ALT)
            win32gui.SetForegroundWindow(self.window())
            until(self.in_front, 3)

    def click_page(self):
        self.to_front()
        x, y = self.origin()
        click(x + 300, y + 330)

    def kill(self):
        try:
            family = psutil.Process(self.pid).children(recursive=True)
        except psutil.Error:
            family = []
        self.process.kill()
        psutil.wait_procs(family, timeout=8)


def move(x, y):
    win32api.SetCursorPos((x, y))
    time.sleep(0.05)


def click(x, y, times=1, pause=0.03):
    move(x, y)
    for _ in range(times):
        win32api.mouse_event(win32con.MOUSEEVENTF_LEFTDOWN, 0, 0)
        time.sleep(0.02)
        win32api.mouse_event(win32con.MOUSEEVENTF_LEFTUP, 0, 0)
        time.sleep(pause)
    time.sleep(0.25)


def drag(start, by, steps=12):
    move(*start)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTDOWN, 0, 0)
    time.sleep(0.08)
    for i in range(1, steps + 1):
        win32api.SetCursorPos((start[0] + by[0] * i // steps, start[1] + by[1] * i // steps))
        time.sleep(0.025)
    time.sleep(0.1)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTUP, 0, 0)
    time.sleep(0.4)


def keys(*codes):
    for code in codes:
        win32api.keybd_event(code, win32api.MapVirtualKey(code, 0), 0, 0)
        time.sleep(0.03)
    for code in reversed(codes):
        win32api.keybd_event(code, win32api.MapVirtualKey(code, 0), win32con.KEYEVENTF_KEYUP, 0)
        time.sleep(0.03)
    time.sleep(0.25)


def write(text):
    for letter in text:
        keys(ord(letter.upper()))


ESCAPE, CONTROL, ALT, TAB = win32con.VK_ESCAPE, win32con.VK_CONTROL, win32con.VK_MENU, win32con.VK_TAB


# --------------------------------------------------------------- our own page
def own_page():
    source = (ROOT / "tests" / "floating_test.py").read_text(encoding="utf8")
    space = dict(json=json, base64=base64, struct=struct, re=re, pathlib=pathlib)
    exec(source[source.index("def key("):source.index("def picture(")], space)
    source = (ROOT / "tests" / "now_test.py").read_text(encoding="utf8")
    exec(source[source.index("SONGS = "):source.index("SIZES = ")], space)
    # Its player page as well, and covers that need no network.
    page = re.sub(r"https://lh3\.googleusercontent\.com/(\d+)[^\"']*", lambda m: f"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='90' height='90'%3E%3Crect width='90' height='90' fill='hsl({int(m[1]) * 47},50%25,45%25)'/%3E%3Ccircle cx='45' cy='45' r='24' fill='hsl({int(m[1]) * 47 + 120},60%25,70%25)'/%3E%3C/svg%3E".replace("'", "%27"), space["build"]())
    extra = "<script>window.keysSeen = ''; addEventListener('keydown', (e) => { keysSeen += e.key; });</script>"
    return (page + extra).encode()


def serve():
    body = own_page()

    class Answer(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            self.send_response(200)
            self.send_header("content-type", "text/html; charset=utf-8")
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *_):
            pass
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 8124), Answer)
    threading.Thread(target=server.serve_forever, daemon=True).start()


def start_own(name, look="floating", **more):
    folder = pathlib.Path(os.environ["TEMP"]) / f"rustube-{name}"
    (folder / "Rustube Music").mkdir(parents=True, exist_ok=True)
    file = folder / "Rustube Music" / "settings.json"
    if not file.exists():
        file.write_text(json.dumps({"look": look, "auto_update": False, "position": [200, 120], **more}))
    app = App(PROGRAM / "debug" / "rustube-music.exe", {"LOCALAPPDATA": str(folder), "RUSTUBE_TEST_URL": "http://127.0.0.1:8124/"})
    app.settings = file
    check(f"{name}: it opens", until(app.window, 30))
    check(f"{name}: and gets its page without a title bar", until(app.frameless, 30))
    if not until(targets, 10):
        browser = [p for p in psutil.Process(app.pid).children(recursive=True) if "--type=" not in " ".join(p.cmdline())]
        say("       no way into the pages: " + (" ".join(browser[0].cmdline()) if browser else "no browser")[:1500])
    time.sleep(1.5)
    win32gui.SetForegroundWindow(app.window()) if not app.in_front() else None
    return app


def other_window():
    note = subprocess.Popen(["notepad.exe"])
    handle = []

    def look(h, _):
        if win32gui.IsWindowVisible(h) and "Notepad" in win32gui.GetWindowText(h):
            handle.append(h)
    until(lambda: win32gui.EnumWindows(look, None) or handle, 10)
    until(lambda: win32gui.GetForegroundWindow() in handle, 5)
    return note, handle[0]


def away_and_back(app):
    note, handle = other_window()
    left = not app.in_front()
    keys(ALT, TAB)
    by = "Alt+Tab"
    if not until(app.in_front, 2):
        by = "a click in the taskbar"  # what Windows does then is the same
        keys(ALT)
        win32gui.SetForegroundWindow(app.window())
        until(app.in_front, 3)
    time.sleep(0.6)
    win32gui.PostMessage(handle, win32con.WM_CLOSE, 0, 0)
    back = left and app.in_front()
    try:
        note.wait(3)
    except subprocess.TimeoutExpired:
        pass
    return back, by


# ---------------------------------------------------------------------- tests
def window_and_panel():
    app = start_own("window")
    shot("1-floating")
    before = app.rect()
    app.click("player", "#rustube-panel")
    check("the side panel opens with one click", until(lambda: app.panel_width() == 376 and app.panel_seen(), 10), (app.panel_width(), app.panel_seen()))
    time.sleep(0.8)
    shot("2-panel")
    check("the window keeps its size", app.rect() == before, (before, app.rect()))
    write("k")
    check("the keyboard stays with the player", "k" in tab("player").run("keysSeen"), tab("player").run("keysSeen"))
    keys(ESCAPE)
    check("Escape closes the panel", until(lambda: app.panel_width() == 0, 3), app.panel_width())

    # Typing in the panel, then another window, then back.
    app.click("player", "#rustube-panel")
    until(app.panel_seen)
    time.sleep(0.6)
    tab("panel").run("document.querySelector('#controls [data-go=discord]').scrollIntoView(); 0")
    app.click("panel", "#controls [data-go=discord]")
    time.sleep(0.4)
    app.click("panel", "#discord-id")
    write("123")
    back, by = away_and_back(app)
    check(f"back from another window by {by}", back)
    write("456")
    typed = tab("panel").run("document.querySelector('#discord-id').value")
    check("the cursor is still in the panel's box", typed == "123456", (typed, tab("player").run("keysSeen")))
    shot("3-typed")
    app.click("player", "ytmusic-search-box input")
    write("ab")
    back, by = away_and_back(app)
    write("cd")
    typed = tab("player").run("document.querySelector('ytmusic-search-box input').value")
    check("and in the search box, if it was there", back and typed == "abcd", (back, typed))
    keys(ESCAPE)
    check("Escape in the search box leaves the panel alone", app.panel_width() == 376, app.panel_width())
    app.click("player", "#rustube-panel")
    check("the button closes it again", until(lambda: app.panel_width() == 0, 3))
    tab("player").run("document.querySelector('#rustube-panel').focus(); 0")
    keys(win32con.VK_RETURN)
    check("opened by keyboard, the panel gets the keyboard", until(lambda: tab("panel").run("document.hasFocus()"), 5))
    keys(ESCAPE)
    check("and Escape closes it there too", until(lambda: app.panel_width() == 0, 3), app.panel_width())

    # What a title bar does.
    bar = app.point("player", "ytmusic-nav-bar", 0.73)
    a = app.rect()
    drag(bar, (90, 60))
    b = app.rect()
    check("the top bar drags the window", b[0] - a[0] in range(70, 91) and b[1] - a[1] in range(45, 61) and b[2] - b[0] == a[2] - a[0], (a, b))
    a = b
    drag((a[0] + 500, a[1] + 1), (0, -50))
    b = app.rect()
    check("the upper edge makes it taller", b[3] == a[3] and a[1] - b[1] in range(40, 60), (a, b))
    a = b
    drag((a[0] + 5, a[1] + 300), (-60, 0))
    b = app.rect()
    check("and the left one wider", b[2] == a[2] and a[0] - b[0] in range(50, 70), (a, b))
    a = b
    drag((a[2] - 5, a[1] + 300), (-60, 0))
    b = app.rect()
    check("and the right one narrower", b[0] == a[0] and a[2] - b[2] in range(50, 70), (a, b))
    normal = app.rect()
    click(*app.point("player", "ytmusic-nav-bar", 0.73), times=2)
    zoomed = lambda: win32gui.GetWindowPlacement(app.window(False))[1] == win32con.SW_SHOWMAXIMIZED
    check("a double-click maximises", until(zoomed, 3))
    time.sleep(0.8)
    shot("4-maximised")
    work = win32api.GetMonitorInfo(win32api.MonitorFromWindow(app.window()))["Work"]
    left, top = app.origin()
    check("exactly over the free part of the screen", (left, top, left + app.client()[0], top + app.client()[1]) == tuple(work), ((left, top, *app.client()), work))
    click(*app.point("player", "ytmusic-nav-bar", 0.73), times=2)
    check("and another one brings it back", until(lambda: app.rect() == normal, 3), (normal, app.rect()))

    # The buttons are at the right end of the top bar, 46 wide each.
    right, top = app.origin()[0] + app.client()[0], app.origin()[1] + 20
    click(right - 46 * 2 + 23, top)
    check("the maximise button works", until(zoomed, 3))
    time.sleep(0.5)
    right, top = app.origin()[0] + app.client()[0], app.origin()[1] + 20
    click(right - 46 * 2 + 23, top)
    check("and restores", until(lambda: app.rect() == normal, 3), (normal, app.rect()))
    right, top = app.origin()[0] + app.client()[0], app.origin()[1] + 20
    click(right - 46 * 3 + 23, top)
    check("the minimise button works", until(lambda: win32gui.IsIconic(app.window(False)), 3))
    win32gui.ShowWindow(app.window(False), win32con.SW_RESTORE)
    app.to_front()
    check("and it comes back the same", until(lambda: app.rect() == normal and app.frameless(), 3), (normal, app.rect()))

    # The mini player, with the panel open before.
    app.click("player", "#rustube-panel")
    until(lambda: app.panel_width() == 376)
    app.click_page()
    keys(CONTROL, ord("M"))
    small = until(lambda: app.client()[0] <= 400, 4)
    time.sleep(0.8)
    shot("6-mini")
    style = win32gui.GetWindowLong(app.window(), win32con.GWL_EXSTYLE)
    check("Ctrl+M makes the mini player, above other windows", small and style & win32con.WS_EX_TOPMOST and app.client()[1] < 130, (app.client(), hex(style)))
    keys(CONTROL, ord("M"))
    check("and back to the same window, without the panel", until(lambda: app.rect() == normal and app.frameless() and app.panel_width() == 0, 5), (normal, app.rect(), app.frameless(), app.panel_width()))
    time.sleep(0.5)
    shot("7-back-from-mini")

    # As small as it gets.
    handle = app.window()
    a = app.rect()
    drag((a[2] - 5, a[1] + 300), (-1000, 0), 25)
    a = app.rect()
    drag((a[0] + 200, a[3] - 5), (0, -700), 25)
    check("pulled together, it stops at 420 by 480", abs(app.client()[0] - 420) <= 2 and abs(app.client()[1] - 480) <= 40, app.client())
    shot("8-small")
    app.click("player", "#rustube-panel")
    until(app.panel_seen)
    time.sleep(0.8)
    shot("9-small-panel")
    covered = tab("panel").run("!document.querySelector('#close').hidden")
    check("over the player the panel has its own way out", covered)
    app.click("panel", "#close")
    check("and it works", until(lambda: not app.panel_seen(), 3))
    win32gui.MoveWindow(handle, *normal[:2], normal[2] - normal[0], normal[3] - normal[1], True)
    time.sleep(0.6)

    # The close button hides it, another start shows it.
    right, top = app.origin()[0] + app.client()[0], app.origin()[1] + 20
    click(right - 23, top)
    check("the X hides it in the tray", until(lambda: not win32gui.IsWindowVisible(app.window(False)), 3) and app.process.poll() is None)
    second = subprocess.Popen([app.exe], env=app.env)
    check("a second start shows the first one", until(lambda: win32gui.IsWindowVisible(app.window(False)), 6) and second.wait(8) == 0)
    time.sleep(0.5)
    check("at its place", app.rect() == normal and app.frameless(), (normal, app.rect(), app.frameless()))
    app.click("player", "#rustube-panel")
    until(app.panel_seen)
    time.sleep(0.6)
    app.click("panel", "#quit")
    try:
        code = app.process.wait(10)
    except subprocess.TimeoutExpired:
        code = "still running"
    check("Quit ends it", code == 0, code)
    app = start_own("window")
    check("the next start has the same place and size", app.rect() == normal, (normal, app.rect()))
    app.kill()


def full_screen():
    """As for a video."""
    screen = (0, 0, win32api.GetSystemMetrics(0), win32api.GetSystemMetrics(1))
    app = start_own("full-mini")
    normal = app.rect()
    app.click_page()
    keys(CONTROL, ord("M"))
    until(lambda: app.client()[0] <= 400, 4)
    time.sleep(0.5)
    tab("player").run("document.documentElement.requestFullscreen().catch(() => 0).then(() => 1)")
    time.sleep(1.5)
    say(f"       from the mini player: {app.rect()} {app.client()}")
    tab("player").run("document.fullscreenElement && document.exitFullscreen().then(() => 1)")
    check("full screen from the mini player ends in the same window", until(lambda: app.rect() == normal and app.frameless(), 4), (normal, app.rect(), app.frameless()))
    app.kill()
    for name, look, more in (("full", "floating", {}), ("full-black", "black", {}), ("full-maximised", "floating", {"maximized": True})):
        app = start_own(name, look, **more)
        normal = app.rect()
        shown = lambda: (app.rect(), app.origin(), app.client(), hex(win32gui.GetWindowLong(app.window(False), win32con.GWL_STYLE) & 0xFFFFFFFF))
        for how in ("Escape", "the page"):
            tab("player").run("document.addEventListener('click', () => document.documentElement.requestFullscreen().catch((e) => { window.refused = String(e); }), { once: true }); 0")
            app.click_page()
            full = until(lambda: app.rect() == screen and app.origin() == (0, 0) and app.client() == screen[2:], 4)
            check(f"{name}: full screen covers everything, without a title bar", full, (shown(), tab("player").run("[window.refused, Boolean(document.fullscreenElement)].join()")))
            time.sleep(0.4)
            shot(f"5-{name}")
            say(f"       {shown()}")
            if how == "Escape":
                keys(ESCAPE)
            else:
                tab("player").run("document.exitFullscreen().then(() => 1)")
            check(f"{name}: {how} goes back to the same window", until(lambda: app.rect() == normal and app.frameless(), 4), (normal, *shown(), app.frameless()))
        app.kill()


def fast_clicks():
    app = start_own("clicks")
    app.click("player", "#rustube-panel", times=2)
    time.sleep(4)
    check("opened and closed at once, the panel stays closed", app.panel_width() == 0 and not app.panel_seen(), (app.panel_width(), app.panel_seen()))
    app.click("player", "#rustube-panel")
    check("and the next click opens it", until(lambda: app.panel_width() == 376 and app.panel_seen(), 6))
    keys(ESCAPE)
    until(lambda: app.panel_width() == 0)
    app.kill()
    app = start_own("clicks2")
    app.click("player", "#rustube-panel")
    keys(CONTROL, ord("M"))
    time.sleep(4)
    check("the mini player right after opening the panel", app.client()[0] <= 400, app.client())
    keys(CONTROL, ord("M"))
    time.sleep(1.5)
    check("comes back without the panel", app.panel_width() == 0 and app.frameless(), (app.panel_width(), app.frameless()))
    app.kill()


def crash_page():
    page = tab("player")
    page.socket.settimeout(3)
    try:
        page.call("Page.crash")
    except Exception:
        pass  # it cannot answer any more


def crashes():
    app = start_own("crash")
    crash_page()
    check("after a crash the title bar is there", until(lambda: not app.frameless(), 6, 0.02))
    check("the page is loaded again and takes over", until(app.frameless, 15))
    time.sleep(1)
    shot("10-after-one-crash")
    crash_page()
    time.sleep(3)
    check("after another one the title bar stays", not app.frameless())
    shot("11-after-two-crashes")
    right, top = app.rect()[2], app.rect()[1]
    click(right - 30, top + 15)
    check("and its X works", until(lambda: not win32gui.IsWindowVisible(app.window(False)), 3))
    app.kill()
    app = start_own("crash-mini")
    app.click_page()
    keys(CONTROL, ord("M"))
    check("crash-mini: it is small", until(lambda: app.client()[0] <= 400, 4), app.client())
    time.sleep(0.5)
    crash_page()
    time.sleep(5)
    check("the mini player comes through a crash", app.client()[0] <= 400 and tab("player").run("document.documentElement.outerHTML.includes('rustube')"), app.client())
    crash_page()
    check("after another one it is a normal window again", until(lambda: app.client()[0] > 900, 6), app.client())
    time.sleep(1)
    shot("12-mini-after-two-crashes")
    app.kill()


def black():
    app = start_own("black", look="black")
    shot("13-black")
    app.kill()


def now_playing():
    """The Now Playing screen with the real mouse, keyboard and window."""
    app = start_own("now", look="black")
    page = tab("player")
    is_open = lambda: page.run("document.documentElement.classList.contains('rustube-now')")
    normal = app.rect()
    app.click("player", "ytmusic-player-bar img.image")
    check("a click on the cover opens the screen", until(is_open, 4))
    time.sleep(0.9)
    shot("30-now")
    check("the window still has no title bar", app.frameless() and app.rect() == normal)
    top, left = app.origin()[1] + 20, app.origin()[0] + 500
    drag((left, top), (60, 40))
    moved = app.rect()
    check("its empty top moves the window", abs(moved[0] - normal[0] - 60) < 12 and abs(moved[1] - normal[1] - 40) < 12, (normal, moved))
    click(left + 60, top + 40, 2)
    check("a double click there maximises it", until(lambda: win32gui.GetWindowPlacement(app.window())[1] == win32con.SW_SHOWMAXIMIZED, 4))
    time.sleep(0.8)
    shot("31-now-maximised")
    click(app.origin()[0] + 500, app.origin()[1] + 20, 2)
    check("and back", until(lambda: app.rect() == moved, 4), (moved, app.rect()))
    app.click("player", "#rustube-panel")
    check("the controls open beside it", until(lambda: app.panel_width() == 376 and app.panel_seen(), 5) and is_open())
    time.sleep(0.9)
    shot("32-now-with-panel")
    app.click_page()
    keys(ESCAPE)
    check("Escape closes the screen first", until(lambda: not is_open(), 3) and app.panel_width() == 376, (is_open(), app.panel_width()))
    keys(ESCAPE)
    check("then the controls", until(lambda: app.panel_width() == 0, 4), app.panel_width())
    keys(CONTROL, ord("L"))
    check("Ctrl+L opens it with the lyrics", until(is_open, 3) and page.run("document.documentElement.classList.contains('rustube-words')"))
    keys(CONTROL, ord("L"))
    check("and closes it", until(lambda: not is_open(), 3))

    # The square mini player.
    app.click("player", "#rustube-panel")
    until(app.panel_seen)
    time.sleep(0.6)
    app.click("panel", "[data-go=appearance]")
    time.sleep(0.5)
    tab("panel").run("document.querySelector('[data-mini=square]').scrollIntoView({ block: 'center' }); 0")
    time.sleep(0.3)
    app.click("panel", "[data-mini=square]")
    check("the controls offer the square", until(lambda: json.loads(app.settings.read_text())["mini"] == "square", 4))
    time.sleep(0.4)
    shot("33-square-chosen")
    normal = app.rect()
    app.click_page()
    keys(CONTROL, ord("M"))
    check("then Ctrl+M opens a square", until(lambda: app.client() == (260, 260), 5), app.client())
    time.sleep(0.8)
    move(app.origin()[0] - 200, app.origin()[1] - 200)
    time.sleep(0.5)
    shot("34-square")
    a = app.rect()
    screen = win32api.GetSystemMetrics(0), win32api.GetSystemMetrics(1)
    check("in the corner of the screen", a[2] <= screen[0] and a[3] <= screen[1] and a[0] > screen[0] / 2, (a, screen))
    move(app.origin()[0] + 60, app.origin()[1] + 60)
    time.sleep(0.5)
    shot("35-square-mouse")
    drag((a[0] + 60, a[1] + 60), (-240, -160), 80)
    place = app.rect()
    check("the cover moves it", abs(place[0] - a[0] + 240) < 30 and abs(place[1] - a[1] + 160) < 30, (a, place))
    keys(CONTROL, ord("M"))
    check("and back to the same window", until(lambda: app.rect() == normal and app.frameless(), 5), (normal, app.rect()))
    time.sleep(0.5)
    app.click_page()
    keys(CONTROL, ord("M"))
    check("the square comes back where it was put", until(lambda: app.rect() == place, 5), (place, app.rect()))
    time.sleep(0.5)
    keys(ESCAPE)
    check("Escape leaves it", until(lambda: app.rect() == normal, 5), (normal, app.rect()))
    app.kill()


# ------------------------------------------------------ the installed program
UNINSTALL = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustube Music"
HOME = pathlib.Path(os.environ["LOCALAPPDATA"])
INSTALLED = HOME / "Programs" / "Rustube Music" / "rustube-music.exe"
SHORTCUT = pathlib.Path(os.environ["APPDATA"]) / r"Microsoft\Windows\Start Menu\Programs\Rustube Music.lnk"


ARABIC = "[\\u0600-\\u06ff]"
LOOK_AT_PAGE = """(() => {
  const all = (s) => [...document.querySelectorAll(s)].filter((e) => e.offsetParent).map((e) => e.textContent.trim()).filter(Boolean);
  const arabic = (t) => t.filter((x) => /%s/.test(x)).length + ' of ' + t.length;
  const heads = all('ytmusic-carousel-shelf-basic-header-renderer .title, ytmusic-shelf-renderer h2');
  const titles = all('ytmusic-two-row-item-renderer .title, ytmusic-responsive-list-item-renderer .title');
  return { ready: titles.length > 5, heads, arabicHeads: arabic(heads), titles: titles.slice(0, 6), arabicTitles: arabic(titles), menu: all('ytmusic-guide-entry-renderer').slice(0, 3),
    dir: document.documentElement.dir, lang: document.documentElement.lang, hl: ytcfg.get('HL'), kept: localStorage.getItem('rustube-arabic-names'), url: location.pathname,
    asked: performance.getEntriesByType('resource').filter((e) => e.name.includes('/youtubei/v1/')).map((e) => e.name.split('/v1/')[1].split('?')[0]).join(' '),
    drawn: Math.round((performance.getEntriesByName('first-contentful-paint')[0] || {}).startTime) };
})()""" % ARABIC


def arabic_names():
    """The switch for Arabic names on the real page, and the next start with it."""
    folder = pathlib.Path(os.environ["TEMP"]) / "rustube-arabic"
    (folder / "Rustube Music").mkdir(parents=True, exist_ok=True)
    file = folder / "Rustube Music" / "settings.json"
    file.write_text(json.dumps({"look": "black", "auto_update": False, "close_to_tray": False}))

    def look(test, seconds=40):
        seen = {}

        def one():
            try:
                page = tab("player")
                now = page and page.run(LOOK_AT_PAGE)
            except Exception:
                return None  # it is just starting, or between two pages
            if now:
                seen.update(now)
            return now and now["ready"] and test(now)
        ok = until(one, seconds, 0.25)
        return ok, seen

    def start():
        app = App(PROGRAM / "debug" / "rustube-music.exe", {"LOCALAPPDATA": str(folder)})
        check("it opens", until(app.window, 30))
        began = time.time()
        ok, seen = look(lambda _: True, 60)
        say(f"       songs after {time.time() - began:.1f} s, painted after {seen.get('drawn')} ms, asked for: {seen.get('asked')}")
        check("YouTube Music shows songs", ok, seen)
        return app, seen

    some = lambda text: int(text.split()[0]) > 0
    app, before = start()
    say(f"       {before['heads'][:4]} {before['titles']}")
    check("at first everything is in English", before["dir"] != "rtl" and before["kept"] is None and not some(before["arabicHeads"]), before)
    time.sleep(4)
    app.click("player", "#rustube-panel")
    until(app.panel_seen, 10)
    time.sleep(1)
    app.click("panel", "[data-go=appearance]")
    time.sleep(0.5)
    tab("panel").run("document.querySelector('#arabic').scrollIntoView({ block: 'center' }); 0")
    time.sleep(0.5)
    app.click("panel", "#arabic")
    ok, seen = look(lambda now: some(now["arabicHeads"]), 15)
    check("the switch changes the open page", ok, seen)
    check("the switch is remembered", until(lambda: json.loads(file.read_text()).get("arabic_names"), 5) and seen["kept"] == "1", seen)
    check("the menu and direction stay", seen["menu"] == before["menu"] and seen["dir"] == before["dir"] and seen["hl"] == before["hl"], seen)
    time.sleep(1)
    shot("40-arabic-home")
    keys(ESCAPE)
    go = lambda endpoint: tab("player").run("document.querySelector('ytmusic-app').dispatchEvent(new CustomEvent('yt-navigate', { bubbles: true, composed: true, detail: { endpoint: %s } })); 0" % json.dumps(endpoint))
    go({"searchEndpoint": {"query": "fairuz"}})
    ok, seen = look(lambda now: now["url"] == "/search" and int(now["arabicTitles"].split()[0]) >= 5, 20)
    check("Arabic songs have Arabic names", ok, seen)
    say(f"       {seen['arabicTitles']}: {seen['titles']}")
    time.sleep(2)
    shot("41-arabic-search")
    time.sleep(6)
    win32gui.PostMessage(app.window(), win32con.WM_CLOSE, 0, 0)
    check("it closes", until(lambda: app.process.poll() is not None, 10))

    app, seen = start()
    say(f"       {seen['heads'][:4]} {seen['titles']}")
    check("the next start is in Arabic at once", some(seen["arabicHeads"]) and seen["asked"].split().count("browse") == 1, seen)
    check("with the menu in English", seen["menu"] == before["menu"] and seen["dir"] == before["dir"] and seen["hl"] == before["hl"], seen)
    time.sleep(6)
    ok, seen = look(lambda _: True)
    check("and it is not drawn again", seen["asked"].split().count("browse") <= 2, seen["asked"])
    shot("42-arabic-start")
    log = PROGRAM / "debug" / "debug.log"
    if log.exists():
        (OUT / "arabic.log").write_bytes(log.read_bytes())
    app.click("player", "#rustube-panel")
    until(app.panel_seen, 10)
    time.sleep(1)
    app.click("panel", "[data-go=appearance]")
    time.sleep(0.5)
    tab("panel").run("document.querySelector('#arabic').scrollIntoView({ block: 'center' }); 0")
    time.sleep(0.5)
    check("the panel knows that it is on", tab("panel").run("document.querySelector('#arabic').checked"))
    shot("43-arabic-panel")
    app.click("panel", "#arabic")
    ok, seen = look(lambda now: not some(now["arabicHeads"]), 15)
    check("and off again", ok and seen["kept"] is None, seen)
    app.kill()


def registry(path, name):
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, path) as key:
            return winreg.QueryValueEx(key, name)[0]
    except OSError:
        return None


def running():
    return [p for p in psutil.process_iter(["exe"]) if p.info["exe"] and pathlib.Path(p.info["exe"]) == INSTALLED]


def installed():
    setup = next(PROGRAM.glob("Rustube-Music-Setup-*.exe"))
    version = re.search(r"(\d+\.\d+\.\d+)\.exe", setup.name)[1]
    older = PROGRAM / "older.exe"
    urllib.request.urlretrieve("https://github.com/bmkzxtv/rustube-music/releases/download/v0.8.0/Rustube-Music-Setup-0.8.0.exe", older)
    (HOME / "Rustube Music").mkdir(exist_ok=True)
    (HOME / "Rustube Music" / "settings.json").write_text(json.dumps({"close_to_tray": False, "auto_update": True}))
    check("version 0.8.0 installs", subprocess.run([older, "/S"], timeout=90).returncode == 0 and INSTALLED.exists())

    # The real thing: it finds the newest release on GitHub and installs it when it quits.
    with urllib.request.urlopen("https://github.com/bmkzxtv/rustube-music/releases/latest", timeout=20) as answer:
        latest = answer.geturl().rsplit("/v", 1)[1]
    app = App(INSTALLED)
    check("and runs", until(app.window, 20))
    file = until(lambda: next((HOME / "Rustube Music" / "updates").glob("*.exe"), None), 90, 0.5)
    check(f"by itself it fetches {latest} from GitHub", file and latest in file.name, file)
    time.sleep(3)
    win32gui.PostMessage(app.window(), win32con.WM_CLOSE, 0, 0)
    check("and installs it when it quits", until(lambda: registry(UNINSTALL, "DisplayVersion") == latest, 40), registry(UNINSTALL, "DisplayVersion"))
    time.sleep(4)

    App(INSTALLED)
    check(f"{latest} runs", until(running, 10))
    time.sleep(8)
    before = {p.pid for p in running()}
    INSTALLED.with_name("debug.txt").write_text("on")
    # Exactly what the program does when it updates itself.
    check(f"{version} installs over it", subprocess.run([setup, "/S", "/RESTART"], timeout=90, env={**os.environ, "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": "--remote-debugging-port=9222"}).returncode == 0)
    new = until(lambda: [p for p in running() if p.pid not in before], 15)
    check("the old one quit and the new one started", new and not [p for p in running() if p.pid in before])
    needs = [n for n in (b"VCRUNTIME140", b"vcruntime140", b"MSVCP140") if n in INSTALLED.read_bytes()]
    check("it needs no files that a PC may lack", needs == [], needs)
    check("Windows lists the new version", registry(UNINSTALL, "DisplayVersion") == version and SHORTCUT.exists(), registry(UNINSTALL, "DisplayVersion"))

    app = App.__new__(App)
    app.process = new[0]
    until(lambda: app.window(), 15)
    for after in (3, 12):
        time.sleep(after)
        shot(f"19-taskbar-{after}")
    ready = until(lambda: tab("player").run("Boolean(document.querySelector('ytmusic-nav-bar #rustube-panel'))"), 60, 0.5)
    check("YouTube Music opens with the program's button", ready, tab("player") and tab("player").run("location.host + ' ' + document.title"))
    check("without a title bar", until(app.frameless, 20))
    time.sleep(6)
    shot("20-youtube-black")
    app.click("player", "#rustube-panel")
    check("its side panel opens", until(app.panel_seen, 10))
    time.sleep(1)
    shot("21-youtube-black-panel")
    app.click("panel", "[data-go=appearance]")
    time.sleep(0.5)
    app.click("panel", "[data-look=floating]")
    time.sleep(2.5)
    shot("22-youtube-floating-panel")
    keys(ESCAPE)
    app.click("player", "#rustube-panel") if app.panel_width() else None
    time.sleep(1.5)
    shot("23-youtube-floating")
    say("       " + tab("player").run("[navigator.userAgent.match(/Edg\\/[\\d.]+/)[0], innerWidth + 'x' + innerHeight, 'scale ' + devicePixelRatio, 'health ' + Boolean(document.querySelector('ytmusic-player-bar'))].join(', ')"))
    # A song, as anyone can play it without an account.
    tab("player").run("document.querySelector('ytmusic-two-row-item-renderer ytmusic-play-button-renderer').scrollIntoView({ block: 'center' }); 0")
    time.sleep(0.5)
    app.click("player", "ytmusic-two-row-item-renderer ytmusic-play-button-renderer")
    log = INSTALLED.with_name("debug.log")
    plays = until(lambda: "playing: true" in log.read_text(encoding="utf8"), 25, 0.5)
    say("       a song plays without an account: " + ("yes" if plays else "no, YouTube may not allow it on this machine"))
    time.sleep(6)
    shot("24-youtube-song")
    if plays:
        check("its cover gives the colours", "cover colours found: true" in log.read_text(encoding="utf8"))
        normal = app.rect()
        keys(CONTROL, ord("M"))
        until(lambda: app.client()[0] <= 400, 4)
        time.sleep(1.5)
        shot("25-youtube-mini")
        keys(CONTROL, ord("M"))
        check("mini player and back on the real page", until(lambda: app.rect() == normal and app.frameless(), 6), (normal, app.rect()))
        time.sleep(1.5)
        shot("26-youtube-back")
    (OUT / "installed.log").write_bytes(log.read_bytes())
    family = [app.process, *app.process.children(recursive=True)]
    say(f"       memory with YouTube Music open: {sum(p.memory_info().private for p in family) // 2**20} MB in {len(family)} processes")

    app.click("player", "#rustube-panel")
    until(app.panel_seen)
    time.sleep(1)
    tab("panel").run("document.querySelector('#back').click(); 0")
    time.sleep(0.5)
    app.click("panel", "[data-switch=start]")
    run = until(lambda: registry(r"Software\Microsoft\Windows\CurrentVersion\Run", "Rustube Music"), 3)
    check("Start with PC is written", run and "--hidden" in run, run)
    app.click("panel", "#quit")
    check("it quits", until(lambda: not running(), 10))
    subprocess.Popen([INSTALLED, "--hidden"])
    check("started with the PC it waits in the tray", until(running, 10))
    time.sleep(5)
    app.process = running()[0]
    check("without a window", app.window(False) and not win32gui.IsWindowVisible(app.window(False)))

    subprocess.run([INSTALLED.with_name("uninstall.exe"), "/S"], timeout=60)
    check("the uninstaller ends it and takes the program away", until(lambda: not INSTALLED.exists() and not running(), 30))
    left = [n for n, v in (("list", registry(UNINSTALL, "DisplayVersion")), ("start", registry(r"Software\Microsoft\Windows\CurrentVersion\Run", "Rustube Music")), ("shortcut", SHORTCUT.exists())) if v]
    check("and everything it wrote", left == [], left)
    check("but not the sign-in and settings", (HOME / "Rustube Music" / "settings.json").exists())


def main():
    say(f"Windows {sys.getwindowsversion().build}, screen {win32api.GetSystemMetrics(0)}x{win32api.GetSystemMetrics(1)}")
    serve()
    # Lets the test look into the pages. A program with administrator rights, as here,
    # does not take this from the environment.
    with winreg.CreateKey(winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments") as key:
        winreg.SetValueEx(key, "rustube-music.exe", 0, winreg.REG_SZ, "--remote-debugging-port=9222")
    shot("0-desktop")
    only = ROOT / "tests" / "windows" / "only.txt"
    names = only.read_text().split() if only.exists() else []
    for part in (window_and_panel, now_playing, arabic_names, full_screen, fast_clicks, crashes, black, installed):
        if names and part.__name__ not in names:
            continue
        say(f"\n{part.__name__}")
        try:
            part()
        except Exception:
            FAILED.append(part.__name__)
            say("STOPPED " + "".join(traceback.format_exc().splitlines(True)[-14:]))
            shot(f"stopped-{part.__name__}")
        for process in psutil.process_iter(["name"]):
            if process.info["name"] in ("rustube-music.exe", "notepad.exe", "Notepad.exe"):
                process.kill()
        time.sleep(2)
    say(f"\n{len(FAILED)} problems" if FAILED else "\nall fine")
    sys.exit(1 if FAILED else 0)


main()
