using System;
using System.Collections.Generic;
using System.IO;
using System.Threading.Tasks;

namespace TerraForge.Logic
{
    /// <summary>
    /// Trial "squelette" (docs/essais/phase3.md, sections 2.9 to 2.15): the Île Mère's relief built the way the real high
    /// islands are. The C# port of tools/reel/proto.py, forme 3 (section 2.15):
    ///  * the outline drawn from what the real islands' shapes are made of (ShapeModel: the Fourier modes of the coasts of
    ///    62 real volcanic islands, the coast's roughness by scale; a rugged coast in the trial "découpe");
    ///  * inside it, a base rising with the distance to the sea as on the real islands, one or two old volcanoes, all worn
    ///    long first (their altered cores into cirques, walls where the rock is hard, the waves cutting cliffs);
    ///  * then the young volcano grown over the old island (stretched along its rift, uneven round it), its lava filling
    ///    the old valleys on its side and drinking the rain (smooth flanks, few valleys), all worn a little more;
    ///  * the sea risen again (closed hollows floored, the drowned valley heads filled with alluvium), the young lava's
    ///    flows down to the sea with their deltas and its scoria cones, the shoreface smoothed, a caldera at the young
    ///    top (a breach and a gorge, sometimes a cone inside and a crater lake), a fine grain on the steep ground.
    /// The erosion: stream power from the receivers on a priority-flooded surface, the big rivers widening their floors,
    /// slopes sliding above the rock's threshold, creep; it stops once a set share is carried away.
    /// A 60 m grid in metres (row 0 north, column 0 west), 1 100 to 1 600 cells a side; made once per world (half a minute
    /// to a minute and a half) and kept on disk (<see cref="CacheDir"/>), or read from the game's files for the worlds made
    /// ahead (<see cref="ReadBundled"/>). Deterministic for a seed on one machine; the same code on another processor may
    /// differ in the last bits of a few functions, and the erosion then finds slightly different streams.
    /// </summary>
    public sealed class SkeletonRelief
    {
        public const double Step = 60.0;
        /// <summary>Bumped whenever the relief made from a seed changes (relief files, hydrology and save keys).</summary>
        public const int Version = 6;   // (2: the erosion goes with the height; 3: the shoreface smoothed; 4: forme 3, the
                                        // outline from the real islands' shape model, the young volcano over the old;
                                        // 5: calderas, summit cones and maars shaped as the real islands measure, 2.17;
                                        // 6: each world takes a real island as its model, its type and settings, its
                                        // summit cone; the low valley floors rise gently inland, 2.19)
        /// <summary>Returned by <see cref="Sample"/> outside the grid (far under the sea floor).</summary>
        public const float Outside = -10000f;

        /// <summary>The prototype's parameters (tools/reel/proto.py PARAMS, forme 3): the erosion's as calibrated on 39
        /// real islands (section 2.12), the mix's on the real young-and-old islands (section 2.15).</summary>
        public sealed class Params
        {
            public double RayonKm = 18.5;            // equivalent radius (1 075 km², our start islands: 1 000 to 1 300 km²)
            public double LoiA = 3.7408, LoiB = 0.5206, LoiSig = 0.4663;   // ln H = a + b ln A on the real high islands
            public double P = 0.9562;                // profile exponent of the volcanoes
            public double PenteSousMarineDeg = 10.0;
            public double BruitM = 21.7;             // seed noise (strength at about 1 km)
            public int Pas = 500;                    // erosion steps (the old island's; half as many afterwards)
            public double K = 7.1e-4;                // incision: f = K A^m / dx per step
            public double M = 0.421;
            public double Durete = 0.8347;           // the rocks' resistance wavers over about 6 km
            public double D = 0.0229;                // creep per step, in cells²
            public double GrainM = 5.0879;           // fine roughness on 10 degree slopes (more where steeper, on crests)
            public double Plateaux = 0.4208;         // the chance the old island is flattened at the top
            public double MerBasseM = 30.3;          // the sea stood this much lower while the valleys were cut
            public double Comblement = 0.55;         // drowned valley heads hemmed in by more land than this fill up
            public double ReculM = 245.9;            // how far the waves cut the coast back
            public double CanalKm2 = 0.08;           // the rivers cut from this drained area on (2.15)
            public double PenteLimiteDeg = 32.8;     // steeper slopes slide (2.15)
            public double Lateral = 0.0062;          // the big rivers wear their banks back, per step
            public double LateralKm2 = 0.5;
            // forme 3 (section 2.15)
            public double Socle = 0.40;              // the old island's base, share of the top where farthest from the sea
            public double VieuxVolume = 0.2185;        // the old island's share carried away before the young volcano grows
            public double JeuneVolume = 0.0386;        // the share of the whole carried away since
            public double Permeable = 0.2825;          // the young lava drinks the rain: the share that runs off
            public double Coeur = 2.635;               // the old volcanoes' altered cores wear this much faster (cirques)
            public double PenteDureDeg = 51.47;       // the hardest rock holds walls this steep
            // The island's type (docs/essais/phase3.md section 2.19, tools/reel/typologie.py): how much of it the young
            // volcano is. 1, 1 to 1.6: as high as the island, one to 1.6 times its reach (the mix, La Réunion, Ténérife);
            // 0: none, the old island alone, worn (Tahiti, Madère); the old volcanoes' heights against the island's.
            public double JeuneHauteur = 1.0;
            // The island's height, as standard normal draws about the real islands' law given the area (0.674 to 1.645:
            // the 75th to 95th percentiles, the player's « plus imposante »; each type has its own, measured, section 2.19)
            public double HauteurZMin = 0.674, HauteurZMax = 1.645;
            public double JeuneRayonMin = 1.0, JeuneRayonMax = 1.6;
            public double VieuxHauteurMin = 0.75, VieuxHauteurMax = 1.0;
            public double Coulees = 1.0, ConesScories = 1.0;   // the young lava's latest flows and scoria cones (times 6 to 15, 12 to 36)
            public double Caldeira = 0.7;            // the chance of a caldera at the young volcano's top
            public double LacCratere = 1.0;          // ... and of a small crater lake on its floor (always: the Fort de l'Œil)
            public double Dechiquete = 0.0;          // the chance of a rugged coast (rias, lava deltas)
            public double LongueurMaxM = 76000.0;    // the outline no longer than this (nine real islands in ten)
            // forme 5 (section 2.17): the shapes measured on the real islands (terraforge reel volcans, section 2.16)
            public double CaldeiraProfMin = 0.05, CaldeiraProfMax = 0.10;     // depth under the rim's median / width (0.06-0.09)
            public double CaldeiraParoiMinDeg = 42.0, CaldeiraParoiMaxDeg = 52.0;   // the walls slide back beyond (p90 40-57)
            public double ConeInterieur = 0.65;      // the chance of a young cone inside the caldera (Teide, Pico do Fogo)
            public double ConePenteMinDeg = 25.0, ConePenteMaxDeg = 31.0;     // young cones' mean slope (25 over 480 m)
            // the summit cone's reach (m), where the young volcano has no caldera: a world's model island gives its own
            // summit's (its slopes over 240 and 960 m, section 2.19): a small cone on a gentle shield (Savai'i), a big one
            // (Pico)
            public double ConeRayonMinM = 1200.0, ConeRayonMaxM = 2200.0;
            // trial "spectaculaire" (section 2.22; the player: « rien de visuellement wahoo », « Teste »): a hero massif,
            // sharp crests and valley lakes, as the game's own islands have them (GenExperiments.Spectacle)
            public bool Spectacle = false;
            public double MaarPenteMaxDeg = 8.0;     // a maar on gentle ground only
            // trial "jeu + réel" (section 2.23, FromGame): the share of the game relief's volume carried away by the rivers
            // once its slopes have slid down to what the rock holds (0: the model island's own, VieuxVolume), how far the
            // waves cut its coast back (times ReculM), the share of its kilometre-scale detail kept under the erosion (0:
            // none, its valleys all cut by the rivers), the seed noise where the streams start (times SeedNoise's), how
            // much lower the sea stood meanwhile (m: its bays and their shallows are the game's, 0 keeps them), its lakes
            // kept from this area (km²) and depth (m) on and below this level (m: the hollows of its tops are no lakes),
            // the hard rims round the massifs' cores (0: none, 1: as the old volcanoes' of Generate), how fast its low
            // ground wears against its mountains (its plains, young lava and alluvium, wear little)
            // (chosen on the player's world, section 2.23: as many slopes over 40° as the game's island and Tahiti, 16 to 19
            // %, crests as sharp as the game's, its summit kept; the waves' cut left out, a trench along the bays)
            public double JeuPart = 0.30, JeuCote = 0.0, JeuGrossier = 0.5, JeuBruit = 1.0, JeuMer = 0.0, JeuLacKm2 = 0.4, JeuLacM = 6.0,
                          JeuLacMaxM = 1500.0, JeuRebord = 0.0, JeuBas = 0.35,
                          // the share of the height its tops lost given back to its mountains, the more the higher (0: none;
                          // 1: its summit as high as the game's, its valleys and crests kept as the rivers cut them)
                          JeuSommet = 1.0,
                          // piste 2 (section 2.27). JeuTasser, 1: the slopes first slid down to what the rock holds, as
                          // "jeu + réel" (0: none, the game's own slopes kept). JeuEntaille, 1: the rivers' cuts spread to
                          // their sides as valleys whose flanks stand at the rock's threshold, the game's detail kept on the
                          // ground between (0: the erosion's threshold capping, every slope above it slid down into planes).
                          // JeuFlancVarDeg: the flanks' threshold wavering by this much (degrees, over a few hundred
                          // metres). JeuSoulever, 1: the height its tops lost (JeuSommet) given back by lifting the massif
                          // as a whole, its valleys with its crests (0: each point raised by its own height, as "jeu + réel")
                          JeuTasser = 1.0, JeuEntaille = 0.0, JeuFlancVarDeg = 0.0, JeuSoulever = 0.0,
                          // piste 2 (section 2.28; the player: « encore très bruitée, avec de nombreuses remontées »): how far
                          // the game's kilometre-scale detail is turned to run down the slope (0: as drawn, bumps laid at
                          // random; 1: smoothed along the slope's lines over JeuOrienteM metres each way, its strength kept
                          // place by place: spurs and furrows going down, as the real islands' detail does), the game's own
                          // detail kept where its ground is flat (its tops, its plains) and round its lakes
                          JeuOriente = 0.0, JeuOrienteM = 900.0,
                          // ... and its spurs sharpened and its furrows deepened across the slope only (an unsharp mask over
                          // about 150 m across the slope's lines, times this), the more the higher: the crests keen up high
                          // (the player: « les hauteurs des crêtes plus nettes que les bases usées »), no bump made down
                          // the slope
                          JeuCreteNette = 0.0;
        }

        public readonly int N;
        /// <summary>Heights in metres, N x N, row 0 north (largest z), column 0 west.</summary>
        public readonly float[] H;
        public double CenterX, CenterZ;   // world position of the grid's centre (set by the island using it)
        public float MaxHeight;
        public double LandRadius;         // the farthest land from the grid's centre (m)
        public double AreaKm2;
        public int Centres;
        public double HeightTarget;       // the edifice's top before the erosion
        public double Removed;            // share of the edifice carried away
        public double Seconds;
        public string Source = "";        // "fait", "disque", "jeu"
        public bool Rugged, HasCaldera, CraterLake;   // forme 3: a rugged coast, a caldera, a crater lake
        public bool Spectacle;                        // trial "spectaculaire" (section 2.22)
        public int ValleyLakeCount;
        /// <summary>Trial "jeu + réel" (section 2.23): the game's own Île Mère worn as the real islands are
        /// (<see cref="FromGame"/>); its lakes kept, its massifs' tops given cores (cirques).</summary>
        public bool FromGameRelief;
        public int GameLakeCount;
        /// <summary>The game relief's noise, the « pistes » (section 2.25): 2, drained; 3, drawn along the slope; 0 otherwise.</summary>
        public int Piste;
        /// <summary>The height step the file is written in (7 cm; 10 cm for a relief higher than 4 187 m, the game's Île
        /// Mère reaching 4 700 m).</summary>
        public double QStepUsed = QStep;
        /// <summary>The real island the world took as its model (<see cref="IslandModels"/>; null: none, the settings as
        /// they are, a probe's trial).</summary>
        public IslandModels.Model Model;

        private ulong _hash;
        /// <summary>A fingerprint of all the heights (the hydrology cache's key: a change anywhere makes it again).</summary>
        public ulong ContentHash
        {
            get
            {
                if (_hash != 0) return _hash;
                ulong x = 1469598103934665603UL;
                for (int i = 0; i < H.Length; i += 7)
                    unchecked { x = (x ^ (ulong)BitConverter.SingleToInt32Bits(H[i])) * 1099511628211UL; }
                return _hash = x | 1UL;
            }
        }
        public int Flows, Cones;                       // lava flows and scoria cones on the young volcano
        public double OldRemoved, YoungRemoved;        // the old island's share carried away, then the whole's
        /// <summary>Where the time went while it was made (stage: seconds), the erosion's steps (old island, then the
        /// whole) and its drainage passes (priority flood, <see cref="Flow"/>): measured only, nothing changed.</summary>
        public string Timings = "";
        public int ErodeSteps1, ErodeSteps2, FlowCalls;
        public double FlowSeconds;
        /// <summary>Where the young volcano's top was placed (metres from the grid's centre, x east, z north): its summit
        /// cone or its caldera stand there (measured only, for the probes' points of view).</summary>
        public double YoungTopX, YoungTopZ;

        private SkeletonRelief(int n, float[] h) { N = n; H = h; }

        // ================================================================== sampling

        /// <summary>Height in metres at a world position (Catmull-Rom between the 60 m cells), <see cref="Outside"/> beyond
        /// the grid.</summary>
        public float Sample(double x, double z)
        {
            double half = N * Step * 0.5;
            double fc = (x - CenterX + half) / Step - 0.5, fr = (CenterZ + half - z) / Step - 0.5;
            if (!(fc >= 1.0 && fr >= 1.0 && fc < N - 2 && fr < N - 2)) return Outside;
            int c = (int)fc, r = (int)fr;
            float tx = (float)(fc - c), tz = (float)(fr - r);
            float x2 = tx * tx, x3 = x2 * tx, z2 = tz * tz, z3 = z2 * tz;
            float a0 = 0.5f * (-x3 + 2f * x2 - tx), a1 = 0.5f * (3f * x3 - 5f * x2 + 2f), a2 = 0.5f * (-3f * x3 + 4f * x2 + tx), a3 = 0.5f * (x3 - x2);
            float b0 = 0.5f * (-z3 + 2f * z2 - tz), b1 = 0.5f * (3f * z3 - 5f * z2 + 2f), b2 = 0.5f * (-3f * z3 + 4f * z2 + tz), b3 = 0.5f * (z3 - z2);
            var h = H;
            int k = (r - 1) * N + c - 1;
            float s0 = a0 * h[k] + a1 * h[k + 1] + a2 * h[k + 2] + a3 * h[k + 3]; k += N;
            float s1 = a0 * h[k] + a1 * h[k + 1] + a2 * h[k + 2] + a3 * h[k + 3]; k += N;
            float s2 = a0 * h[k] + a1 * h[k + 1] + a2 * h[k + 2] + a3 * h[k + 3]; k += N;
            float s3 = a0 * h[k] + a1 * h[k + 1] + a2 * h[k + 2] + a3 * h[k + 3];
            float v = b0 * s0 + b1 * s1 + b2 * s2 + b3 * s3;
            // (never below the lowest of the four cells round the point: the cubic dug pits 2 to 4 m deep, one a cell, in
            // the narrow flat valley floors at +1 m between steep walls near the coast, below the sea, which filled them:
            // the player's « bassins en chapelet », v135, phase3.md 2.16; the tops keep the cubic's rise)
            int k0 = r * N + c;
            float lo = Math.Min(Math.Min(h[k0], h[k0 + 1]), Math.Min(h[k0 + N], h[k0 + N + 1]));
            return v < lo ? lo : v;
        }

        // ================================================================== one relief per world, made in the background

        /// <summary>Where the reliefs are kept (user://relief_cache globalised; null: not kept).</summary>
        public static string CacheDir;
        /// <summary>Reads a relief file shipped with the game (res://addons/terraforge/game/data/relief/NAME), null when there is none.</summary>
        public static Func<string, byte[]> ReadBundled;
        /// <summary>0..1 while the current relief is made.</summary>
        public static volatile float Progress;
        public static string LastStats = "";
        /// <summary>The probes only (PROBE_RELIEF_STAGES=1): the heights after each stage of <see cref="FromGame"/> (its
        /// name, the grid, its side), to see which one made a feature; the game never sets it.</summary>
        public static Action<string, double[], int> Stages;

        private static readonly object Gate = new();
        private static string _key;
        private static Task<SkeletonRelief> _task;
        private static readonly List<Task> Active = new();

        // A seed change can replace _task before the preceding native call returns.
        internal static void WaitForShutdown()
        {
            Task[] pending;
            lock (Gate) pending = Active.ToArray();
            try { Task.WaitAll(pending); }
            catch (AggregateException e) { LastError = e.GetBaseException().Message; }
            lock (Gate) Active.Clear();
        }

        /// <summary>The relief of a world (its seed, the version): the file name without extension.</summary>
        public static string KeyFor(float seedX, float seedZ) => KeyFor(seedX, seedZ, GenExperiments.Decoupe, GenExperiments.Spectacle, GenExperiments.JeuReel, GenExperiments.Piste);
        public static string KeyFor(float seedX, float seedZ, bool rugged, bool spectacle = false, bool jeuReel = false, int piste = 0) =>
            $"relief_{(int)seedX}-{(int)seedZ}_v{Version}" + (piste >= 2 ? "_" + GenExperiments.PisteTag(piste)
                : jeuReel ? "_jeureel" : (rugged ? "_decoupe" : "") + (spectacle ? "_spectacle" : ""));

        /// <summary>The relief in memory forgotten (« Vider les caches »): read or made again at the next Begin.</summary>
        public static void Forget()
        {
            lock (Gate) { _key = null; _task = null; }
        }

        /// <summary>True while the relief of the current world is being made.</summary>
        public static bool Pending { get { lock (Gate) return _task != null && !_task.IsCompleted; } }

        /// <summary>Starts making (or reading) the relief of a world in the background, unless it is already there. The
        /// game's own file for this world, if any, is read here, on the calling thread (the main one: res:// files).</summary>
        public static void Begin(float seedX, float seedZ)
        {
            // (the coast's choice taken now, with the file's name: read later in the background, after the « Relief »
            // button was pressed again, it could make the other island under this name)
            bool rugged = GenExperiments.Decoupe, spectacle = GenExperiments.Spectacle, jeuReel = GenExperiments.JeuReel;
            int piste = GenExperiments.Piste;
            string key = KeyFor(seedX, seedZ, rugged, spectacle, jeuReel, piste);
            lock (Gate)
            {
                if (_key == key && _task != null && !_task.IsFaulted) return;
                _key = key;
                Progress = 0f;
                LastError = null;
                byte[] bundled = null;
                try { bundled = ReadBundled?.Invoke(key + ".bin"); } catch (Exception) { bundled = null; }
                _task = Task.Run(() =>
                {
                    // (made or read by the Rust engine, begun there with the world, Native.World: taken over from it)
                    if (Native.Relief(seedX, seedZ, (p, st) => Report(key, p, string.IsNullOrEmpty(st) ? null : st), out var made)) return made;
                    return LoadOrMake(key, seedX, seedZ, bundled, rugged, spectacle, jeuReel, piste);
                });
                Active.RemoveAll(task => task.IsCompleted);
                Active.Add(_task);
            }
        }

        /// <summary>The bar and the line of the loading screen, for the relief still wanted only.</summary>
        private static void Report(string key, float progress, string stats = null)
        {
            lock (Gate)
            {
                if (_key != key) return;
                Progress = progress;
                if (stats != null) LastStats = stats;
            }
        }

        /// <summary>Why the last relief could not be made (null: it was).</summary>
        public static string LastError;

        /// <summary>The relief of the world, waiting for it if it is being made (null if <see cref="Begin"/> was not called
        /// for it, or if it failed).</summary>
        public static SkeletonRelief Get(float seedX, float seedZ)
        {
            string key = KeyFor(seedX, seedZ);
            Task<SkeletonRelief> t;
            lock (Gate)
            {
                if (_key != key) return null;
                t = _task;
            }
            if (t == null) return null;
            try { return t.Result; }
            catch (Exception e) { LastError = (e.InnerException ?? e).Message; return null; }
        }

        private static ulong SeedOf(float seedX, float seedZ)
        {
            ulong s = 0x5EED_1A1D_0000_0001UL ^ ((ulong)(uint)(int)seedX << 32) ^ (uint)(int)seedZ;
            return SplitMix(ref s);
        }

        /// <summary>The real model island of a world (its seed), as the game draws it (null: none).</summary>
        public static IslandModels.Model ModelFor(float seedX, float seedZ) => IslandModels.Draw(SeedOf(seedX, seedZ));

        /// <summary>The Île Mère's height before the erosion: the real high islands' law of the height given the area
        /// (tools/reel/calibre.py), drawn in the band of standard units the settings give: round its model island's own,
        /// within its type's quartiles (<see cref="IslandModels"/>), the median island of 1 075 km² being 1 600 m high
        /// (without a model, the law's 75th to 95th percentiles, 2 190 to 3 440 m: the player's « plus imposante » of
        /// v13x, steeper than the real islands of that size).</summary>
        public static double MotherHeight(Params P, double u01)
        {
            double med = P.LoiA + P.LoiB * Math.Log(Math.PI * P.RayonKm * P.RayonKm);
            double z = P.HauteurZMin + (P.HauteurZMax - P.HauteurZMin) * u01;
            return Math.Clamp(Math.Exp(med + P.LoiSig * z), 500.0, 3800.0);
        }

        /// <summary>An island's height drawn like the prototype's (<paramref name="z"/> a standard normal draw): the real
        /// islands' law of the height given the area.</summary>
        public static double LawHeight(Params P, double z)
        {
            double med = P.LoiA + P.LoiB * Math.Log(Math.PI * P.RayonKm * P.RayonKm);
            return Math.Clamp(Math.Exp(med + P.LoiSig * z), 500.0, 3800.0);
        }

        private static SkeletonRelief LoadOrMake(string key, float seedX, float seedZ, byte[] bundled, bool rugged, bool spectacle, bool jeuReel = false, int piste = 0)
        {
            if (piste >= 2) jeuReel = false;
            string file = key + ".bin";
            // (the probes only: TD_RELIEF_FICHIER=path, a relief file put in the world's place, a real island's from
            // terraforge reel vers-jeu: seen in the game's own light, at the same points of view, phase3.md section 2.21)
            if (Environment.GetEnvironmentVariable("TD_RELIEF_FICHIER") is { Length: > 0 } other && File.Exists(other))
            {
                var r = Decode(File.ReadAllBytes(other));
                if (r != null) { r.Source = "fichier " + Path.GetFileName(other); Report(key, 1f, r.Stats()); return r; }
            }
            // (a relief read back was made with the world's model: drawn again from the seed, for the report; the trial
            // "jeu + réel" takes Tahiti's erosion whatever the seed)
            var model = jeuReel || piste == 2 ? IslandModels.Find(GameModelId) : piste == 3 ? null : ModelFor(seedX, seedZ);
            try
            {
                var r = bundled != null ? Decode(bundled) : null;
                if (r != null) { r.Source = "jeu"; r.Model = model; r.Spectacle = spectacle; r.FromGameRelief = jeuReel || piste >= 2; r.Piste = piste; Report(key, 1f, r.Stats()); return r; }
            }
            catch (Exception) { /* read from the disk or made below */ }
            try
            {
                if (CacheDir != null && File.Exists(Path.Combine(CacheDir, file)))
                {
                    var r = Decode(File.ReadAllBytes(Path.Combine(CacheDir, file)));
                    if (r != null) { r.Source = "disque"; r.Model = model; r.Spectacle = spectacle; r.FromGameRelief = jeuReel || piste >= 2; r.Piste = piste; Report(key, 1f, r.Stats()); return r; }
                }
            }
            catch (Exception) { /* made again below */ }
            var made = piste == 3 ? MakeOriented(seedX, seedZ, p => Report(key, p))
                     : piste == 2 ? MakeFromGame(seedX, seedZ, p => Report(key, p), Drained)
                     : jeuReel ? MakeFromGame(seedX, seedZ, p => Report(key, p))
                     : MakeForWorld(seedX, seedZ, p => Report(key, p), null, rugged, null, spectacle);
            made.Piste = piste;
            Report(key, Progress, made.Stats());
            if (CacheDir != null)
            {
                try
                {
                    Directory.CreateDirectory(CacheDir);
                    string tmp = Path.Combine(CacheDir, file + ".tmp");
                    File.WriteAllBytes(tmp, made.Encode());
                    File.Move(tmp, Path.Combine(CacheDir, file), true);
                }
                catch (Exception) { /* kept in memory only */ }
            }
            Report(key, 1f);
            return made;
        }

        /// <summary>The Île Mère's relief of a world, made from its seed (what the game makes, or ships made ahead:
        /// PROBE_MODE=relief PROBE_RELIEF_WORLDS, terraforge relief): its real model island drawn from the seed and set on the
        /// settings (<see cref="IslandModels"/>). <paramref name="rugged"/>: its coast rugged (by default as the « Relief »
        /// button is now). <paramref name="tweak"/>: a probe's trial of the settings, made from the settings as they are,
        /// without a model (tools/reel/calibre_types.py measures the generator itself), unless <paramref name="model"/>
        /// names one (a probe's choice instead of the seed's).</summary>
        public static SkeletonRelief MakeForWorld(float seedX, float seedZ, Action<float> progress = null, Action<Params> tweak = null, bool? rugged = null,
                                                  IslandModels.Model model = null, bool? spectacle = null)
        {
            ulong seed = SeedOf(seedX, seedZ);
            // (the trial compares the same island with its coast plain or rugged: never, or always)
            var P = new Params { Dechiquete = (rugged ?? GenExperiments.Decoupe) ? 1.0 : 0.0, Spectacle = spectacle ?? GenExperiments.Spectacle };
            model ??= tweak == null ? IslandModels.Draw(seed) : null;
            if (model != null) IslandModels.Apply(model, P, seed);
            tweak?.Invoke(P);   // (the probes' trials of a parameter, never the game's)
            ulong hs = seed ^ 0xA5A5_5A5A_1234_4321UL;
            double u = (SplitMix(ref hs) >> 11) * (1.0 / 9007199254740992.0);
            var made = Generate(seed, P, MotherHeight(P, u), progress);
            made.Source = "fait";
            made.Model = model;
            return made;
        }

        // ================================================================== trial "jeu + réel" (section 2.23)

        /// <summary>The real island whose erosion the trial "jeu + réel" takes: Tahiti, the closest to the game's Île Mère
        /// (its crests, its relief over a kilometre, its share of mountains and of steep ground, phase3.md section 2.21).</summary>
        public const string GameModelId = "tahiti";

        /// <summary>The trial "jeu + réel" for the world being made (its Île Mère sampled from the game's own relief, so
        /// the world's islands must be set up: TerrainSampler.Configure). <paramref name="tweak"/>: a probe's trial of the
        /// settings.</summary>
        public static SkeletonRelief MakeFromGame(float seedX, float seedZ, Action<float> progress = null, Action<Params> tweak = null)
        {
            ulong seed = SeedOf(seedX, seedZ);
            var P = new Params();
            var model = IslandModels.Find(GameModelId);
            if (model != null) IslandModels.Apply(model, P, seed);
            tweak?.Invoke(P);
            ApplyProbeSettings(P);
            var game = TerrainSampler.StartGameRelief(P.JeuGrossier, out double cx, out double cz, out double half);
            if (game == null) throw new InvalidOperationException("pas d'Île Mère du jeu à cette échelle");
            // (piste 2: the game's relief without its kilometre-scale detail too, the slope its detail is turned along)
            var baseFn = P.JeuOriente > 0 ? TerrainSampler.StartGameRelief(0.0, out _, out _, out _) : null;
            var made = FromGame(seed, game, cx, cz, half, P, progress, baseFn);
            made.Source = "fait";
            made.Model = model;
            return made;
        }

        /// <summary>Piste 2 (sections 2.25 and 2.27): the game's relief as it is drawn, all its kilometre-scale detail kept,
        /// drained by a light erosion (8 % of its volume, Tahiti's rivers): its pits emptied, valleys cut where its rivers
        /// run, their flanks at the rock's threshold, the game's own ground between them; the massif lifted back as a whole
        /// to the game's summit. (v141 to v142: its slopes slid down to the threshold first, all of it planes and pyramids,
        /// walls up to 850 m where the slide had not caught up with the rivers, the player's « murs » and « dents de scie ».)</summary>
        public static readonly Action<Params> Drained = P =>
        {
            P.JeuGrossier = 1.0; P.JeuBruit = 0.0; P.JeuPart = 0.08; P.JeuBas = 1.0; P.GrainM = 0.0; P.JeuSommet = 1.0; P.JeuCote = 0.0;
            P.JeuTasser = 0.0; P.JeuEntaille = 1.0; P.JeuSoulever = 1.0;
            // (v144, section 2.28: its detail turned to run down the slope over 900 m each way, its spurs keener the higher)
            P.JeuOriente = 1.0; P.JeuOrienteM = 900.0; P.JeuCreteNette = 1.0;
        };

        /// <summary>Piste 3 for the world being made (its islands set up: TerrainSampler.Configure).</summary>
        public static SkeletonRelief MakeOriented(float seedX, float seedZ, Action<float> progress = null)
        {
            ulong seed = SeedOf(seedX, seedZ);
            var baseFn = TerrainSampler.StartGameRelief(0.0, out double cx, out double cz, out double half);
            var fullFn = TerrainSampler.StartGameRelief(1.0, out _, out _, out _);
            if (baseFn == null || fullFn == null) throw new InvalidOperationException("pas d'Île Mère du jeu à cette échelle");
            var made = FromGameOriented(seed, baseFn, fullFn, cx, cz, half, progress);
            made.Source = "fait";
            return made;
        }

        /// <summary>
        /// Piste 3 (docs/essais/phase3.md sections 2.24 and 2.25; the player: « comme un bruit dans les différences de
        /// hauteur »): the game's own relief, its base and its kilometre-scale detail as strong as they are place by place,
        /// but the detail's crests and hollows drawn along the slope of the base (a line integral convolution of noise along
        /// the base's downhill lines, three sizes across, 500, 220 and 110 m, three lengths, 3, 1.2 and 0.5 km, sharp
        /// crests kept): crests and ravines radiating from the tops instead of bumps and pits laid at random. Its coast and
        /// sea floor are the game's. <paramref name="baseFn"/>, <paramref name="fullFn"/>: the game's relief without its
        /// kilometre-scale detail and with all of it (TerrainSampler.StartGameRelief).
        /// </summary>
        public static SkeletonRelief FromGameOriented(ulong seed, Func<double, double, float> baseFn, Func<double, double, float> fullFn,
                                                      double cx, double cz, double halfM, Action<float> progress = null)
        {
            var sw = System.Diagnostics.Stopwatch.StartNew();
            var rng = new Rng(seed ^ 0x0E1E_17ED_0000_000AUL);
            int n = (int)(Math.Min(2.0 * halfM, 96000.0) / Step) / 2 * 2;
            int N = n * n;
            var b = new double[N];
            var co = new double[N];
            var land = new bool[N];
            Parallel.For(0, n, r =>
            {
                for (int k = r * n, e = k + n; k < e; k++)
                {
                    double x = cx + CellX(k, n), z = cz + CellZ(k, n);
                    double hb = baseFn(x, z), hf = fullFn(x, z);
                    b[k] = hb; co[k] = hf - hb; land[k] = hf > 0;
                }
            });
            progress?.Invoke(0.25f);
            // the base's downhill direction, smoothed over 600 m (x: columns east, y: rows south)
            var sb = (double[])b.Clone();
            GaussReflect(sb, n, 600.0 / Step);
            var vx = new float[N];
            var vy = new float[N];
            Parallel.For(1, n - 1, r =>
            {
                for (int c = 1; c < n - 1; c++)
                {
                    int k = r * n + c;
                    double gx = 0.5 * (sb[k + 1] - sb[k - 1]), gy = 0.5 * (sb[k + n] - sb[k - n]);
                    double g = Math.Sqrt(gx * gx + gy * gy) + 1e-9;
                    vx[k] = (float)(-gx / g); vy[k] = (float)(-gy / g);
                }
            });
            sb = null;
            // the detail's mean and strength place by place, over about 1.5 km
            var mean = (double[])co.Clone();
            GaussReflect(mean, n, 1500.0 / Step);
            var sq = new double[N];
            for (int k = 0; k < N; k++) sq[k] = co[k] * co[k];
            GaussReflect(sq, n, 1500.0 / Step);
            var amp = new double[N];
            for (int k = 0; k < N; k++) amp[k] = Math.Sqrt(Math.Max(sq[k] - mean[k] * mean[k], 0.0));
            sq = null; co = null;
            progress?.Invoke(0.35f);
            var sum = new double[N];
            var octaves = new (double across, double length, double w)[] { (500.0, 3000.0, 0.6), (220.0, 1200.0, 0.3), (110.0, 500.0, 0.1) };
            int o = 0;
            foreach (var (across, length, w) in octaves)
            {
                var wn = new double[N];
                for (int k = 0; k < N; k++) wn[k] = rng.Normal();
                GaussReflect(wn, n, across / Step / 2.0);
                Standardise(wn);
                var s = Lic(wn, vx, vy, n, (int)(length / Step / 2.0));
                Standardise(s);
                for (int k = 0; k < N; k++)
                {
                    double t = 1.0 - Math.Abs(Math.Tanh(0.8 * s[k]));   // crests where the streaks cross zero: sharp
                    s[k] = t * t;
                }
                Standardise(s);
                for (int k = 0; k < N; k++) sum[k] += w * s[k];
                progress?.Invoke(0.35f + 0.55f * ++o / octaves.Length);
            }
            Standardise(sum);
            var h = new double[N];
            double top = 0, top0 = 0;
            for (int k = 0; k < N; k++)
            {
                h[k] = land[k] ? Math.Max(b[k] + mean[k] + amp[k] * sum[k], 0.5) : b[k];
                top = Math.Max(top, h[k]);
                top0 = Math.Max(top0, b[k] + mean[k]);
            }
            double qs = top > QBase + 65535 * QStep - 10.0 ? 0.1 : QStep;
            var hf2 = new float[N];
            for (int k = 0; k < N; k++) hf2[k] = Quantize(h[k], qs);
            var rel = new SkeletonRelief(n, hf2) { Centres = 1, HeightTarget = top0, FromGameRelief = true, QStepUsed = qs, Piste = 3 };
            rel.Measure();
            rel.Seconds = sw.Elapsed.TotalSeconds;
            progress?.Invoke(1f);
            return rel;
        }

        /// <summary>
        /// Piste 2 (docs/essais/phase3.md section 2.28): the game's kilometre-scale detail turned to run down the slope. Its
        /// detail (the relief less its base, <paramref name="baseFn"/>) is smoothed along the base's downhill lines over
        /// JeuOrienteM metres each way (a line integral convolution, Hann weights) and its strength put back place by place
        /// (its spread over about 1.5 km): its bumps laid at random become spurs and furrows running down the slope, and going
        /// down, the ground no longer climbs again every few hundred metres (measured: the real islands' detail changes 0.73 to
        /// 0.81 times as much down their slope as across it, the game's 1.0). Where the base is nearly flat (its tops, its
        /// plains) and round the kept lakes, the game's own detail stays: its summit peaks, its lakes' rims. Land only.
        /// </summary>
        private static void OrientDetail(double[] h, Func<double, double, float> baseFn, double cx, double cz, int n, Params P, bool[] protect)
        {
            int N = n * n;
            var b = new double[N];
            Parallel.For(0, n, r =>
            {
                for (int k = r * n, e = k + n; k < e; k++) b[k] = baseFn(cx + CellX(k, n), cz + CellZ(k, n));
            });
            var d = new double[N];
            for (int k = 0; k < N; k++) d[k] = h[k] > 0 && b[k] > 0 ? h[k] - b[k] : 0.0;
            // the base's downhill direction, smoothed over 600 m (x: columns east, y: rows south), and its slope
            var sb = (double[])b.Clone();
            GaussReflect(sb, n, 600.0 / Step);
            var vx = new float[N];
            var vy = new float[N];
            var gs = new float[N];
            Parallel.For(1, n - 1, r =>
            {
                for (int c = 1; c < n - 1; c++)
                {
                    int k = r * n + c;
                    double gx = 0.5 * (sb[k + 1] - sb[k - 1]), gy = 0.5 * (sb[k + n] - sb[k - n]);
                    double g = Math.Sqrt(gx * gx + gy * gy);
                    gs[k] = (float)(g / Step);
                    if (g > 1e-9) { vx[k] = (float)(-gx / g); vy[k] = (float)(-gy / g); }
                }
            });
            sb = null;
            var dl = Lic(d, vx, vy, n, Math.Max(1, (int)Math.Round(P.JeuOrienteM / Step)));
            // (its strength put back place by place: the averaging along the lines lowered it)
            var m0 = (double[])d.Clone();
            var m1 = (double[])dl.Clone();
            GaussReflect(m0, n, 1500.0 / Step / 2.0);
            GaussReflect(m1, n, 1500.0 / Step / 2.0);
            var s0 = new double[N];
            var s1 = new double[N];
            for (int k = 0; k < N; k++)
            {
                s0[k] = (d[k] - m0[k]) * (d[k] - m0[k]);
                s1[k] = (dl[k] - m1[k]) * (dl[k] - m1[k]);
            }
            GaussReflect(s0, n, 1500.0 / Step / 2.0);
            GaussReflect(s1, n, 1500.0 / Step / 2.0);
            // where the base slopes, the detail turned; where it is flat and round the lakes, the game's own
            bool anyLake = false;
            foreach (bool p in protect) if (p) { anyLake = true; break; }
            var dProt = new float[N];
            if (anyLake) Edt(protect, n, dProt, new int[N]);
            double g0 = Math.Tan(1.5 * Math.PI / 180.0), g1 = Math.Tan(5.0 * Math.PI / 180.0);
            var wk = new double[N];
            var dd = new double[N];
            for (int k = 0; k < N; k++)
            {
                if (!(h[k] > 0) || !(b[k] > 0)) continue;
                double t = Math.Clamp((gs[k] - g0) / (g1 - g0), 0.0, 1.0);
                double w = P.JeuOriente * t * t * (3.0 - 2.0 * t);
                if (anyLake)
                {
                    double q = Math.Clamp((dProt[k] - 3.0) / 10.0, 0.0, 1.0);
                    w *= q * q * (3.0 - 2.0 * q);
                }
                wk[k] = w;
                double scale = Math.Min(Math.Sqrt(s0[k] / Math.Max(s1[k], 1e-6)), 4.0);
                double turned = m0[k] + (dl[k] - m1[k]) * scale;
                dd[k] = (1.0 - w) * d[k] + w * turned;
            }
            // the spurs sharpened and the furrows deepened across the slope (an unsharp mask along the line square to the
            // slope, ±60 to ±180 m), the more the higher on the base: keen crests up high, nothing changed down the slope
            double topB = 0;
            for (int k = 0; k < N; k++) topB = Math.Max(topB, b[k]);
            var outH = new double[N];
            Parallel.For(0, n, r =>
            {
                for (int c = 0; c < n; c++)
                {
                    int k = r * n + c;
                    if (!(h[k] > 0) || !(b[k] > 0)) { outH[k] = h[k]; continue; }
                    double v = dd[k];
                    if (P.JeuCreteNette > 0 && wk[k] > 0 && topB > 0)
                    {
                        double ht = Math.Clamp((b[k] / topB - 0.3) / 0.4, 0.0, 1.0);
                        double a = P.JeuCreteNette * wk[k] * ht * ht * (3.0 - 2.0 * ht);
                        if (a > 0)
                        {
                            // (across: the slope's line turned a quarter, in cells: columns east, rows south)
                            double ac = -vy[k], ar = vx[k], acc = 0.0, ws = 0.0;
                            for (int s = 1; s <= 3; s++)
                            {
                                double wgt = s == 1 ? 0.5 : s == 2 ? 0.3 : 0.2;
                                acc += wgt * (Bilinear(dd, n, r + s * ar, c + s * ac) + Bilinear(dd, n, r - s * ar, c - s * ac));
                                ws += 2.0 * wgt;
                            }
                            v += a * (v - acc / ws);
                        }
                    }
                    outH[k] = Math.Max(b[k] + v, 0.05);
                }
            });
            for (int k = 0; k < N; k++) h[k] = outH[k];
        }

        /// <summary>Line integral convolution: <paramref name="noise"/> averaged along the lines of the unit field
        /// (<paramref name="vx"/> columns, <paramref name="vy"/> rows), <paramref name="length"/> cells both ways, a Hann
        /// weight: streaks that follow the field and stay continuous wherever it turns.</summary>
        private static double[] Lic(double[] noise, float[] vx, float[] vy, int n, int length)
        {
            var o = new double[n * n];
            Parallel.For(0, n, r =>
            {
                for (int c = 0; c < n; c++)
                {
                    double acc = noise[r * n + c], ws = 1.0;
                    for (int sgn = -1; sgn <= 1; sgn += 2)
                    {
                        double pr = r, pc = c;
                        for (int i = 1; i <= length; i++)
                        {
                            double dr = Bilinear(vy, n, pr, pc), dc = Bilinear(vx, n, pr, pc);
                            pr += sgn * dr; pc += sgn * dc;
                            double w = 0.5 * (1.0 + Math.Cos(Math.PI * i / (length + 1)));
                            acc += w * Bilinear(noise, n, pr, pc);
                            ws += w;
                        }
                    }
                    o[r * n + c] = acc / ws;
                }
            });
            return o;
        }

        private static double Bilinear(float[] f, int n, double r, double c)
        {
            r = Math.Clamp(r, 0.0, n - 1.001); c = Math.Clamp(c, 0.0, n - 1.001);
            int r0 = (int)r, c0 = (int)c;
            double tr = r - r0, tc = c - c0;
            int k = r0 * n + c0;
            double a = f[k] + (f[k + 1] - f[k]) * tc, bb = f[k + n] + (f[k + n + 1] - f[k + n]) * tc;
            return a + (bb - a) * tr;
        }

        private static double Bilinear(double[] f, int n, double r, double c)
        {
            r = Math.Clamp(r, 0.0, n - 1.001); c = Math.Clamp(c, 0.0, n - 1.001);
            int r0 = (int)r, c0 = (int)c;
            double tr = r - r0, tc = c - c0;
            int k = r0 * n + c0;
            double a = f[k] + (f[k + 1] - f[k]) * tc, bb = f[k + n] + (f[k + n + 1] - f[k + n]) * tc;
            return a + (bb - a) * tr;
        }

        private static void Standardise(double[] a)
        {
            double m = 0, s = 0;
            foreach (double v in a) m += v;
            m /= a.Length;
            foreach (double v in a) s += (v - m) * (v - m);
            s = Math.Sqrt(s / a.Length);
            if (s <= 0) s = 1;
            for (int k = 0; k < a.Length; k++) a[k] = (a[k] - m) / s;
        }

        /// <summary>The probes only: TD_JEUREEL="JeuPart=0.3,JeuCote=0.5", settings of the trial "jeu + réel" (named
        /// numeric fields of <see cref="Params"/>) for a sweep; the game never sets it.</summary>
        private static void ApplyProbeSettings(Params P)
        {
            if (Environment.GetEnvironmentVariable("TD_JEUREEL") is not { Length: > 0 } spec) return;
            foreach (var part in spec.Split(','))
            {
                var kv = part.Split('=');
                if (kv.Length != 2) continue;
                var f = typeof(Params).GetField(kv[0].Trim());
                if (f == null || f.FieldType != typeof(double)) continue;
                if (double.TryParse(kv[1].Trim(), System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out double v))
                    f.SetValue(P, v);
            }
        }

        /// <summary>
        /// Trial "jeu + réel" (docs/essais/phase3.md section 2.23; the player, after the v139: « Teste d'appliquer du réel à
        /// mon relief "jeu" »): the game's own Île Mère kept, its outline, its massifs and their heights, its bays and its
        /// lakes, but worn as the real high islands are, by the erosion calibrated on them (section 2.12) with the settings
        /// of Tahiti, in place of the kilometre-scale noise its mountains were made of: valleys the rivers cut down to the
        /// sea and widen downstream, crests between them, cirques where the massifs' altered cores wore faster, walls
        /// where the rock is hard, cliffs where the waves cut the coast back, alluvial floors at the valleys' mouths.
        /// <paramref name="game"/>: the island's game relief in metres at a world position (TerrainSampler.StartGameRelief),
        /// sampled on a 60 m grid of half side <paramref name="halfM"/> round (<paramref name="cx"/>, <paramref name="cz"/>).
        /// </summary>
        public static SkeletonRelief FromGame(ulong seed, Func<double, double, float> game, double cx, double cz, double halfM,
                                              Params P, Action<float> progress = null, Func<double, double, float> baseFn = null)
        {
            var sw = System.Diagnostics.Stopwatch.StartNew();
            var laps = new System.Text.StringBuilder();
            double lapMs = 0;
            void Lap(string stage)
            {
                double now = sw.Elapsed.TotalMilliseconds;
                laps.Append(laps.Length > 0 ? ", " : "").Append(stage).Append(' ')
                    .Append(((now - lapMs) / 1000.0).ToString("0.00", System.Globalization.CultureInfo.InvariantCulture)).Append(" s");
                lapMs = now;
            }
            var rng = new Rng(seed ^ 0x6A3E_5EE1_0000_0009UL);
            int n = (int)(Math.Min(2.0 * halfM, 96000.0) / Step) / 2 * 2;
            int N = n * n;

            // ---- the game's relief, as it is drawn without the trial (its kilometre-scale noise left out, or a share)
            var h = new double[N];
            Parallel.For(0, n, r =>
            {
                for (int k = r * n, e = k + n; k < e; k++) h[k] = game(cx + CellX(k, n), cz + CellZ(k, n));
            });
            Border(h, n, 0.0);
            var orig = (double[])h.Clone();
            double top0 = 0;
            for (int c = 0; c < N; c++) top0 = Math.Max(top0, h[c]);
            progress?.Invoke(0.04f);
            Lap("relief du jeu");

            // ---- its lakes (the closed hollows of its land deeper than 3 m and wider than 0.1 km², as the hydrology makes
            // them) and its lagoons (water below the sea's level shut in by its land), their shores out to 180 m: never cut
            // through, never filled
            var filled = (double[])h.Clone();
            FillBasins(filled, n);
            var depth = new double[N];
            var basin = new bool[N];
            for (int c = 0; c < N; c++) { depth[c] = filled[c] - h[c]; basin[c] = h[c] > 0 && depth[c] > 0.05 && filled[c] <= P.JeuLacMaxM; }
            filled = null;
            var lakeBasin = new bool[N];
            int minCells = (int)Math.Ceiling(P.JeuLacKm2 * 1e6 / (Step * Step));
            int lakes = KeepBigBasins(basin, depth, n, P.JeuLacM, minCells, lakeBasin);
            for (int c = 0; c < N; c++) basin[c] = h[c] <= 0;
            var open = OpenWater(basin, n);
            int lagoons = KeepBigBasins(basin, null, n, 0.0, minCells, lakeBasin, open);
            lakes += lagoons;
            // (the level each kept water spills at: its shores are never raised above it, nor lowered below it)
            var spill = new double[N];
            for (int c = 0; c < N; c++) spill[c] = lakeBasin[c] ? Math.Max(h[c] + depth[c], 0.0) : 0.0;
            basin = null; depth = null; open = null;
            var near = new int[N];
            var dLake = new float[N];
            Edt(lakeBasin, n, dLake, near);
            var protect = new bool[N];
            var shoreLevel = new double[N];
            for (int c = 0; c < N; c++)
            {
                protect[c] = lakes > 0 && dLake[c] <= 3.0f;
                if (protect[c]) shoreLevel[c] = spill[near[c]];
            }
            dLake = null; spill = null;
            Lap($"lacs du jeu ({lakes})");
            if (baseFn != null && P.JeuOriente > 0)
            {
                OrientDetail(h, baseFn, cx, cz, n, P, protect);
                Stages?.Invoke("a0_oriente", h, n);
                Lap("détail orienté");
            }

            // ---- where the streams start, and the rock (as Generate's old island): its resistance wavering over about 6 km,
            // the massifs' altered cores wearing faster (cirques), their hard rims holding walls
            if (P.JeuBruit > 0)
            {
                double b = P.BruitM;
                P.BruitM = b * P.JeuBruit;
                SeedNoise(rng, P, h, n, top0);
                P.BruitM = b;
            }
            var soft = SmoothField(rng.Next(), n, 6000.0 / Step / 2.5);
            var k2 = SmoothField(rng.Next(), n, 2000.0 / Step / 2.5);
            var kf = new float[N];
            var hard01 = new float[N];
            for (int c = 0; c < N; c++)
            {
                kf[c] = (float)Math.Exp(P.Durete * soft[c] + 0.35 * k2[c]);
                hard01[c] = (float)Math.Clamp(-0.6 * soft[c] - 0.1, 0.0, 1.0);
            }
            soft = null; k2 = null;
            var seaFeat = new bool[N];
            for (int c = 0; c < N; c++) seaFeat[c] = !(h[c] > 0);
            var dIn = new float[N];
            Edt(seaFeat, n, dIn, near);
            double dmax = 0;
            for (int c = 0; c < N; c++) if (!seaFeat[c]) dmax = Math.Max(dmax, dIn[c] * Step);
            // the massifs' tops: the highest of the relief smoothed over about 1.5 km, then the next ones at least 8 km away
            // and at least half as high (three at most)
            var sm = (double[])h.Clone();
            GaussReflect(sm, n, 1500.0 / Step / 2.0);
            var tops = new List<int>();
            for (int t = 0; t < 3; t++)
            {
                int best = -1;
                for (int c = 0; c < N; c++)
                {
                    if (seaFeat[c] || (best >= 0 && sm[c] <= sm[best])) continue;
                    double x = CellX(c, n), z = CellZ(c, n);
                    bool far = true;
                    foreach (int o in tops)
                    {
                        double dx = x - CellX(o, n), dz = z - CellZ(o, n);
                        if (dx * dx + dz * dz < 8000.0 * 8000.0) { far = false; break; }
                    }
                    if (far) best = c;
                }
                if (best < 0 || (tops.Count > 0 && sm[best] < 0.5 * sm[tops[0]])) break;
                tops.Add(best);
            }
            sm = null;
            var core = new float[N];
            var rim = new float[N];
            foreach (int t in tops)
            {
                double vx = CellX(t, n), vz = CellZ(t, n);
                double rcore = 0.35 * rng.Uniform(0.9, 1.4) * Math.Min(dmax, dIn[t] * Step * 1.3);
                if (rcore < 600.0) continue;
                Parallel.For(0, n, r =>
                {
                    for (int c = r * n, e = c + n; c < e; c++)
                    {
                        double dx = CellX(c, n) - vx, dz = CellZ(c, n) - vz;
                        double rr = Math.Sqrt(dx * dx + dz * dz);
                        core[c] += (float)Math.Exp(-(rr / rcore) * (rr / rcore));
                        double q = (rr - 1.4 * rcore) / (0.45 * rcore);
                        rim[c] += (float)Math.Exp(-q * q);
                    }
                });
            }
            var tan = new float[N];
            // (piste 2: the flanks' threshold wavering over a few hundred metres, valley sides of no single slope)
            var flank = P.JeuFlancVarDeg > 0 ? SmoothField(rng.Next(), n, 400.0 / Step / 2.5) : null;
            for (int c = 0; c < N; c++)
            {
                // (the low ground wears slower: the game's plains are young lava and alluvium, not old rock)
                double t = Math.Clamp((h[c] - 50.0) / 650.0, 0.0, 1.0);
                kf[c] *= (float)((1.0 + P.Coeur * Math.Clamp(core[c], 0f, 1f)) * (P.JeuBas + (1.0 - P.JeuBas) * t * t * (3.0 - 2.0 * t)));
                double hard = Math.Clamp(Math.Max(hard01[c], 0.85 * P.JeuRebord * Math.Clamp(rim[c], 0f, 1f)), 0.0, 1.0);
                double deg = P.PenteLimiteDeg + (P.PenteDureDeg - P.PenteLimiteDeg) * hard;
                if (flank != null) deg = Math.Clamp(deg + P.JeuFlancVarDeg * Math.Clamp(flank[c], -2f, 2f), 15.0, 75.0);
                tan[c] = (float)Math.Tan(deg * Math.PI / 180.0);
            }
            core = null; rim = null; hard01 = null; dIn = null; flank = null;

            // ---- worn, the sea a little lower meanwhile (the valleys' mouths cut below today's sea: bays), the waves cutting
            // the coast back where it is exposed, until the set share of the volume above the sea is carried away
            double low = P.JeuMer;
            for (int c = 0; c < N; c++) h[c] += low;
            for (int r = 0; r < n; r++)
                for (int c = 0; c < n; c++)
                    if (r < 2 || c < 2 || r >= n - 2 || c >= n - 2) h[r * n + c] = Math.Min(h[r * n + c], -1.0);
            var land = new bool[N];
            for (int c = 0; c < N; c++) { land[c] = h[c] > 0; seaFeat[c] = !land[c]; }
            var dCoast = new float[N];
            Edt(seaFeat, n, dCoast, near);
            var sfr = SmoothField(rng.Next(), n, 4000.0 / Step / 2.5);
            var recul = new float[N];
            for (int c = 0; c < N; c++)
            {
                dCoast[c] *= (float)Step;
                recul[c] = protect[c] ? 0f : (float)(P.JeuCote * P.ReculM * 1.4 * Math.Clamp(0.8 + 1.2 * sfr[c], 0.0, 3.0));
            }
            sfr = null; seaFeat = null; near = null;
            var kfo = Normalised(kf, land);
            for (int c = 0; c < N; c++) if (protect[c]) kfo[c] = 0f;
            kf = null;
            // (piste 2: no cut deeper than the rock's threshold slope from a kept lake's shore: a valley cut 450 m deep
            // beside a lake left it on a pedestal, its shore put back at its level, section 2.27)
            float[] cutLimit = null;
            if (P.JeuEntaille > 0 && lakes > 0)
            {
                var dProt = new float[N];
                Edt(protect, n, dProt, new int[N]);
                cutLimit = new float[N];
                for (int c = 0; c < N; c++) cutLimit[c] = (float)(dProt[c] * Step * tan[c]);
            }
            var work = new Work(N);
            var sea = new bool[N];
            // (first the slopes steeper than the rock holds slide down, as a real edifice's do: the game's mountains were
            // steeper than any rock stands; the share is the rivers' work after that)
            for (int c = 0; c < N; c++) sea[c] = h[c] <= 0;
            var before = (double[])h.Clone();
            double v0 = Volume(before);
            Stages?.Invoke("a_depart", h, n);
            // (piste 2 keeps the game's slopes: slid down to the threshold, the game's detail became planes, its summit
            // 730 m lower, section 2.27)
            if (P.JeuTasser > 0) Erode(h, sea, n, 2, 0.0, P.M, 0.0, P.CanalKm2 * 1e6, tan, 0.0, P.LateralKm2 * 1e6, kfo, null, work);
            Stages?.Invoke("b_tasse", h, n);
            double settled = 0;
            for (int c = 0; c < N; c++) if (before[c] > h[c]) settled += before[c] - h[c];
            before = null;
            var reff = (double[])h.Clone();
            double v = Volume(reff);
            double share = P.JeuPart > 0 ? P.JeuPart : P.VieuxVolume;
            Lap("préparation");
            // (in chunks of five steps at most: the game's island is high, its rivers cut fast, the share is reached early)
            int budget = Math.Max(20, P.Pas / 5);
            double removed = P.JeuEntaille > 0
                ? ErodeSpreadingCuts(h, reff, share * v, budget, P, kfo, tan, cutLimit, n, work, sea, d => progress?.Invoke(0.06f + 0.84f * d / budget))
                : ErodeUntil(h, reff, share * v, budget, P, null, kfo, tan, n, land, dCoast, recul, work, sea,
                             d => progress?.Invoke(0.06f + 0.84f * d / budget));
            int steps = work.Steps, flowCalls = work.FlowCalls;
            double flowS = work.FlowTicks / (double)System.Diagnostics.Stopwatch.Frequency;
            Stages?.Invoke("c_erode", h, n);
            Lap($"érosion ({steps} pas)");
            work = null; reff = null; kfo = null; tan = null; dCoast = null; recul = null;
            for (int c = 0; c < N; c++) h[c] -= low;

            // ---- the sea risen again: closed hollows floored, the drowned valley heads filled with alluvium, the shoreface
            // smoothed; the valley floors rising gently inland; the fine grain of the steep ground
            // (the shallows and the bays' floors are the game's: the sea floor kept as it was, the land only worn; the
            // valleys the rivers cut down to the sea's level stay land, their floors raised below by the alluvium)
            for (int c = 0; c < N; c++)
            {
                if (orig[c] <= 0 && h[c] <= 0 && !lakeBasin[c]) h[c] = orig[c];
                else if (orig[c] > 0 && h[c] < 0.05) h[c] = 0.05;
            }
            for (int c = 0; c < N; c++) land[c] = h[c] > 0;
            FillHoles(h, land, n);
            if (P.Comblement < 1.0 && low > 0) FillDrownedHeads(h, n, low, P.Comblement);
            AlluvialRise(h, n, protect);
            if (P.GrainM > 0) Grain(h, n, rng, P.GrainM);
            // (the game's lakes as they were; their shores neither above the level they spill at, nor below it: the rim
            // keeps its water without standing up as a wall where the ground round it was worn)
            for (int c = 0; c < N; c++)
            {
                if (lakeBasin[c]) h[c] = orig[c];
                else if (protect[c])
                {
                    double lv = Math.Min(orig[c], shoreLevel[c] + 0.5);
                    if (h[c] < lv) h[c] = lv;
                }
            }
            Stages?.Invoke("d_apres", h, n);
            FillBasins(h, n, lakeBasin);
            Stages?.Invoke("e_combles", h, n);
            // (its mountains given back part of the height they lost, the more the higher: the same valleys and crests, the
            // game's massif standing as high as it stood)
            double top1 = 0;
            for (int c = 0; c < N; c++) top1 = Math.Max(top1, h[c]);
            if (P.JeuSommet > 0 && top0 > top1 && P.JeuSoulever > 0)
            {
                // (piste 2: the massif lifted as a whole, a smooth swell shaped as the game's mountains over 2 km, its valleys
                // lifted with its crests: raising each point by its own height steepened every slope of the mountains up
                // to 1.8 times, the cuts' flanks into walls, section 2.27)
                var sm2 = (double[])orig.Clone();
                GaussReflect(sm2, n, 2000.0 / Step);
                double smTop = 0;
                for (int c = 0; c < N; c++) smTop = Math.Max(smTop, sm2[c]);
                double s1 = 0.35 * smTop;
                var lift = new double[N];
                for (int c = 0; c < N; c++)
                {
                    if (!(h[c] > 0) || lakeBasin[c] || protect[c] || smTop <= s1) continue;
                    double u = Math.Clamp((sm2[c] - s1) / (smTop - s1), 0.0, 1.0);
                    lift[c] = u * u;
                }
                sm2 = null;
                // (the swell's height found so that the summit stands as high as the game's, never higher: the highest
                // point after the swell rises with it, a halving search; v144: three steps of a guess overshot to 5 860 m
                // where the eroded summit stood off the swell's top)
                double target = top1 + P.JeuSommet * (top0 - top1), glo = 0.0, ghi = 4.0 * (top0 - top1);
                double MaxWith(double gg)
                {
                    double best = 0;
                    for (int c = 0; c < N; c++) best = Math.Max(best, h[c] + gg * lift[c]);
                    return best;
                }
                if (MaxWith(ghi) <= target) glo = ghi;
                else
                    for (int it = 0; it < 30 && ghi - glo > 0.5; it++)
                    {
                        double gm = 0.5 * (glo + ghi);
                        if (MaxWith(gm) > target) ghi = gm; else glo = gm;
                    }
                double g = glo;
                for (int c = 0; c < N; c++) h[c] += g * lift[c];
                // (the swell tilted the flat floors and the gentle valleys turning towards the massif: their new hollows
                // filled, 50 a hundred km² otherwise)
                FillBasins(h, n, lakeBasin);
            }
            else if (P.JeuSommet > 0 && top0 > top1)
            {
                double gain = P.JeuSommet * (top0 - top1), h1 = 0.35 * top1;
                for (int c = 0; c < N; c++)
                {
                    if (h[c] <= h1) continue;
                    double u = (h[c] - h1) / (top1 - h1);
                    h[c] += gain * u * u * (3.0 - 2.0 * u);
                }
            }
            Stages?.Invoke("f_sommet", h, n);
            progress?.Invoke(0.97f);
            Lap("fin de l'érosion");

            double top = 0;
            for (int c = 0; c < N; c++) top = Math.Max(top, h[c]);
            double qs = top > QBase + 65535 * QStep - 10.0 ? 0.1 : QStep;
            var hf = new float[N];
            for (int c = 0; c < N; c++) hf[c] = Quantize(h[c], qs);
            var rel = new SkeletonRelief(n, hf)
            {
                Centres = tops.Count, HeightTarget = top0, Removed = v > 0 ? removed / v : 0, FromGameRelief = true,
                GameLakeCount = lakes, QStepUsed = qs, OldRemoved = v0 > 0 ? settled / v0 : 0,
            };
            rel.Measure();
            Lap("fin");
            rel.Seconds = sw.Elapsed.TotalSeconds;
            rel.Timings = laps.ToString();
            rel.ErodeSteps1 = steps; rel.FlowCalls = flowCalls; rel.FlowSeconds = flowS;
            if (tops.Count > 0) { rel.YoungTopX = CellX(tops[0], n); rel.YoungTopZ = CellZ(tops[0], n); }
            progress?.Invoke(1f);
            return rel;
        }

        /// <summary>The patches of <paramref name="basin"/> (four-connected) at least <paramref name="minDepth"/> deep where
        /// <paramref name="depth"/> is given and at least <paramref name="minCells"/> cells wide, none of them touching
        /// <paramref name="exclude"/>: marked in <paramref name="keep"/>; their count.</summary>
        private static int KeepBigBasins(bool[] basin, double[] depth, int n, double minDepth, int minCells, bool[] keep, bool[] exclude = null)
        {
            int N = n * n, count = 0;
            var seen = new bool[N];
            var stack = new Stack<int>();
            var cells = new List<int>();
            for (int s = 0; s < N; s++)
            {
                if (!basin[s] || seen[s]) continue;
                cells.Clear();
                seen[s] = true;
                stack.Push(s);
                double deepest = 0;
                bool excluded = false;
                while (stack.Count > 0)
                {
                    int c = stack.Pop();
                    cells.Add(c);
                    if (depth != null) deepest = Math.Max(deepest, depth[c]);
                    if (exclude != null && exclude[c]) excluded = true;
                    int r = c / n, x = c - r * n;
                    if (r > 0 && basin[c - n] && !seen[c - n]) { seen[c - n] = true; stack.Push(c - n); }
                    if (r < n - 1 && basin[c + n] && !seen[c + n]) { seen[c + n] = true; stack.Push(c + n); }
                    if (x > 0 && basin[c - 1] && !seen[c - 1]) { seen[c - 1] = true; stack.Push(c - 1); }
                    if (x < n - 1 && basin[c + 1] && !seen[c + 1]) { seen[c + 1] = true; stack.Push(c + 1); }
                }
                if (excluded || (depth != null && deepest < minDepth) || cells.Count < minCells) continue;
                count++;
                foreach (int c in cells) keep[c] = true;
            }
            return count;
        }

        /// <summary>The water (<paramref name="water"/>) joined to the grid's edge, eight-connected: the open sea.</summary>
        private static bool[] OpenWater(bool[] water, int n)
        {
            int N = n * n;
            var open = new bool[N];
            var stack = new Stack<int>();
            void Push(int k) { if (water[k] && !open[k]) { open[k] = true; stack.Push(k); } }
            for (int i = 0; i < n; i++) { Push(i); Push((n - 1) * n + i); Push(i * n); Push(i * n + n - 1); }
            while (stack.Count > 0)
            {
                int k = stack.Pop(), r = k / n, c = k - r * n;
                for (int dr = -1; dr <= 1; dr++)
                    for (int dc = -1; dc <= 1; dc++)
                    {
                        int rr = r + dr, cc = c + dc;
                        if ((dr | dc) == 0 || rr < 0 || cc < 0 || rr >= n || cc >= n) continue;
                        Push(rr * n + cc);
                    }
            }
            return open;
        }

        public string Stats() => (Piste == 2 ? "piste 2, le relief du jeu orienté dans la pente et creusé de vallées, "
                                  : Piste == 3 ? "piste 3, le détail du jeu orienté dans la pente, "
                                  : FromGameRelief ? $"jeu + réel (relief du jeu, érosion de {Model?.Name ?? "Tahiti"}), "
                                  : Model != null ? $"île modèle {Model.Name} ({Model.TypeLabel}), " : "") +
                                 $"relief {Source} : {N}² cases de {Step:0} m, {Centres} {(FromGameRelief ? "massif(s)" : "volcan(s)")}, {AreaKm2:0} km², sommet {MaxHeight:0} m " +
                                 $"({(FromGameRelief ? "jeu" : "édifice")} {HeightTarget:0} m), {Removed * 100:0.0} % enlevé, terres jusqu'à {LandRadius / 1000:0.0} km" +
                                 (Source == "fait" && FromGameRelief ? $" par les rivières, {OldRemoved * 100:0.0} % par les pentes tassées, {GameLakeCount} lac(s) du jeu gardé(s), {ErodeSteps1} pas" : "") +
                                 (Source == "fait" && !FromGameRelief ? $", vieux massif {OldRemoved * 100:0} % enlevé, {Flows} coulées, {Cones} cônes" +
                                  (HasCaldera ? ", caldeira" + (CraterLake ? " et lac" : "") : "") + (Rugged ? ", côte découpée" : "") +
                                  (Spectacle ? $", spectaculaire ({ValleyLakeCount} lacs de vallée)" : "") : "") +
                                 (Seconds > 0 ? $", {Seconds:0.0} s" : "") +
                                 (Timings.Length > 0 ? $" ({Timings} ; écoulement {FlowCalls} fois, {FlowSeconds:0.0} s)" : "");

        // ---- file: "TDR1", version, n, then the heights as 16-bit steps of 7 cm from -400 m, gzip

        // ("TDR2": the same, with its height step written after the header, for the reliefs above 4 187 m)
        private const int Magic = 0x31524454, Magic2 = 0x32524454;
        private const double QStep = 0.07, QBase = -400.0;

        private static float Quantize(double h) => Quantize(h, QStep);
        private static float Quantize(double h, double q) => (float)(QBase + Math.Clamp(Math.Round((h - QBase) / q), 0, 65535) * q);

        public byte[] Encode()
        {
            using var ms = new MemoryStream();
            using (var gz = new System.IO.Compression.GZipStream(ms, System.IO.Compression.CompressionLevel.Optimal, true))
            using (var w = new BinaryWriter(gz))
            {
                bool two = QStepUsed != QStep;
                w.Write(two ? Magic2 : Magic); w.Write(Version); w.Write(N);
                w.Write(Centres); w.Write(HeightTarget); w.Write(Removed); w.Write(Seconds);
                if (two) w.Write(QStepUsed);
                foreach (float v in H) w.Write((ushort)Math.Clamp(Math.Round((v - QBase) / QStepUsed), 0, 65535));
            }
            return ms.ToArray();
        }

        private static SkeletonRelief Decode(byte[] bytes)
        {
            using var ms = new MemoryStream(bytes);
            using var gz = new System.IO.Compression.GZipStream(ms, System.IO.Compression.CompressionMode.Decompress);
            using var r = new BinaryReader(new BufferedStream(gz, 1 << 16));
            int magic = r.ReadInt32();
            if ((magic != Magic && magic != Magic2) || r.ReadInt32() != Version) return null;
            int n = r.ReadInt32();
            if (n < 64 || n > 4096) return null;
            int centres = r.ReadInt32();
            double ht = r.ReadDouble(), removed = r.ReadDouble(), secs = r.ReadDouble();
            double q = magic == Magic2 ? r.ReadDouble() : QStep;
            if (!(q >= 0.01 && q <= 1.0)) return null;
            var h = new float[n * n];
            for (int k = 0; k < h.Length; k++) h[k] = (float)(QBase + r.ReadUInt16() * q);
            var rel = new SkeletonRelief(n, h) { Centres = centres, HeightTarget = ht, Removed = removed, Seconds = secs, QStepUsed = q };
            rel.Measure();
            return rel;
        }

        private void Measure()
        {
            double half = N * Step * 0.5, far = 0;
            float top = 0f;
            long land = 0;
            for (int r = 0; r < N; r++)
                for (int c = 0; c < N; c++)
                {
                    float v = H[r * N + c];
                    if (v <= 0f) continue;
                    land++;
                    if (v > top) top = v;
                    double dx = (c + 0.5) * Step - half, dz = half - (r + 0.5) * Step;
                    double d = dx * dx + dz * dz;
                    if (d > far) far = d;
                }
            MaxHeight = top;
            LandRadius = Math.Sqrt(far);
            AreaKm2 = land * Step * Step / 1e6;
        }

        // ================================================================== generation

        /// <summary>Makes a relief (tools/reel/proto.py generate): <paramref name="heightM"/> the edifice's top before the
        /// erosion; <paramref name="progress"/> told 0..1 as it goes.</summary>
        public static SkeletonRelief Generate(ulong seed, Params P, double heightM, Action<float> progress = null)
        {
            var sw = System.Diagnostics.Stopwatch.StartNew();
            // (where the time goes, stage by stage: measured only)
            var laps = new System.Text.StringBuilder();
            double lapMs = 0;
            void Lap(string stage)
            {
                double now = sw.Elapsed.TotalMilliseconds;
                laps.Append(laps.Length > 0 ? ", " : "").Append(stage).Append(' ')
                    .Append(((now - lapMs) / 1000.0).ToString("0.00", System.Globalization.CultureInfo.InvariantCulture)).Append(" s");
                lapMs = now;
            }
            var rng = new Rng(seed);
            double R = P.RayonKm * 1000.0;
            double H = heightM;

            // ---- the outline, drawn from the shape model of 62 real volcanic islands (ShapeModel); a rugged coast in
            // the trial "découpe", its roughness drawn from the rugged real ones (Martinique, Raiatea...)
            bool jag = rng.Uniform() < P.Dechiquete;
            var rv = ShapeModel.Roughness;
            double rough = rv[rng.Integers(0, rv.Length)];
            double[] ox, oy;
            // (no longer than nine real islands in ten of this area, 76 km: the Île Mère stays one island to cross)
            while (!DrawOutline(rng, rough, out ox, out oy) || LongAxis(ox, oy) * R * Math.Sqrt(Math.PI) > P.LongueurMaxM) { }
            if (rng.Uniform() < 0.5)
            {
                Array.Reverse(ox); Array.Reverse(oy);
                for (int i = 0; i < oy.Length; i++) oy[i] = -oy[i];
            }
            double ang = rng.Uniform(0.0, 2.0 * Math.PI), ca = Math.Cos(ang), sa = Math.Sin(ang), scl = R * Math.Sqrt(Math.PI);
            double xmin = double.MaxValue, xmax = double.MinValue, ymin = double.MaxValue, ymax = double.MinValue;
            for (int i = 0; i < ox.Length; i++)
            {
                double x = (ox[i] * ca - oy[i] * sa) * scl, y = (ox[i] * sa + oy[i] * ca) * scl;
                ox[i] = x; oy[i] = y;
                xmin = Math.Min(xmin, x); xmax = Math.Max(xmax, x); ymin = Math.Min(ymin, y); ymax = Math.Max(ymax, y);
            }
            double sx = 0.5 * (xmin + xmax), sy = 0.5 * (ymin + ymax);
            for (int i = 0; i < ox.Length; i++) { ox[i] -= sx; oy[i] -= sy; }
            double size = Math.Max(xmax - xmin, ymax - ymin) + 2.0 * 9000.0;
            int n = (int)(Math.Min(Math.Max(size, 3.6 * R), 96000.0) / Step) / 2 * 2;
            int N = n * n;
            // (the volcanoes are placed on the plain outline, so that the rugged trial is the same island)
            var maskBase = RasterPolygon(ox, oy, n);
            // (rugged as the real coasts between the third and the ninth tenth of roughness, Martinique, Raiatea: the most
            // rugged of all, drowned islands like Tutuila or Mayotte, cut their bays to the summit)
            if (jag) Ruggedize(new Rng(seed ^ 0xDEC0_0FE5_7A11_0001UL), ox, oy, rough, rv[(int)(0.75 * rv.Length)], rv[(int)(0.9 * rv.Length)], scl);
            var mask = jag ? RasterPolygon(ox, oy, n) : maskBase;
            var dIn = new float[N];
            var dOut = new float[N];
            var near = new int[N];
            var notMask = new bool[N];
            for (int c = 0; c < N; c++) notMask[c] = !mask[c];
            Edt(notMask, n, dIn, near);                      // land: cells from the sea
            Edt(mask, n, dOut, near);                        // sea: cells from the land
            double dmax = 0;
            for (int c = 0; c < N; c++) { dIn[c] *= (float)Step; dOut[c] *= (float)Step; if (mask[c] && dIn[c] > dmax) dmax = dIn[c]; }
            var dPick = dIn;
            double dmaxPick = dmax;
            if (jag)
            {
                dPick = new float[N];
                for (int c = 0; c < N; c++) notMask[c] = !maskBase[c];
                Edt(notMask, n, dPick, near);
                dmaxPick = 0;
                for (int c = 0; c < N; c++) { dPick[c] *= (float)Step; if (maskBase[c] && dPick[c] > dmaxPick) dmaxPick = dPick[c]; }
            }
            double tanSub = Math.Tan(P.PenteSousMarineDeg * Math.PI / 180.0);
            progress?.Invoke(0.03f);
            Lap("contour");

            // ---- the base: the real islands' median profile against the distance to the sea, spurs and hollows on it
            var prof = ShapeModel.Profile;
            double pmax = 0;
            foreach (double v in prof) pmax = Math.Max(pmax, v);
            var rk = new double[12];
            var pv = new double[12];
            rk[0] = 0; pv[0] = 0; rk[11] = 1; pv[11] = prof[9] / pmax;
            for (int i = 0; i < 10; i++) { rk[i + 1] = (i + 0.5) / 10.0; pv[i + 1] = prof[i] / pmax; }
            var hm1 = SmoothField(rng.Next(), n, 6000.0 / Step / 2.5);
            var hm2 = SmoothField(rng.Next(), n, 2500.0 / Step / 2.5);
            var hmod = new float[N];
            var taper = new float[N];
            var ho = new double[N];
            for (int c = 0; c < N; c++)
            {
                hmod[c] = (float)(1.0 + 0.18 * hm1[c] + 0.06 * hm2[c]);
                taper[c] = (float)Math.Pow(Math.Clamp(dIn[c] / (0.3 * dmax), 0.0, 1.0), 0.7);
                ho[c] = H * P.Socle * Interp(dIn[c] / dmax, rk, pv) * hmod[c];
            }
            hm1 = null; hm2 = null;
            // the young volcano's top: where the real islands' summits stand against the distance to the sea
            double want = ShapeModel.SummitD[rng.Integers(0, ShapeModel.SummitD.Length)];
            int top = PickCell(rng, N, c => maskBase[c] && Math.Abs(dPick[c] / dmaxPick - want) < 0.04);
            if (top < 0) { top = 0; for (int c = 0; c < N; c++) if (dPick[c] > dPick[top]) top = c; }
            double yx = CellX(top, n), yz = CellZ(top, n);
            // the old volcanoes: one or two, on ground far from the sea, away from the young one
            double L = Math.Sqrt(Math.PI) * R;
            var olds = new List<(double x, double z)>();
            int nOld = rng.Uniform() < 0.6 ? 1 : 2;
            for (int o = 0; o < nOld; o++)
            {
                int c0 = PickCell(rng, N, c =>
                {
                    if (!maskBase[c] || dPick[c] <= 0.45 * dmaxPick) return false;
                    double x = CellX(c, n), z = CellZ(c, n);
                    if (Math.Sqrt((x - yx) * (x - yx) + (z - yz) * (z - yz)) <= 0.45 * L) return false;
                    foreach (var (px, pz) in olds) if (Math.Sqrt((x - px) * (x - px) + (z - pz) * (z - pz)) <= 0.35 * L) return false;
                    return true;
                });
                if (c0 < 0) break;
                olds.Add((CellX(c0, n), CellZ(c0, n)));
            }
            if (olds.Count == 0)
            {
                // (a compact island with its summit in the middle: the old volcano on the land farthest from the young one,
                // well inland; the Île Mère always has its old massif)
                int best = -1;
                double bs = 0;
                for (int c = 0; c < N; c++)
                {
                    if (!maskBase[c] || dPick[c] <= 0.25 * dmaxPick) continue;
                    double x = CellX(c, n) - yx, z = CellZ(c, n) - yz;
                    double sc = Math.Sqrt(x * x + z * z) * dPick[c];
                    if (sc > bs) { bs = sc; best = c; }
                }
                if (best >= 0) olds.Add((CellX(best, n), CellZ(best, n)));
            }
            var soft = SmoothField(rng.Next(), n, 6000.0 / Step / 2.5);
            var k2 = SmoothField(rng.Next(), n, 2000.0 / Step / 2.5);
            var kfField = new float[N];
            var hard01 = new float[N];
            for (int c = 0; c < N; c++)
            {
                kfField[c] = (float)Math.Exp(P.Durete * soft[c] + 0.35 * k2[c]);
                hard01[c] = (float)Math.Clamp(-0.6 * soft[c] - 0.1, 0.0, 1.0);
            }
            soft = null; k2 = null;
            double low = P.MerBasseM * (jag ? 2.0 : 1.0);
            var core = new float[N];
            var rim = new float[N];
            foreach (var (vx, vz) in olds)
            {
                double Ro = rng.Uniform(0.9, 1.4) * dmax, Ho = H * rng.Uniform(P.VieuxHauteurMin, P.VieuxHauteurMax);
                var st = new Stretch(rng, Ro);
                double rcore = 0.35 * Ro;
                Parallel.For(0, n, r =>
                {
                    for (int c = r * n, e = c + n; c < e; c++)
                    {
                        double dx = CellX(c, n) - vx, dz = CellZ(c, n) - vz;
                        double v = Ho * Math.Pow(Math.Clamp(1.0 - st.R(dx, dz), 0.0, 1.0), P.P) * taper[c] * hmod[c];
                        if (v > ho[c]) ho[c] = v;
                        double rr = Math.Sqrt(dx * dx + dz * dz);
                        core[c] += (float)Math.Exp(-(rr / rcore) * (rr / rcore));
                        double q = (rr - 1.4 * rcore) / (0.45 * rcore);
                        rim[c] += (float)Math.Exp(-q * q);
                    }
                });
            }
            for (int c = 0; c < N; c++) ho[c] = mask[c] ? Math.Max(ho[c], 1.0) : -dOut[c] * tanSub - 0.5;
            if (olds.Count > 0 && rng.Uniform() < P.Plateaux)
            {
                // (worn old shields flattened at the top: the Alakai of Kauai, the Plaine des Cafres)
                double mx = 0;
                for (int c = 0; c < N; c++) if (mask[c]) mx = Math.Max(mx, ho[c]);
                double lvl = mx * rng.Uniform(0.78, 0.9);
                for (int c = 0; c < N; c++) if (mask[c] && ho[c] > lvl) ho[c] = lvl + (ho[c] - lvl) * 0.12;
            }
            GaussReflect(ho, n, 1.0);
            SeedNoise(rng, P, ho, n, H);
            Border(ho, n, low);
            progress?.Invoke(0.06f);
            Lap("vieux volcans");

            // ---- stage 1: the old island worn long; its altered cores into cirques, walls where the rock is hard
            var kfOld = new float[N];
            var tanOld = new float[N];
            for (int c = 0; c < N; c++)
            {
                kfOld[c] = kfField[c] * (float)(1.0 + P.Coeur * Math.Clamp(core[c], 0f, 1f));
                double hard = Math.Clamp(Math.Max(hard01[c], 0.85 * Math.Clamp(rim[c], 0f, 1f)), 0.0, 1.0);
                tanOld[c] = (float)Math.Tan((P.PenteLimiteDeg + (P.PenteDureDeg - P.PenteLimiteDeg) * hard) * Math.PI / 180.0);
            }
            core = null; rim = null;
            var h = new double[N];
            var land0 = new bool[N];
            var seaFeat = new bool[N];
            for (int c = 0; c < N; c++) { h[c] = ho[c] + low; land0[c] = h[c] > 0; seaFeat[c] = !land0[c]; }
            var dCoast = new float[N];
            Edt(seaFeat, n, dCoast, near);
            var sfr = SmoothField(rng.Next(), n, 4000.0 / Step / 2.5);
            var recul = new float[N];
            for (int c = 0; c < N; c++)
            {
                dCoast[c] *= (float)Step;
                recul[c] = (float)(P.ReculM * 1.4 * Math.Clamp(0.8 + 1.2 * sfr[c], 0.0, 3.0));
            }
            var kfo = Normalised(kfOld, land0);
            var ref1 = (double[])h.Clone();
            double v1 = Volume(ref1);
            var work = new Work(N);
            var sea = new bool[N];
            Lap("préparation");
            double rem1 = ErodeUntil(h, ref1, P.VieuxVolume * v1, P.Pas, P, null, kfo, tanOld, n, land0, dCoast, recul, work, sea,
                                     d => progress?.Invoke(0.06f + 0.5f * d / P.Pas));
            kfo = null;
            int steps1 = work.Steps;
            Lap($"érosion 1 ({steps1} pas)");

            // ---- stage 2: the young volcano grows over the old island, its lava filling the old valleys on its side
            // (stretched along its rift zone and uneven round it: its lava's edge on the old island is no arc)
            double Ry = rng.Uniform(P.JeuneRayonMin, P.JeuneRayonMax) * dmax;
            var sty = new Stretch(rng, Ry);
            var hy = new double[N];
            bool hasYoung = P.JeuneHauteur > 0.0;
            for (int c = 0; c < N; c++)
                hy[c] = H * P.JeuneHauteur * Math.Pow(Math.Clamp(1.0 - sty.R(CellX(c, n) - yx, CellZ(c, n) - yz), 0.0, 1.0), P.P) * taper[c];
            GaussReflect(hy, n, 1.0);
            var noisy = new double[N];
            for (int c = 0; c < N; c++) noisy[c] = Math.Max(hy[c], 0.5);
            SeedNoise(rng, P, noisy, n, H);
            var youngTop = new bool[N];
            var hStart0 = new double[N];
            for (int c = 0; c < N; c++)
            {
                bool on = mask[c] && hy[c] > 0.0;
                double y = on ? noisy[c] + low : double.NegativeInfinity;
                youngTop[c] = y > h[c] + 0.5;
                if (youngTop[c]) h[c] = y;
                hStart0[c] = Math.Max(ho[c], on ? y - low : double.NegativeInfinity);
            }
            hy = null; noisy = null; ho = null; taper = null; hmod = null;
            Border(h, n, low);
            var kf3 = new float[N];
            var tan3 = new float[N];
            var rain = new double[N];
            var land3 = new bool[N];
            for (int c = 0; c < N; c++)
            {
                kf3[c] = youngTop[c] ? kfField[c] : kfOld[c];
                tan3[c] = youngTop[c] ? (float)Math.Tan((P.PenteLimiteDeg + (P.PenteDureDeg - P.PenteLimiteDeg) * hard01[c]) * Math.PI / 180.0) : tanOld[c];
                rain[c] = youngTop[c] ? P.Permeable : 1.0;
                land3[c] = h[c] > 0;
                seaFeat[c] = !land3[c];
            }
            kfField = null; kfOld = null; tanOld = null; hard01 = null;
            GaussReflect(rain, n, 300.0 / Step);
            var rainF = new float[N];
            for (int c = 0; c < N; c++) rainF[c] = (float)rain[c];
            rain = null;
            Edt(seaFeat, n, dCoast, near);
            sfr = SmoothField(rng.Next(), n, 4000.0 / Step / 2.5);
            for (int c = 0; c < N; c++)
            {
                dCoast[c] *= (float)Step;
                recul[c] = (float)(P.ReculM * (youngTop[c] ? 0.3 : 0.6) * Math.Clamp(0.8 + 1.2 * sfr[c], 0.0, 3.0));
            }
            sfr = null;
            // ---- stage 3: everything worn together; the young lava drinks the rain, little runs off it
            var kf3n = Normalised(kf3, land3);
            var ref3 = (double[])h.Clone();
            double v3 = Volume(ref3);
            Lap("volcan jeune");
            double rem3 = ErodeUntil(h, ref3, P.JeuneVolume * v3, P.Pas / 2, P, rainF, kf3n, tan3, n, land3, dCoast, recul, work, sea,
                                     d => progress?.Invoke(0.56f + 0.3f * d / (P.Pas / 2)));
            int steps2 = work.Steps, flowCalls = work.FlowCalls;
            double flowS = work.FlowTicks / (double)System.Diagnostics.Stopwatch.Frequency;
            Lap($"érosion 2 ({steps2} pas)");
            work = null; kf3 = null; kf3n = null; tan3 = null; rainF = null; dCoast = null; recul = null;
            for (int c = 0; c < N; c++) h[c] -= low;

            // closed hollows the risen sea would have drowned inside the land: a low flat floor
            var landNow = new bool[N];
            for (int c = 0; c < N; c++) landNow[c] = h[c] > 0;
            FillHoles(h, landNow, n);
            Lap("creux noyés");
            // the young volcano's latest lava: flows to the sea (deltas: more of them on a rugged coast) and scoria cones
            var rngF = new Rng(seed ^ 0xF10E_5000_0000_0002UL);
            var vents = new Vents(rngF, h, n, yx, yz, Ry);
            var ridge = new double[N];
            int nFlows = rngF.Integers(6, 15), nCones = rngF.Integers(12, 36);
            // (fewer on an island whose young volcano is small or gone: the few late eruptions of the old islands)
            nFlows = (int)Math.Round(nFlows * P.Coulees * (hasYoung ? 1.0 : 0.0));
            nCones = (int)Math.Round(nCones * P.ConesScories);
            var rngC = new Rng(seed ^ 0xC0E5_0000_0000_0003UL);
            int flows = LavaFlows(rngF, h, n, vents, nFlows * (jag ? 2 : 1), jag ? 2.0 : 1.0, ridge);
            int cones = CinderCones(rngC, h, n, new Vents(rngC, h, n, yx, yz, Ry), nCones, youngTop);
            ridge = null;
            Lap("coulées et cônes");
            // the old valleys the young lava dammed (and the hollows behind its flows) fill with alluvium: high plains that
            // drain to their outlet (the Plaine des Palmistes, the Plaine des Cafres of La Réunion), not closed basins the
            // game's hydrology would make into lakes; the caldera's lake comes after
            FillBasins(h, n);
            Lap("hautes plaines");
            // the rivers fill the heads of their drowned valleys with alluvium (not on a rugged coast: the rias stay open)
            if (P.Comblement < 1.0 && low > 0 && !jag) FillDrownedHeads(h, n, low, P.Comblement);
            // the shallow sea floor reworked by the waves (v3: the player's "bourrelets sous l'eau")
            ShelfSmooth(h, n, rng);
            Lap("fonds de baies, avant-côte");
            // the young volcano's caldera, younger than the valleys round it; a crater lake on its floor now and then
            bool caldera = false, lake = false;
            bool wantCaldera = rng.Uniform() < P.Caldeira;
            double rcal = rng.Uniform(0.12, 0.22) * dmaxPick * 1.4;
            var keep = new bool[N];
            // (an old island has neither: its calderas and summits are long worn into cirques and crests)
            if (wantCaldera && hasYoung) (caldera, lake) = Caldera(new Rng(seed ^ 0xCA1D_E7A0_0000_0004UL), P, h, n, yx, yz, rcal, keep);
            // (no caldera: the young volcano ends in a pointed summit cone, as the real young summits do)
            if (!caldera && hasYoung) SummitCone(new Rng(seed ^ 0x5C0E_0000_0000_0006UL), P, h, n, yx, yz);
            // (no lake in it: a maar on the young volcano's flank, an explosion crater with its lake; the Fort de l'Œil
            // stands by the island's biggest lake)
            if (!lake)
            {
                var rngM = new Rng(seed ^ 0x3AA2_0000_0000_0005UL);
                // (an island without a young volcano keeps the lake of one of its old craters on its gentle heights:
                // Grand Étang in Grenada, Freshwater Lake in Dominica, 2.19)
                var where = youngTop;
                if (!hasYoung)
                {
                    where = new bool[N];
                    for (int c = 0; c < N; c++) where[c] = h[c] > 200.0;
                }
                lake = Maar(rngM, h, n, new Vents(rngM, h, n, yx, yz, Ry), where, keep, P.MaarPenteMaxDeg);
            }
            Lap("caldeira, maar");
            // trial "spectaculaire" (section 2.22): what makes the game's own islands impressive, a hero massif, sharp
            // crests, valley lakes (the bare rock over the upper slopes is the terrain's, TerrainSampler.AttachRelief)
            int valleyLakes = 0;
            if (P.Spectacle)
            {
                var rngS = new Rng(seed ^ 0x5BEC_7AC1_E000_0007UL);
                HeroMassif(rngS, h, n);
                Sharpen(h, n, keep);
                valleyLakes = ValleyLakes(rngS, h, n, keep, rngS.Integers(2, 5));
                lake |= valleyLakes > 0;
                Lap("spectaculaire");
            }
            // the low valley floors rise gently inland, as alluvial plains do (not flat at the sea's level for kilometres)
            AlluvialRise(h, n, keep);
            // fine roughness where the ground is steep, more on the crests
            if (P.GrainM > 0) Grain(h, n, rng, P.GrainM);
            // (the grain's pits at the foot of slopes filled too, the caldera and its lake left)
            FillBasins(h, n, keep);
            progress?.Invoke(0.95f);
            Lap("grain");

            var hf = new float[N];
            for (int c = 0; c < N; c++) hf[c] = Quantize(h[c]);
            double v0 = 0;
            for (int c = 0; c < N; c++) if (hStart0[c] > 0) v0 += hStart0[c];
            double after = 0;
            for (int c = 0; c < N; c++) if (h[c] > 0) after += h[c];
            var rel = new SkeletonRelief(n, hf)
            {
                Centres = 1 + olds.Count, HeightTarget = heightM, Removed = v0 > 0 ? Math.Max(0.0, 1.0 - after / v0) : 0,
                Rugged = jag, HasCaldera = caldera, CraterLake = lake, Flows = flows, Cones = cones,
                Spectacle = P.Spectacle, ValleyLakeCount = valleyLakes,
                OldRemoved = v1 > 0 ? rem1 / v1 : 0, YoungRemoved = v3 > 0 ? rem3 / v3 : 0
            };
            rel.Measure();
            Lap("fin");
            rel.Seconds = sw.Elapsed.TotalSeconds;
            rel.Timings = laps.ToString();
            rel.ErodeSteps1 = steps1; rel.ErodeSteps2 = steps2; rel.FlowCalls = flowCalls; rel.FlowSeconds = flowS;
            rel.YoungTopX = yx; rel.YoungTopZ = yz;
            progress?.Invoke(1f);
            return rel;
        }

        // ------------------------------------------------------------------ forme 3 helpers

        private static double CellX(int c, int n) => (c % n + 0.5) * Step - n * Step / 2.0;
        private static double CellZ(int c, int n) => n * Step / 2.0 - (c / n + 0.5) * Step;

        private static double Interp(double x, double[] xs, double[] ys)
        {
            if (x <= xs[0]) return ys[0];
            for (int i = 1; i < xs.Length; i++)
                if (x <= xs[i]) return ys[i - 1] + (ys[i] - ys[i - 1]) * (x - xs[i - 1]) / (xs[i] - xs[i - 1]);
            return ys[^1];
        }

        private static int PickCell(Rng rng, int N, Func<int, bool> ok)
        {
            var idx = new List<int>();
            for (int c = 0; c < N; c++) if (ok(c)) idx.Add(c);
            return idx.Count == 0 ? -1 : idx[rng.Integers(0, idx.Count)];
        }

        private static void Border(double[] h, int n, double low)
        {
            // (the outer cells stay sea: the island never reaches them, and the loops need no bounds checks)
            for (int r = 0; r < n; r++)
                for (int c = 0; c < n; c++)
                    if (r < 2 || c < 2 || r >= n - 2 || c >= n - 2) h[r * n + c] = Math.Min(h[r * n + c], -low - 1.0);
        }

        private static double Volume(double[] h)
        {
            double v = 0;
            foreach (double x in h) if (x > 0) v += x;
            return v;
        }

        private static float[] Normalised(float[] kf, bool[] land)
        {
            double s = 0; long cnt = 0;
            for (int c = 0; c < kf.Length; c++) if (land[c]) { s += kf[c]; cnt++; }
            float k = (float)(cnt > 0 ? cnt / s : 1.0);
            var o = new float[kf.Length];
            for (int c = 0; c < kf.Length; c++) o[c] = kf[c] * k;
            return o;
        }

        /// <summary>A faint noise where the streams will start (stronger on high islands).</summary>
        private static void SeedNoise(Rng rng, Params P, double[] h, int n, double H)
        {
            double amp = P.BruitM * Math.Pow(Math.Max(1.0, H / 1500.0), 0.8);
            var a = SmoothField(rng.Next(), n, 3000.0 / Step / 2.5);
            var b = SmoothField(rng.Next(), n, 1000.0 / Step / 2.5);
            var d = SmoothField(rng.Next(), n, 300.0 / Step / 2.5);
            for (int c = 0; c < h.Length; c++)
                if (h[c] > 0) h[c] += (a[c] * amp * 1.3 + b[c] * amp + d[c] * amp * 0.35) * Math.Clamp(h[c] / 50.0, 0.0, 1.0);
        }

        /// <summary>A random smooth function of the angle (a few harmonics): a circle drawn with it is no longer one.</summary>
        private sealed class Wobble
        {
            private readonly double[] _a, _ph;
            public Wobble(Rng rng, int k, double amp)
            {
                _a = new double[k]; _ph = new double[k];
                for (int j = 0; j < k; j++) _a[j] = rng.Normal() * amp / (j + 1);
                for (int j = 0; j < k; j++) _ph[j] = rng.Uniform(0.0, 2.0 * Math.PI);
            }
            public double At(double th)
            {
                double s = 0;
                for (int j = 0; j < _a.Length; j++) s += _a[j] * Math.Cos((j + 1) * th + _ph[j]);
                return s;
            }
        }

        /// <summary>A volcano's reach stretched along its rift zone (1 to 1.8 times, area kept) and uneven round it.</summary>
        private sealed class Stretch
        {
            private readonly double _e, _ca, _sa, _radius;
            private readonly Wobble _w;
            public Stretch(Rng rng, double radius)
            {
                _e = rng.Uniform(1.0, 1.8);
                double a = rng.Uniform(0.0, Math.PI);
                _ca = Math.Cos(a); _sa = Math.Sin(a);
                _w = new Wobble(rng, 5, 0.18);
                _radius = radius;
            }
            public double R(double dx, double dz)
            {
                double u = dx * _ca + dz * _sa, v = -dx * _sa + dz * _ca;
                double se = Math.Sqrt(_e);
                return Math.Sqrt(u / se * (u / se) + v * se * (v * se)) / (_radius * (1.0 + _w.At(Math.Atan2(v, u))));
            }
        }

        /// <summary>An outline from the shape model: the mean, the first modes drawn from their normal laws, the further
        /// harmonics from the power law with random phases; unit area, counter-clockwise, ShapeModel.M points. False if
        /// 40 draws all crossed themselves.</summary>
        private static bool DrawOutline(Rng rng, double rough, out double[] x, out double[] y)
        {
            int K = ShapeModel.K, M = ShapeModel.M, W = 2 * K + 1, D = 2 * W;
            var mean = ShapeModel.Mean;
            var comp = ShapeModel.Components;
            x = null; y = null;
            for (int t = 0; t < 40; t++)
            {
                var v = (double[])mean.Clone();
                for (int m = 0; m < ShapeModel.Modes; m++)
                {
                    double w = rng.Normal() * Math.Sqrt(ShapeModel.Variances[m]);
                    for (int j = 0; j < D; j++) v[j] += w * comp[m * D + j];
                }
                for (int k = 6; k <= K; k++)
                {
                    double amp = Math.Sqrt(rough * Math.Exp(ShapeModel.SpectrumConst + ShapeModel.SpectrumSlope * Math.Log(k)));
                    foreach (int sg in new[] { 1, -1 })
                    {
                        double re = rng.Normal(), im = rng.Normal();
                        v[sg * k + K] += amp * 0.7 * re / Math.Sqrt(2.0);
                        v[W + sg * k + K] += amp * 0.7 * im / Math.Sqrt(2.0);
                    }
                }
                var px = new double[M];
                var py = new double[M];
                for (int i = 0; i < M; i++)
                {
                    double sxv = 0, syv = 0, ti = 2.0 * Math.PI * i / M;
                    for (int k = -K; k <= K; k++)
                    {
                        double re = v[k + K], im = v[W + k + K];
                        if (re == 0 && im == 0) continue;
                        double cs = Math.Cos(k * ti), sn = Math.Sin(k * ti);
                        sxv += re * cs - im * sn;
                        syv += re * sn + im * cs;
                    }
                    px[i] = sxv; py[i] = syv;
                }
                double area = 0;
                for (int i = 0; i < M; i++) { int j = (i + 1) % M; area += px[i] * py[j] - px[j] * py[i]; }
                area *= 0.5;
                if (area <= 0) continue;
                double f = 1.0 / Math.Sqrt(area);
                for (int i = 0; i < M; i++) { px[i] *= f; py[i] *= f; }
                if (SelfCrossing(px, py)) continue;
                x = px; y = py;
                return true;
            }
            return false;
        }

        /// <summary>The trial "découpe": the same outline with the power of its harmonics k = 6..K raised to a roughness
        /// drawn from the most rugged real coasts (between <paramref name="lo"/> and <paramref name="hi"/>), drawn again
        /// while it crosses itself (40 times at most, then left plain). The points are in metres (<paramref name="scale"/>:
        /// metres a unit of the model).</summary>
        private static void Ruggedize(Rng rng, double[] x, double[] y, double rough, double lo, double hi, double scale)
        {
            int M = x.Length, K = ShapeModel.K;
            double target = rng.Uniform(lo, hi), extra = Math.Max(target - rough, 0.0);
            for (int t = 0; t < 40; t++)
            {
                var nx = (double[])x.Clone();
                var ny = (double[])y.Clone();
                for (int k = 6; k <= K; k++)
                {
                    double amp = scale * Math.Sqrt(extra * Math.Exp(ShapeModel.SpectrumConst + ShapeModel.SpectrumSlope * Math.Log(k))) * 0.7 / Math.Sqrt(2.0);
                    foreach (int sg in new[] { 1, -1 })
                    {
                        double re = rng.Normal() * amp, im = rng.Normal() * amp;
                        for (int i = 0; i < M; i++)
                        {
                            double a = 2.0 * Math.PI * sg * k * i / M, cs = Math.Cos(a), sn = Math.Sin(a);
                            nx[i] += re * cs - im * sn;
                            ny[i] += re * sn + im * cs;
                        }
                    }
                }
                if (SelfCrossing(nx, ny)) continue;
                Array.Copy(nx, x, M);
                Array.Copy(ny, y, M);
                return;
            }
        }

        /// <summary>An outline's extent along its long axis (the main axis of its points' spread).</summary>
        private static double LongAxis(double[] x, double[] y)
        {
            int M = x.Length;
            double mx = 0, my = 0;
            for (int i = 0; i < M; i++) { mx += x[i]; my += y[i]; }
            mx /= M; my /= M;
            double sxx = 0, syy = 0, sxy = 0;
            for (int i = 0; i < M; i++) { double a = x[i] - mx, b = y[i] - my; sxx += a * a; syy += b * b; sxy += a * b; }
            double th = 0.5 * Math.Atan2(2 * sxy, sxx - syy), c = Math.Cos(th), s = Math.Sin(th);
            double lo = double.MaxValue, hi = double.MinValue;
            for (int i = 0; i < M; i++) { double u = x[i] * c + y[i] * s; lo = Math.Min(lo, u); hi = Math.Max(hi, u); }
            return hi - lo;
        }

        private static bool SelfCrossing(double[] x, double[] y)
        {
            int M = x.Length;
            static int Orient(double px, double py, double qx, double qy, double rx, double ry)
                => Math.Sign((qx - px) * (ry - py) - (qy - py) * (rx - px));
            for (int i = 0; i < M; i++)
            {
                int i2 = (i + 1) % M;
                for (int j = i + 2; j < M; j++)
                {
                    if (i == 0 && j == M - 1) continue;
                    int j2 = (j + 1) % M;
                    int o1 = Orient(x[i], y[i], x[i2], y[i2], x[j], y[j]), o2 = Orient(x[i], y[i], x[i2], y[i2], x[j2], y[j2]);
                    if (o1 == o2 || o1 == 0) continue;
                    int o3 = Orient(x[j], y[j], x[j2], y[j2], x[i], y[i]), o4 = Orient(x[j], y[j], x[j2], y[j2], x[i2], y[i2]);
                    if (o3 != o4 && o3 != 0) return true;
                }
            }
            return false;
        }

        /// <summary>The cells inside a polygon (x east, y north, metres from the grid's centre), even-odd by rows.</summary>
        private static bool[] RasterPolygon(double[] x, double[] y, int n)
        {
            var mask = new bool[n * n];
            double half = n * Step / 2.0;
            int M = x.Length;
            var xs = new List<double>();
            for (int r = 0; r < n; r++)
            {
                double z = half - (r + 0.5) * Step;
                xs.Clear();
                for (int i = 0; i < M; i++)
                {
                    int j = (i + 1) % M;
                    if ((y[i] <= z && z < y[j]) || (y[j] <= z && z < y[i]))
                        xs.Add(x[i] + (z - y[i]) * (x[j] - x[i]) / (y[j] - y[i]));
                }
                xs.Sort();
                for (int k = 0; k + 1 < xs.Count; k += 2)
                {
                    int c0 = Math.Max((int)Math.Ceiling((xs[k] + half) / Step - 0.5), 0);
                    int c1 = Math.Min((int)Math.Floor((xs[k + 1] + half) / Step - 0.5), n - 1);
                    for (int c = c0; c <= c1; c++) mask[r * n + c] = true;
                }
            }
            return mask;
        }

        /// <summary>Erosion until the volume carried away from <paramref name="reff"/> reaches the target, in chunks of a
        /// twentieth of the budget that shrink as it nears it (section 2.14: whole twentieths overshot by 5 to 56 %); the
        /// waves cut the coast back as the steps go. Returns the volume carried away.</summary>
        private static double ErodeUntil(double[] h, double[] reff, double target, int budget, Params P, float[] rain, float[] kf,
                                         float[] tanMap, int n, bool[] land0, float[] dCoast, float[] recul, Work work, bool[] sea,
                                         Action<int> stepsDone)
        {
            int N = n * n, done = 0, chunk = Math.Max(1, budget / 20);
            double removed = 0, rate = 0;
            while (done < budget && removed < target)
            {
                int k = rate <= 0 ? chunk : (int)Math.Min(chunk, Math.Max(1.0, Math.Ceiling((target - removed) / rate)));
                k = Math.Min(k, budget - done);
                double frac = Math.Min(1.0, (done + k) / (double)budget);
                for (int c = 0; c < N; c++)
                {
                    if (!land0[c]) continue;
                    double rNow = recul[c] * frac;
                    if (dCoast[c] >= rNow) continue;
                    double depth = 3.0 + 25.0 * Math.Clamp((rNow - dCoast[c]) / Math.Max(rNow, 1.0), 0.0, 1.0);
                    if (h[c] > -depth) h[c] = -depth;
                }
                for (int c = 0; c < N; c++) sea[c] = h[c] <= 0;
                Erode(h, sea, n, k, P.K, P.M, P.D, P.CanalKm2 * 1e6, tanMap, P.Lateral, P.LateralKm2 * 1e6, kf, rain, work);
                done += k;
                double nw = 0;
                for (int c = 0; c < N; c++) { double d = reff[c] - h[c]; if (d > 0) nw += d; }
                rate = (nw - removed) / k;
                removed = nw;
                stepsDone?.Invoke(done);
            }
            work.Steps = done;
            return removed;
        }

        /// <summary>
        /// Piste 2's erosion (docs/essais/phase3.md section 2.27): the rivers cut (stream power, the big ones wearing their
        /// banks back), one step at a time, and every cut spreads to its sides as a valley whose flanks stand at the rock's
        /// threshold (<paramref name="tanMap"/>), until the heights carried away from <paramref name="reff"/>, summed over
        /// the cells, reach <paramref name="target"/>: the ground is only ever lowered by the deepest cone of the cuts round
        /// it, so the game's own detail stays on the slopes between the valleys, shifted down where a valley widens; never
        /// deeper than <paramref name="cutLimit"/> where it is given (round the kept lakes).
        /// (The threshold capping of <see cref="Erode"/> slides every slope above the threshold down into planes; on the
        /// game's relief, far steeper, with a few fast steps, it made planes and pyramids, and walls 450 m high where the
        /// slide had not yet caught up with a cut, section 2.27.)
        /// </summary>
        private static double ErodeSpreadingCuts(double[] h, double[] reff, double target, int budget, Params P, float[] kf,
                                                 float[] tanMap, float[] cutLimit, int n, Work work, bool[] sea, Action<int> stepsDone)
        {
            int N = n * n, done = 0;
            double removed = 0;
            var cut = new double[N];
            while (done < budget && removed < target)
            {
                for (int c = 0; c < N; c++) sea[c] = h[c] <= 0;
                Erode(h, sea, n, 1, P.K, P.M, 0.0, P.CanalKm2 * 1e6, null, P.Lateral, P.LateralKm2 * 1e6, kf, null, work);
                for (int c = 0; c < N; c++) cut[c] = reff[c] > 0 ? Math.Max(reff[c] - h[c], 0.0) : 0.0;
                SpreadCuts(cut, tanMap, n);
                if (cutLimit != null)
                    for (int c = 0; c < N; c++) if (cut[c] > cutLimit[c]) cut[c] = cutLimit[c];
                double nw = 0;
                for (int c = 0; c < N; c++)
                {
                    if (!(reff[c] > 0)) continue;
                    h[c] = Math.Max(reff[c] - cut[c], Math.Min(reff[c], 0.05));
                    nw += reff[c] - h[c];
                }
                removed = nw;
                done++;
                stepsDone?.Invoke(done);
            }
            work.Steps = done;
            return removed;
        }

        /// <summary>Each cut spread to the cells round it, less by the threshold slope for every metre away (a cone of that
        /// slope under each cut, the deepest kept: a grey-level dilation, two raster sweeps each way over 8 neighbours).</summary>
        private static void SpreadCuts(double[] cut, float[] tan, int n)
        {
            const double Sq2 = 1.4142135623730951;
            for (int round = 0; round < 2; round++)
            {
                for (int r = 1; r < n - 1; r++)
                    for (int c = 1; c < n - 1; c++)
                    {
                        int k = r * n + c;
                        double a = tan[k] * Step, b = a * Sq2;
                        double v = Math.Max(Math.Max(cut[k - 1] - a, cut[k - n] - a), Math.Max(cut[k - n - 1] - b, cut[k - n + 1] - b));
                        if (v > cut[k]) cut[k] = v;
                    }
                for (int r = n - 2; r >= 1; r--)
                    for (int c = n - 2; c >= 1; c--)
                    {
                        int k = r * n + c;
                        double a = tan[k] * Step, b = a * Sq2;
                        double v = Math.Max(Math.Max(cut[k + 1] - a, cut[k + n] - a), Math.Max(cut[k + n + 1] - b, cut[k + n - 1] - b));
                        if (v > cut[k]) cut[k] = v;
                    }
            }
        }

        /// <summary>The cells down the steepest slope (8 neighbours) until a pit, the sea or maxSteps; with wander,
        /// sometimes the second steepest (a lava flow's sinuous path).</summary>
        private static List<int> Downhill(double[] h, int n, int start, int maxSteps, Rng rng = null, double wander = 0.0)
        {
            var path = new List<int> { start };
            var seen = new HashSet<int> { start };
            int cur = start;
            for (int s = 0; s < maxSteps; s++)
            {
                if (h[cur] <= 0.0) break;
                int r = cur / n, x = cur % n;
                int best = -1, second = -1;
                double bd = 0, sd = 0;
                for (int dr = -1; dr <= 1; dr++)
                    for (int dc = -1; dc <= 1; dc++)
                    {
                        if (dr == 0 && dc == 0) continue;
                        int rr = r + dr, cc = x + dc;
                        if (rr < 1 || cc < 1 || rr >= n - 1 || cc >= n - 1) continue;
                        int nb = rr * n + cc;
                        if (seen.Contains(nb)) continue;
                        double drop = (h[cur] - h[nb]) / (dr != 0 && dc != 0 ? 1.4142135623730951 : 1.0);
                        if (best < 0 || drop > bd) { second = best; sd = bd; best = nb; bd = drop; }
                        else if (second < 0 || drop > sd) { second = nb; sd = drop; }
                    }
                if (best < 0 || bd <= 0.0) break;
                int next = (wander > 0.0 && second >= 0 && sd > 0.0 && rng.Uniform() < wander) ? second : best;
                path.Add(next);
                seen.Add(next);
                cur = next;
            }
            return path;
        }

        /// <summary>Lowers the ground to a channel along the path: bed level beds[i] at path[i], sides at wallDeg, out to
        /// halfW metres.</summary>
        private static void CarveChannel(double[] h, int n, List<int> path, List<double> beds, double halfW, double wallDeg)
        {
            double t = Math.Tan(wallDeg * Math.PI / 180.0);
            int rad = (int)(halfW / Step) + 1;
            for (int i = 0; i < path.Count; i++)
            {
                int r0 = path[i] / n, c0 = path[i] % n;
                for (int dr = -rad; dr <= rad; dr++)
                    for (int dc = -rad; dc <= rad; dc++)
                    {
                        int rr = r0 + dr, cc = c0 + dc;
                        if (rr < 2 || cc < 2 || rr >= n - 2 || cc >= n - 2) continue;
                        double d = Math.Sqrt(dr * dr + dc * dc) * Step;
                        if (d >= halfW) continue;
                        int k = rr * n + cc;
                        double v = beds[i] + d * t;
                        if (v < h[k]) h[k] = v;
                    }
            }
        }

        /// <summary>Where the young lava came out: along three lines from the young volcano's top mostly, sometimes
        /// anywhere on its land (cells over 30 m).</summary>
        private sealed class Vents
        {
            private readonly Rng _rng;
            private readonly double[] _h;
            private readonly int _n;
            private readonly double _x, _z, _reach;
            private readonly double[] _dirs;
            public Vents(Rng rng, double[] h, int n, double x, double z, double reach)
            {
                _rng = rng; _h = h; _n = n; _x = x; _z = z; _reach = reach;
                _dirs = new double[3];
                for (int i = 0; i < 3; i++) _dirs[i] = rng.Uniform(0.0, 2.0 * Math.PI);
            }
            public int Draw()
            {
                double half = _n * Step / 2.0;
                for (int t = 0; t < 20; t++)
                {
                    int r, c;
                    if (_rng.Uniform() < 0.75)
                    {
                        double a = _dirs[_rng.Integers(0, 3)], f = _rng.Uniform(0.1, 1.0) * 0.8 * _reach;
                        double x = _x + Math.Cos(a) * f + _rng.Normal(0, 400.0), z = _z + Math.Sin(a) * f + _rng.Normal(0, 400.0);
                        r = (int)Math.Clamp((half - z) / Step, 0, _n - 1);
                        c = (int)Math.Clamp((x + half) / Step, 0, _n - 1);
                    }
                    else { r = _rng.Integers(0, _n); c = _rng.Integers(0, _n); }
                    if (_h[r * _n + c] > 30.0) return r * _n + c;
                }
                return -1;
            }
        }

        /// <summary>Lava flows down the young volcano along the steepest slope, a little sinuous: low ridges 4 to 14 m
        /// thick with steep margins, widening downhill; where they reach the sea, a lava delta (a ragged coast).</summary>
        private static int LavaFlows(Rng rng, double[] h, int n, Vents vents, int count, double deltas, double[] add)
        {
            int made = 0;
            for (int f = 0; f < count; f++)
            {
                int v = vents.Draw();
                if (v < 0) continue;
                var path = Downhill(h, n, v, 900, rng, 0.25);
                if (path.Count < 15) continue;
                int L = path.Count;
                double hf = rng.Uniform(4.0, 14.0), w0 = rng.Uniform(150.0, 350.0);
                var widths = new List<double>();
                var tops = new List<double>();
                for (int i = 0; i < L; i++) { widths.Add(w0 * (1.0 + 0.8 * i / L)); tops.Add(hf); }
                if (h[path[^1]] <= 0.0 && L > 3 && deltas > 0)
                {
                    int a = path[^4], b = path[^1];
                    double dr = b / n - a / n, dc = b % n - a % n, nn = Math.Sqrt(dr * dr + dc * dc) + 1e-9;
                    int k = (int)(rng.Uniform(300.0, 1200.0) * deltas / Step);
                    for (int j = 1; j <= k; j++)
                    {
                        int rr = (int)Math.Round(b / n + dr / nn * j), cc = (int)Math.Round(b % n + dc / nn * j);
                        if (rr < 2 || cc < 2 || rr >= n - 2 || cc >= n - 2) break;
                        int cell = rr * n + cc;
                        path.Add(cell);
                        widths.Add(widths[^1] * 0.97);
                        tops.Add(rng.Uniform(2.0, 6.0) - Math.Min(h[cell], 0.0));
                    }
                }
                // (the ridge: over each cell, the thickest of the lobes of the path's cells near it, then added)
                var touched = new List<int>();
                for (int i = 0; i < path.Count; i++)
                {
                    int r0 = path[i] / n, c0 = path[i] % n;
                    double w = widths[i];
                    int rad = (int)(w / Step) + 1;
                    for (int dr = -rad; dr <= rad; dr++)
                        for (int dc = -rad; dc <= rad; dc++)
                        {
                            int rr = r0 + dr, cc = c0 + dc;
                            if (rr < 2 || cc < 2 || rr >= n - 2 || cc >= n - 2) continue;
                            double d = Math.Sqrt(dr * dr + dc * dc) * Step;
                            if (d >= w) continue;
                            double lobe = tops[i] * Math.Pow(Math.Clamp(1.0 - (d / w) * (d / w), 0.0, 1.0), 0.35);
                            int k = rr * n + cc;
                            if (add[k] == 0) touched.Add(k);
                            if (lobe > add[k]) add[k] = lobe;
                        }
                }
                foreach (int k in touched) { h[k] += add[k]; add[k] = 0; }
                made++;
            }
            return made;
        }

        /// <summary>Every closed hollow of the land filled up to its outlet (a priority flood from the sea, with a slight
        /// fall toward the outlet so that the new plains drain).</summary>
        private static void FillBasins(double[] h, int n, bool[] keep = null)
        {
            int N = n * n;
            var done = new bool[N];
            var hv = new double[N];
            var hi = new int[N];
            int size = 0;
            // (the cells kept, a caldera and its lake, are sinks of their own, as the sea is)
            if (keep != null)
                for (int c = 0; c < N; c++)
                    if (keep[c] && h[c] > 0) { done[c] = true; size = Push(hv, hi, size, h[c], c); }
            for (int c = 0; c < N; c++)
            {
                if (h[c] > 0) continue;
                done[c] = true;
                int r = c / n, x = c % n;
                if (r == 0 || x == 0 || r == n - 1 || x == n - 1) continue;
                if (h[c - 1] > 0 || h[c + 1] > 0 || h[c - n] > 0 || h[c + n] > 0) size = Push(hv, hi, size, h[c], c);
            }
            const double Fall = 0.02;   // (2 cm a cell: 33 cm a kilometre, enough to drain)
            while (size > 0)
            {
                double v = hv[0];
                int c = hi[0];
                size--;
                hv[0] = hv[size]; hi[0] = hi[size];
                int k = 0;
                while (true)
                {
                    int l = 2 * k + 1, rr = l + 1, sm = k;
                    if (l < size && hv[l] < hv[sm]) sm = l;
                    if (rr < size && hv[rr] < hv[sm]) sm = rr;
                    if (sm == k) break;
                    (hv[sm], hv[k]) = (hv[k], hv[sm]);
                    (hi[sm], hi[k]) = (hi[k], hi[sm]);
                    k = sm;
                }
                int r0 = c / n, x0 = c % n;
                for (int dr = -1; dr <= 1; dr++)
                    for (int dc = -1; dc <= 1; dc++)
                    {
                        int rr = r0 + dr, cc = x0 + dc;
                        if ((dr == 0 && dc == 0) || rr < 0 || cc < 0 || rr >= n || cc >= n) continue;
                        int nb = rr * n + cc;
                        if (done[nb]) continue;
                        done[nb] = true;
                        if (h[nb] < v + Fall) h[nb] = v + Fall;
                        size = Push(hv, hi, size, h[nb], nb);
                    }
            }
        }

        /// <summary>A maar on the young volcano: an explosion crater 300 to 600 m across its lake, 40 to 80 m deep, in a
        /// low ring of ejecta. Only on gentle ground (the real ones sit on plains and gentle flanks): the crater is dug
        /// below the lowest point of its rim, where the lake will spill, and the ring is laid over the ground as it is
        /// (v135: closed all round on a steep flank, it stood on a cylinder, its lake perched, phase3.md 2.16).
        /// <paramref name="where"/>: the ground it may stand on (the young volcano's; an old island's heights).</summary>
        private static bool Maar(Rng rng, double[] h, int n, Vents vents, bool[] where, bool[] keep, double maxSlopeDeg)
        {
            for (int t = 0; t < 80; t++)
            {
                int v = vents.Draw();
                if (v < 0 || !where[v] || h[v] < 200.0) continue;
                int r0 = v / n, c0 = v % n;
                if (r0 < 6 || c0 < 6 || r0 >= n - 6 || c0 >= n - 6) continue;
                // (the ground round the vent over 600 m: its steepest fall, after half the tries a little steeper allowed)
                double lim = Math.Tan((maxSlopeDeg + (t >= 40 ? 4.0 : 0.0)) * Math.PI / 180.0), worst = 0.0;
                for (int dr = -5; dr <= 5; dr += 5)
                    for (int dc = -5; dc <= 5; dc += 5)
                        if (dr != 0 || dc != 0)
                            worst = Math.Max(worst, Math.Abs(h[(r0 + dr) * n + c0 + dc] - h[v]) / (Math.Sqrt(dr * dr + dc * dc) * Step));
                if (worst > lim) continue;
                double rl = rng.Uniform(300.0, 600.0), depth = rng.Uniform(40.0, 80.0), rimH = rng.Uniform(10.0, 30.0);
                int rad = (int)(rl * 1.8 / Step) + 2;
                // (where the lake will spill: the lowest ground just beyond the crater's edge)
                double spill = double.MaxValue;
                for (int dr = -rad; dr <= rad; dr++)
                    for (int dc = -rad; dc <= rad; dc++)
                    {
                        double d = Math.Sqrt(dr * dr + dc * dc) * Step;
                        if (d >= rl && d < 1.25 * rl) spill = Math.Min(spill, h[(r0 + dr) * n + c0 + dc]);
                    }
                if (spill == double.MaxValue) continue;
                for (int dr = -rad; dr <= rad; dr++)
                    for (int dc = -rad; dc <= rad; dc++)
                    {
                        int rr = r0 + dr, cc = c0 + dc;
                        if (rr < 2 || cc < 2 || rr >= n - 2 || cc >= n - 2) continue;
                        double d = Math.Sqrt(dr * dr + dc * dc) * Step;
                        int k = rr * n + cc;
                        if (d < 1.8 * rl) keep[k] = true;
                        if (d < rl) h[k] = Math.Min(h[k], spill - depth * (1.0 - (d / rl) * (d / rl)));
                        // (the ring of ejecta over the ground, rising from the shore and falling away outside)
                        else if (d < 1.8 * rl) h[k] += rimH * Math.Sin(Math.PI * (d - rl) / (0.8 * rl));
                    }
                return true;
            }
            return false;
        }

        /// <summary>Scoria cones on the young volcano, most along its rifts: 40 to 200 m high, a crater at their top.</summary>
        private static int CinderCones(Rng rng, double[] h, int n, Vents vents, int count, bool[] youngTop)
        {
            int made = 0;
            for (int i = 0; i < count; i++)
            {
                int v = vents.Draw();
                if (v < 0 || !youngTop[v]) continue;
                double hc = Math.Exp(rng.Uniform(Math.Log(40.0), Math.Log(200.0)));
                double rb = hc * rng.Uniform(2.6, 3.6);
                double baseH = h[v];
                int r0 = v / n, c0 = v % n, rad = (int)(rb / Step) + 2;
                for (int dr = -rad; dr <= rad; dr++)
                    for (int dc = -rad; dc <= rad; dc++)
                    {
                        int rr = r0 + dr, cc = c0 + dc;
                        if (rr < 2 || cc < 2 || rr >= n - 2 || cc >= n - 2) continue;
                        double d = Math.Sqrt(dr * dr + dc * dc) * Step;
                        if (d >= rb) continue;
                        int k = rr * n + cc;
                        if (h[k] <= 0) continue;
                        double cone = baseH + hc * Math.Pow(Math.Clamp(1.0 - d / rb, 0.0, 1.0), 1.1);
                        if (hc > 60.0) cone -= 0.25 * hc * Math.Pow(Math.Clamp(1.0 - d / (0.3 * rb), 0.0, 1.0), 2.0);
                        if (cone > h[k]) h[k] = cone;
                    }
                made++;
            }
            return made;
        }

        /// <summary>A caldera at the young volcano's top (Las Cañadas, Chã das Caldeiras, Sete Cidades, Karthala, the
        /// Galápagos), shaped as the real collapse calderas measure (terraforge reel volcans, phase3.md 2.16 and 2.17): an uneven
        /// oval with scalloped walls, as deep as 5 to 10 % of its width below its rim's median (0.06 to 0.09 measured: the
        /// floor stays high on the volcano), a flat floor that drains through a breach at the rim's lowest point and a gorge
        /// down the flank, walls slid back to 42-52 degrees at most (33 to 47 degrees typically, 40 to 57 at their steepest);
        /// two times in three a pointed young cone inside (Teide, Pico do Fogo), and a small crater lake on its floor (the
        /// Fort de l'Œil stands by the island's biggest lake). v135 set the floor on the rim's lowest tenth: on a worn
        /// volcano the valleys pulled it down, a well 0.34 as deep as wide with 76 degree walls.</summary>
        private static (bool made, bool lake) Caldera(Rng rng, Params P, double[] h, int n, double cx, double cz, double rc, bool[] keep)
        {
            int N = n * n;
            double ell = rng.Uniform(1.0, 1.5), rot = rng.Uniform(0.0, Math.PI);
            var wob = new Wobble(rng, 6, 0.16);
            // (half the time a second, smaller collapse overlapping the first: nested calderas, as at Las Cañadas)
            bool two = rng.Uniform() < 0.5;
            double a2 = rng.Uniform(0.0, 2.0 * Math.PI), d2 = rng.Uniform(0.5, 0.8) * rc, rc2 = rng.Uniform(0.45, 0.75) * rc;
            double cx2 = cx + Math.Cos(a2) * d2, cz2 = cz + Math.Sin(a2) * d2;
            var wob2 = new Wobble(rng, 5, 0.16);
            var scal = SmoothField(rng.Next(), n, 400.0 / Step / 2.5);
            double cr = Math.Cos(rot), sr = Math.Sin(rot);
            int rad = (int)((1.6 * rc * ell + (two ? d2 : 0.0)) / Step) + 4;
            double half = n * Step / 2.0;
            int rcen = (int)Math.Clamp((half - cz) / Step, 0, n - 1), ccen = (int)Math.Clamp((cx + half) / Step, 0, n - 1);
            int r0 = Math.Max(rcen - rad, 2), r1 = Math.Min(rcen + rad, n - 3), c0 = Math.Max(ccen - rad, 2), c1 = Math.Min(ccen + rad, n - 3);
            var rho = new Dictionary<int, double>();
            var ring = new List<double>();
            int low = -1, ringAll = 0;
            for (int r = r0; r <= r1; r++)
                for (int c = c0; c <= c1; c++)
                {
                    int k = r * n + c;
                    double dx = CellX(k, n) - cx, dz = CellZ(k, n) - cz;
                    double u = dx * cr + dz * sr, v = -dx * sr + dz * cr;
                    double q = Math.Sqrt((u / ell) * (u / ell) + v * v) / (rc * (1.0 + wob.At(Math.Atan2(v, u))));
                    if (two)
                    {
                        double ex = CellX(k, n) - cx2, ez = CellZ(k, n) - cz2;
                        q = Math.Min(q, Math.Sqrt(ex * ex + ez * ez) / (rc2 * (1.0 + wob2.At(Math.Atan2(ez, ex)))));
                    }
                    q *= 1.0 + 0.05 * scal[k];
                    rho[k] = q;
                    if (q > 0.9 && q < 1.15)
                    {
                        ringAll++;
                        if (h[k] <= 0.0) continue;
                        ring.Add(h[k]);
                        if (low < 0 || h[k] < h[low]) low = k;
                    }
                }
            // (its rim on land all round, or nearly: a volcano's top by the sea has no room for one, v5's first try
            // drowned its floor into a bay)
            if (ring.Count == 0 || ring.Count < 0.9 * ringAll) return (false, false);
            ring.Sort();
            double rimH = ring[ring.Count / 2];
            if (rimH < 300.0) return (false, false);
            double ux = CellX(low, n) - cx, uz = CellZ(low, n) - cz, nn = Math.Sqrt(ux * ux + uz * uz) + 1e-9;
            ux /= nn; uz /= nn;
            double width = 2.0 * rc * Math.Sqrt(ell);
            // (high on the volcano, as the real ones: 55 to 87 % of its height; a low rim takes a shallower caldera)
            double floor = Math.Max(rimH - rng.Uniform(P.CaldeiraProfMin, P.CaldeiraProfMax) * width, 0.55 * rimH);
            var fn = SmoothField(rng.Next(), n, 500.0 / Step / 2.5);
            double sector = 18.0 * Math.PI / 180.0, notchAng = Math.Atan2(uz, ux);
            foreach (var (k, q) in rho)
            {
                if (q < 1.05) keep[k] = true;
                double dx = CellX(k, n) - cx, dz = CellZ(k, n) - cz;
                double along = dx * ux + dz * uz;
                double fl = floor - 0.03 * along + 8.0 * fn[k];
                // (the floor filled flat by its lavas and lake beds, valleys and all; the walls from it up to the rim, the
                // valleys that came through the rim left as they are: breaches)
                if (q < 0.8) h[k] = fl;
                else if (q < 1.0 && h[k] > fl)
                {
                    double w = Math.Pow(Math.Clamp((q - 0.8) / 0.2, 0.0, 1.0), 1.6);
                    h[k] = fl + (h[k] - fl) * w;
                }
                double da = Math.Abs(Math.IEEERemainder(Math.Atan2(dz, dx) - notchAng, 2.0 * Math.PI));
                if (q > 0.7 && q < 1.25 && da < sector && h[k] > fl)
                    h[k] = fl + (h[k] - fl) * Math.Pow(Math.Clamp(da / sector, 0.0, 1.0), 2.0);
            }
            // the gorge: from the breach down the flank, along the steepest slope, its bed going on down 6 %
            var path = Downhill(h, n, low, 400);
            var beds = new List<double>();
            double b = floor - 0.03 * ((CellX(low, n) - cx) * ux + (CellZ(low, n) - cz) * uz);
            int last = -1;
            for (int i = 0; i < path.Count; i++)
            {
                if (i > 0)
                {
                    bool diag = path[i] / n != path[i - 1] / n && path[i] % n != path[i - 1] % n;
                    b -= 0.06 * Step * (diag ? 1.4142135623730951 : 1.0);
                }
                beds.Add(b);
                // (cut while the ground stands above the bed; it stops where it comes out in the open, never digging a
                // trench into a plain further down)
                if (h[path[i]] > b) last = i;
                else if (last >= 0) break;
            }
            if (last >= 0) CarveChannel(h, n, path.GetRange(0, last + 1), beds.GetRange(0, last + 1), 350.0, 35.0);
            // the walls slide back where steeper than the rock holds (the calderas widen by their walls' collapse)
            SlopeLimit(h, n, r0, r1, c0, c1, Math.Tan(rng.Uniform(P.CaldeiraParoiMinDeg, P.CaldeiraParoiMaxDeg) * Math.PI / 180.0));
            bool lake = false;
            double lx = cx, lz = cz;
            if (rng.Uniform() < P.LacCratere)
            {
                // (a closed bowl on the floor, away from the breach)
                double side = rng.Uniform() < 0.5 ? -1.0 : 1.0;
                lx = cx - ux * 0.45 * rc + side * uz * 0.35 * rc; lz = cz - uz * 0.45 * rc - side * ux * 0.35 * rc;
                double rl = rng.Uniform(400.0, 750.0);   // (Lagoa do Fogo, Sete Cidades: the island's biggest lake, the Eye)
                var lw = new Wobble(rng, 4, 0.15);
                double depth = rng.Uniform(30.0, 60.0);
                var inner = new List<(int k, double q)>();
                var around = new List<double>();
                foreach (var (k, _) in rho)
                {
                    double dx = CellX(k, n) - lx, dz = CellZ(k, n) - lz;
                    double q = Math.Sqrt(dx * dx + dz * dz) / (1.0 + lw.At(Math.Atan2(dz, dx)));
                    if (q < rl * 1.5) around.Add(h[k]);
                    if (q < rl) inner.Add((k, q));
                }
                if (around.Count > 0 && inner.Count > 0)
                {
                    around.Sort();
                    double baseH = around[around.Count / 2];
                    foreach (var (k, q) in inner)
                        h[k] = Math.Min(h[k], baseH - depth * Math.Clamp(1.0 - (q / rl) * (q / rl), 0.0, 1.0));
                    lake = true;
                }
            }
            // a young cone inside, on the side away from the lake: pointed, 25 to 31 degrees on average, steeper at the top,
            // gullied, a small crater on its summit; big ones bury part of the rim (the Teide its caldera's north wall)
            if (rng.Uniform() < P.ConeInterieur)
            {
                double ox = cx - lx, oz = cz - lz, on = Math.Sqrt(ox * ox + oz * oz);
                if (on < 1.0) { double t0 = rng.Uniform(0.0, 2.0 * Math.PI); ox = Math.Cos(t0); oz = Math.Sin(t0); on = 1.0; }
                double off = rng.Uniform(0.1, 0.3) * rc;
                double kx = cx + ox / on * off, kz = cz + oz / on * off;
                double rcone = rng.Uniform(0.45, 0.7) * rc * Math.Sqrt(ell);
                Cone(rng, h, n, kx, kz, rcone, floor, Math.Tan(rng.Uniform(P.ConePenteMinDeg, P.ConePenteMaxDeg) * Math.PI / 180.0));
            }
            return (true, lake);
        }

        /// <summary>A young cone: its base at baseH, rcone wide, its slope `slope` on average (rise over run), steeper near
        /// the top (a concave profile, as the real stratovolcanoes': 25 degrees measured over their top 480 m), its foot
        /// uneven, its flanks cut by gullies unevenly spaced, each with its own depth, head and wander (a single even
        /// comb made a sun, v5's first try), a crater at its summit (0.15 as deep as wide); two times in five a smaller
        /// cone on its flank (Pico Viejo beside the Teide). Raises the ground only.</summary>
        private static void Cone(Rng rng, double[] h, int n, double kx, double kz, double rcone, double baseH, double slope, bool side = true,
                                 double tiltX = 0.0, double tiltZ = 0.0)
        {
            var wob = new Wobble(rng, 6, 0.16);
            double hc = slope * rcone;
            double rcr = rng.Uniform(0.06, 0.11) * rcone, dcr = 0.3 * rcr;
            int ng = Math.Max(6, (int)Math.Round(2.0 * Math.PI * rcone / 450.0 * rng.Uniform(0.7, 1.3)));
            var gA = new double[ng]; var gD = new double[ng]; var gH = new double[ng]; var gW = new double[ng];
            var gM = new double[ng]; var gP = new double[ng];
            double tot = 0;
            for (int i = 0; i < ng; i++) { gA[i] = rng.Uniform(0.35, 1.65); tot += gA[i]; }
            double acc = rng.Uniform(0.0, 2.0 * Math.PI);
            for (int i = 0; i < ng; i++)
            {
                acc += gA[i] / tot * 2.0 * Math.PI;
                gA[i] = acc;
                gD[i] = rng.Uniform(0.25, 1.0);      // depth (a share of the deepest)
                gH[i] = rng.Uniform(0.08, 0.6);      // head: how far down from the summit it starts (share of the radius)
                gW[i] = rng.Uniform(0.6, 1.5);       // width
                gM[i] = rng.Uniform(0.0, 0.10);      // wander (radians)
                gP[i] = rng.Uniform(0.0, 2.0 * Math.PI);
            }
            double half = n * Step / 2.0;
            int rcen = (int)Math.Clamp((half - kz) / Step, 0, n - 1), ccen = (int)Math.Clamp((kx + half) / Step, 0, n - 1);
            int rad = (int)(rcone * 1.25 / Step) + 2;
            for (int r = Math.Max(rcen - rad, 2); r <= Math.Min(rcen + rad, n - 3); r++)
                for (int c = Math.Max(ccen - rad, 2); c <= Math.Min(ccen + rad, n - 3); c++)
                {
                    int k = r * n + c;
                    double dx = CellX(k, n) - kx, dz = CellZ(k, n) - kz;
                    double th = Math.Atan2(dz, dx), rr = Math.Sqrt(dx * dx + dz * dz);
                    double re = rcone * (1.0 + wob.At(th));
                    if (rr >= re || h[k] <= 0.0) continue;   // (on land only: a cone never builds an island in the sea)
                    double f = 1.0 - rr / re, down = 1.0 - f;
                    // (its base on the plane of the ground round it: on a slope its foot meets the ground below as above)
                    double z = baseH + tiltX * dx + tiltZ * dz + hc * Math.Pow(f, 1.35);
                    double cut = 0.0;
                    for (int i = 0; i < ng; i++)
                    {
                        if (down <= gH[i]) continue;
                        double da = Math.Abs(Math.IEEERemainder(th - gA[i] - gM[i] * Math.Sin(6.0 * down + gP[i]), 2.0 * Math.PI));
                        double wang = gW[i] * 90.0 / Math.Max(rr, 150.0);
                        if (da > 3.0 * wang) continue;
                        double grow = Math.Clamp((down - gH[i]) / 0.2, 0.0, 1.0) * Math.Clamp((1.0 - down) / 0.15, 0.0, 1.0);
                        cut = Math.Max(cut, 0.07 * hc * gD[i] * grow * Math.Exp(-(da / wang) * (da / wang)));
                    }
                    z -= cut;
                    if (rr < rcr) z -= dcr * (1.0 - (rr / rcr) * (rr / rcr));
                    if (z > h[k]) h[k] = z;
                }
            if (side && rng.Uniform() < 0.4)
            {
                double a = rng.Uniform(0.0, 2.0 * Math.PI), d = rng.Uniform(0.55, 0.85) * rcone;
                double sx = Math.Cos(a) * d, sz = Math.Sin(a) * d;
                Cone(rng, h, n, kx + sx, kz + sz, rcone * rng.Uniform(0.35, 0.55), baseH + tiltX * sx + tiltZ * sz, slope * rng.Uniform(0.9, 1.05),
                     false, tiltX, tiltZ);
            }
        }

        /// <summary>The young volcano's summit cone, where it has no caldera: pointed as the real young summits are (25 to
        /// 31 degrees over their top 500 m against 9 to 16 for v135's, worn round), set on the summit's ground round the
        /// highest point near the volcano's top, 1.2 to 2.2 km in reach (<see cref="Params.ConeRayonMinM"/>: a world's
        /// model island gives its own summit's slope and reach, section 2.19).</summary>
        private static void SummitCone(Rng rng, Params P, double[] h, int n, double yx, double yz)
        {
            double half = n * Step / 2.0;
            int rc0 = (int)Math.Clamp((half - yz) / Step, 0, n - 1), cc0 = (int)Math.Clamp((yx + half) / Step, 0, n - 1);
            int look = (int)(2500.0 / Step), best = rc0 * n + cc0;
            for (int r = Math.Max(rc0 - look, 2); r <= Math.Min(rc0 + look, n - 3); r++)
                for (int c = Math.Max(cc0 - look, 2); c <= Math.Min(cc0 + look, n - 3); c++)
                    if (h[r * n + c] > h[best]) best = r * n + c;
            double kx = CellX(best, n), kz = CellZ(best, n);
            // (the whole cone on land: no wider than three quarters of the way to the sea, none by the shore; a young top
            // by the sea built an island in its bay in v5's first try)
            int br = best / n, bc = best % n, reach = (int)(2600.0 / Step);
            double dsea = 2600.0;
            for (int r = Math.Max(br - reach, 0); r <= Math.Min(br + reach, n - 1); r++)
                for (int c = Math.Max(bc - reach, 0); c <= Math.Min(bc + reach, n - 1); c++)
                    if (h[r * n + c] <= 0.0) dsea = Math.Min(dsea, Math.Sqrt((r - br) * (r - br) + (c - bc) * (c - bc)) * Step);
            double want = rng.Uniform(P.ConeRayonMinM, P.ConeRayonMaxM);
            double rcone = Math.Min(want, 0.75 * dsea);
            if (rcone < Math.Min(700.0, 0.6 * want)) return;
            // (its base: the plane of the ground on the circle round it, fitted; tilted no more than 20 degrees)
            double sh = 0, sx = 0, sz = 0, sxx = 0, szz = 0, sxz = 0, sxh = 0, szh = 0; int cnt = 0;
            for (int i = 0; i < 48; i++)
            {
                double a = 2.0 * Math.PI * i / 48, ox = Math.Cos(a) * rcone, oz = Math.Sin(a) * rcone;
                int r = (int)Math.Round((half - (kz + oz)) / Step), c = (int)Math.Round((kx + ox + half) / Step);
                if (r < 0 || c < 0 || r >= n || c >= n || h[r * n + c] <= 0.0) continue;
                double v = h[r * n + c];
                sh += v; sx += ox; sz += oz; sxx += ox * ox; szz += oz * oz; sxz += ox * oz; sxh += ox * v; szh += oz * v; cnt++;
            }
            if (cnt < 24) return;
            double mx = sx / cnt, mz = sz / cnt, mh = sh / cnt;
            double cxx = sxx / cnt - mx * mx, czz = szz / cnt - mz * mz, cxz = sxz / cnt - mx * mz;
            double cxh = sxh / cnt - mx * mh, czh = szh / cnt - mz * mh, det = cxx * czz - cxz * cxz;
            double gx = Math.Abs(det) > 1e-9 ? (cxh * czz - czh * cxz) / det : 0.0, gz = Math.Abs(det) > 1e-9 ? (czh * cxx - cxh * cxz) / det : 0.0;
            double gl = Math.Sqrt(gx * gx + gz * gz), gmax = Math.Tan(20.0 * Math.PI / 180.0);
            if (gl > gmax) { gx *= gmax / gl; gz *= gmax / gl; }
            double b0 = mh - gx * mx - gz * mz;
            Cone(rng, h, n, kx, kz, rcone, b0, Math.Tan(rng.Uniform(P.ConePenteMinDeg, P.ConePenteMaxDeg) * Math.PI / 180.0), true, gx, gz);
        }

        /// <summary>Within the window, the ground slides down wherever it stands steeper than `tan` above a neighbour
        /// (only lowering; the steepest ground first gives way: the cap spreads outward and upward over the passes).</summary>
        private static void SlopeLimit(double[] h, int n, int r0, int r1, int c0, int c1, double tan)
        {
            double capS = tan * Step, capD = capS * 1.4142135623730951;
            for (int pass = 0; pass < 60; pass++)
            {
                bool changed = false;
                for (int r = Math.Max(r0, 1); r <= Math.Min(r1, n - 2); r++)
                    for (int c = Math.Max(c0, 1); c <= Math.Min(c1, n - 2); c++)
                    {
                        int k = r * n + c;
                        double hk = h[k];
                        if (hk <= 0.0) continue;
                        double cap = Math.Min(Math.Min(Math.Min(h[k - 1], h[k + 1]), Math.Min(h[k - n], h[k + n])) + capS,
                                              Math.Min(Math.Min(h[k - n - 1], h[k - n + 1]), Math.Min(h[k + n - 1], h[k + n + 1])) + capD);
                        if (hk > cap + 0.01) { h[k] = cap; changed = true; }
                    }
                if (!changed) break;
            }
        }

        // ------------------------------------------------------------------ erosion

        private sealed class Work
        {
            public readonly double[] F, A, Lap, Hv;
            public readonly int[] Rcv, Hi, Order, Land, Seeds;
            public readonly bool[] Closed, Diag;
            public int OrderCount, LandCount, SeedCount;
            public long FlowTicks;    // (measured only: the time in Flow, its calls, the last ErodeUntil's steps)
            public int FlowCalls, Steps;
            public Work(int n)
            {
                F = new double[n]; A = new double[n]; Lap = new double[n]; Hv = new double[n];
                Rcv = new int[n]; Hi = new int[n]; Order = new int[n]; Land = new int[n]; Seeds = new int[n];
                Closed = new bool[n]; Diag = new bool[n];
            }
        }

        /// <summary>Erosion steps on the land (tools/reel/proto.py _erode): stream power from the receivers on a
        /// priority-flooded surface, downstream first; the big rivers' banks worn back; slopes above the threshold
        /// slid down; creep. The sea is fixed meanwhile (the land never goes under: the rivers cut down to the sea level,
        /// the creep stops at 5 cm).</summary>
        private static void Erode(double[] h, bool[] sea, int n, int steps, double K, double m, double D, double aCanal,
                                  float[] tanMap, double kLat, double aLat, float[] kf, float[] rain, Work w)
        {
            int N = n * n;
            int[] nb8 = { -n - 1, -n, -n + 1, -1, 1, n - 1, n, n + 1 };
            bool[] dg8 = { true, false, true, false, false, true, false, true };
            int lc = 0, sc = 0;
            for (int c = 0; c < N; c++)
            {
                w.Closed[c] = sea[c];
                if (!sea[c]) { w.Land[lc++] = c; continue; }
                int r = c / n, x = c - r * n;
                if (r == 0 || x == 0 || r == n - 1 || x == n - 1) continue;
                for (int q = 0; q < 8; q++)
                    if (!sea[c + nb8[q]]) { w.Seeds[sc++] = c; break; }
            }
            w.LandCount = lc; w.SeedCount = sc;
            var F = w.F; var A = w.A; var rcv = w.Rcv; var order = w.Order; var land = w.Land; var diag = w.Diag;
            const double Sq2 = 1.4142135623730951;
            for (int it = 0; it < steps; it++)
            {
                long tf = System.Diagnostics.Stopwatch.GetTimestamp();
                Flow(h, sea, n, w, nb8, dg8);
                w.FlowTicks += System.Diagnostics.Stopwatch.GetTimestamp() - tf;
                w.FlowCalls++;
                int oc = w.OrderCount;
                for (int i = 0; i < lc; i++) A[land[i]] = rain != null ? rain[land[i]] : 1.0;   // (the share that runs off)
                for (int i = 0; i < sc; i++) A[w.Seeds[i]] = 0.0;
                for (int i = oc - 1; i >= 0; i--)
                {
                    int c = order[i];
                    int r = rcv[c];
                    if (r >= 0) A[r] += A[c];
                }
                // implicit stream power, n = 1, downstream first
                for (int i = 0; i < oc; i++)
                {
                    int c = order[i];
                    int r = rcv[c];
                    if (r < 0) continue;
                    double hr = h[r] > 0.0 ? h[r] : 0.0;           // the sea level is the base: no cutting below it
                    double a = A[c] * 3600.0;
                    if (h[c] > hr && a >= aCanal)
                    {
                        double f = K * kf[c] * Math.Pow(a, m) / (diag[c] ? Sq2 : 1.0);
                        h[c] = (h[c] + f * hr) / (1.0 + f);
                    }
                }
                // the big rivers wear their banks back: wider valley floors downstream
                if (kLat > 0.0)
                {
                    for (int i = 0; i < lc; i++)
                    {
                        int c = land[i];
                        double a = A[c] * 3600.0;
                        if (a < aLat) continue;
                        double ww = Math.Min(Math.Sqrt(a / aLat), 10.0);
                        double hc = h[c];
                        int nb = c + n; if (!sea[nb] && h[nb] > hc) h[nb] -= kLat * ww * (h[nb] - hc);
                        nb = c - n; if (!sea[nb] && h[nb] > hc) h[nb] -= kLat * ww * (h[nb] - hc);
                        nb = c + 1; if (!sea[nb] && h[nb] > hc) h[nb] -= kLat * ww * (h[nb] - hc);
                        nb = c - 1; if (!sea[nb] && h[nb] > hc) h[nb] -= kLat * ww * (h[nb] - hc);
                    }
                }
                // slopes steeper than the rock's threshold slide down, from the low cells up (the sea cliffs are left:
                // the waves keep them steep)
                if (tanMap != null)
                {
                    for (int i = 0; i < oc; i++)
                    {
                        int c = order[i];
                        double capS = tanMap[c] * 60.0, capD = capS * Sq2;
                        double hc = h[c];
                        for (int q = 0; q < 8; q++)
                        {
                            int nb = c + nb8[q];
                            if (sea[nb]) continue;
                            double cap = h[nb] + (dg8[q] ? capD : capS);
                            if (hc > cap) hc = cap;
                        }
                        h[c] = hc;
                    }
                }
                // creep (explicit, land only)
                if (D > 0.0)
                {
                    var lap = w.Lap;
                    Parallel.For(0, (lc + 4095) / 4096, b =>
                    {
                        for (int i = b * 4096, e = Math.Min(lc, i + 4096); i < e; i++)
                        {
                            int c = land[i];
                            lap[c] = h[c - n] + h[c + n] + h[c - 1] + h[c + 1] - 4.0 * h[c];
                        }
                    });
                    Parallel.For(0, (lc + 4095) / 4096, b =>
                    {
                        for (int i = b * 4096, e = Math.Min(lc, i + 4096); i < e; i++)
                        {
                            int c = land[i];
                            double hn = h[c] + D * lap[c];
                            h[c] = hn > 0.05 ? hn : 0.05;
                        }
                    });
                }
            }
        }

        /// <summary>Priority flood with epsilon from the sea (F), the land cells in the order they come out (rising F:
        /// every cell after its receiver), then the steepest descent on F.</summary>
        private static void Flow(double[] h, bool[] sea, int n, Work w, int[] nb8, bool[] dg8)
        {
            var F = w.F; var closed = w.Closed; var hv = w.Hv; var hi = w.Hi; var order = w.Order; var land = w.Land;
            int lc = w.LandCount;
            for (int i = 0; i < lc; i++) { int c = land[i]; closed[c] = false; F[c] = h[c]; }
            int size = 0;
            for (int i = 0; i < w.SeedCount; i++) { int s = w.Seeds[i]; F[s] = h[s]; size = Push(hv, hi, size, h[s], s); }
            const double Eps = 1e-4;
            int oc = 0;
            while (size > 0)
            {
                // pop
                double v = hv[0];
                int c = hi[0];
                size--;
                if (size > 0)
                {
                    double lv = hv[size]; int li = hi[size];
                    int k = 0;
                    while (true)
                    {
                        int l = 2 * k + 1;
                        if (l >= size) break;
                        int rr = l + 1;
                        int s = rr < size && hv[rr] < hv[l] ? rr : l;
                        if (hv[s] >= lv) break;
                        hv[k] = hv[s]; hi[k] = hi[s];
                        k = s;
                    }
                    hv[k] = lv; hi[k] = li;
                }
                if (!sea[c]) order[oc++] = c;
                for (int q = 0; q < 8; q++)
                {
                    int nb = c + nb8[q];
                    if (closed[nb]) continue;
                    closed[nb] = true;
                    if (F[nb] <= v + Eps) F[nb] = v + Eps;
                    size = Push(hv, hi, size, F[nb], nb);
                }
            }
            w.OrderCount = oc;
            var rcv = w.Rcv; var diag = w.Diag;
            const double Sq2 = 1.4142135623730951;
            Parallel.For(0, (lc + 4095) / 4096, b =>
            {
                for (int i = b * 4096, e = Math.Min(lc, i + 4096); i < e; i++)
                {
                    int c = land[i];
                    double best = 0.0, fc = F[c];
                    int r = -1;
                    bool dd = false;
                    for (int q = 0; q < 8; q++)
                    {
                        int nb = c + nb8[q];
                        double drop = dg8[q] ? (fc - F[nb]) / Sq2 : fc - F[nb];
                        if (drop > best) { best = drop; r = nb; dd = dg8[q]; }
                    }
                    rcv[c] = r; diag[c] = dd;
                }
            });
        }

        private static int Push(double[] hv, int[] hi, int size, double v, int i)
        {
            int k = size;
            while (k > 0)
            {
                int p = (k - 1) >> 1;
                if (hv[p] <= v) break;
                hv[k] = hv[p]; hi[k] = hi[p];
                k = p;
            }
            hv[k] = v; hi[k] = i;
            return size + 1;
        }

        // ------------------------------------------------------------------ after the erosion

        /// <summary>Sea cells not joined to the open sea (4 neighbours) get a low flat floor (scipy binary_fill_holes).</summary>
        private static void FillHoles(double[] h, bool[] land, int n)
        {
            int N = n * n;
            var open = new bool[N];
            var stack = new Stack<int>();
            for (int i = 0; i < n; i++)
                foreach (int c in new[] { i, (n - 1) * n + i, i * n, i * n + n - 1 })
                    if (!land[c] && !open[c]) { open[c] = true; stack.Push(c); }
            while (stack.Count > 0)
            {
                int c = stack.Pop();
                int r = c / n, x = c - r * n;
                if (r > 0 && !land[c - n] && !open[c - n]) { open[c - n] = true; stack.Push(c - n); }
                if (r < n - 1 && !land[c + n] && !open[c + n]) { open[c + n] = true; stack.Push(c + n); }
                if (x > 0 && !land[c - 1] && !open[c - 1]) { open[c - 1] = true; stack.Push(c - 1); }
                if (x < n - 1 && !land[c + 1] && !open[c + 1]) { open[c + 1] = true; stack.Push(c + 1); }
            }
            for (int c = 0; c < N; c++) if (!land[c] && !open[c]) h[c] = 1.5;
        }

        // ------------------------------------------------------------------ trial "spectaculaire" (section 2.22)

        /// <summary>The island's highest massif rises well above the rest, as the Teide over Tenerife or the Pico over its
        /// island: a broad dome 8 to 11 km in reach added under its top, its valleys and crests deepened as it rises (up
        /// to 3.25 times their relief at the scale of a few hundred metres), the top brought to 2 400 to 3 200 m when it
        /// was lower; the lowlands and the coast far from it untouched.
        /// (Multiplying the massif's heights instead, 2.7 times on the player's world, made needles: crests of 24 degrees
        /// against the game's 9.) Measured: the game's own islands 3 400 to 4 700 m, a fifth of their land above
        /// 2 000 m; ours 1 000 to 2 500 m.</summary>
        private static void HeroMassif(Rng rng, double[] h, int n)
        {
            int N = n * n, top = 0;
            for (int c = 0; c < N; c++) if (h[c] > h[top]) top = c;
            double ht = h[top];
            double target = rng.Uniform(2400.0, 3200.0), R = rng.Uniform(8000.0, 11000.0);
            if (ht <= 0.0 || target <= ht) return;
            double A = target - ht, tx = CellX(top, n), tz = CellZ(top, n), carve = 1.0 + 1.5 * Math.Min(A / ht, 1.5);
            // (the massif's own valleys and crests deepened with it, its detail at the scale of a few hundred metres
            // strengthened as it rises: a dome alone made a smooth hill of plaster under them)
            var smooth = (double[])h.Clone();
            GaussReflect(smooth, n, 6.0);
            Parallel.For(0, n, r =>
            {
                for (int k = r * n, e = k + n; k < e; k++)
                {
                    if (h[k] <= 0.0) continue;
                    double dx = CellX(k, n) - tx, dz = CellZ(k, n) - tz, u = (dx * dx + dz * dz) / (R * R);
                    if (u >= 1.0) continue;
                    double b = (1.0 - u) * (1.0 - u);
                    h[k] = Math.Max(h[k] + A * b + (carve - 1.0) * b * (h[k] - smooth[k]), Math.Min(h[k], 1.0));
                }
            });
        }

        /// <summary>Sharp crests, as the game's own islands have them (the crests' fall over 120 m: 8 to 9 degrees; the
        /// real islands 5 to 7.5; ours 4): the mountains' relief at the scale of a few hundred metres strengthened
        /// (unsharp masking: what stands above its surroundings raised, what lies below lowered), over the mountains only
        /// (from a fifth of the top up, fading in), the lakes left.</summary>
        private static void Sharpen(double[] h, int n, bool[] keep)
        {
            int N = n * n;
            double top = 0.0;
            for (int c = 0; c < N; c++) top = Math.Max(top, h[c]);
            if (top <= 0.0) return;
            var g1 = (double[])h.Clone();
            GaussReflect(g1, n, 2.5);
            var g2 = (double[])h.Clone();
            GaussReflect(g2, n, 7.0);
            Parallel.For(0, n, r =>
            {
                for (int k = r * n, e = k + n; k < e; k++)
                {
                    if (h[k] <= 0.0 || keep[k]) continue;
                    double t = Math.Clamp((h[k] - 0.2 * top) / (0.25 * top), 0.0, 1.0), w = t * t * (3.0 - 2.0 * t);
                    if (w <= 0.0) continue;
                    double v = h[k] + w * (0.6 * (h[k] - g1[k]) + 0.3 * (h[k] - g2[k]));
                    h[k] = Math.Max(v, Math.Min(h[k], 1.0));
                }
            });
        }

        /// <summary>Lakes in the valleys, as the game's own islands have them (twelve on the player's world) and as real
        /// islands do where a landslide or a lava flow dammed a valley (Lac Vaihiria in Tahiti): up to
        /// <paramref name="count"/>, dug in valley floors of the lowlands and middle slopes (80 to 900 m high, 1.5 km at
        /// least from the sea, gentle over 300 m, 25 m at least below the ground 600 m round), 500 to 1 100 m across, 15 to
        /// 35 m deep, 3 km apart, kept from the fills (the hydrology fills them to where they spill).</summary>
        private static int ValleyLakes(Rng rng, double[] h, int n, bool[] keep, int count)
        {
            int N = n * n;
            var sea = new bool[N];
            for (int c = 0; c < N; c++) sea[c] = h[c] <= 0.0;
            var dsea = new float[N];
            var near = new int[N];
            Edt(sea, n, dsea, near);
            var made = new List<(double x, double z)>();
            double gentle = Math.Tan(7.0 * Math.PI / 180.0);
            for (int t = 0; t < 6000 && made.Count < count; t++)
            {
                int r0 = rng.Integers(12, n - 12), c0 = rng.Integers(12, n - 12), v = r0 * n + c0;
                if (sea[v] || keep[v] || h[v] < 80.0 || h[v] > 900.0 || dsea[v] * Step < 1500.0) continue;
                double worst = 0.0;
                for (int dr = -5; dr <= 5; dr += 5)
                    for (int dc = -5; dc <= 5; dc += 5)
                        if (dr != 0 || dc != 0)
                            worst = Math.Max(worst, Math.Abs(h[(r0 + dr) * n + c0 + dc] - h[v]) / (Math.Sqrt(dr * dr + dc * dc) * Step));
                if (worst > gentle) continue;
                double ring = 0.0;
                for (int i = 0; i < 16; i++)
                {
                    double a = 2.0 * Math.PI * i / 16.0;
                    ring += h[(r0 + (int)Math.Round(10.0 * Math.Sin(a))) * n + c0 + (int)Math.Round(10.0 * Math.Cos(a))];
                }
                if (ring / 16.0 - h[v] < 25.0) continue;
                double x = CellX(v, n), z = CellZ(v, n);
                bool close = false;
                foreach (var (mx, mz) in made) close |= (mx - x) * (mx - x) + (mz - z) * (mz - z) < 3000.0 * 3000.0;
                if (close) continue;
                double rl = rng.Uniform(250.0, 550.0), depth = rng.Uniform(15.0, 35.0);
                int rad = (int)(rl * 1.6 / Step) + 2;
                if (r0 - rad < 2 || c0 - rad < 2 || r0 + rad >= n - 2 || c0 + rad >= n - 2) continue;
                double spill = double.MaxValue;
                for (int dr = -rad; dr <= rad; dr++)
                    for (int dc = -rad; dc <= rad; dc++)
                    {
                        double d = Math.Sqrt(dr * dr + dc * dc) * Step;
                        if (d >= rl && d < 1.25 * rl) spill = Math.Min(spill, h[(r0 + dr) * n + c0 + dc]);
                    }
                if (spill == double.MaxValue || spill <= 5.0) continue;
                for (int dr = -rad; dr <= rad; dr++)
                    for (int dc = -rad; dc <= rad; dc++)
                    {
                        int k = (r0 + dr) * n + c0 + dc;
                        double d = Math.Sqrt(dr * dr + dc * dc) * Step;
                        if (d < 1.6 * rl) keep[k] = true;
                        if (d < rl) h[k] = Math.Min(h[k], spill - depth * (1.0 - (d / rl) * (d / rl)));
                    }
                made.Add((x, z));
            }
            return made.Count;
        }

        /// <summary>The low ground rises gently inland, as alluvial plains and fans do: at least 1 m at the shore, 6 m more
        /// within the first kilometre or so, then 0.2 % (4.3 m at 300 m from the open sea, 8 m at 1 km, 17 m at 5 km; the
        /// game's beaches stop 4 to 9 m above the sea, so the beach keeps to the coast's first few hundred metres). The fills
        /// of the drowned and closed hollows left the valley floors flat at 0.4 to 3 m above the sea for kilometres
        /// inland, where the game paints its beaches: v138's first island of the player's world (its model Oahu, worn
        /// low) had 17 km² of « beach » more than 3 km from the sea (phase3.md section 2.19). Only raises the ground; the
        /// caldera's and the maar's lakes are left (<paramref name="keep"/>).</summary>
        private static void AlluvialRise(double[] h, int n, bool[] keep)
        {
            int N = n * n;
            // (the open sea: the water joined to the grid's edge; closed water inside the land is not the sea)
            var open = new bool[N];
            var stack = new Stack<int>();
            void Push(int k)
            {
                if (h[k] <= 0.0 && !open[k]) { open[k] = true; stack.Push(k); }
            }
            for (int i = 0; i < n; i++) { Push(i); Push((n - 1) * n + i); Push(i * n); Push(i * n + n - 1); }
            while (stack.Count > 0)
            {
                int k = stack.Pop(), r = k / n, c = k % n;
                if (r > 0) Push(k - n);
                if (r < n - 1) Push(k + n);
                if (c > 0) Push(k - 1);
                if (c < n - 1) Push(k + 1);
            }
            var dist = new float[N];
            var near = new int[N];
            Edt(open, n, dist, near);
            Parallel.For(0, n, r =>
            {
                for (int k = r * n, e = k + n; k < e; k++)
                {
                    if (open[k] || keep[k] || h[k] <= 0.0) continue;
                    double d = dist[k] * Step;
                    double floor = 1.0 + 6.0 * (1.0 - Math.Exp(-d / 500.0)) + 0.002 * d;
                    if (h[k] < floor) h[k] = floor;
                }
            });
        }

        /// <summary>Drowned valley heads (sea shallower than the lowered sea was) hemmed in by land within 1 km fill with
        /// alluvium.</summary>
        private static void FillDrownedHeads(double[] h, int n, double low, double share)
        {
            int N = n * n;
            int rr = (int)Math.Round(1000.0 / Step);
            var pre = new int[n * (n + 1)];                  // land count per row, prefix sums
            for (int r = 0; r < n; r++)
            {
                int o = r * (n + 1);
                for (int c = 0; c < n; c++) pre[o + c + 1] = pre[o + c] + (h[r * n + c] > 0 ? 1 : 0);
            }
            var wd = new int[2 * rr + 1];
            int disk = 0;
            for (int dy = -rr; dy <= rr; dy++)
            {
                int w = (int)Math.Floor(Math.Sqrt(rr * rr - dy * dy) + 1e-9);
                wd[dy + rr] = w;
                disk += 2 * w + 1;
            }
            var fill = new double[N];
            Parallel.For(0, n, r =>
            {
                for (int c = 0; c < n; c++)
                {
                    int k = r * n + c;
                    fill[k] = double.NaN;
                    if (!(h[k] <= 0 && h[k] > -low)) continue;
                    int s = 0;
                    for (int dy = -rr; dy <= rr; dy++)
                    {
                        int y = r + dy;
                        if (y < 0 || y >= n) continue;
                        int w = wd[dy + rr];
                        int a = Math.Max(c - w, 0), b = Math.Min(c + w, n - 1);
                        s += pre[y * (n + 1) + b + 1] - pre[y * (n + 1) + a];
                    }
                    double frac = s / (double)disk;
                    if (frac > share) fill[k] = 0.4 + 6.0 * (frac - share);
                }
            });
            for (int k = 0; k < N; k++) if (!double.IsNaN(fill[k])) h[k] = fill[k];
        }

        /// <summary>
        /// The sea floor near the shore as the real islands have it: a smooth shoreface deepening as A d^(2/3) (Dean's
        /// profile, d the distance from the shore), A from 0.24 to 0.43 m^(1/3) along the coast: 30 m deep 1.4 km out
        /// (the median of the 65 real high islands, GMRT, docs/essais/reel/fonds.json) to 0.6 km out (their first
        /// quartile); a fifth of the drowned relief kept (rocks, the drowned valleys' line). The land is not touched.
        /// </summary>
        private static void ShelfSmooth(double[] h, int n, Rng rng)
        {
            int N = n * n;
            var land = new bool[N];
            for (int c = 0; c < N; c++) land[c] = h[c] > 0;
            var dist = new float[N];
            var near = new int[N];
            Edt(land, n, dist, near);
            var af = SmoothField(rng.Next(), n, 10000.0 / Step / 2.5);
            const double Keep = 0.2;
            Parallel.For(0, n, r =>
            {
                for (int c = r * n, e = c + n; c < e; c++)
                {
                    if (land[c]) continue;
                    double d = Math.Max(dist[c] * Step - 0.5 * Step, 5.0);   // (the shore lies between the cells)
                    if (d > 6000.0) continue;
                    double A = 0.235 + 0.195 * Math.Clamp(0.5 + 0.35 * af[c], 0.0, 1.0);
                    double target = -Math.Min(A * Math.Pow(d, 2.0 / 3.0), 90.0);
                    double hn = target + Keep * (h[c] - target);
                    double w = 1.0 - Math.Clamp((d - 4000.0) / 2000.0, 0.0, 1.0);
                    hn = h[c] + (hn - h[c]) * w;
                    h[c] = Math.Min(hn, -0.3);
                }
            });
        }

        /// <summary>Fine roughness on the steep ground and the crests (the real islands' relief finer than the valleys).</summary>
        private static void Grain(double[] h, int n, Rng rng, double grainM)
        {
            int N = n * n;
            var g1 = SmoothField(rng.Next(), n, 1.0);
            var g2 = SmoothField(rng.Next(), n, 2.0);
            var g4 = SmoothField(rng.Next(), n, 4.0);
            var sm = (double[])h.Clone();
            GaussReflect(sm, n, 1.5);
            var curv = new double[N];
            double s = 0, s2 = 0;
            long cnt = 0;
            for (int r = 1; r < n - 1; r++)
                for (int c = 1; c < n - 1; c++)
                {
                    int k = r * n + c;
                    double v = sm[k - n] + sm[k + n] + sm[k - 1] + sm[k + 1] - 4.0 * sm[k];
                    curv[k] = v;
                    if (h[k] > 0) { s += v; s2 += v * v; cnt++; }
                }
            sm = null;
            double mean = cnt > 0 ? s / cnt : 0, std = cnt > 0 ? Math.Sqrt(Math.Max(s2 / cnt - mean * mean, 0)) : 1;
            var outH = new double[N];
            Parallel.For(1, n - 1, r =>
            {
                for (int c = 1; c < n - 1; c++)
                {
                    int k = r * n + c;
                    if (!(h[k] > 0)) { outH[k] = double.NaN; continue; }
                    double gx = (h[k + 1] - h[k - 1]) / (2 * Step), gy = (h[k + n] - h[k - n]) / (2 * Step);
                    double slope = Math.Atan(Math.Sqrt(gx * gx + gy * gy)) * 180.0 / Math.PI;
                    double crest = Math.Clamp(-curv[k] / (std + 1e-9), 0.0, 3.0);
                    double amp = grainM * Math.Clamp(slope / 10.0, 0.0, 3.0) * (1.0 + 0.6 * crest);
                    double g = g1[k] * 0.5 + g2[k] * 0.35 + g4[k] * 0.15;
                    outH[k] = Math.Max(h[k] + g * amp, 0.05);
                }
            });
            for (int r = 1; r < n - 1; r++)
                for (int c = 1; c < n - 1; c++)
                {
                    int k = r * n + c;
                    if (!double.IsNaN(outH[k]) && h[k] > 0) h[k] = outH[k];
                }
        }

        // ================================================================== fields

        /// <summary>White noise smoothed over <paramref name="sigma"/> cells (wrapping round), scaled to a unit spread
        /// (proto.py smooth_field). Each row its own generator: the same field whatever the threads.</summary>
        private static float[] SmoothField(ulong seed, int n, double sigma)
        {
            int N = n * n;
            var f = new float[N];
            Parallel.For(0, n, j =>
            {
                ulong s = seed ^ ((ulong)(j + 1) * 0x9E3779B97F4A7C15UL);
                var r = new Rng(SplitMix(ref s));
                int o = j * n;
                for (int i = 0; i < n; i++) f[o + i] = (float)r.Normal();
            });
            var t = new float[N];
            if (sigma > 7.0)
            {
                var sizes = BoxesForGauss(sigma, 3);
                foreach (int w in sizes) BoxRowsWrap(f, n, (w - 1) / 2);
                Transpose(f, t, n);
                foreach (int w in sizes) BoxRowsWrap(t, n, (w - 1) / 2);
                Transpose(t, f, n);
            }
            else
            {
                var ker = Kernel(sigma);
                ConvRowsWrap(f, t, n, ker);
                Transpose(t, f, n);
                ConvRowsWrap(f, t, n, ker);
                Transpose(t, f, n);
            }
            double sum = 0, sum2 = 0;
            for (int k = 0; k < N; k++) { double v = f[k]; sum += v; sum2 += v * v; }
            double mean = sum / N, std = Math.Sqrt(Math.Max(sum2 / N - mean * mean, 0));
            float inv = (float)(1.0 / (std + 1e-12));
            for (int k = 0; k < N; k++) f[k] *= inv;
            return f;
        }

        private static double[] Kernel(double sigma)
        {
            int rad = (int)(4.0 * sigma + 0.5);
            var k = new double[2 * rad + 1];
            double s = 0;
            for (int i = -rad; i <= rad; i++) { k[i + rad] = Math.Exp(-0.5 * i * i / (sigma * sigma)); s += k[i + rad]; }
            for (int i = 0; i < k.Length; i++) k[i] /= s;
            return k;
        }

        /// <summary>Widths of three boxes whose succession approximates a Gaussian of this sigma.</summary>
        private static int[] BoxesForGauss(double sigma, int count)
        {
            double wIdeal = Math.Sqrt(12.0 * sigma * sigma / count + 1.0);
            int wl = (int)Math.Floor(wIdeal);
            if (wl % 2 == 0) wl--;
            int wu = wl + 2;
            double mIdeal = (12.0 * sigma * sigma - count * wl * wl - 4.0 * count * wl - 3.0 * count) / (-4.0 * wl - 4.0);
            int m = (int)Math.Round(mIdeal);
            var sizes = new int[count];
            for (int i = 0; i < count; i++) sizes[i] = i < m ? wl : wu;
            return sizes;
        }

        private static int Wrap(int i, int n) { i %= n; return i < 0 ? i + n : i; }

        private static void BoxRowsWrap(float[] f, int n, int r)
        {
            Parallel.For(0, n, () => new float[n], (j, _, tmp) =>
            {
                int o = j * n;
                double acc = 0;
                for (int k = -r; k <= r; k++) acc += f[o + Wrap(k, n)];
                double inv = 1.0 / (2 * r + 1);
                for (int i = 0; i < n; i++)
                {
                    tmp[i] = (float)(acc * inv);
                    acc += f[o + Wrap(i + r + 1, n)] - f[o + Wrap(i - r, n)];
                }
                Array.Copy(tmp, 0, f, o, n);
                return tmp;
            }, _ => { });
        }

        private static void ConvRowsWrap(float[] src, float[] dst, int n, double[] ker)
        {
            int rad = ker.Length / 2;
            Parallel.For(0, n, j =>
            {
                int o = j * n;
                for (int i = 0; i < n; i++)
                {
                    double s = 0;
                    if (i >= rad && i < n - rad)
                        for (int k = -rad; k <= rad; k++) s += ker[k + rad] * src[o + i + k];
                    else
                        for (int k = -rad; k <= rad; k++) s += ker[k + rad] * src[o + Wrap(i + k, n)];
                    dst[o + i] = (float)s;
                }
            });
        }

        private static void Transpose(float[] src, float[] dst, int n)
        {
            Parallel.For(0, (n + 31) / 32, bj =>
            {
                for (int bi = 0; bi < n; bi += 32)
                    for (int j = bj * 32, je = Math.Min(n, j + 32); j < je; j++)
                        for (int i = bi, ie = Math.Min(n, bi + 32); i < ie; i++)
                            dst[i * n + j] = src[j * n + i];
            });
        }

        private static void Transpose(double[] src, double[] dst, int n)
        {
            Parallel.For(0, (n + 31) / 32, bj =>
            {
                for (int bi = 0; bi < n; bi += 32)
                    for (int j = bj * 32, je = Math.Min(n, j + 32); j < je; j++)
                        for (int i = bi, ie = Math.Min(n, bi + 32); i < ie; i++)
                            dst[i * n + j] = src[j * n + i];
            });
        }

        private static int Reflect(int i, int n)
        {
            while (i < 0 || i >= n) i = i < 0 ? -i - 1 : 2 * n - i - 1;
            return i;
        }

        /// <summary>Gaussian smoothing with the edges mirrored (scipy gaussian_filter, mode "reflect", truncate 4), in place.</summary>
        private static void GaussReflect(double[] f, int n, double sigma)
        {
            var ker = Kernel(sigma);
            int rad = ker.Length / 2;
            var t = new double[f.Length];
            void Rows(double[] src, double[] dst) => Parallel.For(0, n, j =>
            {
                int o = j * n;
                for (int i = 0; i < n; i++)
                {
                    double s = 0;
                    if (i >= rad && i < n - rad)
                        for (int k = -rad; k <= rad; k++) s += ker[k + rad] * src[o + i + k];
                    else
                        for (int k = -rad; k <= rad; k++) s += ker[k + rad] * src[o + Reflect(i + k, n)];
                    dst[o + i] = s;
                }
            });
            Rows(f, t);
            Transpose(t, f, n);
            Rows(f, t);
            Transpose(t, f, n);
        }

        // ================================================================== exact distance

        /// <summary>Euclidean distance (in cells) from every cell to the nearest feature cell, and that cell's index
        /// (Felzenszwalb and Huttenlocher; scipy distance_transform_edt with return_indices).</summary>
        private static void Edt(bool[] feat, int n, float[] dist, int[] near)
        {
            int N = n * n;
            var g = new double[N];
            var gr = new int[N];
            const double Inf = 1e12;
            Parallel.For(0, n, i =>
            {
                int last = -1;
                for (int j = 0; j < n; j++)
                {
                    int k = j * n + i;
                    if (feat[k]) last = j;
                    if (last >= 0) { double d = j - last; g[k] = d * d; gr[k] = last; }
                    else { g[k] = Inf; gr[k] = -1; }
                }
                last = -1;
                for (int j = n - 1; j >= 0; j--)
                {
                    int k = j * n + i;
                    if (feat[k]) last = j;
                    if (last >= 0) { double d = last - j; if (d * d < g[k]) { g[k] = d * d; gr[k] = last; } }
                }
            });
            Parallel.For(0, n, () => (new int[n], new double[n + 1]), (j, _, buf) =>
            {
                var (v, z) = buf;
                int o = j * n;
                int k = 0;
                v[0] = 0; z[0] = double.NegativeInfinity; z[1] = double.PositiveInfinity;
                for (int q = 1; q < n; q++)
                {
                    double fq = g[o + q] + (double)q * q;
                    double s = (fq - (g[o + v[k]] + (double)v[k] * v[k])) / (2.0 * (q - v[k]));
                    while (s <= z[k])
                    {
                        k--;
                        s = (fq - (g[o + v[k]] + (double)v[k] * v[k])) / (2.0 * (q - v[k]));
                    }
                    k++;
                    v[k] = q; z[k] = s; z[k + 1] = double.PositiveInfinity;
                }
                k = 0;
                for (int q = 0; q < n; q++)
                {
                    while (z[k + 1] < q) k++;
                    int c = v[k];
                    double dq = q - c;
                    dist[o + q] = (float)Math.Sqrt(dq * dq + g[o + c]);
                    int fr = gr[o + c];
                    near[o + q] = fr >= 0 ? fr * n + c : o + q;
                }
                return buf;
            }, _ => { });
        }

        // ================================================================== random numbers

        private static ulong SplitMix(ref ulong x)
        {
            x += 0x9E3779B97F4A7C15UL;
            ulong z = x;
            z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9UL;
            z = (z ^ (z >> 27)) * 0x94D049BB133111EBUL;
            return z ^ (z >> 31);
        }

        /// <summary>xoshiro256** with the draws the prototype uses (numpy's Generator in spirit, not its numbers).</summary>
        private sealed class Rng
        {
            private ulong _s0, _s1, _s2, _s3;
            private double _spare;
            private bool _hasSpare;

            public Rng(ulong seed)
            {
                ulong x = seed;
                _s0 = SplitMix(ref x); _s1 = SplitMix(ref x); _s2 = SplitMix(ref x); _s3 = SplitMix(ref x);
            }

            private static ulong Rotl(ulong x, int k) => (x << k) | (x >> (64 - k));

            public ulong Next()
            {
                ulong result = Rotl(_s1 * 5, 7) * 9;
                ulong t = _s1 << 17;
                _s2 ^= _s0; _s3 ^= _s1; _s1 ^= _s2; _s0 ^= _s3;
                _s2 ^= t;
                _s3 = Rotl(_s3, 45);
                return result;
            }

            public double Uniform() => (Next() >> 11) * (1.0 / 9007199254740992.0);
            public double Uniform(double a, double b) => a + (b - a) * Uniform();
            public int Integers(int lo, int hiExclusive) => lo + (int)Math.Min(Uniform() * (hiExclusive - lo), hiExclusive - lo - 1);

            public double Normal(double mu = 0.0, double sig = 1.0)
            {
                if (_hasSpare) { _hasSpare = false; return mu + sig * _spare; }
                double u, v, s;
                do
                {
                    u = 2.0 * Uniform() - 1.0;
                    v = 2.0 * Uniform() - 1.0;
                    s = u * u + v * v;
                } while (s >= 1.0 || s == 0.0);
                double m = Math.Sqrt(-2.0 * Math.Log(s) / s);
                _spare = v * m;
                _hasSpare = true;
                return mu + sig * u * m;
            }

            /// <summary>Beta(2, 2): the middle one of three uniforms.</summary>
            public double Beta22()
            {
                double a = Uniform(), b = Uniform(), c = Uniform();
                return Math.Max(Math.Min(a, b), Math.Min(Math.Max(a, b), c));
            }

            public int Choice(int[] values, double[] p)
            {
                double u = Uniform(), acc = 0;
                for (int i = 0; i < values.Length; i++) { acc += p[i]; if (u < acc) return values[i]; }
                return values[^1];
            }

            public void Shuffle(List<int> list)
            {
                for (int i = list.Count - 1; i > 0; i--)
                {
                    int j = Integers(0, i + 1);
                    (list[i], list[j]) = (list[j], list[i]);
                }
            }
        }
    }
}
