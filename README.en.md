# PIGG · Procedural Island Generator for Godot

[Français](README.md) · **English** · [Open the web editor](https://aciderix.github.io/PIGG/atelier/?lang=en) · [Downloads](https://github.com/aciderix/PIGG/releases/latest)

Generate a 3D archipelago in your browser and open the same landscape in Godot using a JSON profile. PIGG uses the v162 Rust generator and its terrain textures, river systems, vegetation and day and night cycle.

![Offshore view in Godot with the reference profile](docs/archipel.png)

## Getting started

| To… | Choose |
| --- | --- |
| Try PIGG without installing anything | [Web editor](https://aciderix.github.io/PIGG/atelier/?lang=en) or [mobile mode](https://aciderix.github.io/PIGG/atelier/?mode=eco&lang=en) |
| Open the example project | **PIGG-Godot.zip** |
| Add the plugin to an existing Godot .NET project | **PIGG-addon.zip** |
| Host the web editor yourself | **PIGG-Web.zip** |

The [latest release](https://github.com/aciderix/PIGG/releases/latest) includes the three archives and their SHA-256 checksums. GitHub’s automatic source code downloads omit the prebuilt native libraries.

The project was renamed **PIGG** in 0.5.0. The `addons/terraforge/` paths, `TerraForge` C# assembly, `TerraWorld3D` scene and v162 profiles are compatible with 0.4.x. To update the plugin, back up your scenes and profiles, close Godot, replace the plugin folder and rebuild.

## Web editor

Use a browser with WebAssembly and WebGL 2. The initial download is about **218 MiB**. Terrain and river generation run locally. Use **FR** or **EN** to change languages without reloading the scene. The `?lang=en` and `?lang=fr` URL parameters take priority over your saved preference, followed by the browser language.

1. In **World**, choose an X/Z seed, one of six landforms and one of three scales. **Randomize** changes the seed. **Defaults** restores the original form values.
2. In **Terrain**, search the 124 parameters in English, French or by field name. Try “beach” or `beachScale`.
3. Click **Generate landscape** to apply your settings. **Undo** and **Redo** regenerate previous and subsequent versions. History holds up to 20 generations per session.
4. In **Lighting**, use the slider or choose Dawn, Noon, Evening or Night. **Resume** restarts the solar cycle.
5. In **Profiles**, export the form to a JSON file or import one and generate the landscape. **Bookmark** saves the current viewpoint and displays a GDScript snippet. **Return** restores that viewpoint until you generate another landscape.

A profile contains the seed, landform, scale and all 124 terrain parameters. Camera position, time and render quality are separate.

On desktop, click the landscape and move with the arrow keys or WASD (ZQSD on AZERTY). Drag to look around. Space moves up, C moves down, Shift speeds up and Escape stops movement. The target button takes you back to the start. On mobile, drag to look around, hold the arrows to move and use + and − for altitude. Tap the active tab again to close it.

| Quality | Settings |
| --- | --- |
| [High](https://aciderix.github.io/PIGG/atelier/?mode=godot&lang=en) | 90% 3D resolution, 4× MSAA, glow and shadows up to 90 m |
| [Smooth](https://aciderix.github.io/PIGG/atelier/?mode=fluide&lang=en) | 75% resolution, shadows up to 28 m, no MSAA or glow |
| [Eco](https://aciderix.github.io/PIGG/atelier/?mode=eco&lang=en) | 60% resolution, no shadows, MSAA or glow. River calculations for distant islands wait until you are within 6 km. |

On devices with a coarse primary pointer, the default is Eco unless the URL specifies another mode. Changing quality takes effect immediately. Texture assets and download size stay the same. Available memory can limit use on phones. Touch controls were tested using Chromium mobile emulation.

To host the standalone version, extract **PIGG-Web.zip**, run `python3 -m http.server 8000 --bind 127.0.0.1` in that directory and open [localhost](http://127.0.0.1:8000/?lang=en). A static HTTP server is sufficient.

## Installation

The Godot archives support **Windows x64** and **Linux x86_64**. Install Godot **4.7.2 .NET** and the .NET 8 and 9 SDKs. The standard Godot edition cannot compile the C# project. The releases include the Windows DLL and Linux shared library. The release pipeline checks that required glibc symbols are no newer than 2.39.

### Example project

1. Extract **PIGG-Godot.zip** and run `dotnet build` in the folder containing `TerraForge.csproj`.
2. In the Godot .NET Project Manager, choose **Import**, select `project.godot` and open the project. Let Godot import the assets.
3. Press **F5**. The console should show `Rust True x86_64`. If Rust is inactive, check **Use Rust**, the platform and the files under `addons/terraforge/game/native/`.

Hold the right mouse button to look around. Use the arrow keys or WASD to move, Shift to speed up and Space or C for altitude. G toggles walking, B toggles boat mode and N generates a random world.

### Plugin for an existing project

1. Extract **PIGG-addon.zip** into the project root. Confirm that `res://addons/terraforge/plugin.cfg` exists.
2. Add these properties to a `PropertyGroup` in your project’s `.csproj` file. Run `dotnet build`.

```xml
<AllowUnsafeBlocks>true</AllowUnsafeBlocks>
<LangVersion>latest</LangVersion>
```

3. Enable **PIGG** under **Project Settings → Plugins**. Restart the editor to load the shader settings.
4. Open a 3D scene with a root node and select **Project → Tools → PIGG • Add landscape**. Only one landscape can be active per process.

![Ground view in Godot](docs/sous-bois.png)

## Preview in Godot without pressing Play

The **PIGG** screen is available from test build **0.6.0** onward. The 0.5.0 Store package predates this feature. To try the branch, sign in to GitHub, open the latest successful [PIGG editor preview](https://github.com/aciderix/PIGG/actions?query=branch%3Afeature%2F0.6-editor-preview) run, download the **PIGG-Godot-preview** artifact and follow steps 1 and 2 for the example project.

1. Open `addons/terraforge/TerraWorld3D.tscn` or add a landscape to a 3D scene. Select **TerraWorld3D** and click **3D preview** in the Inspector. You can also open **PIGG** at the top of the editor and click **Generate**.
2. Change the seed or settings on **WorldManager**. Generate again, or enable **Auto refresh** to regenerate when you pause editing. The preview includes unsaved settings.
3. Drag with the left mouse button to orbit, right to look around or Shift and left to pan. Scroll to zoom. **Reset view** returns to the starting camera.
4. Toggle terrain, ocean, rivers and vegetation to inspect the landscape. The distance limit takes effect immediately. The next generation uses the selected quality. Both controls affect only the preview.
5. Click **Show in 3D scene** to position your own objects in the regular editor. Return to **PIGG** to remove the overlay. **Stop** interrupts generation and **Clear** removes the preview.

![Reference landscape inside the Godot editor](docs/preview.png)

The preview covers the area loaded around the starting camera. Godot runs the generator in a separate process and loads a temporary scene. Allow memory and disk space for the second instance. Computing rivers and compiling shaders can take time on the first run. Saving the edited scene leaves out the temporary terrain. Use **F5** to test streaming, physics and the day and night cycle.

After building the native library, run `python3 tests/preview.py --godot <Godot-.NET-executable>` to test an isolated copy. With a display, add `--render` to save two screenshots in `build/preview-render/`.

## Walk on the terrain in Godot

In the **0.7.0-dev** test build, open `res://addons/terraforge/examples/BeachWalk.tscn` and press **F6**. The player spawns on the reference beach. Use the arrow keys to walk, hold the right mouse button and drag to look around, and press Space to jump. The original startup scene keeps its free camera.

![BeachWalk starting view in Godot](docs/beach-walk.png)

To integrate your own player, select **WorldManager** and expand **Gameplay / Jeu**.

1. Enable **Terrain Collisions**. They are off by default. Set **Collision Radius** between 8 and 256 m (default 96 m). PIGG creates static bodies for visible tiles intersecting this area. Creation starts after the landscape loads, with priority given to tiles near the center.
2. Set **Follow Target** to the root of your player, such as a `CharacterBody3D` next to `TerraWorld3D`. Make the player's own camera current. Terrain streaming follows the player and PIGG suspends its free camera controls. Without a target, the terrain follows PIGG's camera.
3. Include **Terrain Collision Layer** in the player's collision mask. **Terrain Collision Mask** selects the layers the terrain interacts with. For spawning, wait until `WorldManager.HasTerrainCollision(global_position)` is true and raycast for the floor in `_physics_process`. See the example scene for placing the capsule above the hit point.

`TerraWorld3D.ToGodotPosition(x, y, z)` converts absolute generator coordinates into a Godot position. `ToWorldPosition(global_position)` returns all three absolute coordinates in double precision. PIGG moves the target and its children when the floating origin shifts. Apply the translation from `WorldManager.OriginShifted` once to other gameplay objects that need to stay aligned.

The physical ground uses terrain triangles before shader deformation. Water and vegetation remain visual. The radius is horizontal and coverage depends on loaded tiles. After teleporting or regenerating, wait for the ground to return before reapplying gravity. Gameplay settings belong to the Godot scene and are independent of v162 JSON profiles.

After building and importing, run `python3 tests/gameplay.py --godot <Godot-.NET-executable>`.

## Inspector and API

The PIGG controls follow the Godot editor language, with English and French available. Select **TerraWorld3D** to set a fixed time, randomize the seed or import and export profiles. Use Ctrl+Z to undo changes. Uncheck **Freeze Time** to restart the solar cycle.

In **WorldManager**, keep **Preset** set to **Custom** and expand **Params**. You can also adjust **Seed**, **Relief**, **WorldScale**, **StartQuality**, **ForestMode**, **GroundStrength** and **UseRust** on this node. The effect of each parameter depends on the selected generation mode. The legacy `chunkRenderDistance` field does not control the current quadtree.

**Before running the scene**, the Inspector can change the scale during import. **At runtime**, `ImportProfile(json)` requires the scene to use the profile’s scale already. On success it returns an empty string and regenerates the landscape. Invalid data leaves the active profile intact.

Attach this GDScript example to the parent of `TerraWorld3D`. The `paysage.SetView(...)` line can be replaced with the one copied from the web editor.

```gdscript
extends Node3D

@onready var paysage = $TerraWorld3D

func _ready():
    if not paysage.IsLoaded():
        await paysage.LandscapeReady
    var profil = paysage.ExportProfile()
    var params = paysage.get_node("WorldManager").Params.duplicate()
    params.beachGrassBlend = 0.81
    paysage.Generate(Vector2(12345, 67890), params)
    await paysage.LandscapeReady
    print(paysage.HeightAt(19181, -24953))
    print(paysage.SampleGrid(19181, -24953, 32, 32, 1.0).size())
    paysage.SetView(19181, 4.76617, -24953, 61.0, -6.0)
    print(profil)
```

Use absolute X and Z coordinates in the generator’s coordinate system. The API handles the floating origin and Godot’s reversed Z axis. `HeightAt` can return `NaN` when a height is unavailable. `SampleGrid` accepts 1 to 2,048 samples per axis and a positive spacing. Before loading finishes or if the arguments are invalid, it returns an empty array. The signals are `GenerationStarted`, `ProgressChanged` and `LandscapeReady`. Use `IsNative()` and `EngineStops()` to check the Rust engine.

## Measurements and reference profile

After the reference landscape loaded, 16 consecutive 25 m moves along X triggered 1,858 vegetation updates, down from 5,167 in 0.3.0. Binary data sent by the Worker to the scene totaled 23.9 MB, down from 58.3 MB. This measures in-memory transfers independently of frame rate and network bandwidth.

A second Worker simulates distant river basins. Each island’s rivers are fitted to the terrain and affected tiles are updated. The order in which distant islands become ready depends on movement and the cache. A scene that is still loading may differ from the settled reference.

### Reference views

Use X **12345**, Z **67890**, **Variant 2** (`Piste2` in Godot) and **Tahiti** scale. The two Godot screenshots above were captured at 09:30. This web editor screenshot uses Chromium with software rendering. Its frame rate reflects the test machine.

![Web editor in English](docs/web-english.png)

| Check on this profile | Result |
| --- | --- |
| Visible native terrain tiles compared with v162, offshore | 381 of 381 identical |
| Visible native terrain tiles compared with v162, beach | 361 of 361 identical |
| Godot and WebAssembly heights in Chromium | 5,402 of 5,402 identical |
| Web Worker streaming | 381 then 361 tiles, rivers and vegetation loaded |

[Compare the views with the slider](https://aciderix.github.io/PIGG/?lang=en#comparaison). At 09:30 the two 960 × 540 captures without the interface had a mean absolute difference of 4.74 out of 255 per RGB channel. This applies only to that view. Wave and cloud animations are not frame-synchronized.

These numbers describe the reference machine. The same seed can produce different hashes on different machines. On Linux and Windows the preview test compares each tile against the game running on the same machine. The log also reports how many tiles exactly match the recorded v162 reference.

The native comparison checks vertices, normals, colors, UVs, UV2, CUSTOM0 and indices against the hashes in [tests/fixtures](tests/fixtures), using matching hydrology data. Heights were sampled at 500 m intervals. The tests do not cover every seed or every pixel. The web version uses Godot’s Compatibility renderer and the native reference uses Mobile. The [WebGL shader adaptation](tools/linear_light.py) combines direct and ambient lighting in linear space. Texture filtering, transparent water, shadows and post-processing can vary across drivers and renderers.

## Building and GitHub Pages

On Linux x86_64, install Python 3.10+, Make, Node.js 22+, stable Rust with rustup, .NET SDKs 8 and 9, Godot 4.7.2 .NET and standard Godot 4.7.2 with its official single-threaded Web template. Put the standard executable on your PATH as `godot`.

```sh
export GD=/path/to/godot-mono
rustup target add wasm32-unknown-unknown
make native          # Rust library, C# assembly and Godot import
make test            # Godot, WebAssembly and Worker checks
make package pages   # archives in dist/ and site in dist/pages/
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist/pages
```

To build the plugin on Windows x64, install .NET SDKs 8 and 9, PowerShell 7, stable Rust MSVC and the Visual C++ build tools. Run `pwsh -File tools/windows.ps1`. The script downloads Godot 4.7.2 .NET, verifies its SHA-256 checksum, builds the DLL and C# project, then tests generation and early shutdown. To use an existing installation, add `-Godot "C:\path\Godot_v4.7.2-stable_mono_win64_console.exe"`.

For Chromium tests, install Playwright for Node.js and its Chromium browser, then run these commands while the server is running.

```sh
PAGES_URL=http://127.0.0.1:8000/ node tests/site.cjs
ATELIER_URL=http://127.0.0.1:8000/atelier/ node tests/controls.cjs
ATELIER_URL=http://127.0.0.1:8000/atelier/ node tests/browser.cjs --render
ATELIER_URL=http://127.0.0.1:8000/atelier/ node tests/streaming.cjs
```

The [Pages workflow](.github/workflows/pages.yml) builds from `main` and deploys only `dist/pages`. On a fork, select **Settings → Pages → Source → GitHub Actions**, then run **Publier PIGG** in Actions. The site uses relative paths and needs only one branch. Local archives contain whichever native libraries are installed locally. The release workflow combines the two tested platforms.

Source code and assets retain their respective rights. See [third-party credits](THIRD-PARTY.txt).
