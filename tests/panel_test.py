"""The settings window (src/panel/panel.html) in Chromium.

    python tests/panel_test.py [folder for screenshots]
"""
import json, pathlib, re, sys
from playwright.sync_api import sync_playwright
ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
HTML = (ROOT / 'src/panel/panel.html').read_text(encoding='utf8').replace('__START__', 'equaliser')
rust = (ROOT / 'src/settings.rs').read_text(encoding='utf8')
PRESETS = [{'name': 'Flat', 'gains': [0] * 10, 'own': False}] + [
    {'name': n, 'gains': [float(x) for x in g.split(',')], 'own': False} for n, g in re.findall(r'\(\s*"([\w ]+)",\s*\[([-\d., \n]+?),?\s*\]', rust)]
QR = 'M0 0h1v1h-1zM5 5h9v9h-9zM20 3h2v9h-2z'

HOSTS = [{'id': '', 'network': None, 'address': 'rustube.local', 'now': True},
         {'id': '192.168.1.5', 'network': 'Ethernet', 'address': '192.168.1.5:47810', 'now': False}]


def state(**change):
    s = {
        'equaliser': {'on': True, 'gains': PRESETS[1]['gains'], 'presets': PRESETS, 'failed': False},
        'phone': {'on': True, 'qr': QR, 'size': 29, 'link': 'http://rustube.local/#k', 'seen': True, 'hosts': HOSTS},
        'discord': {'on': False, 'id': '', 'text': '', 'kind': ''},
        'updates': {'version': '0.0.0', 'on': True, 'text': 'You have the newest version.', 'kind': 'good', 'ready': False, 'busy': False, 'missing': []},
    }
    for part, values in change.items():
        s[part].update(values)
    return s


def main():
    done = 0

    def check(name, ok, detail=''):
        nonlocal done
        assert ok, f'FAILED: {name} {detail}'
        done += 1
        print('ok -', name)

    assert len(PRESETS) == 7, PRESETS
    with sync_playwright() as p:
        page = p.chromium.launch().new_page(viewport={'width': 800, 'height': 600})
        errors = []
        page.on('pageerror', lambda e: errors.append(str(e)))
        page.add_init_script('window.sent = []; window.ipc = { postMessage: (m) => sent.push(JSON.parse(m)) };')
        page.route('**/*', lambda r: r.fulfill(body=HTML, content_type='text/html'))
        page.goto('http://panel.test/')
        show = lambda **change: page.evaluate(f'show({json.dumps(state(**change))})')
        sent = lambda kind: [{k: v for k, v in m.items() if k != 'type'} for m in page.evaluate('sent') if m['type'] == kind]
        shot = lambda name: OUT and page.screenshot(path=OUT / f'panel-{name}.png')
        pressed = lambda: page.locator('#presets [aria-pressed=true]').all_text_contents()
        show()
        check('the preset in use is marked', pressed() == ['Bass'] and page.is_hidden('#keep'), pressed())
        page.get_by_role('button', name='Voice').click()
        check('a preset is sent at once', sent('equaliser')[-1] == {'on': True, 'gains': [-3, -2, -1, 1, 3, 4, 4, 2, 0, -1]} and pressed() == ['Voice'])
        page.evaluate("const b = document.getElementById('band-9'); b.value = 6; b.oninput(); 0")
        check('own settings can be named', pressed() == [] and page.is_visible('#keep'))
        page.fill('#keep-name', 'سماعات')
        page.keyboard.press('Enter')
        check('and saved', sent('preset-save') == [{'name': 'سماعات'}])
        mine = [-3, -2, -1, 1, 3, 4, 4, 2, 0, 6]
        own = PRESETS + [{'name': 'سماعات', 'gains': mine, 'own': True}]
        show(equaliser={'gains': mine, 'presets': own})
        shot('equaliser')
        check('a saved one is marked too', pressed() == ['سماعات'] and page.is_hidden('#keep'))
        page.get_by_role('button', name='Delete سماعات').click()
        check('and can be deleted', sent('preset-delete') == [{'name': 'سماعات'}])

        box = page.locator('#band-4').bounding_box()
        page.mouse.move(box['x'] + 12, box['y'] + 60), page.mouse.down()
        held = page.evaluate("document.getElementById('band-4').value")
        show(equaliser={'gains': [0] * 10})
        check('a slider that is held stays put', page.evaluate("document.getElementById('band-4').value") == held != '0', held)
        page.mouse.up()
        show(equaliser={'gains': PRESETS[2]['gains'], 'on': True})
        check('a change from a phone shows', pressed() == ['Deep bass'])

        page.click('[data-page=phone]')
        shown = lambda: page.evaluate("document.getElementById('host').selectedOptions[0].textContent")
        check('the name is offered first', shown() == 'rustube.local', shown())
        shot('phone')
        page.select_option('#host', '192.168.1.5')
        check('a number can be chosen instead', sent('phone-address') == [{'ip': '192.168.1.5'}])
        show(phone={'hosts': [{**h, 'now': not h['now']} for h in HOSTS]})
        check('and stays chosen', shown() == '192.168.1.5:47810 (Ethernet)', shown())
        page.select_option('#host', '')
        check('and the name again', sent('phone-address')[-1] == {'ip': ''})
        page.click('#phone-copy')
        check('the link can be copied', page.text_content('#phone-copy') == 'Copied')

        page.click('[data-page=updates]')
        show(updates={'missing': ['The queue on your phone']})
        shot('updates')
        check('updates need no address', page.is_checked('#auto-update') and page.locator('#updates input').count() == 1 and page.is_enabled('#check'))
        page.click('#auto-update')
        check('and can be turned off', sent('auto-update') == [{'on': False}])
        page.click('#releases')
        check('the releases open in the browser', sent('open-releases') == [{}])
        check('missing parts are named', page.text_content('#missing-parts li') == 'The queue on your phone')
        page.click('[data-page=about]')
        check('the version is on the about page', page.text_content('#about-version') == '0.0.0')
        check('and who made it', page.locator('.people li span:first-child').all_text_contents() == ['Faisal Al-Mutairi', 'Claude', 'Gemini'])
        page.click('#author-site')
        check('the profile opens in the browser', sent('open-author-site') == [{}])
        shot('about')
        wide = page.evaluate("[...document.querySelectorAll('main *')].filter((e) => e.scrollWidth > e.clientWidth + 2 && e.clientWidth && getComputedStyle(e).display !== 'inline').map((e) => e.id || e.className || e.localName)")
        check('nothing is cut off', wide == [], wide)
        check('no script errors', errors == [], errors)
    print(f'{done} checks passed')


main()
