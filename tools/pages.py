"""Publish only the landing page and the playable export, under any Pages prefix."""
import gzip
from pathlib import Path
import shutil

base = Path(__file__).resolve().parents[1]
src = base/'dist/web'
site = base/'dist/pages'
dest = site/'atelier'
if site.exists():
    shutil.rmtree(site)
dest.mkdir(parents=True)
for name in ['archipel.png','sous-bois.png','web-vue.png']:
    shutil.copyfile(base/'docs'/name,site/name)
shutil.copyfile(base/'THIRD-PARTY.txt',dest/'THIRD-PARTY.txt')
for name in ('world.wasm','world.js','terraforge.wasm','worker.js','client.js','navigation.js','language.js','style.css',
             'species.bin','plants.json','kit.bin','megapack.bin','options.bin','schema.json',
             'world.audio.position.worklet.js','world.audio.worklet.js'):
    shutil.copyfile(src/name,dest/name)
# Pages serves .bin without a Content-Encoding header. Stream the gzip data
# through the browser's own decompressor before giving the pack to Godot.
with (src/'world.pck').open('rb') as raw, (dest/'pack.bin').open('wb') as output:
    with gzip.GzipFile(fileobj=output,mode='wb',compresslevel=6,mtime=0) as pack:
        shutil.copyfileobj(raw,pack,1024*1024)
html = (src/'index.html').read_text()
assert '<body>' in html
(dest/'index.html').write_text(html.replace('<body>','<body data-pack="pack.bin">'))
size = sum(f.stat().st_size for f in dest.iterdir())
(site/'index.html').write_text((base/'site/index.html').read_text().replace('{{size}}',str(round(size/1048576))))
print(f'Atelier: {size/1048576:.1f} MiB')
