"""Record the actual Guide player and compare the clock to a second Playground session.

Requires playwright, Chrome, imageio-ffmpeg. Run against a local packaged bundle.
Each movie contains every frame delivered to the player on the sample clock.
"""
import argparse
import base64
import functools
import json
import subprocess
import threading
from concurrent.futures import ThreadPoolExecutor
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

SETUP = """async layout=>{
  const app=window.keybindApp, q=s=>document.querySelector(s);
  const profile=JSON.parse(app.catalog()).layouts[layout];
  for (const k of ['controller','gyro','variant']) q('[data-'+k+'="'+profile[k]+'"]').click();
  if (JSON.parse(app.catalog()).selection!==layout) throw Error('Layout mismatch');
  const module=performance.getEntriesByType('resource').find(r=>r.name.includes('/scenes.js'));
  const {Scenes}=await import(module.name), draw=Scenes.prototype.draw;
  Scenes.prototype.draw=function(){
    window.player=this;
    draw.call(this);
    cancelAnimationFrame(this.frame);
  };
  q('#scene-restart').click();
  const read=player.read;
  player.read=json=>window.state=read(json);
  const reference=app.demonstration(layout);
  let clock=performance.now(), short, start;
  performance.now=()=>clock;
  window.pick=path=>{
    q('[data-path="'+path+'"]').click();
    if(player.path!==path)throw Error('Failed to select '+path);
    const id=player.choice?.index??player.selected.index;
    short=path.endsWith('/hold');
    const slider=q('#demo-speed');
    slider.value=6;
    slider.dispatchEvent(new Event('input'));
    q('#scene-restart').click();
    if(!player.paused)throw Error('Autoplay');
    reference.scale(8);
    reference[short?'play_hold':'play'](id);
    reference.pause(false);
    start=clock;
    return {id,beats:state.scene.beats,short, label:q('#scene-title').textContent,
      shortcut:q('#scene-shortcut').textContent};
  };
  window.advance=ms=>{
    clock=start+ms;
    if(ms)player.draw();
    const actual=state, check=read(reference.frame(ms*8,-1,0));
    for(const key of ['now','stack','held','down','surfaces','gyro','axes','modifier','mode','timers']){
      if(JSON.stringify(actual[key])!==JSON.stringify(check[key]))throw Error('Clock mismatch '+key+' '+ms+' '+JSON.stringify([actual[key],check[key]]));
    }
    const {scene,surfaces,gyro}=actual;
    const root=q('#demo-stage');
    if(actual.error || root.querySelector('[font-size="NaN"]'))throw Error(actual.error||'Invalid label');
    for(const pad of root.querySelectorAll('.pad-map')){
      const seen=new Set();
      for(const side of pad.querySelectorAll('[data-side]')){
        const slot=side.dataset.side;
        if(seen.has(slot))throw Error('Overlapping caption '+slot);
        seen.add(slot);
      }
    }
    const at=scene.at, line=q('#scene .line');
    if(scene.playing && line.firstChild.textContent!==scene.beats[at].act)throw Error('Instruction mismatch');
    const exiting=Array.from(root.querySelectorAll('[data-exit]'),e=>e.dataset.control||e.dataset.stick||e.dataset.pad);
    const leaving=scene.beats[at]?.part==='leave';
    const routes=scene.cue?.routes;
    const id=c=>c.endsWith('_trigger') ? c+'/edge' : c;
    const drawn=kind=>Array.from(root.querySelectorAll('[data-exit='+kind+']'),e=>e.dataset.control||e.dataset.stick||e.dataset.pad);
    const actualCue=leaving?scene.cue.controls.map(id):[];
    const all=new Set([...actualCue,...(routes?.ways??[]).flatMap(w=>w.controls)]);
    if(exiting.length!==all.size || exiting.some(c=>!all.has(c)))throw Error('Incorrect alternatives '+at);
    const taken=drawn('taken');
    if(taken.length!==actualCue.length || taken.some(c=>!actualCue.includes(c)))throw Error('Incorrect active exit '+at);
    if(q('#scene-exits').hidden===Boolean(routes?.ways.length>1))throw Error('Incorrect exit panel '+at);
    if(routes && player.selected.kind==='held' && q('#scene .step-info span').textContent!=='Exit '+routes.name)throw Error('Wrong heading');
    if(leaving && scene.cue.sticks && root.querySelectorAll('.direction:not([display])').length!==2)throw Error('Missing stick directions');
    return {ms,at,mode:actual.mode,keys:actual.down.map(k=>k.id),held:actual.held,
      tilt:player.drawing.body.style.transform,gyro:gyro.state,contacts:surfaces,exiting,taken,playing:scene.playing};
  };
  return {profile,hash:JSON.parse(app.diagnostic_snapshot()).sha256,
    paths:[...document.querySelectorAll('[data-path^="gestures/"]')].map(n=>n.dataset.path)};
}"""


class Quiet(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


class Server(ThreadingHTTPServer):
    request_queue_size = 100


def record(args, url, layout, mobile):
    from playwright.sync_api import sync_playwright
    import imageio_ffmpeg
    width, height = (390, 844) if mobile else (1200, 900)
    label = f"{layout:02}-{'mobile' if mobile else 'desktop'}"
    folder = args.output / label
    folder.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as pw:
        browser = pw.chromium.launch(channel='chrome', headless=True)
        page = browser.new_page(viewport=dict(width=width, height=height), is_mobile=mobile, has_touch=mobile)
        errors = []
        page.on('pageerror', lambda error: errors.append(str(error)))
        page.goto(url + '#gestures')
        page.wait_for_selector('#demo-stage .controller')
        info = page.evaluate(SETUP, layout)
        info.update(viewport=[width, height], fps=args.fps)
        session = page.context.new_cdp_session(page)
        for i, path in enumerate(info.pop('paths')):
            dest = folder / f"{i:02}-{path.replace('/', '-')}"
            if dest.with_suffix('.json').exists() and dest.with_suffix('.mp4').exists():
                continue
            meta = page.evaluate('p=>pick(p)', path)
            # Settle the newly mounted drawing before advancing the sample clock.
            page.wait_for_timeout(240)
            page.evaluate("document.querySelector('#scene-play').click()")
            frames = []
            proc = subprocess.Popen([imageio_ffmpeg.get_ffmpeg_exe(), '-loglevel', 'error',
                '-framerate', str(args.fps), '-f', 'image2pipe', '-vcodec', 'mjpeg', '-threads','1',
                '-i', '-', '-c:v', 'libx264', '-threads','2','-preset', 'veryfast', '-crf', '18',
                '-pix_fmt', 'yuv420p', '-movflags', '+faststart', '-y', str(dest.with_suffix('.mp4'))],
                stdin=subprocess.PIPE)
            try:
                for k in range(30 * args.fps):
                    frame = page.evaluate('t=>advance(t)', round(k*1000/args.fps))
                    frames.append(frame)
                    pic = session.send('Page.captureScreenshot', dict(format='jpeg', quality=91,
                                                                     optimizeForSpeed=True))
                    proc.stdin.write(base64.b64decode(pic['data']))
                    if not frame['playing']:
                        # Capture the end of the release transition after input has stopped.
                        for _ in range(round(args.fps * .35)):
                            page.wait_for_timeout(round(1000 / args.fps))
                            pic = session.send('Page.captureScreenshot', dict(format='jpeg', quality=91))
                            proc.stdin.write(base64.b64decode(pic['data']))
                            frames.append(frame)
                        break
            finally:
                proc.stdin.close()
                status = proc.wait()
            assert status == 0, dest
            assert not errors, (dest, errors)
            assert set(f['at'] for f in frames) == set(range(len(meta['beats'])+1)), (dest, meta, frames[-1])
            dest.with_suffix('.json').write_text(json.dumps(dict(**info, **meta, path=path, frames=frames),
                ensure_ascii=False), encoding='utf8')
            print(label, i, path, len(frames), flush=True)
            if args.limit and i+1 >= args.limit:
                break
        browser.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--bundle', type=Path, default=Path(__file__).resolve().parents[1]/'dist')
    parser.add_argument('--jobs', type=int, default=4)
    parser.add_argument('--limit', type=int, help='Trial capture only. Review requires complete layouts.')
    parser.add_argument('--layout', type=int, action='append')
    parser.add_argument('--fps', type=int, default=20)
    args = parser.parse_args()
    server = Server(('127.0.0.1', 0), functools.partial(Quiet, directory=str(args.bundle)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = f'http://127.0.0.1:{server.server_port}/'
    from playwright.sync_api import sync_playwright
    with sync_playwright() as pw:
        browser = pw.chromium.launch(channel='chrome', headless=True)
        page = browser.new_page()
        page.goto(url)
        page.wait_for_selector('#stage .controller')
        layouts = page.evaluate('JSON.parse(keybindApp.catalog()).layouts')
        assert len(layouts) == 16, 'Regenerate the catalog and rebuild the WASM module'
        browser.close()
    with ThreadPoolExecutor(args.jobs) as pool:
        calls = [pool.submit(record, args, url, layout, mobile)
                 for layout in (args.layout or range(len(layouts))) for mobile in (True,False)]
        for call in calls:
            call.result()


if __name__ == '__main__':
    main()
