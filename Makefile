GD ?= godot-mono
export GD
PLUGIN = godot/addons/terraforge
.PHONY: native web test pages package

native:
	cd rust && cargo build --locked --release -p terraforge-godot
	install -Dm755 rust/target/release/libterraforge.so $(PLUGIN)/game/native/linux/libterraforge.so
	cd godot && dotnet build -p:NuGetAudit=false
	python3 tools/import.py "$(GD)" godot

web: native
	python3 build_wasm.py
	python3 build_web.py --bake

test: web
	python3 tests/gameplay.py
	python3 tests/preview.py
	"$(GD)" --headless --path godot --script "$(CURDIR)/tests/smoke.gd"
	"$(GD)" --headless --path godot --script "$(CURDIR)/tests/close.gd"
	python3 tests/manuals.py
	python3 tests/compare.py
	python3 tests/compare.py --beach
	node tests/wasm.mjs tests/fixtures/grid.json
	node tests/worker.cjs

pages: web
	python3 tools/pages.py

package: web
	python3 package.py
