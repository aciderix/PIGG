"""Run an actual editor session in an isolated copy, without --script or Play."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('--godot', default=os.environ.get('GD', 'godot'))
parser.add_argument('--render', action='store_true', help='capture the editor on a real or virtual display')
args = parser.parse_args()
godot = Path(shutil.which(args.godot) or args.godot).resolve()
out = root / 'build' / ('preview-render' if args.render else 'preview')
out.mkdir(parents=True, exist_ok=True)
env = dict(os.environ, PIGG_SCREENSHOTS=out.as_posix() if args.render else '',
           TF_OUT=out.as_posix(), TF_BEACH='0', PIGG_REFERENCE=(out / 'mesh.json').as_posix())

def run(stage, command, marker=None):
    log = out / (stage + '.log')
    with log.open('wb') as stream:
        result = subprocess.run(command, env=env, stdout=stream, stderr=subprocess.STDOUT, timeout=420)
    text = log.read_text(encoding='utf-8', errors='replace')
    if result.returncode or 'ERROR:' in text or (marker and marker not in text):
        print(text[-3500:])
        raise SystemExit(f'{stage} failed ({result.returncode}), see {log}')
    for line in text.splitlines():
        if line.startswith(('PASS |', 'Preview:')):
            print(line)
    print(stage, 'OK', flush=True)

with tempfile.TemporaryDirectory(prefix='pigg-') as tmp:
    project = Path(tmp) / 'godot'
    shutil.copytree(root / 'godot', project, ignore=shutil.ignore_patterns('.godot', '.mono'))
    config = project / 'project.godot'
    settings = config.read_text(encoding='utf-8').replace('config/name="PIGG"', 'config/name="PIGG Preview Tests"')
    config.write_text(settings, encoding='utf-8')
    packages = godot.parent / 'GodotSharp/Tools/nupkgs'
    run('build', ['dotnet', 'build', project / 'TerraForge.csproj', '-p:NuGetAudit=false',
                  f'-p:RestoreAdditionalProjectSources={packages}'])
    command = [godot, '--path', project, '--audio-driver', 'Dummy']
    run('import', [*command, '--headless', '--import'])
    # Compare against an independent runtime run on the same host, with the
    # same native math libraries and hydrology cache. Keep the v162 grid fixed.
    if not args.render:
        (out / 'mesh.json').unlink(missing_ok=True)
        run('runtime', [*command, '--headless', '--script', root / 'tests/compare.gd'], 'Probed 381 tiles')
        game = json.loads((root / 'tests/fixtures/archipel.json').read_text())
        runtime = json.loads((out / 'mesh.json').read_text())
        if game.keys() != runtime.keys():
            raise SystemExit('Runtime tile positions differ from the v162 reference')
        count = sum(game[key] == runtime[key] for key in game)
        print(f'Runtime vs recorded v162 buffers: {count}/{len(game)} identical')
    (project / 'host.gd').write_text('extends Node\nfunc _ready():\n\tpush_error("Host autoload started")\n\tget_tree().quit(90)\n')
    test = project / 'addons/check'
    test.mkdir()
    shutil.copyfile(root / 'tests/preview.gd', test / 'check.gd')
    (test / 'plugin.cfg').write_text('[plugin]\nname="PreviewTest"\nscript="check.gd"\n')
    settings = config.read_text(encoding='utf-8').replace('"res://addons/terraforge/plugin.cfg"',
                      '"res://addons/terraforge/plugin.cfg", "res://addons/check/plugin.cfg"')
    config.write_text(settings + '\n[autoload]\nHost="*res://host.gd"\n', encoding='utf-8')
    display = ['--windowed', '--resolution', '1600x900'] if args.render else ['--headless']
    run('editor', [*command, '--editor', *display], 'PASS | editor preview without Play')
