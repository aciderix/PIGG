using Godot;

namespace TerraForge.World
{
    /// <summary>
    /// Ambiances (v118, proposals to the player after his AI « vision » images, docs/VISION.md): the light, colours, sky
    /// and haze of the world, as presets over the scene's environment: the sun (height, colour, strength), the
    /// tonemapping and colour adjustments, the ambient light, the glow, the aerial haze (fog) and the sky shader's
    /// colours, clouds, stars and disc. Nothing added to draw: settings only. Since v119 they are the stages of the day
    /// (WorldManager.DayCycle, the player: « brumeuse c'est petit matin, actuelle matin, tropicale midi,
    /// actuelle/tropicale après-midi, dorée soir + nuit »), blended from one to the next as the hour runs; TD_LOOK=name
    /// shows one alone (probes, which otherwise see the first, the scene as it is, unless TD_HOUR gives an hour).
    /// </summary>
    public partial class WorldManager
    {
        private sealed class Look
        {
            public string Name = "", Label = "";
            public float SunElevation = 38.3f;               // degrees above the horizon (the scene's: SetupSun)
            // the direction the light travels, set by the day (the sun's, or the moon's at night); zero: from SunElevation
            public Vector3 LightDir;
            public Color SunColor = new(1f, 0.94f, 0.83f);
            public float SunEnergy = 2.7f;
            public float Exposure = 0.95f, White = 6f;
            public float Saturation = 1.06f, Contrast = 1.08f, Brightness = 1f;
            public float AmbientEnergy = 0.7f;
            public float GlowIntensity = 0.25f, GlowBloom = 0.02f;
            public Color FogColor = new(0.62f, 0.82f, 1f);
            public float FogBegin = 1f, FogEnd = 1f, FogDensity = 0.75f;   // begin and end as factors of the usual ones
            // the haze taking the sky's colour in each direction (aerial perspective: golden toward a low sun, the horizon's
            // colour over the sea), and the sun's light scattered in it
            public float FogAerial, FogSunScatter;
            public Color Zenith = new(0.40f, 0.66f, 0.96f), Horizon = new(0.62f, 0.82f, 1f), SunGlowColor = new(1f, 0.86f, 0.62f);
            // the sky below the horizon, seldom seen (the sea hides it) but half of the ambient light: a warm ground there
            // gives walls and the undersides of eaves the light the sunlit ground sends back (none in this renderer)
            public Color Ground = new(0.62f, 0.82f, 1f);
            public float SunGlow = 0.45f, CloudCoverage = 0.46f;
            public Color CloudLight = new(1f, 1f, 1f), CloudShade = new(0.74f, 0.80f, 0.90f);
            // grading, a colour table after the tonemapping (one lookup in a pass the screen makes anyway): vibrance (more
            // colour where there is little: foliage, sea, sky; little more where there is much: roofs, orange soils, which
            // a plain saturation burns), and tints added to the darks and to the lights (cool shadows, warm lights)
            public float Vibrance;
            public Vector3 ShadowTint, LightTint;
            // the night (v119): the sun's (or moon's) disc in the sky, the stars, the windows and lanterns lit
            public float Disc = 6f, Stars, NightLights;
            // set by the day (v121), zero for an ambiance shown alone: where the sun is (the sky's glow follows it, not the
            // light, which is the moon's at night), its disc and the moon's (each its course, setting and rising in turn)
            public Vector3 SkySun, SunDiscDir, MoonDiscDir;
            public float SunDiscStrength, MoonDiscStrength;
            public Color SunDiscColor;
            // the warm band along the horizon on a low sun's side (sky.gdshader), 0 to 1, and its colour
            public float Sunset;
            public Color SunsetColor = new(1f, 0.45f, 0.2f);
            public bool Graded => Vibrance > 0.002f || ShadowTint.LengthSquared() > 1e-7f || LightTint.LengthSquared() > 1e-7f;

            public Look Clone() => (Look)MemberwiseClone();

            /// <summary>Between two ambiances (the day going from one stage to the next).</summary>
            public static Look Lerp(Look a, Look b, float t) => LerpInto(a, b, t, new Look());

            /// <summary>The same into a look kept for it (the day, each frame: nothing allocated).</summary>
            public static Look LerpInto(Look a, Look b, float t, Look o)
            {
                t = Mathf.Clamp(t, 0f, 1f);
                float F(float x, float y) => x + (y - x) * t;
                o.Name = t < 0.5f ? a.Name : b.Name; o.Label = t < 0.5f ? a.Label : b.Label;
                o.SunElevation = F(a.SunElevation, b.SunElevation); o.LightDir = a.LightDir.Lerp(b.LightDir, t);
                o.SunColor = a.SunColor.Lerp(b.SunColor, t); o.SunEnergy = F(a.SunEnergy, b.SunEnergy);
                o.Exposure = F(a.Exposure, b.Exposure); o.White = F(a.White, b.White);
                o.Saturation = F(a.Saturation, b.Saturation); o.Contrast = F(a.Contrast, b.Contrast); o.Brightness = F(a.Brightness, b.Brightness);
                o.AmbientEnergy = F(a.AmbientEnergy, b.AmbientEnergy);
                o.GlowIntensity = F(a.GlowIntensity, b.GlowIntensity); o.GlowBloom = F(a.GlowBloom, b.GlowBloom);
                o.FogColor = a.FogColor.Lerp(b.FogColor, t); o.FogBegin = F(a.FogBegin, b.FogBegin); o.FogEnd = F(a.FogEnd, b.FogEnd);
                o.FogDensity = F(a.FogDensity, b.FogDensity); o.FogAerial = F(a.FogAerial, b.FogAerial); o.FogSunScatter = F(a.FogSunScatter, b.FogSunScatter);
                o.Zenith = a.Zenith.Lerp(b.Zenith, t); o.Horizon = a.Horizon.Lerp(b.Horizon, t); o.SunGlowColor = a.SunGlowColor.Lerp(b.SunGlowColor, t);
                o.Ground = a.Ground.Lerp(b.Ground, t); o.SunGlow = F(a.SunGlow, b.SunGlow); o.CloudCoverage = F(a.CloudCoverage, b.CloudCoverage);
                o.CloudLight = a.CloudLight.Lerp(b.CloudLight, t); o.CloudShade = a.CloudShade.Lerp(b.CloudShade, t);
                o.Vibrance = F(a.Vibrance, b.Vibrance); o.ShadowTint = a.ShadowTint.Lerp(b.ShadowTint, t); o.LightTint = a.LightTint.Lerp(b.LightTint, t);
                o.Disc = F(a.Disc, b.Disc); o.Stars = F(a.Stars, b.Stars); o.NightLights = F(a.NightLights, b.NightLights);
                return o;
            }
        }

        private static readonly Look[] Looks =
        {
            // the scene as it is (v117): the morning (9 h 30) in the day
            new Look { Name = "actuelle", Label = "A · actuelle" },
            // bright tropical noon (the vision's quay and bay): a high strong sun, a deeper sky, foliage and sea revived (the
            // vibrance), a blue haze that sets the far hills back, fuller clouds
            new Look
            {
                Name = "tropicale", Label = "B · tropicale", SunElevation = 55f, SunColor = new Color(1f, 0.93f, 0.80f), SunEnergy = 3.4f, Exposure = 1.06f,
                Saturation = 1.0f, Contrast = 1.12f, AmbientEnergy = 0.65f, GlowIntensity = 0.35f, GlowBloom = 0.04f,
                Vibrance = 0.5f, ShadowTint = new Vector3(-0.01f, 0f, 0.03f), LightTint = new Vector3(0.03f, 0.012f, -0.02f),
                FogColor = new Color(0.68f, 0.82f, 0.96f), FogBegin = 0.5f, FogEnd = 0.8f, FogDensity = 0.85f, FogAerial = 0.6f, FogSunScatter = 0.1f,
                Zenith = new Color(0.15f, 0.43f, 0.92f), Horizon = new Color(0.66f, 0.84f, 1f), SunGlowColor = new Color(1f, 0.9f, 0.7f),
                Ground = new Color(0.58f, 0.52f, 0.40f), CloudCoverage = 0.55f, CloudShade = new Color(0.60f, 0.68f, 0.82f),
            },
            // late afternoon, golden (the vision's sunset vista and warm streets): a low sun, long shadows, gold light and
            // a warm haze, a blue sky overhead; the evening in the day
            new Look
            {
                Name = "doree", Label = "C · dorée", SunElevation = 24f, SunColor = new Color(1f, 0.80f, 0.56f), SunEnergy = 3.0f, Exposure = 1.04f,
                Saturation = 1.0f, Contrast = 1.12f, AmbientEnergy = 0.6f, GlowIntensity = 0.4f, GlowBloom = 0.05f,
                Vibrance = 0.35f, ShadowTint = new Vector3(-0.02f, 0f, 0.04f), LightTint = new Vector3(0.02f, 0.008f, -0.01f),
                FogColor = new Color(0.92f, 0.85f, 0.76f), FogBegin = 0.55f, FogEnd = 0.9f, FogDensity = 0.85f, FogAerial = 0.5f, FogSunScatter = 0.35f,
                Zenith = new Color(0.28f, 0.52f, 0.88f), Horizon = new Color(0.95f, 0.86f, 0.76f), SunGlowColor = new Color(1f, 0.72f, 0.42f), SunGlow = 0.9f,
                Ground = new Color(0.66f, 0.52f, 0.38f), CloudCoverage = 0.5f, CloudLight = new Color(1f, 0.86f, 0.68f), CloudShade = new Color(0.62f, 0.62f, 0.74f),
            },
            // humid tropics (the vision's misty mountains and jungle): softer light, a haze that comes close, more clouds;
            // the early morning in the day
            new Look
            {
                Name = "brumeuse", Label = "D · brumeuse", SunElevation = 42f, SunColor = new Color(1f, 0.95f, 0.88f), SunEnergy = 2.6f, Exposure = 1.04f,
                Saturation = 1.0f, Contrast = 1.04f, AmbientEnergy = 0.85f, GlowIntensity = 0.3f, GlowBloom = 0.03f,
                Vibrance = 0.3f, ShadowTint = new Vector3(0f, 0.01f, 0.02f),
                FogColor = new Color(0.74f, 0.86f, 0.90f), FogBegin = 0.25f, FogEnd = 0.75f, FogDensity = 0.9f, FogAerial = 0.3f, FogSunScatter = 0.15f,
                Zenith = new Color(0.42f, 0.60f, 0.84f), Horizon = new Color(0.80f, 0.88f, 0.92f),
                Ground = new Color(0.55f, 0.58f, 0.50f), CloudCoverage = 0.7f, CloudShade = new Color(0.72f, 0.78f, 0.84f),
            },
            // the night (v119): moonlight, cold and soft; a navy sky with its stars; a blue night haze; the colours faded as
            // the eye sees them at night, still readable (a game's night, not a black screen); windows and lanterns lit
            new Look
            {
                Name = "nuit", Label = "nuit", SunElevation = 40f, SunColor = new Color(0.62f, 0.72f, 1f), SunEnergy = 0.75f, Exposure = 1.2f,
                Saturation = 0.78f, Contrast = 1.04f, AmbientEnergy = 1.5f, GlowIntensity = 0.3f, GlowBloom = 0.02f,
                ShadowTint = new Vector3(-0.005f, 0.005f, 0.035f), LightTint = new Vector3(-0.015f, 0f, 0.02f),
                FogColor = new Color(0.10f, 0.14f, 0.24f), FogBegin = 0.45f, FogEnd = 0.85f, FogDensity = 0.85f, FogAerial = 0.4f,
                Zenith = new Color(0.04f, 0.07f, 0.16f), Horizon = new Color(0.12f, 0.17f, 0.30f), SunGlowColor = new Color(0.55f, 0.65f, 1f), SunGlow = 0.25f,
                Ground = new Color(0.12f, 0.15f, 0.24f), CloudCoverage = 0.4f, CloudLight = new Color(0.30f, 0.34f, 0.46f), CloudShade = new Color(0.08f, 0.10f, 0.16f),
                Disc = 2.2f, Stars = 1f, NightLights = 1f,
            },
        };

        /// <summary>An ambiance by its name; also the afternoon, halfway between the morning and noon (the player's
        /// « actuelle/tropicale »).</summary>
        private static Look FindLook(string name)
        {
            if (name == "apresmidi") return _afternoon ??= MakeAfternoon();
            foreach (var l in Looks) if (l.Name == name) return l;
            return null;
        }

        private static Look _afternoon;
        private static Look MakeAfternoon()
        {
            var l = Look.Lerp(FindLook("actuelle"), FindLook("tropicale"), 0.5f);
            l.Name = "apresmidi";
            l.Label = "après-midi";
            return l;
        }

        private Look _look;
        private bool _lookInit;

        /// <summary>The ambiance shown: its name (the probes' TD_LOOK) and its label (the report).</summary>
        public string LookName => EnsureLook().Name;
        public string LookLabel => EnsureLook().Label;

        /// <summary>The first time: the day (its hour as kept, TD_HOUR for the probes), or one ambiance alone (TD_LOOK; the
        /// probes without TD_HOUR: the first, so that their pictures stay comparable).</summary>
        private Look EnsureLook()
        {
            if (_lookInit) return _look;
            _lookInit = true;
            string want = System.Environment.GetEnvironmentVariable("TD_LOOK");
            bool probe = !string.IsNullOrEmpty(System.Environment.GetEnvironmentVariable("PROBE_MODE"));
            if (probe) _daySaveQuiet = true;   // (the probes never write the settings)
            if (!string.IsNullOrEmpty(want) || (probe && string.IsNullOrEmpty(System.Environment.GetEnvironmentVariable("TD_HOUR"))))
            {
                var l = FindLook(string.IsNullOrEmpty(want) ? "actuelle" : want);
                if (l == null) { GD.PrintErr($"[look] unknown look {want}"); l = Looks[0]; }
                _dayCycle = false;
                _look = l;
                _gradeA = _gradeB = l;
                _gradeT = 0f;
                return _look;
            }
            _dayCycle = true;
            InitDay();
            _look = DayLook(_hour);
            return _look;
        }

        /// <summary>One ambiance alone, now (the probes: TD_LOOK, PROBE_LOOKS): the day stops.</summary>
        public void SetLook(string name, bool save = false)
        {
            EnsureLook();
            var l = FindLook(name);
            if (l == null) { GD.PrintErr($"[look] unknown look {name}"); return; }
            _dayCycle = false;
            _look = l;
            _gradeA = _gradeB = l;
            _gradeT = 0f;
            ConfigureEnvironment();
        }

        // --- the grading table: one 32^3 texture, its texels updated as the day goes from one stage to the next

        private const int GradeN = 32;
        private ImageTexture3D _gradeTex;
        private readonly System.Collections.Generic.Dictionary<string, byte[]> _gradeBytes = new();
        private Look _gradeA, _gradeB;          // the two stages the grading comes from, and how far between them
        private float _gradeT;
        private Look _gradeShownA, _gradeShownB;
        private float _gradeShownT = -1f;

        /// <summary>A look's colour table, red along x, green along y, blue across the slices, on the colours as the screen
        /// shows them (after the tonemapping); kept per stage.</summary>
        private byte[] GradeBytes(Look l)
        {
            if (_gradeBytes.TryGetValue(l.Name, out var have)) return have;
            const int n = GradeN;
            var bytes = new byte[n * n * n * 3];
            for (int b = 0; b < n; b++)
                for (int g = 0; g < n; g++)
                    for (int r = 0; r < n; r++)
                    {
                        // (the texel centres: the lookup interpolates between them)
                        var c = new Vector3((r + 0.5f) / n, (g + 0.5f) / n, (b + 0.5f) / n);
                        float y = c.X * 0.2126f + c.Y * 0.7152f + c.Z * 0.0722f;
                        float hi = Mathf.Max(c.X, Mathf.Max(c.Y, c.Z)), lo = Mathf.Min(c.X, Mathf.Min(c.Y, c.Z));
                        float sat = hi > 1e-4f ? (hi - lo) / hi : 0f;
                        var grey = new Vector3(y, y, y);
                        var o = grey + (c - grey) * (1f + l.Vibrance * (1f - sat));
                        o += l.ShadowTint * (1f - y) * (1f - y) + l.LightTint * y * y;
                        int k = ((b * n + g) * n + r) * 3;
                        bytes[k] = (byte)Mathf.RoundToInt(Mathf.Clamp(o.X, 0f, 1f) * 255f);
                        bytes[k + 1] = (byte)Mathf.RoundToInt(Mathf.Clamp(o.Y, 0f, 1f) * 255f);
                        bytes[k + 2] = (byte)Mathf.RoundToInt(Mathf.Clamp(o.Z, 0f, 1f) * 255f);
                    }
            _gradeBytes[l.Name] = bytes;
            return bytes;
        }

        /// <summary>The grading for the stages shown: none where the look is ungraded (the scene's own look, exactly), else
        /// the table between the two stages, rebuilt only when the day has moved on enough (1/48 of the way).</summary>
        private void UpdateGrade(Environment env)
        {
            var a = _gradeA ?? _look;
            var b = _gradeB ?? a;
            float t = Mathf.Clamp(_gradeT, 0f, 1f);
            bool used = (a.Graded && t < 0.999f) || (b.Graded && t > 0.001f);
            if (!used)
            {
                env.AdjustmentColorCorrection = null;
                return;
            }
            if (_gradeTex != null && a == _gradeShownA && b == _gradeShownB && Mathf.Abs(t - _gradeShownT) < 1f / 48f)
            {
                env.AdjustmentColorCorrection = _gradeTex;
                return;
            }
            const int n = GradeN;
            var slices = GradeSlices(a, b, t);
            if (_gradeTex == null)
            {
                _gradeTex = new ImageTexture3D();
                _gradeTex.Create(Image.Format.Rgb8, n, n, n, false, slices);
            }
            else _gradeTex.Update(slices);
            _gradeShownA = a;
            _gradeShownB = b;
            _gradeShownT = t;
            env.AdjustmentColorCorrection = _gradeTex;
        }

        private Godot.Collections.Array<Image> GradeSlices(Look a, Look b, float t)
        {
            const int n = GradeN;
            byte[] ba = GradeBytes(a), bb = a == b ? ba : GradeBytes(b);
            var slices = new Godot.Collections.Array<Image>();
            var slice = new byte[n * n * 3];
            for (int s = 0; s < n; s++)
            {
                int o = s * n * n * 3;
                if (a == b || t <= 0f) System.Array.Copy(ba, o, slice, 0, slice.Length);
                else if (t >= 1f) System.Array.Copy(bb, o, slice, 0, slice.Length);
                else for (int i = 0; i < slice.Length; i++) slice[i] = (byte)(ba[o + i] + (bb[o + i] - ba[o + i]) * t + 0.5f);
                slices.Add(Image.CreateFromData(n, n, false, Image.Format.Rgb8, slice));
            }
            return slices;
        }

        private Look _skyShown;

        private Vector3 _skySunShown;

        /// <summary>The sky as it was last set, still close enough (its colours within 0.006, the sun within a degree): each
        /// change has its ambient light recomputed over several frames.</summary>
        private bool SkySame(Look a, Look b, Vector3 sunToward)
        {
            if (b == null) return false;
            static bool C(Color x, Color y) => Mathf.Abs(x.R - y.R) + Mathf.Abs(x.G - y.G) + Mathf.Abs(x.B - y.B) < 0.006f;
            return C(a.Zenith, b.Zenith) && C(a.Horizon, b.Horizon) && C(a.Ground, b.Ground) && C(a.SunGlowColor, b.SunGlowColor)
                && C(a.CloudLight, b.CloudLight) && C(a.CloudShade, b.CloudShade) && C(a.SunColor, b.SunColor)
                && Mathf.Abs(a.SunGlow - b.SunGlow) < 0.004f && Mathf.Abs(a.CloudCoverage - b.CloudCoverage) < 0.004f
                && Mathf.Abs(a.Stars - b.Stars) < 0.004f && Mathf.Abs(a.Sunset - b.Sunset) < 0.01f && C(a.SunsetColor, b.SunsetColor)
                && sunToward.Dot(_skySunShown) > 0.99985f;
        }

        /// <summary>Applies the ambiance over the environment (after ConfigureEnvironment: the haze's begin and end are
        /// factors of the usual ones, and the colour it returns to out of the water is the look's).</summary>
        private void ApplyLook()
        {
            var l = EnsureLook();
            var env = Environment?.Environment;
            if (env == null) return;
            if (Sun != null)
            {
                var dir = l.LightDir;
                if (dir.LengthSquared() < 1e-6f)
                {
                    var flat = new Vector3(-0.55f, 0f, -0.56f).Normalized();
                    float e = Mathf.DegToRad(l.SunElevation);
                    dir = new Vector3(flat.X * Mathf.Cos(e), -Mathf.Sin(e), flat.Z * Mathf.Cos(e));
                }
                dir = dir.Normalized();
                Sun.Basis = Basis.LookingAt(dir, Mathf.Abs(dir.Y) > 0.999f ? Vector3.Forward : Vector3.Up);
                SetCanopySun(-dir);   // (trial « canopée »: the trees on a slope turned from the sun in its shade)
                // (the sky does not read this light, v120: it moves every frame; the sky has the sun by steps)
                Sun.SkyMode = DirectionalLight3D.SkyModeEnum.LightOnly;
                Sun.LightColor = l.SunColor;
                // (none at the moment the sun hands over to the moon; the light stays there, hidden it would be another
                // version of every shader to compile, a freeze on the phone)
                Sun.LightEnergy = l.SunEnergy;
            }
            env.TonemapExposure = l.Exposure;
            env.TonemapWhite = l.White;
            env.AdjustmentEnabled = true;
            env.AdjustmentSaturation = l.Saturation;
            env.AdjustmentContrast = l.Contrast;
            env.AdjustmentBrightness = l.Brightness;
            env.AmbientLightEnergy = l.AmbientEnergy;
            env.GlowIntensity = l.GlowIntensity;
            env.GlowBloom = l.GlowBloom;
            UpdateGrade(env);
            _airFogColor = l.FogColor;
            _airFogBegin *= l.FogBegin;
            _airFogEnd *= l.FogEnd;
            if (!_underwater)
            {
                env.FogLightColor = l.FogColor;
                env.FogDepthBegin = _airFogBegin;
                env.FogDepthEnd = _airFogEnd;
                env.FogDensity = l.FogDensity;
                env.FogAerialPerspective = l.FogAerial;
                env.FogSunScatter = l.FogSunScatter;
            }
            // (the sky only when it changed: each change has its ambient light recomputed over several frames, and set again
            // every 2 s with the same values it never finished, the probes' views stayed in the night's light)
            // (the sky's glow where the sun is, under the horizon too: at dusk it stays in the west, not jumping to the moon)
            var toward = l.SkySun.LengthSquared() > 0.5f ? l.SkySun.Normalized()
                : Sun != null ? Sun.Basis.Z.Normalized() : new Vector3(0.5499f, 0.6199f, 0.5599f);
            if (env.Sky?.SkyMaterial is ShaderMaterial sky && !SkySame(l, _skyShown, toward))
            {
                _skyShown = l.Clone();
                _skySunShown = toward;
                sky.SetShaderParameter("sun_dir", toward);
                sky.SetShaderParameter("sun_color", l.SunColor);
                sky.SetShaderParameter("zenith_color", l.Zenith);
                sky.SetShaderParameter("horizon_color", l.Horizon);
                sky.SetShaderParameter("ground_color", l.Ground);
                sky.SetShaderParameter("sun_glow_color", l.SunGlowColor);
                sky.SetShaderParameter("sun_glow", l.SunGlow);
                sky.SetShaderParameter("cloud_coverage", l.CloudCoverage);
                sky.SetShaderParameter("cloud_light", l.CloudLight);
                sky.SetShaderParameter("cloud_shade", l.CloudShade);
                sky.SetShaderParameter("stars", l.Stars);
                sky.SetShaderParameter("sunset", l.Sunset);
                sky.SetShaderParameter("sunset_color", l.SunsetColor);
            }
            // the sea's and the rivers' reflection of the sky: the same sky
            foreach (var water in new[] { _waterMaterial, FreshwaterMaterial })
            {
                water?.SetShaderParameter("sky_zenith", l.Zenith);
                water?.SetShaderParameter("sky_horizon", l.Horizon);
            }
            ApplyInsideLight(l);
            // the windows and lanterns lit at night (town_kit, town_kit_glass)
            if (Mathf.Abs(l.NightLights - _nightShown) > 0.001f)
            {
                _nightShown = l.NightLights;
                RenderingServer.GlobalShaderParameterSet("night_lights", l.NightLights);
            }
        }

        private float _nightShown = -1f;
        private Vector3 _roomSkyShown = new(-1f, -1f, -1f), _roomLampShown = new(-1f, -1f, -1f);

        // the light inside the houses (v120): by day the sky's share and the warm one's (the lamps and the sun coming in by
        // the windows), as measured on a laid inside against the room painted behind the same window (terraforge probe, TD_NOINT,
        // PROBE_HOURS); at night the lamps of a house lit then, NightLampBoost times brighter (its windows then glow against
        // the moonlit walls), and the painted room's lamp light matched to them
        private const float LampShare = 0.45f, DayGain = 1.1f, NightLampPainted = 1.1f, NightLampBoost = 3f, LampEnergy = 1.1f;
        private static readonly Color LampColor = new(1f, 0.82f, 0.6f);
        private static float _skyRef = -1f;

        /// <summary>The sky's light reaching inside a house at this hour (linear, its colour kept), the morning's as 1.</summary>
        private static Vector3 InsideSky(Look l)
        {
            static Vector3 Lin(Color c) { var k = c.SrgbToLinear(); return new Vector3(k.R, k.G, k.B); }
            var v = (Lin(l.Zenith) + 2f * Lin(l.Horizon) + Lin(l.Ground)) * 0.25f * l.AmbientEnergy;
            return v;
        }

        private static float Lum(Vector3 v) => v.X * 0.2126f + v.Y * 0.7152f + v.Z * 0.0722f;

        /// <summary>The lamps' strength at this point of the day: the day's, and NightLampBoost times it at night.</summary>
        public float LampLevel => 1f + (NightLampBoost - 1f) * (_look?.NightLights ?? 0f);

        /// <summary>The globals the windows read (room_sky, room_lamp) and the laid insides' lamps.</summary>
        private void ApplyInsideLight(Look l)
        {
            if (_skyRef < 0f) _skyRef = Lum(InsideSky(FindLook("actuelle")));
            var sky = InsideSky(l) / _skyRef * (1f - LampShare) * DayGain;
            var lc = LampColor.SrgbToLinear();
            float night = l.NightLights;
            var lamp = new Vector3(lc.R, lc.G, lc.B) / Lum(new Vector3(lc.R, lc.G, lc.B)) * (LampShare * DayGain * (1f - night) + NightLampPainted * night);
            if ((sky - _roomSkyShown).LengthSquared() > 1e-6f)
            {
                _roomSkyShown = sky;
                RenderingServer.GlobalShaderParameterSet("room_sky", sky);
            }
            if ((lamp - _roomLampShown).LengthSquared() > 1e-6f)
            {
                _roomLampShown = lamp;
                RenderingServer.GlobalShaderParameterSet("room_lamp", lamp);
            }
        }

        // --- the discs of the sun and of the moon: far quads, moved every frame with the camera and their courses

        private sealed class DiscQuad
        {
            public MeshInstance3D Mi;
            public ShaderMaterial Mat;
            public float Strength = -1f;
            public Color Color;
        }

        private DiscQuad _sunDisc, _moonDisc;
        private const float SunDiscRadius = 0.0346f;    // radians (the sky shader's former disc: 2°)
        private const float MoonDiscRadius = 0.026f;
        private static readonly Color MoonColor = new(0.86f, 0.9f, 1f);

        private DiscQuad MakeDisc(string name, float halo)
        {
            var mat = new ShaderMaterial { Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/sun_disc.gdshader") };
            mat.SetShaderParameter("halo", halo);
            var mi = new MeshInstance3D
            {
                Name = name,
                Mesh = new QuadMesh { Size = Vector2.One },
                MaterialOverride = mat,
                CastShadow = GeometryInstance3D.ShadowCastingSetting.Off,
                ExtraCullMargin = 16384f,
            };
            AddChild(mi);
            return new DiscQuad { Mi = mi, Mat = mat };
        }

        /// <summary>A disc just inside the camera's far end in that direction (the sea and the hills in front of it hide it
        /// as it sets), of that strength and colour.</summary>
        private void PlaceDisc(DiscQuad q, Vector3 toward, float radius, float strength, Color color)
        {
            bool on = strength > 0.01f && toward.LengthSquared() > 0.5f;
            q.Mi.Visible = on;
            if (!on) return;
            float d = Camera.Far * 0.9f;
            float size = 4f * d * Mathf.Tan(radius);
            q.Mi.GlobalTransform = new Transform3D(Basis.Identity.Scaled(new Vector3(size, size, size)), Camera.GlobalPosition + toward.Normalized() * d);
            if (Mathf.Abs(strength - q.Strength) > 0.002f || !color.IsEqualApprox(q.Color))
            {
                q.Strength = strength;
                q.Color = color;
                q.Mat.SetShaderParameter("strength", strength);
                q.Mat.SetShaderParameter("disc_color", new Vector3(color.R, color.G, color.B));
            }
        }

        /// <summary>Each frame: the sun's disc and the moon's where the day puts them (v121: the sun sets to the end behind the
        /// horizon, the moon rises in the east as the sky darkens; v120 dimmed the sun's two degrees early and moved the one
        /// disc to the moon at once, the player: « le soleil à moitié visible à l'horizon puis a disparu d'un coup, la lune
        /// apparue d'un coup »); an ambiance shown alone: one disc where its light comes from.</summary>
        private void UpdateSunDisc()
        {
            if (Sun == null || Camera == null || _look == null) return;
            _sunDisc ??= MakeDisc("SunDisc", 0.35f);
            _moonDisc ??= MakeDisc("MoonDisc", 0.5f);
            var l = _look;
            bool day = l.SunDiscDir.LengthSquared() > 0.5f;
            PlaceDisc(_sunDisc, day ? l.SunDiscDir : Sun.Basis.Z, SunDiscRadius, day ? l.SunDiscStrength : l.Disc, day ? l.SunDiscColor : l.SunColor);
            PlaceDisc(_moonDisc, l.MoonDiscDir, MoonDiscRadius, day ? l.MoonDiscStrength : 0f, MoonColor);
        }
    }
}
