#!/usr/bin/env bash
# Godot .NET bakes the materials. The standard renderer exports to WebGL.
set -euo pipefail
trap 'echo "::error file=tools/install-godot.sh,line=$LINENO::Installation interrompue à la ligne $LINENO"' ERR
version=4.7.2
dir="$RUNNER_TEMP/godot"
mkdir -p "$dir"
cd "$dir"
base="https://github.com/godotengine/godot-builds/releases/download/$version-stable/Godot_v$version-stable"
curl -fLSs --retry 3 "${base}_linux.x86_64.zip" -o godot.zip
curl -fLSs --retry 3 "${base}_mono_linux_x86_64.zip" -o mono.zip
curl -fLSs --retry 3 "${base}_export_templates.tpz" -o templates.tpz
sha256sum --check <<'HASHES'
cadd3204e728a35d3f13adb7fd0d7902636b79f6b95c40c265eb73b6c35329e4  godot.zip
129f82db7bafd54ae14bb5bb284041c73860e8c7a009a3a026ca5e946cbff247  mono.zip
f298490b8d44d934be425a5a65a51bf15f422428b229a06a6e11d9ffea248011  templates.tpz
HASHES
unzip -q godot.zip
unzip -q mono.zip
ln -s "Godot_v$version-stable_linux.x86_64" godot
echo "$dir" >> "$GITHUB_PATH"
mono="$dir/Godot_v$version-stable_mono_linux_x86_64"
echo "GD=$mono/Godot_v$version-stable_mono_linux.x86_64" >> "$GITHUB_ENV"
dotnet nuget add source "$mono/GodotSharp/Tools/nupkgs" --name GodotLocal
templates="$HOME/.local/share/godot/export_templates/$version.stable"
mkdir -p "$templates"
unzip -joq templates.tpz 'templates/web_nothreads_release.zip' -d "$templates"
