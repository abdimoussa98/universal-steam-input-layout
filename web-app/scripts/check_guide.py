"""Check responsive Guide navigation against the catalog in Chromium and WebKit."""
import functools
import sys
import threading
from pathlib import Path

from record_guide import Quiet, Server

SIZES = [(1440, 900), (820, 1100), (801, 900), (800, 900), (844, 390), (667, 331), (430, 932), (393, 880), (390, 844), (375, 667), (320, 568)]
CHECK = """([model,mobile,gyro,variant])=>{
    const q=s=>document.querySelector(s), all=s=>Array.from(document.querySelectorAll(s));
    const test=(b,s)=>{if(!b)throw Error(model+' '+innerWidth+' '+s)};
    const fit=label=>test(document.documentElement.scrollWidth<=innerWidth+1,label+' overflow');
    const current=()=>q('#lesson-list [aria-current=page]');
    test(!q('#input-status').textContent.includes('getGamepads'),'raw API error');
    const checkActions=()=>{
        for(const button of all('#guide button[aria-expanded]')){
            const action=button.querySelectorAll('.control-action');
            const panel=document.getElementById(button.getAttribute('aria-controls'));
            const open=button.getAttribute('aria-expanded')==='true';
            test(panel && open===!panel.hidden,'invalid panel '+button.textContent);
            const label=(open?'Hide':'Show')+(button.id==='lesson-row'?' lessons':'');
            test(action.length===1&&action[0].textContent===label,'wrong action '+button.textContent);
        }
        test(!q('#lesson-list [data-path] .control-action'),'action on leaf');
    };
    q('[data-controller="'+model+'"]').click();
    q('[data-gyro="'+gyro+'"]').click();
    q('[data-variant="'+variant+'"]').click();
    const catalog=JSON.parse(keybindApp.catalog()), layout=catalog.layouts[catalog.selection];
    test(layout.controller===model&&layout.gyro===gyro&&layout.variant===variant,'wrong layout');
    test(all('.pages [aria-current]').length===1&&q('.pages a:last-child[aria-current=page]'),'Guide tab');
    const dual=['ibex','neptune'].includes(model);
    test(all('[data-path^="gestures/"]').length===(dual?52:model==='dse'?37:33),'choices');
    test(Boolean(q('[data-path=touchpad]'))===(model==='dse'),'center pad');
    test(Boolean(q('[data-path=right-pad]'))===dual,'two pads');
    test(Boolean(q('[data-path^="gestures/held/thumb"]'))===dual,'thumb');
    test(Boolean(q('[data-group=motion]'))===(model!=='generic'),'trackpad group');
    test(Boolean(q('#lesson-row').offsetWidth)===mobile,'presentation');
    const target='gestures/stateful/gamepad/right';
    q('[data-path="'+target+'"]').click();
    q('#scene-next').click();
    const instruction=q('#scene .line').textContent, drawing=q('#demo-stage svg');
    test(q('#scene-play').textContent==='Play','unexpected autoplay');
    for(let n=0;n<7;n++){
        const box=q('#demo-speed');
        box.value=n;
        box.dispatchEvent(new Event('input'));
        test(q('#demo-speed-now').textContent===(n===6?'1×':'1/'+(64>>n)+'×'),'speed '+n);
        test(q('#speed-now').textContent==='1/8×','Playground changed');
    }
    const reopen=()=>{
        const toggle=mobile?q('#lesson-row'):q('#lesson-list [data-topic=gestures] > button');
        if(toggle.getAttribute('aria-expanded')==='true')toggle.click();
        const y=scrollY;
        toggle.click();
        const pane=q(mobile?'#lesson-list':'#guide nav').getBoundingClientRect();
        const item=current().getBoundingClientRect();
        test(item.height>0 && item.top>=pane.top-1 && item.bottom<=pane.bottom+1,'selection out of view');
        test(scrollY===y,'opening scrolled the page');
    };
    reopen();
    for(const branch of all('#scenes [data-group] > button')){
        if(branch.getAttribute('aria-expanded')!=='true')branch.click();
        test(branch.getAttribute('aria-expanded')==='true','manual browsing overridden');
        checkActions();
        fit(branch.textContent);
        test(all('#lesson-list [aria-current]').length===1,'multiple selected');
        test(current().dataset.path===target,'selection lost');
        for(const el of all('#lesson-list button').filter(e=>e.offsetWidth)){
            test(!mobile||el.offsetHeight>=44,'short row '+el.textContent);
            test(el.scrollWidth<=el.clientWidth+1,'clipped '+el.textContent);
        }
    }
    reopen();
    if(mobile)document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'}));
    test(!mobile||q('#lesson-list').hidden,'close');
    test(q('#demo-stage svg')===drawing&&q('#scene .line').textContent===instruction,'lesson reset');
    checkActions();
    fit('lesson');
    all('#scenes [data-group=buttons] [data-path]').at(-1).click();
    reopen();
    if(mobile)q('#lesson-row').click();
    for(const id of ['wasd','turning','touchpad','trackpads','right-pad','sensitivity']){
        const button=q('[data-path="'+id+'"]');
        if(!button)continue;
        button.click();
        test(current()===button,'wrong lesson '+id);
        if(id==='turning'){
            const rule=q('#sens-activation').textContent;
            const expected=gyro==='hold'?(dual?'Touch either stick and hold':'Hold a bumper'):
                (dual?'Touch or deflect':'Aiming starts');
            test(rule.includes(expected)&&q('#gyro-state').title===rule,'activation '+rule);
            const cases=all('#sens-case button');
            const [mouse,mod]=variant==='default'?['L2 or R2','L1 or R1']:['L1 or R1','L2 or R2'];
            test(cases[1].textContent.includes(mouse)&&cases[2].textContent.includes(mod),'button names');
            for(const [i,layer] of all('#sens-layer button').entries()){
                layer.click();
                for(const [k,choice] of cases.entries()){
                    choice.click();
                    const chart=all('#sens-ramps b').map(b=>b.textContent).join();
                    const speeds=k===2?(i?'150%,Off,Off':'75%,Off,Off'):'150%,200%,250%';
                    test(chart===speeds,'turning speeds '+chart);
                    if(i&&k===0)test(q('#sens-turn strong').textContent.includes(gyro==='hold'?'off':'pauses'),'gyro edge');
                    fit('turning case');
                }
            }
            cases[0].click();
        }
        fit(id);
    }
}"""


def check_playground_exit(page, mobile):
    """The selected key stays outlined after touchend or moving the mouse away."""
    page.locator('.pages a').first.click()
    page.locator('button[data-goal=gyro]').click()
    page.wait_for_function("document.querySelector('#rail-title').textContent === 'Gyro'")
    page.locator('button[data-goal=mod0]').click()
    page.wait_for_selector('#routes button[aria-expanded]')
    group = page.locator('#routes button[aria-expanded]:has(+ .exit-keys [aria-label="Press A"])')
    key = page.locator('#routes .exit-keys:not([hidden]) [aria-label="Press A"]')
    for button in (group, key):
        if mobile:
            button.tap()
        else:
            button.click()
            page.mouse.move(1, 1)
    page.wait_for_function("document.querySelector('#routes [aria-pressed=true]') !== null", timeout=4000)
    marked = page.locator('#stage [data-exit]').evaluate_all('nodes => nodes.map(n=>n.dataset.control)')
    assert marked == ['button_diamond/button_a'], ('exit preview', marked)
    assert page.locator('#rail-title').inner_text() == 'Held Gyro Cursor'


def check(browser, url):
    for width, height in SIZES:
        mobile = width <= 800 or (height <= 520 and height < width <= 1180)
        # Each pass changes controllers in one tab. Start the next pass in a fresh tab
        # to stay below WebKit's pushState/replaceState limit during accelerated navigation.
        choices = [('always', 'default')]
        if width in (1440, 390):
            choices += [('hold', 'default'), ('always', 'alternative'), ('hold', 'alternative')]
        for gyro, variant in choices:
            page = browser.new_page(viewport=dict(width=width, height=height), is_mobile=mobile,
                                    has_touch=mobile, reduced_motion='reduce' if width in (320,820) else 'no-preference')
            errors = []
            page.on('pageerror', lambda e: errors.append(str(e)))
            page.goto(url+'#gestures')
            page.wait_for_selector('#demo-stage .controller')
            for model in ('ibex', 'neptune', 'dse', 'generic'):
                page.evaluate(CHECK, [model, mobile, gyro, variant])
                assert not errors, errors
            if width in (1440, 390):
                check_playground_exit(page, mobile)
                assert not errors, errors
            page.close()
        print(browser.browser_type.name, width, height, 4 * len(choices), 'layouts passed', flush=True)


if __name__ == '__main__':
    from playwright.sync_api import sync_playwright
    bundle=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parents[1]/'dist'
    server=Server(('127.0.0.1',0),functools.partial(Quiet,directory=str(bundle)))
    threading.Thread(target=server.serve_forever,daemon=True).start()
    url=f'http://127.0.0.1:{server.server_port}/'
    with sync_playwright() as pw:
        for engine,kwargs in [(pw.webkit,{}),(pw.chromium,dict(channel='chrome'))]:
            instance=engine.launch(headless=True,**kwargs)
            check(instance, url)
            instance.close()
