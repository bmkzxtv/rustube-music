"""The side panel (src/panel/panel.html) in Chromium.

    python tests/panel_test.py [folder for screenshots]
"""
import base64, json, pathlib, re, struct, sys
from playwright.sync_api import sync_playwright
ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
FONT = ''.join(f"@font-face{{font-family:Rubik;font-weight:300 900;src:url(data:font/woff2;base64,{base64.b64encode((ROOT / f'assets/rubik/rubik-{n}-wght-normal.woff2').read_bytes()).decode()});unicode-range:{r}}}" for n, r in [('latin', 'U+20-7E,U+A0-FF,U+2013-2026'), ('arabic', 'U+600-6FF')])
HTML = (ROOT / 'src/panel/panel.html').read_text(encoding='utf8').replace('__START__', 'controls').replace('/*__FONT__*/', FONT)
rust = (ROOT / 'src/settings.rs').read_text(encoding='utf8')
PRESETS = [{'name': 'Flat', 'gains': [0] * 10, 'own': False}] + [
    {'name': n, 'gains': [float(x) for x in g.split(',')], 'own': False} for n, g in re.findall(r'\(\s*"([\w ]+)",\s*\[([-\d., \n]+?),?\s*\]', rust)]
QR = 'M0 0h1v1h-1zM5 5h9v9h-9zM20 3h2v9h-2z'

HOSTS = [{'id': '', 'network': None, 'address': 'rustube.local', 'now': True},
         {'id': '192.168.1.5', 'network': 'Ethernet', 'address': '192.168.1.5:47810', 'now': False}]


def picture():
    """A small BMP like the one the app makes."""
    w, h = 64, 40
    rows = b''.join(bytes((90 + y * 2, 40 + x // 2, 20 + x * 2)) for y in range(h) for x in range(w))
    head = b'BM' + struct.pack('<IIIIII', 54 + len(rows), 0, 54, 40, w, h) + struct.pack('<HH', 1, 24) + bytes(24)
    return 'data:image/bmp;base64,' + base64.b64encode(head + rows).decode()


def state(**change):
    s = {
        'sleep': {'choice': 'off', 'until': None},
        'switches': {'close-to-tray': True, 'shortcuts': False, 'start': True},
        'equaliser': {'on': True, 'gains': PRESETS[1]['gains'], 'presets': PRESETS, 'failed': False, 'name': 'Bass'},
        'phone': {'on': True, 'qr': QR, 'size': 29, 'link': 'http://rustube.local/#k', 'seen': True, 'hosts': HOSTS},
        'discord': {'on': False, 'id': '', 'short': 'Off', 'text': '', 'kind': '', 'built_in': False},
        'look': {'look': 'black', 'blur': 'full', 'mini': 'strip', 'arabic': False},
        'updates': {'version': '0.9.2', 'on': True, 'text': 'You have the newest version.', 'kind': 'good', 'ready': False, 'busy': False, 'missing': []},
        'signin': False,
    }
    for part, values in change.items():
        s[part].update(values)
    return s


def frame(**change):
    f = {'frameless': True, 'maximized': False, 'look': 'black', 'scale': 1, 'accent': '#ffc65c', 'tint': '#1c2c5e', 'picture': None, 'beside': 0}
    return {**f, **change}


FLOATING = frame(look='floating', picture=picture(), beside=904)


def main():
    done = 0

    def check(name, ok, detail=''):
        nonlocal done
        assert ok, f'FAILED: {name} {detail}'
        done += 1
        print('ok -', name)

    assert len(PRESETS) == 7, PRESETS
    with sync_playwright() as p:
        page = p.chromium.launch().new_page(viewport={'width': 376, 'height': 780})
        errors = []
        page.on('pageerror', lambda e: errors.append(str(e)))
        page.add_init_script('window.sent = []; window.ipc = { postMessage: (m) => sent.push(JSON.parse(m)) };')
        page.route('http://panel.test/', lambda r: r.fulfill(body=HTML, content_type='text/html'))
        page.goto('http://panel.test/')
        show = lambda **change: page.evaluate(f'panel.show({json.dumps(state(**change))})')
        look = lambda f: page.evaluate(f'panel.frame({json.dumps(f)})')
        sent = lambda kind: [{k: v for k, v in m.items() if k != 'type'} for m in page.evaluate('sent') if m['type'] == kind]
        pressed = lambda box: page.locator(f'{box} [aria-pressed=true]').all_text_contents()
        note = lambda tile: page.locator(f'{tile} span span').text_content()
        go = lambda name: (page.click('#back') if page.is_visible('#back') else None, page.click(f'[data-go={name}]'), page.wait_for_timeout(300))
        wide = []

        def shot(name):
            page.wait_for_timeout(300)
            wide.extend(f'{name}: {w}' for w in page.evaluate("[...document.querySelectorAll('main *, header *')].filter((e) => e.clientWidth && e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline' && !e.matches('svg, svg *')).map((e) => (e.id || e.className || e.localName) + ' ' + e.textContent.slice(0, 20))"))
            if page.evaluate("document.querySelector('main').scrollWidth > document.querySelector('main').clientWidth"):
                wide.append(f'{name}: main')
            if OUT:
                page.screenshot(path=OUT / f'panel-{name}.png')

        page.click('#discord-tile'), page.evaluate("document.querySelector('[data-look=black]').click(); 0")
        check('a click before the app has said anything does nothing', errors == [] and sent('look') == [])
        look(frame()), show()
        shot('controls')
        page.click('#sleep-tile')
        shot('sleep')
        page.click('#sleep-tile')
        check('it starts with the controls', page.text_content('#title') == 'Controls' and page.is_hidden('#back'))
        check('the switches show how they stand', note('[data-switch=close-to-tray]') == 'When closed' and note('[data-switch=shortcuts]') == 'Off' and note('[data-switch=start]') == 'On')
        page.click('[data-switch=shortcuts]'), page.click('[data-switch=start]')
        check('and are sent', sent('set') == [{'switch': 'shortcuts', 'on': True}, {'switch': 'start', 'on': False}], sent('set'))
        check('the sleep times are out of the way', page.is_hidden('#sleep') and note('#sleep-tile') == 'Off')
        page.click('#sleep-tile'), page.get_by_role('button', name='2 hours').click()
        check('and go again once one is chosen', page.is_hidden('#sleep'))
        page.click('#sleep-tile'), page.get_by_role('button', name='At the end of this song').click()
        check('the sleep timer has all six choices', sent('sleep') == [{'choice': '120'}, {'choice': 'end'}] and page.locator('#sleep button').count() == 6)
        show(sleep={'choice': '30', 'until': '23:45'})
        check('and says when it ends', pressed('#sleep') == ['30'] and note('#sleep-tile') == 'Until 23:45' and page.get_attribute('#sleep-tile', 'aria-pressed') == 'true')
        for name in ['mini', 'reload', 'quit']:
            page.click(f'#{name}')
        check('mini player, reload and quit', [len(sent(k)) for k in ['mini', 'reload', 'quit']] == [1, 1, 1])
        page.locator('#quick').get_by_role('button', name='Voice').click()
        check('a preset from the front', sent('equaliser')[-1] == {'on': True, 'gains': [-3, -2, -1, 1, 3, 4, 4, 2, 0, -1]} and page.text_content('#eq-name') == 'Voice')
        show(equaliser={'gains': PRESETS[2]['gains']})
        check('the one in use is always there', pressed('#quick') == ['Deep bass'] and page.locator('#quick button').count() == 4)

        page.click('#discord-tile')
        check('without an ID, Discord asks for one', page.text_content('#title') == 'Discord' and page.is_visible('#discord-help') and sent('discord') == [])
        page.fill('#discord-id', '123456789012345678')
        page.click('#discord-save')
        check('and it can be saved', sent('discord') == [{'on': False, 'id': '123456789012345678'}])
        shot('discord')
        page.keyboard.press('Escape')
        check('Escape goes back first', page.text_content('#title') == 'Controls' and sent('close') == [])
        show(discord={'built_in': True})
        page.click('#discord-tile')
        check('with one built in, one tap is enough', sent('discord')[-1] == {'on': True, 'id': ''} and page.text_content('#title') == 'Controls')
        show(discord={'built_in': True, 'on': True, 'short': 'Connected', 'kind': 'good', 'text': 'Connected.'})
        check('and the tile says how it goes', note('#discord-tile') == 'Connected' and page.get_attribute('#discord-tile', 'aria-pressed') == 'true')
        show(discord={'on': True, 'id': '123456789012345678', 'short': 'Connected', 'kind': 'good', 'text': 'Connected.'})
        page.click('#controls [data-go=discord]')
        check('a working ID can still be changed', page.text_content('#title') == 'Discord' and page.input_value('#discord-id') == '123456789012345678')
        page.click('#back')
        show(discord={'built_in': True, 'on': True, 'short': 'Refused', 'kind': 'bad', 'text': 'Discord refused the ID: no'})
        page.click('#discord-tile')
        check('a problem opens its page', page.text_content('#discord-status') == 'Discord refused the ID: no' and page.is_hidden('#discord-help'))
        show()

        go('equaliser')
        check('all presets are there', page.locator('#presets .chip').all_text_contents() == [x['name'] for x in PRESETS] and pressed('#presets') == ['Bass'])
        page.evaluate("const b = document.getElementById('band-9'); b.value = 6; b.oninput(); 0")
        check('own settings can be named', pressed('#presets') == [] and page.is_visible('#keep'))
        page.fill('#keep-name', 'سماعات')
        page.keyboard.press('Enter')
        check('and saved', sent('preset-save') == [{'name': 'سماعات'}])
        mine = [6, 5, 4, 2, 0, 0, 0, 0, 0, 6]
        show(equaliser={'gains': mine, 'presets': PRESETS + [{'name': 'سماعات', 'gains': mine, 'own': True}]})
        shot('equaliser')
        check('a saved one is marked too', pressed('#presets') == ['سماعات'] and page.is_hidden('#keep'))
        page.get_by_role('button', name='Delete سماعات').click()
        check('and can be deleted', sent('preset-delete') == [{'name': 'سماعات'}])
        box = page.locator('#band-4').bounding_box()
        page.mouse.move(box['x'] + 12, box['y'] + 50), page.mouse.down()
        held = page.evaluate("document.getElementById('band-4').value")
        show(equaliser={'gains': [0] * 10})
        check('a slider that is held stays put', page.evaluate("document.getElementById('band-4').value") == held != '0', held)
        page.mouse.up()
        show(equaliser={'gains': PRESETS[2]['gains'], 'on': True})
        check('a change from a phone shows', pressed('#presets') == ['Deep bass'])
        page.click('#eq-on')
        check('it can be turned off', sent('equaliser')[-1]['on'] is False and pressed('#presets') == [])
        show(equaliser={'failed': True})
        check('a failure is told', 'could not connect' in page.text_content('#eq-status'))
        show()

        go('phone')
        check('the code is not shown by itself', page.is_hidden('#qr') and page.text_content('#phone-seen') == 'A phone is connected.')
        shot('phone')
        page.click('#reveal')
        shown = lambda: page.evaluate("document.getElementById('host').selectedOptions[0].textContent")
        check('it appears on request, the name first', page.is_visible('#qr') and shown() == 'rustube.local', shown())
        shot('phone-code')
        page.select_option('#host', '192.168.1.5')
        check('a number can be chosen instead', sent('phone-address') == [{'ip': '192.168.1.5'}])
        show(phone={'hosts': [{**h, 'now': not h['now']} for h in HOSTS]})
        check('and stays chosen', shown() == '192.168.1.5:47810 (Ethernet)' and page.is_visible('#qr'), shown())
        page.select_option('#host', '')
        check('and the name again', sent('phone-address')[-1] == {'ip': ''})
        page.click('#phone-copy')
        check('the link can be copied', page.text_content('#phone-copy') == 'Copied')
        page.click('#phone-reset')
        check('and a new code be made', sent('phone-reset') == [{}])
        page.click('#back'), page.click('[data-go=phone]')
        check('leaving hides the code again', page.is_hidden('#qr'))
        page.click('#reveal')
        page.evaluate("panel.go('controls')"), page.evaluate("panel.go('phone')")
        check('closing the panel does too', page.is_hidden('#qr'))
        show(phone={'on': False, 'qr': None, 'seen': False})
        check('off is off', page.is_hidden('#pair') and page.text_content('#phone-short') == 'Off')
        show(phone={'qr': None, 'error': 'This PC is not connected to a home network, so a phone cannot reach it.'})
        check('and a problem is told', 'not connected' in page.text_content('#phone-error') and page.is_hidden('#pair'))
        show()

        go('appearance')
        check('there are two looks', pressed('#looks') == ['Black frame'] and page.is_hidden('#blur-part'))
        page.click('[data-look=floating]')
        check('Floating can be chosen', sent('look') == [{'look': 'floating', 'blur': 'full'}])
        show(look={'look': 'floating'}), look(FLOATING)
        check('and then its blur', page.is_visible('#blur-part') and pressed('#blur') == ['Full'])
        shot('appearance')
        page.get_by_role('button', name='Reduced').click()
        check('which is sent with it', sent('look')[-1] == {'look': 'floating', 'blur': 'reduced'})
        check('the mini player is a strip', pressed('#minis') == ['Strip'] and 'beside it' in page.text_content('#mini-note'))
        page.click('[data-mini=square]')
        check('or a square', sent('mini-shape') == [{'shape': 'square'}])
        show(look={'look': 'floating', 'mini': 'square'})
        check('as the app then says', pressed('#minis') == ['Square'] and 'Only the cover' in page.text_content('#mini-note'))
        page.evaluate("document.querySelector('main').scrollTop = 9999; 0")
        page.click('text=Song names in Arabic')
        check('songs can have their Arabic names', sent('arabic-names') == [{'on': True}])
        show(look={'look': 'floating', 'mini': 'square', 'arabic': True})
        check('as the app then knows', page.is_checked('#arabic'))
        shot('mini-shape')
        page.click('#back')
        shot('floating')
        look(frame()), show()

        go('updates')
        show(updates={'missing': ['The queue on your phone'], 'ready': True, 'text': 'Version 0.9.2 is ready. It installs when you quit.'})
        shot('updates')
        check('updates need no address', page.is_checked('#auto-update') and page.locator('#updates input').count() == 1 and page.is_enabled('#check'))
        page.click('#auto-update'), page.click('#check'), page.click('#install')
        check('and can be turned off, looked for and installed', sent('auto-update') == [{'on': False}] and len(sent('update-check')) == len(sent('update-install')) == 1)
        page.click('#releases')
        check('the releases open in the browser', sent('open-releases') == [{}])
        check('missing parts are named', page.text_content('#missing-parts li') == 'The queue on your phone')
        check('the front mentions an update', note('#updates-tile') == 'Ready to install')
        go('about')
        check('the version is on the about page', page.text_content('#about-version') == '0.9.2')
        check('and who made it', page.locator('.people li span:first-child').all_text_contents() == ['Faisal Al-Mutairi', 'Claude', 'Gemini'])
        page.click('#author-site')
        check('the profile opens in the browser', sent('open-author-site') == [{}])
        shot('about')
        page.click('#back')

        for name in ['minimize', 'maximize', 'shut']:
            page.click(f'#{name}')
        check("the window's buttons work", sent('window') == [{'act': 'minimize'}, {'act': 'maximize'}, {'act': 'close'}], sent('window'))
        page.mouse.dblclick(120, 32)
        check('a double-click maximises', sent('window')[-1] == {'act': 'maximize'} and sent('drag') == [])
        page.mouse.move(120, 32), page.mouse.down(), page.mouse.move(140, 40), page.mouse.up()
        check('its upper end drags the window', len(sent('drag')) == 1)
        page.mouse.click(120, 32, button='right')
        check("a right-click opens the window's menu", sent('window')[-1] == {'act': 'menu'})
        page.mouse.move(100, 2), page.mouse.down(), page.mouse.up()
        check('the upper edge resizes it', sent('window')[-1] == {'act': 'size-top'})
        look(frame(maximized=True))
        check('not when it is maximised', page.is_hidden('#edge') and page.get_attribute('#maximize', 'title') == 'Restore')
        check('it needs no way out of its own beside the player', page.is_hidden('#close'))
        look(frame(covers=True))
        overlap = page.evaluate("(() => { const at = (s) => document.querySelector(s).getBoundingClientRect(); return at('#title').right > at('#close').left || at('#close').right > at('#window').left; })()")
        check('over the player it has one, and it is no second X', page.is_visible('#close') and not overlap and page.get_attribute('#close path', 'd').count('l6 6-6 6') == 2)
        shot('covers')
        page.click('#close')
        check('which closes only the panel', sent('close') == [{}] and sent('window')[-1] != {'act': 'close'})
        page.evaluate('sent.splice(sent.findIndex((m) => m.type === "close"), 1); 0')
        look(frame(frameless=False))
        count = len(sent('window'))
        page.mouse.dblclick(120, 32)
        check('with a normal title bar they are gone', page.is_hidden('#window') and page.is_visible('#close') and len(sent('window')) == count)
        page.click('#close')
        check('and the panel has its own way out', sent('close') == [{}])
        page.keyboard.press('Control+KeyM')
        check('Ctrl+M works here too', len(sent('mini')) == 2)
        page.set_viewport_size({'width': 376, 'height': 480})
        check('a low window scrolls', page.evaluate("(() => { const m = document.querySelector('main'); return m.scrollHeight > m.clientHeight && getComputedStyle(document.body).overflow === 'hidden'; })()"))
        check('nothing is cut off', wide == [], wide)
        page.wait_for_timeout(500)
        check('nothing keeps moving', page.evaluate("document.getAnimations().filter((a) => a.playState === 'running').length") == 0)
        check('no script errors', errors == [], errors)
    print(f'{done} checks passed')


main()
