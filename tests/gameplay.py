"""Run native Godot physics checks and the playable example on Linux or Windows."""
import argparse
import os
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('--godot', default=os.environ.get('GD', 'godot'))
args = parser.parse_args()
out = root / 'build' / 'gameplay'
out.mkdir(parents=True, exist_ok=True)

for name, marker in [('gameplay', 'PASS | gameplay radius'), ('beach_walk', 'PASS | BeachWalk')]:
    log = out / (name + '.log')
    with log.open('wb') as stream:
        result = subprocess.run([args.godot, '--headless', '--path', root / 'godot',
                                 '--script', root / 'tests' / (name + '.gd')],
                                stdout=stream, stderr=subprocess.STDOUT, timeout=360)
    text = log.read_text(encoding='utf-8', errors='replace')
    if result.returncode or 'ERROR:' in text or marker not in text:
        print(text[-2800:])
        raise SystemExit(f'{name} failed ({result.returncode}), see {log}')
    for line in text.splitlines():
        if line.startswith('PASS |'):
            print(line, flush=True)
