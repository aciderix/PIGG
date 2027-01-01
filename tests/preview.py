"""Run an actual editor session in an isolated copy, without --script or Play."""
import argparse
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
           PIGG_REFERENCE=(root / 'tests/fixtures/archipel.json').as_posix())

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
    config.write_text(config.read_text(encoding='utf-8').replace('config/name="PIGG"', 'config/name="PIGG Preview Tests"'), encoding='utf-8')
    packages = godot.parent / 'GodotSharp/Tools/nupkgs'
    run('build', ['dotnet', 'build', project / 'TerraForge.csproj', '-p:NuGetAudit=false',
                  f'-p:RestoreAdditionalProjectSources={packages}'])
    command = [godot, '--path', project, '--audio-driver', 'Dummy']
    run('import', [*command, '--headless', '--import'])
    test = project / 'addons/check'
    test.mkdir()
    shutil.copyfile(root / 'tests/preview.gd', test / 'check.gd')
    (test / 'plugin.cfg').write_text('[plugin]\nname="PreviewTest"\nscript="check.gd"\n')
    config.write_text(config.read_text(encoding='utf-8').replace('"res://addons/terraforge/plugin.cfg"',
                      '"res://addons/terraforge/plugin.cfg", "res://addons/check/plugin.cfg"'), encoding='utf-8')
    display = ['--windowed', '--resolution', '1600x900'] if args.render else ['--headless']
    run('editor', [*command, '--editor', *display], 'PASS | editor preview without Play')
