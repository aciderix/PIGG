"""Compare the plugin against the captured terrain buffers of v162."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

base = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('--render', action='store_true', help='also capture the viewport, requires a display')
parser.add_argument('--beach', action='store_true')
args = parser.parse_args()
data_home = Path(os.environ.get('XDG_DATA_HOME', Path.home()/'.local/share'))
cache = data_home/'godot/app_userdata/TerraForge/hydro_cache'
name = ('beach-' if args.beach else '') + ('view' if args.render else 'check')
out = base/'build/comparison'/name
(out/'result.json').unlink(missing_ok=True)

def probe(app, project, dest):
    dest.mkdir(exist_ok=True, parents=True)
    (dest/'mesh.json').unlink(missing_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        if cache.exists():
            shutil.copytree(cache,Path(tmp)/'godot/app_userdata'/app/'hydro_cache')
        env = dict(os.environ, XDG_DATA_HOME=tmp, TF_OUT=str(dest),
                   TD_NO_PLACES='1', TF_BEACH=str(int(args.beach)), TF_NO_RENDER='0')
        options = [] if args.render else ['--headless']
        with (dest/'output.log').open('w') as log:
            subprocess.run([os.environ.get('GD','godot'), *options, '--audio-driver','Dummy',
                            '--resolution','960x540','--path',project,'--script',base/'tests/compare.gd'],
                           check=True, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=420)
        log = (dest/'output.log').read_text()
        if 'ERROR:' in log or 'EXCEPTION:' in log:
            raise RuntimeError(f"Invalid Godot run. Inspect {dest/'output.log'} before comparing")
        return json.loads((dest/'mesh.json').read_text())

game = json.loads((base/'tests/fixtures'/('plage.json' if args.beach else 'archipel.json')).read_text())
addon = probe('TerraForge',base/'godot',out/'plugin')
keys = set(game) | set(addon)
different = sorted(key for key in keys if game.get(key) != addon.get(key))
print(name,len(keys)-len(different),'/',len(keys),'identical visible terrain tiles')
(out/'result.json').write_text(json.dumps(dict(total=len(keys),different=different),indent=2))
if not keys or different:
    raise SystemExit('See '+str(out/'result.json'))
