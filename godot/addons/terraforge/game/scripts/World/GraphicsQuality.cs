using Godot;

namespace TreasureDigger.World
{
    /// <summary>
    /// Graphics quality presets (Low / Medium / High), switchable at runtime (F2 or the
    /// menu) and saved in user://terraforge_settings.cfg. Medium is the default on phones, High on desktop.
    /// </summary>
    public partial class GraphicsQuality : Node
    {
        public enum Level { Low = 0, Medium = 1, High = 2 }

        public static GraphicsQuality Instance { get; private set; }
        public Level Current { get; private set; } = Level.High;

        [Export] public DirectionalLight3D Sun;
        [Export] public WorldEnvironment Environment;

        private const string SettingsPath = "user://terraforge_settings.cfg";

        public override void _Ready()
        {
            Instance = this;
            Apply((int)WorldManager.Instance.StartQuality);
        }

        public override void _ExitTree()
        {
            if (Instance == this) Instance = null;
        }

        public override void _UnhandledInput(InputEvent e)
        {
            if (e is InputEventKey k && k.Pressed && !k.Echo && k.PhysicalKeycode == Key.F2)
                Cycle();
        }

        public void Cycle() => Apply(((int)Current + 1) % 3);

        public void Apply(int levelIndex)
        {
            Current = (Level)levelIndex;
            var vp = GetViewport();
            var world = WorldManager.Instance;
            var env = Environment?.Environment;

            switch (Current)
            {
                case Level.Low:
                    // 3D at reduced resolution (bilinear upscale): little visible on a phone screen, much less
                    // GPU work. UI stays at full resolution.
                    vp.Scaling3DMode = Viewport.Scaling3DModeEnum.Bilinear;   // FSR 1.0 is Forward+-only (Godot 4.5, still in 4.7.2: « FSR1 3D scaling is only available when using the Forward+ renderer »)
                    vp.Scaling3DScale = 0.6f;
                    vp.Msaa3D = Viewport.Msaa.Disabled;
                    if (Sun != null) Sun.ShadowEnabled = false;
                    if (env != null) env.GlowEnabled = false;
                    world?.SetQuality(splitFactor: 1.15f, visibleDistance: 20000f, hexNear: 25f, hexDraw: 70f, detail: 0f, waterDetail: 0.2f);
                    world?.SetPropShadows(false);
                    break;
                case Level.Medium:
                    vp.Scaling3DMode = Viewport.Scaling3DModeEnum.Bilinear;   // FSR 1.0 is Forward+-only (Godot 4.5, still in 4.7.2: « FSR1 3D scaling is only available when using the Forward+ renderer »)
                    vp.Scaling3DScale = 0.75f;
                    vp.Msaa3D = Viewport.Msaa.Disabled;   // measured on a phone: MSAA + glow ~10-15 ms
                    if (Sun != null)
                    {
                        Sun.ShadowEnabled = true;
                        Sun.DirectionalShadowMode = DirectionalLight3D.ShadowMode.Orthogonal;
                        // (28 m, 40 before: the shadows cost 16 ms an image in the port on the player's phone, v111)
                        Sun.DirectionalShadowMaxDistance = 28f;
                    }
                    // Measured on a Mali-G57: glow ~8-10 ms, shadows ~7 ms (2048 map) at 50 % resolution.
                    RenderingServer.DirectionalShadowAtlasSetSize(1024, true);
                    // Hard edges (steps of 12 cm, fixed on the ground). Their flicker as the camera moved, the player's
                    // v95 remark, came from the floating origin 30 km away (WorldManager.OriginStep); the lightest
                    // soft filter dithered them with a pattern fixed on the screen, which crawled over them (measured
                    // with PROBE_SWEEP: leftover on the edges 12 against 5 for hard ones, 6.7 with 8 samples).
                    RenderingServer.DirectionalSoftShadowFilterSetQuality(RenderingServer.ShadowQuality.Hard);
                    if (Sun != null) Sun.ShadowBlur = 1f;
                    if (env != null) env.GlowEnabled = false;
                    world?.SetQuality(splitFactor: 1.3f, visibleDistance: 35000f, hexNear: 55f, hexDraw: 160f, detail: 0.8f, waterDetail: 0.25f);
                    world?.SetPropShadows(false);
                    break;
                default:
                    vp.Scaling3DMode = Viewport.Scaling3DModeEnum.Bilinear;   // FSR 1.0 is Forward+-only (Godot 4.5, still in 4.7.2: « FSR1 3D scaling is only available when using the Forward+ renderer »)
                    vp.Scaling3DScale = 0.9f;
                    vp.Msaa3D = Viewport.Msaa.Msaa4X;
                    if (Sun != null)
                    {
                        Sun.ShadowEnabled = true;
                        Sun.DirectionalShadowMode = DirectionalLight3D.ShadowMode.Parallel2Splits;
                        Sun.DirectionalShadowMaxDistance = 90f;
                    }
                    RenderingServer.DirectionalShadowAtlasSetSize(4096, true);
                    RenderingServer.DirectionalSoftShadowFilterSetQuality(RenderingServer.ShadowQuality.SoftLow);
                    if (Sun != null) Sun.ShadowBlur = 1.0f;
                    if (env != null) env.GlowEnabled = true;
                    world?.SetQuality(splitFactor: 2.0f, visibleDistance: 50000f, hexNear: 60f, hexDraw: 180f, detail: 1f, waterDetail: 0.3f);
                    world?.SetPropShadows(true);
                    break;
            }

            MaxScale = vp.Scaling3DScale;
            _dynScale = MaxScale;
        }

        // --- Dynamic resolution (phones): the 3D resolution follows the frame time, between 50 % and the
        // preset's scale, so a heavy view costs sharpness rather than smoothness. ---
        public static bool DynamicPaused;           // the benchmark measures at fixed settings
        public float MaxScale { get; private set; } = 1f;
        private float _dynScale = 1f;
        private double _acc; private int _frames;

        public override void _Process(double delta)
        {
            if (!OS.HasFeature("mobile") && System.Environment.GetEnvironmentVariable("TD_DYNRES") != "1") return;
            if (DynamicPaused) { _acc = 0; _frames = 0; return; }
            _acc += delta; _frames++;
            if (_acc < 1.0) return;
            double ms = _acc * 1000.0 / _frames;
            _acc = 0; _frames = 0;
            float target = _dynScale;
            if (ms > 1000.0 / 28.0) target -= ms > 1000.0 / 18.0 ? 0.1f : 0.05f;   // under 28 FPS: lower
            else if (ms < 1000.0 / 40.0) target += 0.05f;                            // above 40 FPS: raise
            target = Mathf.Clamp(target, 0.5f, MaxScale);
            if (Mathf.Abs(target - _dynScale) > 0.001f)
            {
                _dynScale = target;
                GetViewport().Scaling3DScale = _dynScale;
            }
        }

        public static string Label(Level l) => l switch { Level.Low => "Basse", Level.Medium => "Moyenne", _ => "Haute" };
    }
}
