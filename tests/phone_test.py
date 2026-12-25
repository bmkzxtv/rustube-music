"""The phone page (src/remote/phone.*) against a stand-in PC, at real screen sizes.

    python tests/phone_test.py [folder for screenshots]

The main thing it guards: nothing may be wider than the screen, however long a
title is, and the player must fit without scrolling.
"""
import json, pathlib, sys
from playwright.sync_api import sync_playwright
ROOT = pathlib.Path(__file__).resolve().parent.parent
D = ROOT / 'src/remote'
OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
LONG="خليجي استكنان | ابيك تفضها سيره ، ابقتل كل شي فيني - تعديل مميز طويل جدا للاختبار"
T=["Ma Tara Lak",LONG,"WAH'Y GALBY واه ياقلبي - a rather long title that keeps going on and on","جميلة","Verylongwordwithoutanyspaceatallthatcannotbebrokenbynormalrules","Meta Meta","أهلا"]
A=["Ayed","راشد الماجد","Husain Al Jassmi & Somebody Else With A Long Name","شملان العميري"]
def art(i,w=1,h=1): return f"https://i.ytimg.com/{w}x{h}/{i}.svg"
def svg(u):
    w,h=u.split('/')[3].split('x'); i=int(u.split('/')[4].split('.')[0]); W,H=int(w)*160,int(h)*160
    hue=(i*47)%360
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}"><defs><linearGradient id="g" x2="1" y2="1"><stop stop-color="hsl({hue} 45% 42%)"/><stop offset="1" stop-color="hsl({(hue+50)%360} 50% 22%)"/></linearGradient></defs><rect width="{W}" height="{H}" fill="url(#g)"/><circle cx="{W/2}" cy="{H/2}" r="{H*.3}" fill="hsl({(hue+30)%360} 60% 65% / .55)"/></svg>'
M=[{"icon":"radio","label":"Start radio","play":{"v":"abcdefghijk","p":"RDAMVMabcdefghijk","x":"","s":""}},{"icon":"next","label":"Play next","queue":{"v":"abcdefghijk","p":"","next":True}},{"icon":"last","label":"Add to queue","queue":{"v":"abcdefghijk","p":"","next":False}},{"icon":"artist","label":"Go to artist","open":{"id":"UC1","params":""}}]
def song(i,**k): return {"title":T[i%len(T)],"sub":["Song • حسين الجسمي • 293M plays",A[i%4],A[i%4]+" • 12M plays"][i%3],"art":art(i),"shape":"square","number":"","length":"3:41","explicit":i%5==2,"play":{"v":f"song{i:07d}","p":"PL1","x":"","s":""},"menu":M,**k}
def card(i,shape="square",**k):
    a=art(i,16,9) if shape=="wide" else art(i)
    main={"play":{"v":f"vid{i:08d}","p":"","x":"","s":""}} if shape=="wide" else {"open":{"id":("UC" if shape=="round" else "VLPL")+str(i),"params":""}}
    return {"title":T[(i+1)%len(T)],"sub":"Playlist • "+A[i%4],"art":a,"shape":shape,"explicit":False,**main,"menu":M,**k}
tile=lambda i:{"title":["Chill","Commute","رومانسي","Energy boosters","Feel good","Party","Workout","Sleep"][i%8],"shape":"tile","color":["#ff8a3d","#4caf90","#a066d3","#e05577"][i%4],"open":{"id":"FEmusic_moods","params":""}}
E0={"header":None,"chips":[],"sections":[],"next":"","note":""}
def ask(q):
    k=q["kind"]
    if k=="page" and q["id"]=="FEmusic_home": return {**E0,"chips":[{"label":l,"on":i==0 and bool(q.get("params")),"open":{"id":"FEmusic_home","params":"x"}} for i,l in enumerate(["Energize","Workout","Relax","Focus","Commute","Romance","Sad"])],"sections":[
        {"kind":"columns","title":"Quick picks","over":"START RADIO FROM A SONG","items":[song(i) for i in range(12)],"open":{"id":"FEmusic_listen","params":""}},
        {"kind":"cards","title":"Listen again","over":"","items":[card(i,"round" if i==2 else "square") for i in range(9)]},
        {"kind":"cards","title":"Music videos for you","over":"","items":[card(20+i,"wide") for i in range(5)]}],"next":"tok1"}
    if k=="page" and q["id"]=="FEmusic_explore": return {**E0,"sections":[{"kind":"tiles","title":"","items":[tile(i) for i in range(3)]},{"kind":"cards","title":"New albums & singles","over":"","items":[card(40+i) for i in range(6)],"open":{"id":"x","params":""}},{"kind":"tilerow","title":"Moods & genres","over":"","items":[tile(i) for i in range(20)]},{"kind":"columns","title":"Trending","over":"","items":[song(60+i,number=str(i+1)) for i in range(8)]}]}
    if k=="page" and q["id"]=="FEmusic_library_landing": return {**E0,"chips":[{"label":l,"on":False,"open":{"id":"FEmusic_liked","params":""}} for l in ["Playlists","Songs","Albums","Artists"]],"sections":[{"kind":"grid","title":"","items":[card(80+i,"round" if i%5==4 else "square") for i in range(14)]}]}
    if k=="page" and q["id"].startswith("UC"): return {**E0,"header":{"title":"حسين الجسمي","by":"","sub":"","more":"5.2M monthly audience","art":art(7),"round":True,"actions":[{"icon":"shuffle","label":"Shuffle","play":{"v":"","p":"RD1","x":"","s":""}},{"icon":"radio","label":"Radio","play":{"v":"","p":"RD2","x":"","s":""}}]},"sections":[{"kind":"list","title":"Top songs","items":[song(i) for i in range(5)],"open":{"id":"VL1","params":""}},{"kind":"cards","title":"Albums","over":"","items":[card(i) for i in range(6)]},{"kind":"text","title":"About","text":"A singer.\n"+LONG*3}]}
    if k=="page": return {**E0,"header":{"title":LONG,"by":"F","byOpen":{"id":"UC2","params":""},"sub":"Playlist • Private • 2026","more":"126 songs • 8+ hours","art":art(5),"round":False,"actions":[]},"sections":[{"kind":"list","title":"","items":[song(i,art="" if q["id"].startswith("MPRE") else art(i),number=str(i+1)) for i in range(40)]}],"next":"tok2"}
    if k=="more": return {"sections":[{"kind":"cards","title":"More from the end","over":"","items":[card(100+i) for i in range(5)]}],"items":[],"next":""} if q["token"]=="tok1" else {"sections":[],"items":[song(200+i) for i in range(10)],"next":""}
    if k=="search": return {**E0,"chips":[{"label":l,"on":False,"open":{"q":q["q"],"params":"p"}} for l in ["Songs","Videos","Albums","Artists"]],"sections":[{"kind":"top","title":"Top result","items":[{**card(7,"round"),"title":"حسين الجسمي","sub":"Artist • 5M"},song(1),song(2)],"actions":[{"label":"Shuffle","play":{"v":"","p":"RD","x":"","s":""}},{"label":"Radio","play":{"v":"","p":"RD","x":"","s":""}}]},{"kind":"list","title":"","items":[song(i) for i in range(10)]}]}
    if k=="suggest": return {"words":["husain al jassmi","حسين الجسمي "+LONG,"husain"],"items":[song(3)]}
    if k=="related": return {**E0,"sections":[{"kind":"columns","title":"You might also like","over":"","items":[song(i) for i in range(8)]},{"kind":"cards","title":"Similar artists","over":"","items":[card(i,"round") for i in range(5)]}]}
    if k=="lyrics": return {"state":"synced","lines":[[i*4,["هذا سطر للتجربة","وهذا سطر آخر أطول قليلا","","سطر ثالث للاختبار فقط","A line in English that is quite a bit longer than the others"][i%5]] for i in range(40)]}
class PC:
    def __init__(s,shape=(1,1),title=LONG): s.v=1; s.extras={'sleep':{'choice':'off','until':None},'equaliser':{'on':False,'name':'Flat','presets':['Flat','Bass','Deep bass','Voice','Bright','Car','Night','سماعات']},'timing':0}; s.signin=False; s.dead=0; s.taps=[]; s.did=[]; s.asked=[]; s.shape=shape; s.player={"playing":True,"title":title,"artist":A[1],"album":"","art":art(3,*shape),"id":"song0000001","duration":233,"live":False,"position":61,"volume":80,"like":"none","repeat":"all"}
    def state(s): return {"version":s.v,"player":s.player,"lists":{"queue":[{"title":T[i%len(T)],"artist":A[i%4],"art":art(i),"length":"4:05","now":i==3} for i in range(30)]},"extras":s.extras}
    def route(s,r):
        u=r.request.url
        if '/api/' in u and s.dead: s.dead-=1; return
        if '/api/state' in u:
            if u.endswith(f'v={s.v}'): return
            r.fulfill(json=s.state())
        elif '/api/do' in u:
            tap=json.loads(r.request.post_data); n=tap.pop('n'); s.taps.append(n); s.did.append(tap); r.fulfill(body='{}')
        elif '/api/ask' in u:
            q=json.loads(r.request.post_data); s.asked.append(q); a=ask(q); r.fulfill(status=409) if s.signin else r.fulfill(json=a) if a is not None else r.fulfill(status=504)
        elif 'ytimg' in u: r.fulfill(body=svg(u),content_type='image/svg+xml')
        elif u.endswith('.css'): r.fulfill(path=D/'phone.css',content_type='text/css')
        elif u.endswith('.js'): r.fulfill(path=D/'phone.js',content_type='text/javascript')
        elif u.endswith('.png'): r.fulfill(path=ROOT / 'assets/icon.png')
        else: r.fulfill(path=D/'phone.html',content_type='text/html',headers={"Content-Security-Policy":"default-src 'none'; img-src 'self' https:; style-src 'self'; script-src 'self'; connect-src 'self'"})
WIDE="""() => { const w = document.documentElement.clientWidth, bad = [];
  const slides = '.slide,.columns,.tilerow,.chips,#glow';
  for (const e of document.querySelectorAll('body *')) { if (e.closest(slides) && !e.matches('.slide,.columns,.tilerow,.chips')) continue; if (e.closest('#toast') || e.localName === 'bdi' || e.matches('#title span, #artist span, #mini-title span, #mini-artist span')) continue; // cut off with … by their own box
   
    const b = e.getBoundingClientRect(); if (b.width && (b.right > w + 1 || b.left < -1)) bad.push(e.tagName + '#' + e.id + '.' + e.className + ' ' + Math.round(b.left) + '..' + Math.round(b.right)); }
  return { screen: innerWidth, wanted: w, page: document.documentElement.scrollWidth, scale: visualViewport.scale, bad: bad.slice(0, 5) }; }"""
SIZES={"iPhone 15":(393,659),"iPhone 15 app":(393,852),"small":(320,568),"Android":(412,915),"Pro Max":(430,740),"landscape":(844,390)}

fails=0
with sync_playwright() as p:
    b=p.chromium.launch()
    for name,(w,h) in SIZES.items():
        for shape in ((1,1),(16,9)):
            pc=PC(shape); c=b.new_context(viewport={"width":w,"height":h},device_scale_factor=2,is_mobile=True,has_touch=True); pg=c.new_page(); errs=[]
            pg.on('pageerror',lambda e:errs.append(str(e))); pg.on('console',lambda m:errs.append(m.text) if m.type=='error' else None)
            pg.route('**/*',pc.route); pg.goto('http://192.168.1.5:47810/#k'); pg.wait_for_timeout(500)
            tag=f"{name.replace(' ','')}-{shape[0]}"
            def snap(what):
                global fails
                pg.locator('.view[inert]:not([hidden])').wait_for(state='detached') # the old page has slid out
                r=pg.evaluate(WIDE)
                if r['bad'] or r['screen']!=w or r['page']>w or r['scale']!=1: fails+=1; print('WIDE',tag,what,r)
                if OUT and (shape==(1,1) or what=='player'): pg.screenshot(path=OUT/f"{tag}-{what}.png")
            snap('home'); 
            if shape==(1,1):
                pg.tap('[data-root=explore]'); pg.wait_for_timeout(300); snap('explore')
                pg.tap('[data-root=library]'); pg.wait_for_timeout(300); snap('library')
                pg.locator('.view:not([hidden]):not([inert]) .card').nth(0).tap(); pg.wait_for_timeout(300); snap('playlist')
                pg.go_back(); pg.wait_for_timeout(200)
                pg.locator('.view:not([hidden]):not([inert]) .card').nth(4).tap(); pg.wait_for_timeout(300); snap('artist')
                pg.locator('.view:not([hidden]):not([inert]) .dots').nth(0).tap(); pg.wait_for_timeout(300); snap('menu'); pg.go_back(); pg.wait_for_timeout(200)
                pg.locator('.view:not([hidden]):not([inert]) [aria-label=Search]').tap(); pg.wait_for_timeout(200); pg.fill('.searchbox input','husa'); pg.wait_for_timeout(450); snap('suggest')
                pg.keyboard.press('Enter'); pg.wait_for_timeout(300); snap('search')
            pg.tap('#mini-open'); pg.wait_for_timeout(500); snap('player')
            box=pg.evaluate("(()=>{const r=(q)=>{const b=document.querySelector(q).getBoundingClientRect();return [Math.round(b.width),Math.round(b.height),Math.round(b.bottom)]};return {cover:r('#cover'),tabs:r('#panel-tabs'),h:innerHeight}})()")
            ratio=box['cover'][0]/box['cover'][1]; ok=abs(ratio-shape[0]/shape[1])<.03 and box['tabs'][2]<=box['h']+1
            if not ok: fails+=1
            print('ok ' if ok else 'BAD',tag,box)
            if shape==(1,1):
                for t in('queue','lyrics','related'): pg.tap(f'[data-panel={t}]'); pg.wait_for_timeout(700); snap(t)
                pg.tap('#player-menu'); pg.wait_for_timeout(300); pg.locator('.do',has_text='Equaliser').tap(); pg.wait_for_timeout(500); snap('sound')
            if errs: fails+=1; print('ERR',tag,errs[:3])
            pg.unroute_all(behavior='ignoreErrors'); c.close()

    # What taps, the back button and swipes do
    def check(name, ok, detail=''):
        global fails
        fails += not ok
        print('ok -' if ok else 'FAILED -', name, '' if ok else detail)
    pc=PC(); c=b.new_context(viewport={"width":393,"height":660},is_mobile=True,has_touch=True); pg=c.new_page(); errors=[]
    pg.on('pageerror',lambda e:errors.append(str(e))); pg.route('**/*',pc.route); pg.goto('http://192.168.1.5:47810/#k'); pg.wait_for_timeout(700)
    here='.view:not([hidden]):not([inert])'
    pg.locator('.columns .go').nth(0).tap(); pg.wait_for_timeout(200)
    check('a tap plays the song and shows it at once',pc.did[-1]=={'do':'play','v':'song0000000','p':'PL1','x':'','s':''} and pg.text_content('#mini-title')=='Ma Tara Lak',pc.did[-1])
    pg.locator('.columns .dots').nth(1).tap(); pg.wait_for_timeout(200); pg.get_by_text('Play next').tap(); pg.wait_for_timeout(400)
    check('the menu adds to the queue and closes',pc.did[-1]['do']=='enqueue' and pc.did[-1]['next'] and pg.is_hidden('#sheet') and pg.text_content('#toast')=='Plays next',pc.did[-1])
    pg.locator('.columns .dots').nth(1).tap(); pg.wait_for_timeout(200); pg.get_by_text('Go to artist').tap(); pg.wait_for_timeout(600)
    check('the menu opens the artist',pg.locator(f'{here} .hero h1').text_content()=='حسين الجسمي')
    pg.tap('#mini-open'); pg.wait_for_timeout(400); pg.go_back(); pg.wait_for_timeout(300)
    check('back closes only the player',pg.is_hidden('#player') and pg.locator(f'{here} .hero').count()==1)
    pg.go_back(); pg.wait_for_timeout(300); check('back again returns to Home',pg.locator(f'{here} .bar h1').text_content()=='Home')
    top=f"document.querySelector('{here}').scrollTop"
    pg.evaluate(top+'=400'); pg.tap('[data-root=library]'); pg.wait_for_timeout(300); pg.tap('[data-root=home]'); pg.wait_for_timeout(300)
    check('a page stays where it was scrolled to',abs(pg.evaluate(top)-400)<3)
    check('a long page goes on by itself',any(q['kind']=='more' for q in pc.asked))
    pg.tap('#mini-open'); pg.wait_for_timeout(400); box=pg.locator('#cover').bounding_box()
    pg.mouse.move(box['x']+200,box['y']+80); pg.mouse.down(); pg.mouse.move(box['x']+60,box['y']+80,steps=5); pg.mouse.up(); pg.wait_for_timeout(100)
    check('a swipe skips',pc.did[-1]=={'do':'next'},pc.did[-1])
    did=len(pc.did); pg.mouse.move(box['x']+100,box['y']+60); pg.mouse.down(); pg.mouse.move(box['x']+104,box['y']+100,steps=4); pg.mouse.up(); pg.wait_for_timeout(100)
    check('a short slip downwards does nothing',len(pc.did)==did and pg.is_visible('#player'),pc.did[did:])
    pg.mouse.move(box['x']+100,box['y']+60); pg.mouse.down(); pg.mouse.move(box['x']+110,box['y']+190,steps=6); pg.mouse.up(); pg.wait_for_timeout(400)
    check('a swipe down closes the player and changes nothing',len(pc.did)==did and pg.is_hidden('#player'),pc.did[did:])
    pg.tap('#mini-open'); pg.wait_for_timeout(400)
    pg.tap('#cover'); pg.wait_for_timeout(100); check('a tap on the cover pauses',pc.did[-1]=={'do':'playing','to':False},pc.did[-1])

    # Extras of the PC
    def push(): pc.v+=1; pg.evaluate("document.dispatchEvent(new Event('visibilitychange'))"); pg.wait_for_timeout(400)
    pg.tap('#player-menu'); pg.wait_for_timeout(300); pg.locator('.do',has_text='Sleep timer').tap(); pg.wait_for_timeout(400)
    check('the timer shows what is set',pg.locator('.do[aria-pressed=true]').all_text_contents()==['Off'])
    pg.get_by_text('30 minutes').tap(); pg.wait_for_timeout(300); check('the sleep timer can be set',pc.did[-1]=={'do':'sleep','to':'30'} and pg.is_visible('#player') and pg.is_hidden('#sheet'),pc.did[-1])
    pc.extras['sleep']={'choice':'30','until':'1:30 AM'}; push()
    check('the player says when it stops',pg.text_content('#where')=='Stops at 1:30 AM',pg.text_content('#where'))
    pg.tap('#player-menu'); pg.wait_for_timeout(300); pg.locator('.do',has_text='Equaliser: off').tap(); pg.wait_for_timeout(400)
    pg.get_by_text('سماعات').tap(); pg.wait_for_timeout(300); check('own presets can be chosen',pc.did[-1]=={'do':'equaliser','to':'سماعات'},pc.did[-1])
    pc.extras['equaliser'].update(on=True,name='Bass'); push(); pg.tap('#player-menu'); pg.wait_for_timeout(300)
    check('the menu names the preset',pg.locator('.do',has_text='Equaliser: Bass').count()==1)
    did=len(pc.did); pg.evaluate("[...document.querySelectorAll('.do')].filter((b) => b.textContent.startsWith('Start radio')).forEach((b) => { b.click(); b.click(); })"); pg.wait_for_timeout(500)
    check('two quick taps count once',len(pc.did)==did+1 and pg.is_visible('#player') and pg.is_hidden('#sheet'),pc.did[did:])
    pc.player['title']='Another'; push(); pg.wait_for_timeout(500); check('with the player open, a new song asks what comes next',[d['do'] for d in pc.did[did:]].count('lists')==1,pc.did[did:])
    pg.go_back(); pg.wait_for_timeout(400); did=len(pc.did); pc.player['title']='And another'; push(); pg.wait_for_timeout(500); check('with the player closed it does not',pc.did[did:]==[],pc.did[did:]); pg.tap('#mini-open'); pg.wait_for_timeout(500)

    pg.tap('[data-panel=lyrics]'); pg.wait_for_timeout(500); pg.locator('.lines button').nth(20).tap(); pg.wait_for_timeout(200)
    check('a line of the lyrics jumps there',pc.did[-1]=={'do':'seek','to':80} and pg.locator('.lines .on').count()==1,pc.did[-1])
    pg.get_by_label('half a second earlier').tap(); pg.get_by_label('half a second earlier').tap(); pg.wait_for_timeout(100)
    check('lyrics can be moved for both screens',pc.did[-1]=={'do':'timing','id':pc.player['id'],'to':1} and pg.locator('.timing span').text_content()=='+1 s',pc.did[-1])
    pg.locator('.lines button').nth(21).tap(); pg.wait_for_timeout(100); check('and lines still jump to the right place',pc.did[-1]=={'do':'seek','to':83},pc.did[-1])
    pc.extras['timing']=-2; push(); check('a change on the PC shows',pg.locator('.timing span').text_content()=='-2 s')
    pg.tap('[data-panel=queue]'); pg.wait_for_timeout(300); pg.locator('#panel .go').nth(5).tap(); pg.wait_for_timeout(100)
    check('the queue plays by number',pc.did[-1]=={'do':'queue','index':5},pc.did[-1])
    # Phone control was turned off and on: two old connections that nobody answers
    pc.dead=2; pc.v+=1; pc.player['title']='After the pause'; pg.evaluate("version = 0; polling.abort()"); pg.wait_for_timeout(9500)
    check('a dead connection is given up soon',pg.text_content('#title')=='After the pause',pg.text_content('#title'))
    was=pg.get_attribute('#cover','class'); did=len(pc.did); pc.dead=1; pg.tap('#play'); pg.wait_for_timeout(3200)
    check('a tap that got lost is sent again',len(pc.did)==did+1 and pc.did[-1]['do']=='playing',pc.did[did:])
    pg.tap('#play'); pg.wait_for_timeout(300); did=len(pc.did); pc.dead=1; pg.tap('#play'); pg.wait_for_timeout(500); pg.tap('#play'); pg.wait_for_timeout(3500)
    check('only the last of two taps counts',len(pc.did)==did+1,pc.did[did:])
    check('every tap has its own number',len(set(pc.taps))==len(pc.taps))
    was=pg.get_attribute('#cover','class'); pg.evaluate("window.fetch2=fetch; window.fetch=(u,o)=>String(u).includes('/api/do')?Promise.reject(new TypeError('gone')):fetch2(u,o); 0"); pg.tap('#play'); pg.wait_for_timeout(1500)
    check('if nothing arrives, the phone says so and shows the truth',pg.text_content('#toast')=='Your PC did not answer' and pg.get_attribute('#cover','class')==was,(pg.text_content('#toast'),was,pg.get_attribute('#cover','class')))
    pg.evaluate("window.fetch=fetch2; 0")

    # Covers follow the finger, and the next song shows before the PC has it
    if pg.is_visible('#panel'): pg.locator('#panel-tabs [aria-selected=true]').tap()
    pc.player.update(title=T[3],artist=A[3],art=art(3),playing=True); push(); pg.wait_for_timeout(700)
    see=lambda: pg.evaluate("[document.querySelector('#title').textContent, document.querySelector('#cover img').src.split('/').pop(), document.querySelector('#beside').hidden]")
    check('the cover shows the song',see()==[T[3],'3.svg',True],see())
    box=pg.locator('#cover').bounding_box(); cx,cy=box['x']+box['width']/2,box['y']+100
    def pull(dx,dy,steps=8,up=True):
        pg.mouse.move(cx,cy); pg.mouse.down()
        for i in range(1,steps+1): pg.mouse.move(cx+dx*i/steps,cy+dy*i/steps); pg.wait_for_timeout(16)
        if up: pg.mouse.up()
    pull(-120,4,up=False); at=pg.evaluate("[document.querySelector('#cover'), document.querySelector('#beside')].map((e) => Math.round(new DOMMatrix(getComputedStyle(e).transform).m41))")
    check('both covers follow the finger',at==[-120,-120+393-48+24] and pg.evaluate("document.querySelector('#beside img').src").endswith('/4.svg'),at)
    pg.wait_for_timeout(120); pg.mouse.move(cx-40,cy); pg.wait_for_timeout(120); did=len(pc.did); pg.mouse.up(); pg.wait_for_timeout(500)
    check('and go back if it was not far enough',see()==[T[3],'3.svg',True] and pc.did[did:]==[],(see(),pc.did[did:]))
    pull(-150,0); pg.wait_for_timeout(60)
    check('a swipe shows the next song at once',see()[:2]==[T[4],'4.svg'] and pc.did[-1]=={'do':'next'},(see(),pc.did[-1]))
    pc.player['volume']=33; push(); check('late news about the old song changes nothing',see()==[T[4],'4.svg',True] and pg.input_value('#volume')=='33',see())
    pg.tap('#next'); pg.wait_for_timeout(80); check('two songs in a row work',see()[:2]==[T[5],'5.svg'],see())
    pc.player.update(title=T[5],artist=A[1],art=art(5)); push(); pg.wait_for_timeout(500); check('then the PC agrees',see()==[T[5],'5.svg',True],see())
    pull(150,0); pg.wait_for_timeout(60); check('a swipe back plays the song before',see()[:2]==[T[4],'4.svg'] and {'do':'queue','index':4} in pc.did[-3:],(see(),pc.did[-3:]))
    pg.wait_for_timeout(4600); check('if the PC never does it, the phone shows the truth',see()==[T[5],'5.svg',True],see())
    did=len(pc.did); pg.tap('#previous'); pg.wait_for_timeout(100); check('the button waits, since it may start the song again',see()[0]==T[5] and pc.did[did]=={'do':'previous'},see())
    pull(0,70,up=False); y=pg.evaluate("Math.round(document.querySelector('#player').getBoundingClientRect().top)"); pg.wait_for_timeout(120); pg.mouse.up(); pg.wait_for_timeout(450)
    check('the player follows a pull and springs back',y==70 and pg.evaluate("document.querySelector('#player').getBoundingClientRect().top")==0,y)
    pull(0,140); pg.wait_for_timeout(90); mid=pg.evaluate("[document.querySelector('#player').hidden, document.querySelector('#player').getBoundingClientRect().top]"); pg.wait_for_timeout(400)
    check('it slides away when it closes',mid[0] is False and mid[1]>140 and pg.is_hidden('#player'),mid)
    pg.tap('#mini-open'); pg.wait_for_timeout(60); pg.evaluate("history.back()"); pg.wait_for_timeout(60); pg.evaluate("document.querySelector('#mini-open').click()"); pg.wait_for_timeout(700)
    check('closing and opening in one go ends open',pg.is_visible('#player') and pg.evaluate("document.querySelector('#player').getBoundingClientRect().top")==0 and not pg.evaluate("document.querySelector('#player').inert"))
    pg.tap('#player-close'); pg.wait_for_timeout(400); pg.tap('[data-root=library]'); pg.wait_for_timeout(400)
    pg.locator(f'{here}:not([inert]) .card').nth(0).tap(); pg.wait_for_timeout(90); two=pg.locator('.view:not([hidden])').count(); pg.wait_for_timeout(450)
    check('a page slides in over the other',two==2 and pg.locator('.view:not([hidden])').count()==1,two)
    pg.evaluate("history.back()"); pg.wait_for_timeout(50); pg.evaluate("history.forward()"); pg.wait_for_timeout(50); pg.evaluate("history.back()"); pg.wait_for_timeout(600)
    check('quick steps back and forth leave one page',pg.locator('.view:not([hidden])').count()==1 and pg.locator(f'{here} .bar h1').text_content()=='Library' and not pg.evaluate("document.querySelector('.view:not([hidden])').inert"))
    pg.emulate_media(reduced_motion='reduce'); pg.tap('#mini-open'); pg.tap('#next'); moving=pg.evaluate("document.getAnimations().filter((a) => a.constructor.name === 'Animation').length"); pg.wait_for_timeout(50)
    check('nothing moves for people who want less motion',moving==0 and see()[2] is True,(moving,see())); pg.tap('#player-close'); pg.wait_for_timeout(50); check('and it still closes',pg.is_hidden('#player')); pg.emulate_media(reduced_motion='no-preference')
    pg.tap('[data-root=home]'); pg.wait_for_timeout(500); pg.tap('#mini-open'); pg.wait_for_timeout(500)

    # The browser's own gesture has already moved the page, the player with it.
    pg.tap('#player-menu'); pg.wait_for_timeout(300); pg.locator('#sheet').get_by_text('Find ').tap(); pg.wait_for_timeout(700); left=pg.is_hidden('#player')
    pg.tap('#mini-open'); pg.wait_for_timeout(600); slid="document.getAnimations().filter((a) => a.constructor.name === 'Animation' && a.playState === 'running').map((a) => a.effect.target.id || a.effect.target.className)"
    moving=pg.evaluate("new Promise((done) => { const own = Object.getOwnPropertyDescriptor(PopStateEvent.prototype, 'hasUAVisualTransition'); Object.defineProperty(PopStateEvent.prototype, 'hasUAVisualTransition', { configurable: true, get: () => true }); addEventListener('popstate', () => setTimeout(() => { Object.defineProperty(PopStateEvent.prototype, 'hasUAVisualTransition', own); done(%s); }), { once: true }); history.go(-2); })"%slid); pg.wait_for_timeout(300)
    check('after a back gesture nothing is animated twice',left and moving==[] and pg.is_hidden('#player') and pg.locator(f'{here} .bar h1').text_content()=='Home',(left,moving)); pg.tap('#mini-open'); pg.wait_for_timeout(500)

    # Songs without a cover, shown before the PC has them.
    small=lambda: pg.evaluate("(() => { const e = document.querySelector('#mini-art'); return [e.hidden, (e.getAttribute('src') || '').split('/').pop()]; })()")
    pg.evaluate("(() => { player = { ...player, title: 'x' }; goAhead({ index: 1, title: 'No cover', artist: '', art: '', length: '3:00' }, 'next'); })()"); none=small()
    pg.evaluate("goAhead({ index: 2, title: 'With cover', artist: '', art: 'https://lh3.googleusercontent.com/7.svg', length: '3:00' }, 'next')"); some=small()
    check('a song without a cover shows no empty picture, and the next one has its own',none[0] is True and some[0] is False and some[1].startswith('7.svg'),(none,some)); pg.wait_for_timeout(4200)

    # Holding a card opens its menu, unless the finger moves. An iPhone gives no movementX.
    pg.go_back(); pg.wait_for_timeout(300); go=pg.locator('.view:not([hidden]):not([inert]) .card').nth(0); go.scroll_into_view_if_needed(); pg.wait_for_timeout(200); b1=go.bounding_box(); x,y=b1['x']+30,b1['y']+30
    pg.evaluate("for (const k of ['movementX', 'movementY']) Object.defineProperty(MouseEvent.prototype, k, { get: () => undefined }); 0")
    pg.mouse.move(x,y); pg.mouse.down(); pg.mouse.move(x+4,y+2); pg.wait_for_timeout(600); held=pg.is_visible('#sheet'); pg.mouse.up()
    check('holding opens the menu',held,(b1,pg.is_visible('#player'),pg.evaluate(f"document.elementFromPoint({x},{y}).outerHTML.slice(0,200)")))
    if held: pg.go_back(); pg.wait_for_timeout(300)
    pg.mouse.move(x,y); pg.mouse.down(); pg.mouse.move(x+25,y+5,steps=5); pg.wait_for_timeout(600); check('a finger that moves does not',pg.is_hidden('#sheet')); pg.mouse.move(5,5); pg.mouse.up(); pg.wait_for_timeout(100)
    pc.signin=True; pg.tap('[data-root=explore]'); pg.wait_for_timeout(200); pg.tap('[data-root=explore]'); pg.wait_for_timeout(300)
    check('signing in on the PC is explained','signing in' in pg.locator('.view:not([hidden]):not([inert]) .message').text_content())
    check('no script errors',errors==[],errors); pg.unroute_all(behavior='ignoreErrors')
    print('all fine' if not fails else f'{fails} problems')
sys.exit(1 if fails else 0)
