"""Decode every recorded frame and make per-layout review sheets and a local clip index."""
import csv
import hashlib
import html
import json
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import subprocess
import sys

from browser_scenes import LAYERS, expected


def check_exit(meta):
    """Compare every frame of the first exit with the independent layout fixture."""
    first = next((i for i, beat in enumerate(meta['beats']) if beat['part'] == 'leave'), None)
    if first is None:
        return True
    name, profile = meta['label'], meta['profile']
    right = meta['path'].endswith('/right')
    alternate = not right if name == 'Held Gyro' else right
    controls = expected(profile['controller'], profile['variant'], LAYERS.get(name), alternate, profile['gyro'])
    return not controls or all(set(f['exiting']) == controls for f in meta['frames'] if f['at'] == first)


def check(path):
    import imageio_ffmpeg
    import numpy as np
    from PIL import Image
    meta = json.loads(path.read_text(encoding='utf8'))
    frames = meta['frames']
    movie = path.with_suffix('.mp4')
    mobile = 'mobile' in path.parent.name
    # Includes the full controller and trigger row on each model, excludes menu and timer.
    crop = '390:396:0:272' if mobile else '520:494:340:208'
    stream = subprocess.check_output([imageio_ffmpeg.get_ffmpeg_exe(),'-loglevel','error','-xerror',
        '-threads','1','-i', str(movie), '-filter_threads','1','-vf',f'crop={crop},scale=168:168',
        '-pix_fmt','rgb24','-f','rawvideo','-'])
    pixels = np.frombuffer(stream, np.uint8).reshape((-1,168,168,3))
    assert len(pixels) == len(frames), path
    scores = np.abs(pixels.astype(np.int16) - pixels[0]).sum(axis=(1,2,3))
    selected = []
    for i in range(len(meta['beats'])):
        times = [k for k,f in enumerate(frames) if f['at']==i]
        selected.append(max(times, key=lambda t: scores[t]))
    issues = []
    if not check_exit(meta):
        issues.append('exit alternatives')
    last = frames[-1]
    route = meta['path']
    menu = route.endswith(('-start/hold','-select/hold'))
    if last['mode'] != ('Menu' if menu else 'Base') or last['held'] or last['keys'] or last['playing']:
        issues.append('final state')
    if any(c['touching'] for c in last['contacts'].values()):
        issues.append('stuck contact')
    if scores.max() < 10000:
        issues.append('low visual change')
    poses = len({f['tilt'] for f in frames})
    if any(x in route for x in ['/thumb/', '/temp/', '/gyro','/cursor']) and poses < 3:
        issues.append('missing tilt')
    observed = {k for frame in frames for k in frame['keys']}
    if '/swipe/' in route:
        key = dict(up='TAB',down='BACKSPACE',right='RETURN',left='ESCAPE')[route.split('/')[-1]]
        if observed != {key}:
            issues.append('swipe')
    if '/middle/' in route and observed != {'CAPSLOCK' if route.endswith('left') else 'mouse_button MIDDLE'}:
        issues.append('center')
    if '/scroll/' in route and not any(f['contacts'].get('right_trackpad',{}).get('circling') for f in frames):
        issues.append('scroll')
    if '/gamepad/' in route and 'xinput_button A' not in observed:
        issues.append('gamepad')
    if any(x in route for x in ['/gyro','/cursor','/temp/']):
        # Include the strongest tilted frame in the sampling.
        selected.append(max(range(len(frames)), key=lambda i:scores[i] if frames[i]['tilt'] else 0))
    primary = int(scores.argmax())
    if '/swipe/' in route or '/scroll/' in route:
        primary = max(range(len(frames)),key=lambda t: scores[t] if any(
            c['swiped'] is not None or c['circling'] for c in frames[t]['contacts'].values()) else 0)
    keyframes = sorted(set([0,*selected,primary,len(frames)-1]))
    profile = meta['profile']
    row = [path.parent.name,profile['controller'],profile['gyro'],profile['variant'],profile['version'],
           meta['hash'],route,meta['label'],meta['shortcut'],len(meta['beats']),len(frames),poses,
           ' '.join(sorted(observed)),last['mode'],str(movie.relative_to(path.parents[1]).as_posix()),
           hashlib.sha256(movie.read_bytes()).hexdigest(),'; '.join(issues) or 'pass']
    return row, [Image.fromarray(pixels[k]) for k in keyframes], Image.fromarray(pixels[primary]),frames


def review(root, layout):
    from PIL import Image, ImageDraw
    desktop = sorted((root/f'{layout:02}-desktop').glob('*.json'))
    mobile = sorted((root/f'{layout:02}-mobile').glob('*.json'))
    assert len(desktop)==len(mobile) and desktop, layout
    model = json.loads(desktop[0].read_text(encoding='utf8'))['profile']['controller']
    expected = {'ibex':52, 'neptune':52, 'dse':37, 'generic':33}[model]
    assert len(desktop) == expected, (layout, len(desktop), expected)
    out = root/'review'
    out.mkdir(exist_ok=True)
    short = Image.new('RGB',(8*132,((len(desktop)+3)//4)*138),'#0a0c10')
    text = ImageDraw.Draw(short)
    rows = []
    with ThreadPoolExecutor(4) as pool:
        items = pool.map(check, [file for pair in zip(desktop,mobile) for file in pair])
        for index in range(len(desktop)):
            pair = next(items),next(items)
            assert pair[0][0][1:10] == pair[1][0][1:10] and pair[0][3] == pair[1][3], (layout,index)
            strip = Image.new('RGB',(168*max(len(part[1]) for part in pair),336))
            x,y=(index%4)*264,(index//4)*138
            for side,(row,samples,peak,_) in enumerate(pair):
                rows.append(row)
                for i,image in enumerate(samples):
                    strip.paste(image,(168*i,side*168))
                short.paste(peak.resize((130,118)),(x+side*132,y+17))
            text.text((x+3,y+1),f'{index:02}  {row[7]}   {row[8]}',fill='#d3eee7')
            strip.save(out/f'{layout:02}-{index:02}.jpg',quality=90)
    short.save(out/f'layout-{layout:02}.jpg',quality=90)
    print(layout,len(rows),sum(row[10] for row in rows),[(r[6],r[-1]) for r in rows if r[-1]!='pass'][:6],flush=True)
    return rows


def main(root, layouts):
    rows = [row for layout in layouts for row in review(root,layout)]
    with (root/'review.csv').open('w',encoding='utf-8-sig',newline='') as stream:
        writer=csv.writer(stream)
        writer.writerow('viewport controller gyro buttons version layout-hash path title shortcut steps frames poses keys final clip clip-hash checks'.split())
        writer.writerows(rows)
    failed = [r[14] for r in rows if r[-1] != 'pass']
    if failed:
        raise SystemExit(f'{len(failed)} clips failed. See review.csv for details.')
    page = ['<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">',
            '<title>Guide playback review</title><style>body{max-width:1100px;margin:auto;background:#0b0d12;color:#eee;font:16px system-ui;padding:12px}a{color:#93e1cb}details{margin:12px 0}summary{cursor:pointer;padding:10px}video{width:100%;max-height:70vh}div{display:grid;grid-template-columns:2fr 1fr;gap:10px}img{width:100%}</style>',
            '<h1>Guide playback review</h1><a href="review.csv">Frame checks and layout hashes</a>']
    for i in layouts:
        part = [r for r in rows if r[0].startswith(f'{i:02}-')]
        page.append(f'<details><summary>{" · ".join(part[0][1:5])}</summary>')
        for k in range(0,len(part),2):
            a,b=part[k:k+2]
            page.append(f'<details><summary>{html.escape(a[7])} · {html.escape(a[8])}</summary>'
                        f'<div><video controls playsinline preload="none" src="{a[14]}"></video>'
                        f'<video controls playsinline preload="none" src="{b[14]}"></video></div>'
                        f'<img loading="lazy" alt="Step samples" src="review/{i:02}-{k//2:02}.jpg"></details>')
        page.append('</details>')
    (root/'index.html').write_text(''.join(page),encoding='utf8')


if __name__=='__main__':
    main(Path(sys.argv[1]),list(map(int,sys.argv[2:])) or list(range(16)))
