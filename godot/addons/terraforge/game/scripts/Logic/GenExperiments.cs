using System;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// Terrain shaping applied after the hydrology (the river beds are cut afterwards, through whatever this
    /// adds). The environment variable TD_GEN switches features for A/B renders:
    ///  * ravines (on; "noravines" turns them off): gullies and sharp spurs running down the slopes, branching
    ///    (stripes that follow the downhill direction, blended across a jittered grid with a phase-preserving
    ///    sum, three octaves, each bending toward the gullies of the previous one);
    ///  * coasts (experiment, "coasts"; tried on in v55, dropped: cliffs inside coves, blocky sea stacks): cliffs on the coasts exposed to the trade-wind swell and on headlands,
    ///    coves and pocket beaches between them, beaches and estuaries kept at the river mouths, a strip of
    ///    rubble and sand at the cliff foot, sea stacks offshore.
    /// The downhill direction comes from the island's hydrology grid (eroded relief, ~20-70 m cells).
    /// </summary>
    public static class GenExperiments
    {
        public static readonly string Flags = Environment.GetEnvironmentVariable("TD_GEN") ?? "";
        public static readonly bool Ravines = !Flags.Contains("noravines");
        public static readonly bool Coasts = Flags.Contains("coasts");   // off: cliffs inside coves, odd sea stacks (v55)
        // Sea cliffs (CoastCliffs) and the relief of the gorges below waterfalls: on since v62, the player tests them
        // in game; TD_GEN=ref (the "before" of the probes), nocliffs or nogorges turns them off.
        public static readonly bool Cliffs = !Flags.Contains("nocliffs") && !Flags.Contains("ref");
        public static readonly bool Gorges = !Flags.Contains("nogorges") && !Flags.Contains("ref");
        // Round coves behind the cliffed coasts (CoastCliffs.Bowl, 18 November): TD_GEN=nobowls turns them off.
        public static readonly bool Bowls = Cliffs && !Flags.Contains("nobowls") && !Flags.Contains("geo");
        // The rock decides the coast (Geology, 18 November, experiment "geo", see docs/recherches/criques.md): bays in the
        // soft lava flows, headlands on the hard ones, narrow inlets along the faults and the dykes' contacts, dykes
        // standing out in ribs. Replaces the round coves and the cliff line's random coves.
        public static readonly bool Geo = Cliffs && Flags.Contains("geo");
        public static readonly bool RavinesNoFade = Flags.Contains("ravnofade");   // test only: v51 behaviour
        // test only: the cliffs without their scree aprons, or without the gullies and ribs of the face
        public static readonly bool NoScree = Flags.Contains("noscree");
        public static readonly bool NoGully = Flags.Contains("nogully");
        public static readonly bool Any = Ravines || Coasts || Cliffs;
        // Trials on the island shape (30 November, docs/essais/phase3.md section 2.2), measured against the real islands
        // (tools/reel): "vallees", a longer and stronger stream-power erosion (valley floors near the sea, concave river
        // profiles); "cretes", the kilometre-scale bumps of the relief turned down (the valleys and ridges show);
        // "allonge", each island stretched along a rift axis (elongation 1.6 to 2.4, area kept).
        public static readonly bool Valleys = Flags.Contains("vallees");
        public static readonly bool Ridges = Flags.Contains("cretes");
        public static readonly bool Elongate = Flags.Contains("allonge");
        // "grain": the detail of the relief follows the slope and the shape of the ground like the real islands' (TerrainSampler)
        public static readonly bool Grain = Flags.Contains("grain");
        /// <summary>The waterfalls placed as before v145 (by the steepness of a reach and drawn heights, 1 700 steps on the
        /// Île Mère), for the probes' before / after: TD_GEN=chutesvieilles (docs/essais/phase3.md section 3.5).</summary>
        public static readonly bool OldFalls = Flags.Contains("chutesvieilles");
        /// <summary>
        /// Trial "squelette" (docs/essais/phase3.md section 2.13; the player: « branche une version pour tester »): the Île
        /// Mère's relief made like the real high islands' (SkeletonRelief: skeleton, edifice and erosion of the prototype
        /// calibrated on 39 real islands) in place of its Unity shape and its kilometre-scale detail; the rivers, lakes,
        /// cliffs, places and the hunt are worked out on it as before. TD_GEN=squelette, or the « Relief » button in game
        /// (kept in user://terraforge_settings.cfg, the world made again). A world of its own: IslandSystem.ParamsHash changes with it
        /// (terrain and river caches, the hunt, the digs and the explored map apart).
        /// </summary>
        public static bool Squelette { get; private set; } = Flags.Contains("squelette") || Flags.Contains("decoupe") || Flags.Contains("spectacle")
                                                              || Flags.Contains("jeureel") || Flags.Contains("piste2") || Flags.Contains("piste3");
        /// <summary>Trial "découpe" (section 2.15; the player: « un littoral parfois plus irrégulier, déchiqueté (à
        /// tester) »): with the trial relief, the Île Mère's coast always rugged (its roughness drawn from the most rugged
        /// real coasts, the drowned valleys left open, the sea lower while they were cut, more lava deltas); otherwise never,
        /// so that the two can be compared on the same island. TD_GEN=decoupe, or the « Relief » button's third state.</summary>
        public static bool Decoupe { get; private set; } = Flags.Contains("decoupe");
        /// <summary>Trial "spectaculaire" (docs/essais/phase3.md section 2.22; the player, after the v138: « rien de
        /// visuellement wahoo », « la moyenne moyenne moyennée », then « Teste »): with the trial relief, what makes the
        /// game's own islands impressive brought to the real islands' (SkeletonRelief.Params.Spectacle: a hero massif,
        /// sharp crests, valley lakes; bare rock over the upper slopes, TerrainSampler.AttachRelief). TD_GEN=spectacle, or
        /// the « Relief » button's third state.</summary>
        public static bool Spectacle { get; private set; } = Flags.Contains("spectacle");
        /// <summary>Trial "jeu + réel" (docs/essais/phase3.md section 2.23; the player, after the v139: « Teste d'appliquer
        /// du réel à mon relief "jeu" »): the game's own Île Mère, its outline, massif, bays and lakes, worn by the erosion
        /// calibrated on the real islands (SkeletonRelief.FromGame) in place of its kilometre-scale noise. TD_GEN=jeureel,
        /// or the « Relief » button's second state.</summary>
        public static bool JeuReel { get; private set; } = Flags.Contains("jeureel");
        /// <summary>
        /// The game relief's noise (docs/essais/phase3.md sections 2.24 and 2.25; the player: « comme un bruit dans les
        /// différences de hauteur », then « montre-moi les différentes pistes en jeu »): 0, the game's relief as it is; 1,
        /// its kilometre-scale detail halved (TerrainSampler); 2, the same relief drained by a light erosion
        /// (SkeletonRelief.FromGame); 3, the same detail drawn along the slope (SkeletonRelief.FromGameOriented).
        /// TD_GEN=piste1..piste3, or the « Relief » button.
        /// </summary>
        public static int Piste { get; private set; } = FlagPiste();
        private static int FlagPiste()
        {
            for (int k = 3; k >= 1; k--) if (Flags.Contains("piste" + k)) return k;
            return 0;
        }
        public static void SetSquelette(bool on, bool decoupe = false, bool spectacle = false, bool jeuReel = false, int piste = 0)
        {
            // (TD_GEN=reliefjeu: the game's relief as drawn, whatever the settings say; piste 2 is the default since v145)
            if (Flags.Contains("reliefjeu")) { on = false; piste = 0; }
            Piste = FlagPiste() > 0 ? FlagPiste() : Math.Clamp(piste, 0, 3);
            Squelette = on || Piste >= 2 || Flags.Contains("squelette") || Flags.Contains("decoupe") || Flags.Contains("spectacle") || Flags.Contains("jeureel");
            Decoupe = (on && decoupe) || Flags.Contains("decoupe");
            Spectacle = (on && spectacle) || Flags.Contains("spectacle");
            JeuReel = (on && jeuReel) || Flags.Contains("jeureel");
        }
        /// <summary>Appended to the hydrology cache's key: the trials that change the rivers are never read as the normal
        /// ones (relief changes are caught by HydroCache.ReliefPrint as well).</summary>
        public static string HydroKey => (OrographicRain.On ? "_pluie" : "") + (Valleys ? "_vallees2" : "") + (Ridges ? "_cretes" : "")
                                         + (Elongate ? "_allonge" : "") + (Grain ? "_grain" : "") + (OldFalls ? "_chutesvieilles" : "")
                                         + (Squelette ? "_squelette2" : "")    // (2: the river grid on the relief's 60 m cells)
                                         + (Decoupe ? "_decoupe" : "") + (Spectacle ? "_spectacle" : "") + (JeuReel ? "_jeureel" : "")
                                         + (Piste > 0 ? "_" + PisteTag(Piste) : "");
        /// <summary>A piste's name in the keys of its relief, its rivers and its saves, with its revision when its relief
        /// changed (v143: piste 2 cut into valleys instead of slid into planes, phase3.md section 2.27; v144: its detail turned
        /// down the slope, section 2.28): nothing made with an earlier one is read back.</summary>
        public static string PisteTag(int piste) => piste == 2 ? "piste2r3" : "piste" + piste;
        /// <summary>Appended to the terrain caches' keys (an experiment never reads normal terrain back).</summary>
        public static string CacheKey => (Flags.Length == 0 ? "" : "_x" + Flags.Replace(",", "").Replace(" ", ""))
                                         + (IslandHydrology.TrialRivers ? "_bwb" : "");   // (the Blendworks trial's banks, v124)

        /// <summary>Coasts (before the rivers: they cut notches through the cliffs).</summary>
        public static float ApplyCoasts(IslandHydrology hy, double x, double z, float h)
        {
            if (!Coasts || !hy.GridGradient(x, z, out float gx, out float gz)) return h;
            return Coast(hy, x, z, h, gx, gz);
        }

        /// <summary>
        /// Ravines, added after the river beds and faded out near every river: a gully floor (down to ~25 m)
        /// must never dig under the water (rivers floated over trenches, or flew over ravines crossing them).
        /// Nothing within 2.5 half widths + 12 m of a river's centre line, in full beyond + 80 m.
        /// </summary>
        public static float RavinesFaded(IslandHydrology hy, double x, double z, float h, float riverKeep)
        {
            if (!Ravines || !hy.GridGradient(x, z, out float gx, out float gz)) return 0f;
            float fade = RavinesNoFade ? 1f : riverKeep;
            if (fade <= 0f) return 0f;
            return RavineOffset(hy, x, z, h, gx, gz) * fade;
        }

        // ------------------------------------------------------------------ ravines

        // (v56: shallower, the finer octaves especially, and less pointed spurs: the slopes looked lumpy all over)
        private static readonly (float L, float A)[] Octaves = { (260f, 16f), (95f, 4.5f), (34f, 1.3f) };

        /// <summary>Debug: the octaves of the ravines at a point.</summary>
        public static string RavineDebug(IslandHydrology hy, double x, double z, float h)
        {
            if (!hy.GridGradient(x, z, out float gx, out float gz)) return "no gradient";
            float s = MathF.Sqrt(gx * gx + gz * gz);
            Stripes(hy, x, z, Octaves[0].L, 0f, 0f, 1301u, out _, out _, out _, out float sAvg);
            float amp = SmoothStep(0.12f, 0.55f, sAvg) * SmoothStep(8f, 80f, h);
            var sb = new System.Text.StringBuilder($"slope {s:0.00} mean {sAvg:0.00} amp {amp:0.00}:");
            float bendX = 0f, bendZ = 0f; uint o = 0;
            foreach (var (L, A) in Octaves)
            {
                float v = Stripes(hy, x, z, L, bendX, bendZ, 1301u + o++, out float sinPh, out float ax, out float az);
                float prof = v > 0f ? MathF.Pow(v, 0.8f) : -MathF.Pow(-v, 1.35f);
                sb.Append($" [L{L:0} v {v:0.00} prof {prof * A:0.0} bend {bendX:0.00},{bendZ:0.00}]");
                bendX = ax * sinPh * 0.6f; bendZ = az * sinPh * 0.6f;
            }
            return sb.ToString();
        }

        /// <summary>
        /// Depth of the gullies: their amplitude follows the slope averaged over the first octave's cells (~260 m),
        /// not the slope at the point, which drops to zero on every crest line within a few metres: the gullies
        /// stopped there in a wall up to 20 m high.
        /// </summary>
        public static float RavineOffset(IslandHydrology hy, double x, double z, float h, float gx, float gz)
        {
            float hAmp = SmoothStep(8f, 80f, h);
            if (hAmp <= 0f) return 0f;
            float total = 0f, bendX = 0f, bendZ = 0f, amp = 0f;
            uint o = 0;
            foreach (var (L, A) in Octaves)
            {
                float v = Stripes(hy, x, z, L, bendX, bendZ, 1301u + o, out float sinPh, out float ax, out float az, out float sl);
                if (o++ == 0)
                {
                    amp = SmoothStep(0.12f, 0.55f, sl) * hAmp;
                    if (amp <= 0f) return 0f;
                }
                // +1: spur crest (sharpened), -1: gully floor (rounded)
                float prof = v > 0f ? MathF.Pow(v, 0.8f) : -MathF.Pow(-v, 1.35f);
                total += prof * A;
                // the next octave's gullies bend toward this octave's gully floors (tributaries)
                bendX = ax * sinPh * 0.6f;
                bendZ = az * sinPh * 0.6f;
            }
            return total * amp;
        }

        /// <summary>
        /// Stripes running down the island's slopes, <paramref name="L"/> metres apart (see <see cref="Stripes"/>): +1 on
        /// a stripe's middle line, -1 halfway between two, the same value all down a slope. The sea cliffs' gullies.
        /// </summary>
        public static float DownhillStripes(IslandHydrology hy, double x, double z, float L, uint seed)
            => Stripes(hy, x, z, L, 0f, 0f, seed, out _, out _, out _);

        /// <summary>
        /// Stripes parallel to the downhill direction (wavelength L across the slope). Each cell of a jittered
        /// grid carries a wave oriented by the slope at its point; waves are summed as unit complex numbers
        /// weighted by distance and the result normalised: constant contrast, continuous stripes.
        /// The weight falls to exactly zero before any cell outside the 3 x 3 window could reach the point (points
        /// jittered within the middle 40 % of their cell, kernel radius 1.15 cells): a Gaussian there still gave a
        /// cell 5-11 % of the weight as it left the window, and the relief jumped by up to 10 m (vertical walls
        /// drawn as giant teeth). Where the waves cancel out, the contrast fades instead of pinching.
        /// </summary>
        private static float Stripes(IslandHydrology hy, double x, double z, float L, float bendX, float bendZ, uint seed,
            out float sinPh, out float ax, out float az)
            => Stripes(hy, x, z, L, bendX, bendZ, seed, out sinPh, out ax, out az, out _);

        /// <summary>A cell of the stripes' jittered grid: its point, and the island's slope there. The same for every point round it, and a
        /// terrain node asks for the same few at each of its vertices: each thread keeps the last ones.</summary>
        private struct StripeCell
        {
            public long Cx, Cz;
            public uint Seed;
            public float L;
            public int Run;            // kept since the last change of island (_stripesRun): older ones are no longer good
            public bool Known, Ok;     // its slope looked up; there is one there
            public double Px, Pz, Sg;
            public float Sgx, Sgz, Flat, Turn;
        }
        private const int StripeCells = 512;
        [ThreadStatic] private static StripeCell[] _stripes;
        [ThreadStatic] private static float[] _stripesOf;   // the heights they were read from (IslandHydrology.Height, set once)
        [ThreadStatic] private static int _stripesRun;

        /// <summary><paramref name="slope"/>: mean slope of the cells, weighted like the waves (smooth at the scale L).</summary>
        private static float Stripes(IslandHydrology hy, double x, double z, float L, float bendX, float bendZ, uint seed,
            out float sinPh, out float ax, out float az, out float slope)
        {
            double fx = x / L, fz = z / L;
            long ix = (long)Math.Floor(fx), iz = (long)Math.Floor(fz);
            double sc = 0, ss = 0, axs = 0, azs = 0, wsum = 0, slw = 0, sls = 0;
            const double R2 = 1.15 * 1.15;
            double invL2 = 1.0 / (L * L * R2);
            var kept = _stripes ??= new StripeCell[StripeCells];
            if (_stripesOf != hy.Height) { _stripesOf = hy.Height; _stripesRun++; }
            int run = _stripesRun;
            for (int j = -1; j <= 1; j++)
                for (int i = -1; i <= 1; i++)
                {
                    long cx = ix + i, cz = iz + j;
                    ref var c = ref kept[(int)(((ulong)cx * 31UL + (ulong)cz * 1031UL + seed * 97UL) % StripeCells)];
                    if (c.Cx != cx || c.Cz != cz || c.Seed != seed || c.L != L || c.Run != run)
                    {
                        float r1 = Hash(cx, cz, seed), r2 = Hash(cx, cz, seed + 17u);
                        c = new StripeCell { Cx = cx, Cz = cz, Seed = seed, L = L, Run = run, Px = (cx + 0.3 + 0.4 * r1) * L, Pz = (cz + 0.3 + 0.4 * r2) * L };
                    }
                    double dx = x - c.Px, dz = z - c.Pz;
                    double q = (dx * dx + dz * dz) * invL2;
                    if (q >= 1.0) continue;
                    double w = (1.0 - q) * (1.0 - q) * (1.0 - q);
                    if (!c.Known)
                    {
                        c.Known = true;
                        c.Ok = hy.GridSlope(c.Px, c.Pz, out c.Sgx, out c.Sgz);
                        c.Sg = Math.Sqrt(c.Sgx * c.Sgx + c.Sgz * c.Sgz);
                        c.Flat = SmoothStep(0f, 0.02f, (float)c.Sg);  // flat: no direction, no weight (no jump)
                        c.Turn = Hash(cx, cz, seed + 31u);
                    }
                    if (!c.Ok) continue;
                    double sg = c.Sg;
                    slw += w; sls += w * sg;
                    // Downhill, bent toward the previous octave's gullies by at most ~30 degrees: the bend scales
                    // with the slope (added as is, it spun the stripes of gentle cells round and packed them into
                    // walls).
                    double dlx = -c.Sgx + bendX * sg, dlz = -c.Sgz + bendZ * sg;
                    double dl = Math.Sqrt(dlx * dlx + dlz * dlz);
                    if (dl < 1e-6) continue;
                    w *= c.Flat;
                    dlx /= dl; dlz /= dl;
                    double acx = -dlz, acz = dlx;                    // across the slope
                    double ph = 2.0 * Math.PI * ((dx * acx + dz * acz) / L + c.Turn);
                    sc += w * Math.Cos(ph);
                    ss += w * Math.Sin(ph);
                    axs += w * acx; azs += w * acz;
                    wsum += w;
                }
            slope = slw > 1e-12 ? (float)(sls / slw) : 0f;
            double mag = Math.Max(Math.Sqrt(sc * sc + ss * ss), 0.5 * wsum);
            if (mag < 1e-9) { sinPh = 0f; ax = az = 0f; return 0f; }
            sinPh = (float)(ss / mag);
            // Mean direction across the slope, shrinking where the cells disagree (normalised, it flipped there
            // and bent the next octave's stripes by a jump).
            double an = Math.Max(Math.Sqrt(axs * axs + azs * azs), 0.5 * wsum);
            ax = (float)(axs / an); az = (float)(azs / an);
            return (float)(sc / mag);
        }

        // ------------------------------------------------------------------ coasts

        private const float SwellX = 0.93f, SwellZ = 0.37f;   // trade-wind swell from the east-north-east

        /// <summary>0 on open coast, 1 at a river mouth (beach / estuary kept within ~500 m, fading out to 900 m).</summary>
        private static float MouthShelter(IslandHydrology hy, double x, double z)
        {
            var mouths = hy.SeaMouths;
            if (mouths == null)
            {
                var list = new System.Collections.Generic.List<(double, double)>();
                foreach (var r in hy.Rivers)
                {
                    if (!r.ToSea || r.Still || r.Count < 2) continue;
                    int k = r.Count - 1;
                    while (k > 0 && r.W[k] < 0.5f) k--;
                    list.Add((r.X[k], r.Z[k]));
                }
                hy.SeaMouths = mouths = list.ToArray();
            }
            double best = double.MaxValue;
            foreach (var (mx, mz) in mouths)
            {
                double d = (mx - x) * (mx - x) + (mz - z) * (mz - z);
                if (d < best) best = d;
            }
            return 1f - SmoothStep(500f, 900f, (float)Math.Sqrt(best));
        }

        private static float Coast(IslandHydrology hy, double x, double z, float h, float gx, float gz)
        {
            if (h > 200f || h < -24f) return h;
            float gl = MathF.Sqrt(gx * gx + gz * gz);
            if (gl < 1e-4f) return h;
            float sx = -gx / gl, sz = -gz / gl;                  // seaward
            // Where the ground is nearly flat the seaward direction is undefined (it flipped on plateaus and the cliffs
            // came and went in steps): no cliff there.
            float defined = SmoothStep(0.004f, 0.03f, gl);
            if (defined <= 0f) return h;
            float exposure = sx * SwellX + sz * SwellZ;
            // Headlands at several scales, coves cut between them.
            float headland = TerrainSampler.ValueNoiseD(x / 1700.0, z / 1700.0, 711u) * 0.55f
                           + TerrainSampler.ValueNoiseD(x / 620.0, z / 620.0, 713u) * 0.3f
                           + TerrainSampler.ValueNoiseD(x / 230.0, z / 230.0, 715u) * 0.15f;
            float cliff = SmoothStep(0.15f, 0.45f, exposure * 0.5f + (headland - 0.5f) * 2.2f + 0.1f);
            float cove = TerrainSampler.ValueNoiseD(x / 380.0, z / 380.0, 719u);
            cliff *= 1f - SmoothStep(0.6f, 0.78f, cove);                // pocket beaches
            if (cliff <= 0f) return h;
            cliff *= (1f - MouthShelter(hy, x, z)) * defined;           // rivers build beaches / estuaries
            if (cliff <= 0f) return h;
            float hc = (14f + 44f * TerrainSampler.ValueNoiseD(x / 2600.0, z / 2600.0, 717u)) * (0.55f + 0.45f * cliff);
            if (h > 0f)
            {
                // Lifted coastal plateau: a near-vertical rise just above the waterline (a strip of sand and
                // rubble stays at its foot), fading out inland.
                float lift = hc * SmoothStep(0.25f, 0.9f, h) * (1f - SmoothStep(hc, hc * 3.5f, h));
                float rubble = h < 0.6f ? (TerrainSampler.ValueNoiseD(x / 3.0, z / 3.0, 733u) - 0.35f) * 0.9f * (1f - h / 0.6f) : 0f;
                return h + (lift + Math.Max(rubble, 0f)) * cliff;
            }
            // Sea stacks offshore of the cliffs.
            if (cliff < 0.35f) return h;
            float st = SeaStack(x, z, out float sh);
            if (st > 0f) return h + (hc * sh - h) * st * SmoothStep(0.35f, 0.7f, cliff) * SmoothStep(-24f, -3f, h);
            return h;
        }

        private static float SeaStack(double x, double z, out float heightFactor)
        {
            const double C = 130.0;
            long ix = (long)Math.Floor(x / C), iz = (long)Math.Floor(z / C);
            float best = 0f;
            heightFactor = 0.6f;
            for (int j = -1; j <= 1; j++)
                for (int i = -1; i <= 1; i++)
                {
                    long cx = ix + i, cz = iz + j;
                    if (Hash(cx, cz, 721u) > 0.42f) continue;
                    double px = (cx + 0.2 + 0.6 * Hash(cx, cz, 723u)) * C, pz = (cz + 0.2 + 0.6 * Hash(cx, cz, 727u)) * C;
                    float r = 6f + 12f * Hash(cx, cz, 729u);
                    double d = Math.Sqrt((x - px) * (x - px) + (z - pz) * (z - pz));
                    float wob = 0.8f + 0.4f * TerrainSampler.ValueNoiseD(x / 5.0, z / 5.0, 731u);
                    float m = 1f - SmoothStep(r * 0.6f * wob, r * wob, (float)d);
                    if (m > best) { best = m; heightFactor = 0.45f + 0.45f * Hash(cx, cz, 737u); }
                }
            return best;
        }

        // ------------------------------------------------------------------ helpers

        private static float SmoothStep(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }

        private static float Hash(long x, long z, uint seed)
        {
            unchecked
            {
                ulong h = (ulong)x * 0x9E3779B97F4A7C15UL ^ (ulong)z * 0xC2B2AE3D27D4EB4FUL ^ seed * 0x165667B19E3779F9UL;
                h ^= h >> 31;
                h *= 0xBF58476D1CE4E5B9UL;
                h ^= h >> 29;
                return (h >> 40) / 16777216f;
            }
        }
    }
}
