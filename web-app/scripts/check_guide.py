"""Check responsive Guide navigation against the catalog in Chromium and WebKit."""
import functools
import sys
import threading
from pathlib import Path

from record_guide import Quiet, Server

SIZES = [(1440, 900), (820, 1100), (667, 331), (430, 932), (390, 844), (375, 667), (320, 568)]
CHECK = """([model,mobile])=>{
    const q=s=>document.querySelector(s), all=s=>Array.from(document.querySelectorAll(s));
    const test=(b,s)=>{if(!b)throw Error(model+' '+innerWidth+' '+s)};
    const fit=label=>test(document.documentElement.scrollWidth<=innerWidth+1,label+' overflow');
    const current=()=>q('#lesson-list [aria-current=page]');
    q('[data-controller="'+model+'"]').click();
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
    if(mobile)q('#lesson-row').click();
    for(const branch of all('#scenes [data-group] > button')){
        if(branch.getAttribute('aria-expanded')!=='true')branch.click();
        fit(branch.textContent);
        test(all('#lesson-list [aria-current]').length===1,'multiple selected');
        test(current().dataset.path===target,'selection lost');
        for(const el of all('#lesson-list button').filter(e=>e.offsetWidth)){
            test(!mobile||el.offsetHeight>=44,'short row '+el.textContent);
            test(el.scrollWidth<=el.clientWidth+1,'clipped '+el.textContent);
        }
    }
    if(mobile)document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'}));
    test(!mobile||q('#lesson-list').hidden,'close');
    test(q('#demo-stage svg')===drawing&&q('#scene .line').textContent===instruction,'lesson reset');
    fit('lesson');
    for(const id of ['wasd','turning','touchpad','trackpads','right-pad','sensitivity']){
        const button=q('[data-path="'+id+'"]');
        if(!button)continue;
        button.click();
        test(current()===button,'wrong lesson '+id);
        fit(id);
    }
}"""


def check(browser, url):
    for width,height in SIZES:
        mobile=width<=800
        page=browser.new_page(viewport=dict(width=width,height=height),is_mobile=mobile,has_touch=mobile,
                              reduced_motion='reduce' if width in (320,820) else 'no-preference')
        errors=[]
        page.on('pageerror', lambda e: errors.append(str(e)))
        page.goto(url+'#gestures')
        page.wait_for_selector('#demo-stage .controller')
        for model in ('ibex','neptune','dse','generic'):
            page.evaluate(CHECK,[model,mobile])
        assert not errors,errors
        page.close()
        print(browser.browser_type.name,width,height,'pass',flush=True)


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
