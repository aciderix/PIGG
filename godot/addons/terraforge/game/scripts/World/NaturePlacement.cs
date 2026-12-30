using System;
using System.Collections.Generic;
using Godot;
using TreasureDigger.Logic;
using NV = System.Numerics.Vector2;

namespace TreasureDigger.World
{
    /// <summary>
    /// The mega pack in the wild (docs/MEGAPACK.md, worker threads): what grows, lies and stands between the trees, on the
    /// slopes, along the rivers and the shores, square of 64 m by square of 64 m. The same world, the same nature: every
    /// draw comes from the world's own grids.
    ///
    /// It is laid as groups, each a small scene with a reason to be where it is, never one thing a cell nor rows nor rings
    /// (the player, v117: « tout fait artificiel, en cercle »): a drift of ferns, a fallen trunk and what grows along it, an
    /// outcrop with its broken stones downhill, a bank of reeds, a wrack line. A group's members lie at Gaussian offsets
    /// round its middle, drawn out along the ground's own lines (the contour, the shore, the slope), the big ones first and
    /// nearer its middle, their sizes lognormal. Which group a place takes follows its ground: the forest's shade, the slope,
    /// the hollows and the ridges, the altitude, the distance to the water; and slow noises gather the groups, with bare
    /// ground between.
    ///
    /// Rarer: a great tree standing alone, a scene worth a halt, a ruin the green has taken back, an old camp, a wreck.
    /// </summary>
    public static class NaturePlacement
    {
        public const float Size = KitAssembler.ChunkSize;

        /// <summary>A square's nature: its pieces (KitMesher merges them), what stops a walker, what casts a shadow.</summary>
        public sealed class Square
        {
            public long Ix, Iz;                      // the world's 64 m grid (x east, z north)
            public KitChunk Chunk = new();
            public WalkMap Walk;
            public List<Vector3> Casters = new();
            public int Things, Groups;
            public int Tall, Low;                    // what is seen from afar in it (great trees, a tower), and the rest
            public bool Seen;                        // something in it has a third level
            public List<(string what, double x, double z)> Notes;   // dev (Noting): what was laid where
            public float Lo = float.MaxValue, Hi = float.MinValue;
        }

        /// <summary>Is there, by the world's draw alone, something to be seen from afar in this square?</summary>
        public static bool MayBeFar(long ix, long iz) => HeroDraw(ix, iz) < HeroShare || CoastDraw(ix, iz) || SiteOf(ix, iz, out _, out _, out _);

        /// <summary>Dev (the probe's « @ruine », « @roseaux » views): each group's kind and place noted.</summary>
        public static bool Noting;

        /// <summary>Dev: the nth of a kind of group, going round out from a point (null: none within 6 km).</summary>
        public static (double x, double z)? Search(string what, double x, double z, int nth)
        {
            Noting = true;
            long cx = (long)Math.Floor(x / Size), cz = (long)Math.Floor(z / Size);
            for (int r = 0; r < 96; r += 4)
            {
                // (four rings of squares at a time, side by side)
                var ring = new List<(long, long)>();
                for (int k = r; k < r + 4; k++)
                    for (long j = -k; j <= k; j++)
                        for (long i = -k; i <= k; i++)
                            if (Math.Max(Math.Abs(i), Math.Abs(j)) == k) ring.Add((cx + i, cz + j));
                var found = new List<(double d, double x, double z)>();
                System.Threading.Tasks.Parallel.ForEach(ring, c =>
                {
                    var sq = Place(c.Item1, c.Item2);
                    if (sq.Notes == null) return;
                    foreach (var (w, nx, nz) in sq.Notes)
                        if (w == what) lock (found) found.Add(((nx - x) * (nx - x) + (nz - z) * (nz - z), nx, nz));
                });
                found.Sort();
                if (found.Count > nth) return (found[nth].x, found[nth].z);
                nth -= found.Count;
            }
            return null;
        }

        // the trail's caches: one must be able to dig there
        private static volatile (double x, double z)[] _keepClear = Array.Empty<(double, double)>();
        /// <summary>The points no rock, trunk nor tree is laid on (the hunt's caches).</summary>
        public static void KeepClear((double x, double z)[] pts) { _keepClear = pts ?? Array.Empty<(double, double)>(); Native.NaturePlacement_KeepClear(pts); }

        private const float HeroShare = 0.11f;
        private static float HeroDraw(long ix, long iz) => R(Hash(ix, iz, 0x4E50u), 1);

        // the lone sites (ruins, camps, landmarks): one cell of 384 m in two holds one, in one of its squares
        private const int SiteCells = 6;
        private static bool SiteOf(long ix, long iz, out double x, out double z, out uint h)
        {
            long ci = FloorDiv(ix, SiteCells), cj = FloorDiv(iz, SiteCells);
            h = Hash(ci, cj, 0x517Eu);
            x = (ci * SiteCells + 0.5 + R(h, 2) * (SiteCells - 1)) * Size;
            z = (cj * SiteCells + 0.5 + R(h, 3) * (SiteCells - 1)) * Size;
            return R(h, 1) < 0.55f && (long)Math.Floor(x / Size) == ix && (long)Math.Floor(z / Size) == iz;
        }

        // the shore's own scenes: one square in twenty, where the sea's edge runs through it (the lone sites, drawn over the
        // whole island, gave one wreck, two arches and five batteries for 200 km of coast)
        private static bool CoastDraw(long ix, long iz) => R(Hash(ix, iz, 0x4E52u), 1) < 0.05f;

        private static long FloorDiv(long a, long b) => a >= 0 ? a / b : -((-a + b - 1) / b);

        public static Square Place(long ix, long iz)
        {
            var b = new Build(ix, iz);
            b.Run();
            return b.Sq;
        }

        // ------------------------------------------------------------------ the ground under a square

        private struct Spot
        {
            public float H, Slope, Dx, Dz;    // the ground (m), its gradient
            public float Water;               // a river's or a lake's level at the point, -inf none
            public float Bank;                // the nearest river's level, -inf none
            public float Flow, Wet, Ice, Bar;
            public int Isl;
            public bool Ok;
            public float Dry => H - Math.Max(Water, Bank);
        }

        private sealed class Build
        {
            public readonly Square Sq;
            private readonly double _x0, _z0;
            private readonly TerrainSampler.Field _f;
            private const double G = 4.0, M = 28.0;
            private const int N = (int)((Size + 2 * M) / G) + 1;
            private readonly float[] _h = new float[N * N], _wl = new float[N * N], _bl = new float[N * N], _flow = new float[N * N], _wet = new float[N * N], _ice = new float[N * N], _bar = new float[N * N];
            private readonly int[] _isl = new int[N * N];
            private readonly List<(double x, double z, float r)> _taken = new();
            private float _snow, _sand;
            private float _tone = 1f;      // how light the place is: under the trees, in the open, on the sand
            private static readonly Color White = new(1, 1, 1);

            public Build(long ix, long iz)
            {
                Sq = new Square { Ix = ix, Iz = iz };
                _x0 = ix * (double)Size; _z0 = iz * (double)Size;
                _f = TerrainSampler.GetField(_x0 - M - 2, _z0 - M - 2, _x0 + Size + M + 2, _z0 + Size + M + 2);
                Sq.Chunk.Centre = new Vector3(Size / 2f, 0f, Size / 2f);
                Sq.Chunk.Extra = new Dictionary<NV, float>();
            }

            public void Run()
            {
                if (_f.IsEmpty) return;
                bool land = false;
                for (int j = 0; j < N; j++)
                    for (int i = 0; i < N; i++)
                    {
                        int k = j * N + i;
                        double x = _x0 - M + i * G, z = _z0 - M + j * G;
                        float y = TerrainSampler.Sample(_f, x, z, true, out int dd, out var inf);
                        if (PlaceGrounds.Any) y = PlaceGrounds.Adjust(x, z, y);
                        _h[k] = y; _isl[k] = dd; _wl[k] = inf.WaterLevel; _bl[k] = inf.BankLevel; _flow[k] = inf.Flow; _wet[k] = inf.Wet; _ice[k] = inf.Ice; _bar[k] = inf.Bar;
                        land |= dd >= 0 && y > -5f;
                    }
                if (!land) return;
                _snow = HydrologySystem.SnowLine(_x0 + Size / 2, _z0 + Size / 2);
                _sand = 0.6f;
                foreach (var isl in _f.Islands) { _sand = isl.Surface.stepHeight * isl.Surface.beachScale; break; }
                Site();
                Coast();
                Hero();
                Groups();
                foreach (var it in Sq.Chunk.Insts) if (TownKit.PackItem(it.Piece).Triangles(2) > 0) { Sq.Seen = true; break; }
            }

            private float At(float[] a, double x, double z)
            {
                double fx = Math.Clamp((x - _x0 + M) / G, 0, N - 1.0001), fz = Math.Clamp((z - _z0 + M) / G, 0, N - 1.0001);
                int ix = (int)fx, iz = (int)fz;
                float tx = (float)(fx - ix), tz = (float)(fz - iz);
                int k = iz * N + ix;
                float p = a[k] + (a[k + 1] - a[k]) * tx, q = a[k + N] + (a[k + N + 1] - a[k + N]) * tx;
                return p + (q - p) * tz;
            }

            private Spot Look(double x, double z)
            {
                int ix = (int)Math.Clamp((x - _x0 + M) / G, 0, N - 1.0001), iz = (int)Math.Clamp((z - _z0 + M) / G, 0, N - 1.0001);
                int k = iz * N + ix;
                float dx = (At(_h, x + 1.5, z) - At(_h, x - 1.5, z)) / 3f, dz = (At(_h, x, z + 1.5) - At(_h, x, z - 1.5)) / 3f;
                float Max4(float[] a) => Math.Max(Math.Max(a[k], a[k + 1]), Math.Max(a[k + N], a[k + N + 1]));
                return new Spot
                {
                    H = At(_h, x, z), Dx = dx, Dz = dz, Slope = MathF.Sqrt(dx * dx + dz * dz), Water = Max4(_wl), Bank = Max4(_bl),
                    Flow = Max4(_flow), Wet = Max4(_wet), Ice = Max4(_ice), Bar = Max4(_bar), Isl = _isl[k],
                    Ok = _isl[k] >= 0 && _isl[k + 1] >= 0 && _isl[k + N] >= 0 && _isl[k + N + 1] >= 0,
                };
            }

            /// <summary>The ground against the mean of a ring 20 m round: a hollow (under 0), a ridge.</summary>
            private float Relief(double x, double z, float h)
            {
                float s = 0f;
                for (int a = 0; a < 8; a++) { var (sn, cs) = Math.SinCos(a * Math.PI / 4); s += At(_h, x + 20 * cs, z + 20 * sn); }
                return h - s / 8f;
            }

            // -------------------------------------------------------------- laying one thing

            private bool Free(double x, double z, float r)
            {
                foreach (var (tx, tz, tr) in _taken)
                {
                    double dx = tx - x, dz = tz - z, d = tr + r;
                    if (dx * dx + dz * dz < d * d) return false;
                }
                return true;
            }

            /// <summary>
            /// A piece of the pack at (x, z): turned by rot (its own x toward that way: 0 east), at scale s, leaning with the
            /// ground by lean (0 upright, 1 laid on it), sunk by a share of its height. Water: how deep under water it may
            /// stand (m). Hard things keep clear of one another, stop a walker, cast a shadow.
            /// </summary>
            private bool Lay(string name, double x, double z, float rot, float s, float lean = 0.3f, float sink = 0.04f, bool hard = false, float under = -0.25f, float maxSlope = 0.9f, float room = 0.75f, Color? tint = null, float raise = 0f)
            {
                int piece = TownKit.Index(name);
                var it = piece >= 0 ? TownKit.PackItem(piece) : null;
                if (it == null) return false;
                if (SettlementMask.Blocks(x, z) || PlaceGrounds.BlocksVegetation(x, z) || DigState.IsDugAt(x, z)) return false;
                var box = it.Box;
                float w = Math.Max(box.Size.X, box.Size.Z) * s;
                if (PlaceGrounds.Any && (PlaceGrounds.Crowded(x, z, 1.2f + 0.5f * w) || PlaceGrounds.Distance(x, z) <= 0.0)) return false;
                bool tree = it.Has("tree");
                float r = tree ? 0.8f : 0.5f * w * room * 0.8f;
                if (hard && !Free(x, z, r)) return false;
                if (hard || tree) foreach (var (kx, kz) in _keepClear) if (Math.Abs(kx - x) + Math.Abs(kz - z) < 4f + 0.6f * w) return false;
                var sp = Look(x, z);
                if (!sp.Ok || sp.Slope > maxSlope || sp.Ice > 0.05f) return false;
                float y = TerrainSampler.Sample(_f, x, z, true, out int dd, out var inf);
                if (dd < 0) return false;
                if (PlaceGrounds.Any) y = PlaceGrounds.Adjust(x, z, y);
                // (a sharp bank: on its drawn face)
                if (MathF.Abs(y - sp.H) > 0.35f) y = sp.H;
                float wl = Math.Max(inf.WaterLevel, y < 0.8f ? 0f : float.NegativeInfinity);
                if (wl - y > under) return false;
                float slope = MathF.Min(sp.Slope, 1.2f);
                var up = Vector3.Up;
                if (lean > 0f && slope > 0.01f) up = new Vector3(-sp.Dx * lean, 1f, sp.Dz * lean).Normalized();
                var (sn, cs) = MathF.SinCos(rot);
                var ax = new Vector3(cs, 0f, -sn);
                ax = (ax - up * ax.Dot(up)).Normalized();
                var az = ax.Cross(up).Normalized();
                // (where it stands upright on a slope, its lower side would hang: down by as much)
                float hang = (1f - lean) * slope * (tree ? 0.35f : 0.28f * w);
                float top = box.End.Y * s;
                y += raise - sink * top - hang;
                var c = new NV((float)(x - _x0), (float)(z - _z0) - Size);
                var xf = new Transform3D(new Basis(ax * s, up * s, az * s), new Vector3(c.X, y, -c.Y));
                // (a group spills over its square's edge: its things hand over with the square all the same, the shaders finding
                // their quarter by their centre)
                var home = new NV(Math.Clamp(c.X, 0.02f, Size - 0.02f), Math.Clamp(c.Y, 0.02f - Size, -0.02f));
                uint th = Hash((long)Math.Round(x * 20), (long)Math.Round(z * 20), 0x70E1u);
                float tone = _tone * (0.88f + 0.24f * R(th, 1));
                var tn = tint ?? (name == "n_leaflitter" ? Dead : White);
                Sq.Chunk.Insts.Add(new KitInst { Piece = piece, Xf = xf, Tint = new Color(Math.Min(1f, tn.R * tone * 0.8f * (0.97f + 0.06f * R(th, 2))), Math.Min(1f, tn.G * tone * 0.8f), Math.Min(1f, tn.B * tone * 0.8f * (0.95f + 0.08f * R(th, 3)))), Paint = White, Centre = home });
                Sq.Things++;
                Sq.Lo = Math.Min(Sq.Lo, y); Sq.Hi = Math.Max(Sq.Hi, y + top);
                // how much further than a thing a metre wide it hands its levels over
                // (the trees and the landmarks have rings of their own)
                float big = Math.Max(w * (it.Has("plant") ? 0.8f : 1f), top);
                float extra = IsFar(it, s) ? 0f : Math.Clamp((big - 1.2f) * 2.4f, 0f, 10f);
                if (extra > 0.5f)
                {
                    Sq.Chunk.Extra[home] = extra;
                    Sq.Chunk.SquareExtra = Math.Max(Sq.Chunk.SquareExtra, extra);
                    int q = (home.X < Size / 2f ? 0 : 1) + (-home.Y < Size / 2f ? 0 : 2);
                    Sq.Chunk.QuarterExtra[q] = Math.Max(Sq.Chunk.QuarterExtra[q], extra);
                }
                if (IsFar(it, s)) Sq.Tall++; else Sq.Low++;
                if (hard) _taken.Add((x, z, r));
                if (hard && it.Solid || tree)
                {
                    Sq.Walk ??= new WalkMap();
                    if (tree) Sq.Walk.Round(c, Math.Clamp(0.05f * top, 0.18f, 0.7f), y - 0.5f, y + top);
                    else if (it.Feet != null) it.Stop(Sq.Walk, c, new NV(cs, sn), new NV(sn, -cs), s, s, y);
                    else if (top > 0.45f)
                    {
                        // (its bounds a little within: a rock is not a box)
                        float hx = 0.40f * box.Size.X * s, hz = 0.40f * box.Size.Z * s, mx = (box.Position.X + box.Size.X / 2f) * s, mz = (box.Position.Z + box.Size.Z / 2f) * s;
                        var ex = new NV(cs, sn);
                        var ez = new NV(sn, -cs);
                        if (hx / Math.Max(hz, 0.01f) is > 0.7f and < 1.4f) Sq.Walk.Round(c + ex * mx + ez * mz, (hx + hz) / 2f, y - 0.5f, y + 0.85f * top);
                        else
                        {
                            var o = c + ex * mx + ez * mz;
                            Sq.Walk.Block(new[] { o - ex * hx - ez * hz, o + ex * hx - ez * hz, o + ex * hx + ez * hz, o - ex * hx + ez * hz }, y - 0.5f, y + 0.85f * top);
                        }
                    }
                }
                var laid = Sq.Chunk.Insts[^1];
                if (Casts(laid) && KitAssembler.CasterFor(piece) is { } cast)
                    foreach (var v in cast) Sq.Casters.Add(xf * v);
                return true;
            }

            private bool Noted(string what, double x, double z) { Note(what, x, z); return true; }
            private void Note(string what, double x, double z) { if (Noting) (Sq.Notes ??= new()).Add((what, x, z)); }

            /// <summary>Members of a group: n of them, one of the names each, at Gaussian offsets (sigma along dir, across it
            /// less), the first ones nearer its middle and larger.</summary>
            private int Some(uint h, int k0, int n, double x, double z, float dir, float along, float across, float s0, float s1, string[] names, float lean = 0.3f, float sink = 0.04f, bool hard = false, float under = -0.25f, float maxSlope = 0.9f, Color? tint = null)
            {
                int put = 0;
                var (sn, cs) = MathF.SinCos(dir);
                for (int i = 0; i < n; i++)
                {
                    uint q = Mix(h, k0 * 97 + i);
                    float near = n <= 1 ? 0f : 0.35f + 0.65f * i / (n - 1f);
                    float u = along * near * Gauss(q, 1), v = across * near * Gauss(q, 3);
                    float size = s0 + (s1 - s0) * Math.Clamp(0.5f + 0.28f * Gauss(q, 5) + 0.25f * (0.5f - near), 0f, 1f);
                    string name = names[(int)(R(q, 7) * names.Length) % names.Length];
                    if (Lay(name, x + cs * u - sn * v, z + sn * u + cs * v, R(q, 8) * MathF.Tau, size, lean, sink, hard, under, maxSlope, tint: tint)) put++;
                }
                return put;
            }

            private static float Slow(double x, double z, double cell, double ox, double oz) => NoiseTextures.LatticeNoise(x / cell + ox, z / cell + oz, 2);

            // -------------------------------------------------------------- the groups

            private static readonly string[] Ferns = { "n_fern_a", "n_fern_b", "n_fern_a", "n_fern_c" }, FernB = { "n_fern_b" }, FernA = { "n_fern_a", "n_fern_a", "n_fern_c" }, FernC = { "n_fern_c" };
            private static readonly Color Dead = new(0.58f, 0.62f, 0.62f);
            private static readonly string[] Litter = { "n_leaflitter" }, Moss = { "n_moss" }, Mush = { "n_mushrooms" }, Ivy = { "n_ivy_ground" };
            private static readonly string[] MossRocks = { "n_moss_a", "n_moss_b", "n_moss_c", "n_moss_d" }, MossSmall = { "n_moss_a", "n_moss_c", "n_moss_c" }, Rocks = { "n_rock_a", "n_rock_b", "n_rock_c", "n_rock_d" }, RockSmall = { "n_rock_a", "n_rock_c", "n_rock_c" };
            private static readonly string[] Grass = { "n_grass_patch", "n_grass_a", "n_grass_b" }, GrassB = { "n_grass_b", "n_grass_a" }, Flowers = { "n_flowers_patch", "n_flowers_patch", "n_flowers_a" };
            private static readonly string[] Shrubs = { "n_shrub", "n_shrub", "n_shrub_big" }, Sea = { "n_sea_a", "n_sea_b" }, Coral = { "n_coral_a", "n_coral_b" }, Drift = { "n_drift_a", "n_drift_b", "n_drift_pile" };

            private void Groups()
            {
                // candidates at random in the square (no grid shows), the ground deciding what each becomes, if anything
                const int tries = 50;
                for (int k = 0; k < tries; k++)
                {
                    uint h = Hash(Sq.Ix * 521 + k, Sq.Iz, 0x6A01u);
                    double x = _x0 + R(h, 1) * Size, z = _z0 + R(h, 2) * Size;
                    var s = Look(x, z);
                    if (!s.Ok || s.Ice > 0.02f || s.H > _snow * 0.92f || s.H < -4f) continue;
                    double place = PlaceGrounds.Any ? PlaceGrounds.Distance(x, z) : 1e6;
                    if (place <= 0) continue;
                    float draw = R(h, 3);
                    float contour = MathF.Atan2(s.Dx, -s.Dz);          // along the contour (plan angle, 0 east, toward north)
                    float down = MathF.Atan2(-s.Dz, -s.Dx);            // down the slope
                    bool river = !float.IsNegativeInfinity(s.Bank) || !float.IsNegativeInfinity(s.Water);
                    float dry = river ? s.H - Math.Max(s.Water, s.Bank) : s.H;
                    _tone = 1f;
                    if (river && dry < 1.8f) { if (draw < 0.75f) Water(h, x, z, s, dry, contour, down); continue; }
                    _tone = 1.22f;
                    if (s.H < _sand * 1.5f + 1.6f) { Shore(h, x, z, s, draw, contour, down); continue; }
                    if (s.Wet > 0.15f || s.Bar > 0.1f) continue;
                    float forest = VegetationPlacement.RealForests ? VegetationPlacement.ForestReal(x, z, s.H) : VegetationPlacement.ForestMask(x, z);
                    // (tended near the places: the dead wood gathered, the stones cleared)
                    float wild = 0.35f + 0.65f * Smooth(20f, 220f, (float)Math.Min(place, 1e5));
                    float alt = s.H / Math.Max(1f, _snow);
                    _tone = forest > 0.5f ? 0.86f : 1.06f;
                    if (forest > 0.5f) Woods(h, x, z, s, draw / wild, alt, forest, contour, down);
                    else Open(h, x, z, s, draw / wild, alt, forest, contour, down);
                }
            }

            /// <summary>Under the trees: rich and bare places by turns, ferns in the shade, big leaves in the damp hollows, dead
            /// wood and mossy stones where they roll to.</summary>
            private void Woods(uint h, double x, double z, Spot s, float draw, float alt, float forest, float contour, float down)
            {
                float rich = Slow(x, z, 46.0, 7.0, 23.0), kind = Slow(x, z, 70.0, 41.0, 3.0), damp = Math.Clamp(0.5f - 0.22f * Relief(x, z, s.H), 0f, 1f);
                float share = 0.32f + 0.68f * Smooth(0.32f, 0.58f, rich);
                if (draw > share * (1f - Smooth(0.62f, 0.80f, alt))) return;
                Sq.Groups++;
                float pick = R(h, 9);
                bool low = alt < 0.33f;   // the hot lowlands; above, the misty forest of ferns
                if (s.Slope > 0.62f)
                {
                    // steep: stones held by roots, ferns hanging on
                    if (pick < 0.5f) Outcrop(h, x, z, s, MossRocks, MossSmall, true, down);
                    else Some(h, 1, 3 + (int)(R(h, 10) * 4), x, z, contour, 2.6f, 1.2f, 0.7f, 1.2f, Ferns, 0.45f, maxSlope: 1.1f);
                    return;
                }
                if (pick < 0.30f)
                {
                    Note("fougeres", x, z);
                    // a drift of ferns, one kind mostly
                    var of = kind < 0.45f ? FernB : kind < 0.55f ? Ferns : FernA;
                    Some(h, 1, 5 + (int)(R(h, 10) * 9), x, z, contour, 3.0f, 1.7f, 0.65f, 1.35f, of);
                    if (R(h, 11) < 0.6f) Some(h, 2, 2, x, z, contour, 2.4f, 1.8f, 0.9f, 1.5f, Litter, 1f, 0f);
                    if (R(h, 12) < 0.35f) Some(h, 3, 3, x, z, contour, 3f, 2f, 0.5f, 0.8f, FernC);
                }
                else if (pick < 0.44f && low)
                {
                    Note("feuilles", x, z);
                    // big leaves in the damp: one kind a patch
                    var of = kind < 0.36f ? new[] { "n_taro" } : kind < 0.46f ? new[] { "n_monstera" } : kind < 0.56f ? new[] { "n_caladium", "n_caladium", "n_taro" } : new[] { "n_palm_s", "n_fanpalm" };
                    Some(h, 1, 3 + (int)((R(h, 10) + damp) * 3), x, z, contour, 2.0f, 1.3f, 0.6f, 1.15f, of);
                    if (R(h, 11) < 0.5f) Some(h, 2, 2, x, z, contour, 2.4f, 1.6f, 0.6f, 1.0f, Ferns);
                    if (R(h, 12) < 0.5f) Some(h, 3, 2, x, z, contour, 2f, 1.6f, 0.9f, 1.4f, Litter, 1f, 0f);
                }
                else if (pick < 0.44f) Grove(h, x, z, contour, new[] { "n_treefern" }, 1 + (int)(R(h, 10) * 3), 2.2f, 0.75f, 1.25f, FernB);
                else if (pick < 0.54f) NurseLog(h, x, z, s, contour, down);
                else if (pick < 0.68f) Outcrop(h, x, z, s, MossRocks, MossSmall, true, down);
                else if (pick < 0.75f)
                {
                    Note("souche", x, z);
                    // a stump, a root plate torn up, what lives on them
                    string what = R(h, 10) < 0.45f ? "n_stump_b" : R(h, 10) < 0.8f ? "n_stump_a" : "n_roots";
                    if (!Lay(what, x, z, R(h, 13) * MathF.Tau, 0.55f + 0.4f * R(h, 14), 0.6f, 0.08f, hard: true, maxSlope: 0.5f)) return;
                    Some(h, 1, 2 + (int)(R(h, 11) * 3), x, z, contour, 1.6f, 1.3f, 0.6f, 1.0f, Ferns);
                    if (R(h, 12) < 0.6f) Some(h, 2, 2, x, z, contour, 1.2f, 1.1f, 0.6f, 1.0f, Mush, 1f, 0f);
                    Some(h, 3, 2, x, z, contour, 1.4f, 1.3f, 0.8f, 1.3f, Litter, 1f, 0f);
                }
                else if (pick < 0.81f && low && Noted("bananiers", x, z)) Grove(h, x, z, contour, new[] { "n_banana_a", "n_banana_c", "n_banana_b", "n_banana_c" }, 2 + (int)(R(h, 10) * 3), 1.9f, 0.7f, 1.1f, R(h, 11) < 0.5f ? new[] { "n_heliconia" } : new[] { "n_taro", "n_caladium" });
                else if (pick < 0.85f && low && s.Slope < 0.3f && Noted("bambou", x, z)) Grove(h, x, z, contour, new[] { "n_bamboo" }, 2 + (int)(R(h, 10) * 3), 1.7f, 0.8f, 1.3f, Litter);
                else if (pick < 0.89f && low) Grove(h, x, z, contour, new[] { "n_heliconia", "n_heliconia", "n_strelitzia", "n_croton", "n_cordyline" }, 3 + (int)(R(h, 10) * 3), 1.6f, 0.75f, 1.2f, Ferns);
                else if (pick < 0.91f && s.Slope < 0.28f) Lay(low ? "n_scene_jungle" : "n_scene_brook", x, z, R(h, 13) * MathF.Tau, 0.9f + 0.25f * R(h, 14), 0.9f, 0.03f, hard: true, maxSlope: 0.35f);
                else
                {
                    // the floor itself: leaves, creeping ivy, moss
                    Some(h, 1, 3 + (int)(R(h, 10) * 3), x, z, contour, 2.6f, 1.8f, 0.9f, 1.7f, R(h, 11) < 0.55f ? Litter : Ivy, 1f, 0f);
                    Some(h, 2, 2, x, z, contour, 2f, 1.6f, 0.6f, 1.1f, Moss, 1f, 0f);
                    Some(h, 3, 2, x, z, contour, 2.4f, 1.8f, 0.5f, 0.9f, FernC);
                }
            }

            /// <summary>In the open: tall grass and flowers by swathes, shrubs, stones showing on the ridges; the bare heights.</summary>
            private void Open(uint h, double x, double z, Spot s, float draw, float alt, float forest, float contour, float down)
            {
                float rich = Slow(x, z, 58.0, 3.0, 61.0), kind = Slow(x, z, 90.0, 17.0, 29.0), rel = Relief(x, z, s.H);
                float stony = Smooth(0.25f, 0.6f, s.Slope) + 0.5f * Smooth(0.5f, 2.5f, rel) + 0.6f * Smooth(0.45f, 0.75f, alt);
                float share = (0.20f + 0.62f * Smooth(0.38f, 0.62f, rich)) * (1f - 0.65f * Smooth(0.6f, 0.85f, alt));
                if (draw > share + 0.18f * stony) return;
                Sq.Groups++;
                float pick = R(h, 9);
                if (pick < 0.22f + 0.34f * stony)
                {
                    if (alt > 0.4f || s.Slope > 0.5f)
                    {
                        if (R(h, 15) < 0.30f) Ledge(h, x, z, s, down);
                        else Outcrop(h, x, z, s, Rocks, RockSmall, false, down);
                    }
                    else Outcrop(h, x, z, s, Rocks, RockSmall, false, down);
                    return;
                }
                if (alt > 0.5f)
                {
                    if (pick < 0.8f) Some(h, 1, 3 + (int)(R(h, 10) * 4), x, z, contour, 2.8f, 1.6f, 0.6f, 1.0f, GrassB);
                    else Some(h, 1, 2, x, z, contour, 1.5f, 1.2f, 0.7f, 1.2f, new[] { "n_stones" }, 1f, 0f);
                    return;
                }
                if (pick < 0.60f)
                {
                    Note("herbes", x, z);
                    // a swathe of tall grass, flowers in it here and there
                    Some(h, 1, 4 + (int)(R(h, 10) * 6), x, z, contour, 3.6f, 1.9f, 0.8f, 1.35f, Grass, 0.7f, 0.05f);
                    if (kind > 0.48f) Some(h, 2, 2 + (int)(R(h, 11) * 3), x, z, contour, 2.6f, 1.6f, 0.75f, 1.1f, Flowers, 0.7f, 0.05f);
                }
                else if (pick < 0.76f)
                {
                    Note("fleurs", x, z);
                    var of = alt > 0.24f && kind < 0.5f ? new[] { "n_lavender" } : Flowers;
                    Some(h, 1, 4 + (int)(R(h, 10) * 6), x, z, contour, 2.4f, 1.4f, 0.8f, 1.25f, of, 0.7f, 0.05f);
                }
                else if (pick < 0.92f)
                {
                    Note("buissons", x, z);
                    // shrubs, in flower now and then, the grass long at their foot
                    var of = R(h, 11) < 0.62f ? Shrubs : kind < 0.46f ? new[] { "n_hibiscus", "n_shrub" } : kind < 0.55f ? new[] { "n_jasmine", "n_shrub" } : new[] { "n_bougain", "n_shrub", "n_bougain_coral" };
                    Some(h, 1, 1 + (int)(R(h, 10) * 4), x, z, contour, 1.9f, 1.3f, 0.7f, 1.35f, of, 0.15f);
                    Some(h, 2, 3, x, z, contour, 2.2f, 1.7f, 0.8f, 1.1f, GrassB, 0.6f, 0.05f);
                }
                else if (pick < 0.96f && s.Slope > 0.15f) Some(h, 1, 2 + (int)(R(h, 10) * 3), x, z, contour, 1.8f, 1.2f, 0.7f, 1.3f, new[] { "n_agave" }, 0.4f);
                else if (s.Slope < 0.28f) Lay(R(h, 12) < 0.65f ? "n_scene_glade" : "n_scene_dry", x, z, R(h, 13) * MathF.Tau, 0.9f + 0.25f * R(h, 14), 0.9f, 0.03f, hard: true, maxSlope: 0.35f);
            }

            /// <summary>A rock standing out of the ground, a second against it, its broken stones strewn downhill, what grows in
            /// its shelter.</summary>
            private void Outcrop(uint h, double x, double z, Spot s, string[] big, string[] small, bool shade, float down)
            {
                Note(shade ? "rochers_moussus" : "rochers", x, z);
                float size = MathF.Exp(0.05f + 0.34f * Gauss(h, 20));
                size = Math.Clamp(size, 0.5f, 2.1f) * (s.Slope > 0.4f ? 1.15f : 1f);
                string first = R(h, 21) < 0.16f ? shade ? "n_rocks_moss_a" : "n_rocks_a" : R(h, 21) < 0.27f ? shade ? "n_slabs_moss" : "n_slabs" : big[(int)(R(h, 22) * big.Length) % big.Length];
                if (first.Length > 8) size = Math.Clamp(size, 0.6f, 1.15f);
                if (!Lay(first, x, z, R(h, 23) * MathF.Tau, size, 0.55f, 0.20f, hard: true, maxSlope: 1.15f)) return;
                var (sn, cs) = MathF.SinCos(down);
                if (R(h, 24) < 0.55f)
                {
                    float a = down + 1.6f * Gauss(h, 25), d = 0.9f * size + 0.5f;
                    Lay(big[(int)(R(h, 27) * big.Length) % big.Length], x + d * MathF.Cos(a), z + d * MathF.Sin(a), R(h, 28) * MathF.Tau, size * (0.40f + 0.3f * R(h, 29)), 0.6f, 0.22f, hard: true, maxSlope: 1.15f, room: 0.55f);
                }
                int n = 1 + (int)(R(h, 30) * (s.Slope > 0.3f ? 6 : 3.4f));
                float run = 1.4f + 3.6f * Math.Min(s.Slope, 0.8f);
                Some(h, 5, n, x + cs * run * 0.8f, z + sn * run * 0.8f, down, run * 0.7f, 0.9f, 0.25f, 0.65f, small, 0.8f, 0.2f, hard: true, maxSlope: 1.1f);
                if (R(h, 31) < 0.5f) Some(h, 6, 1 + (int)(R(h, 32) * 2), x + cs * run, z + sn * run, down, run * 0.6f, 1f, 0.7f, 1.1f, new[] { shade ? "n_stones_moss" : "n_stones" }, 1f, 0f, maxSlope: 0.8f);
                if (shade)
                {
                    Some(h, 7, 2 + (int)(R(h, 33) * 3), x, z, down + 1.57f, 1.1f * size + 0.4f, 0.8f * size + 0.3f, 0.6f, 1.0f, Ferns);
                    if (R(h, 34) < 0.5f) Some(h, 8, 2, x, z, down, size, size, 0.6f, 1.1f, Moss, 1f, 0f);
                }
                else if (s.H < 0.5f * _snow) Some(h, 7, 2 + (int)(R(h, 33) * 4), x, z, down + 1.57f, 1.1f * size + 0.4f, 0.8f * size + 0.3f, 0.7f, 1.1f, R(h, 35) < 0.2f ? new[] { "n_agave", "n_grass_b" } : GrassB, 0.5f, 0.05f);
            }

            /// <summary>A bed of rock laid bare on a slope: slabs, or on the steepest the basalt's columns, stones below.</summary>
            private void Ledge(uint h, double x, double z, Spot s, float down)
            {
                bool cols = s.Slope > 0.55f;
                Note(cols ? "basalte" : "dalles", x, z);
                if (!Lay(cols ? R(h, 21) < 0.5f ? "n_basalt_a" : "n_basalt_b" : "n_slabs", x, z, down - MathF.PI / 2f + 0.25f * Gauss(h, 22), (cols ? 0.95f : 0.75f) + 0.55f * R(h, 23), cols ? 0.3f : 0.7f, cols ? 0.32f : 0.15f, hard: true, maxSlope: 1.2f)) return;
                var (sn, cs) = MathF.SinCos(down);
                Some(h, 3, 2 + (int)(R(h, 24) * 4), x + cs * 3.2f, z + sn * 3.2f, down, 1.6f, 1.5f, 0.3f, 0.7f, RockSmall, 0.8f, 0.2f, hard: true, maxSlope: 1.1f);
                Some(h, 4, 2, x + cs * 3.4f, z + sn * 3.4f, down, 1.4f, 1.5f, 0.7f, 1.1f, new[] { "n_stones" }, 1f, 0f, maxSlope: 0.8f);
            }

            /// <summary>A fallen trunk, down the slope or as the wind threw it, and what grows along it.</summary>
            private void NurseLog(uint h, double x, double z, Spot s, float contour, float down)
            {
                float a = s.Slope > 0.15f && R(h, 20) < 0.6f ? down + 0.5f * (R(h, 21) - 0.5f) : R(h, 21) * MathF.Tau;
                float size = 0.8f + 0.55f * R(h, 22);
                if (!Lay("n_log", x, z, a, size, 1f, 0.12f, hard: true, maxSlope: 0.6f)) return;
                Note("tronc", x, z);
                var (sn, cs) = MathF.SinCos(a);
                for (int i = 0; i < 3 + (int)(R(h, 23) * 4); i++)
                {
                    uint q = Mix(h, 60 + i);
                    float u = (R(q, 1) - 0.5f) * 4.6f * size, v = (R(q, 2) < 0.5f ? -1f : 1f) * (0.5f + 0.7f * R(q, 3)) * size;
                    string what = R(q, 4) < 0.68f ? Ferns[(int)(R(q, 5) * 4) % 4] : R(q, 4) < 0.84f ? "n_mushrooms" : "n_moss";
                    Lay(what, x + cs * u - sn * v, z + sn * u + cs * v, R(q, 6) * MathF.Tau, 0.55f + 0.5f * R(q, 7), what[2] == 'f' ? 0.3f : 1f, 0.02f);
                }
                if (R(h, 24) < 0.5f) Some(h, 4, 1 + (int)(R(h, 25) * 2), x, z, a, 2.6f, 1.6f, 0.4f, 0.8f, MossSmall, 0.6f, 0.2f, hard: true);
                Some(h, 5, 2, x, z, a, 2f, 1.2f, 0.9f, 1.4f, Litter, 1f, 0f);
            }

            /// <summary>Tall ones together, their young round them.</summary>
            private void Grove(uint h, double x, double z, float dir, string[] tall, int n, float spread, float s0, float s1, string[] foot)
            {
                if (Some(h, 1, n, x, z, dir, spread, spread * 0.7f, s0, s1, tall, 0.12f, 0.02f, maxSlope: 0.6f) == 0) return;
                Some(h, 2, 2 + (int)(R(h, 40) * 3), x, z, dir, spread * 1.3f, spread, 0.55f, 0.95f, foot, foot == Litter ? 1f : 0.3f, 0.02f);
            }

            /// <summary>By a river or a lake: reeds, papyrus and lilies where the water is still, mossy stones where it runs, big
            /// leaves and tree ferns leaning over the bank.</summary>
            private void Water(uint h, double x, double z, Spot s, float dry, float contour, float down)
            {
                float rich = Slow(x, z, 27.0, 31.0, 7.0), alt = s.H / Math.Max(1f, _snow), pick = R(h, 9);
                if (R(h, 4) > 0.22f + 0.78f * Smooth(0.36f, 0.6f, rich) || alt > 0.6f) return;
                bool calm = s.Flow < 0.02f;
                Sq.Groups++;
                if (dry < -0.2f)
                {
                    if (calm && dry > -1.6f && dry < -0.35f && s.Flow < 0.004f && alt < 0.3f)
                        for (int i = 0; i < 2 + (int)(R(h, 10) * 4); i++)
                        {
                            uint q = Mix(h, 30 + i);
                            double px = x + 1.8 * Gauss(q, 1), pz = z + 1.8 * Gauss(q, 3);
                            float wl = At(_wl, px, pz), y = At(_h, px, pz);
                            if (float.IsNaN(wl) || float.IsInfinity(wl) || wl - y < 0.3f) continue;
                            Lay("n_lilies", px, pz, R(q, 5) * MathF.Tau, 0.7f + 0.5f * R(q, 6), 0f, 0f, under: 2.5f, raise: wl - y + 0.02f);
                        }
                    return;
                }
                if (calm && dry < 0.55f && alt < 0.35f)
                {
                    Note("roseaux", x, z);
                    var of = pick < 0.45f ? new[] { "n_reeds_patch", "n_reeds" } : pick < 0.75f ? new[] { "n_papyrus" } : new[] { "n_taro", "n_papyrus" };
                    Some(h, 1, 3 + (int)(R(h, 10) * 5), x, z, contour, 2.8f, 0.6f, 0.75f, 1.15f, of, 0.1f, 0.03f, under: 0.45f);
                    return;
                }
                if (pick < 0.42f)
                {
                    Note("ruisseau", x, z);
                    // stones on the bank, damp and green; a brook's own scene now and then
                    if (pick < 0.12f && !calm && alt < 0.45f && s.Slope < 0.5f) { Lay("n_rocks_moss_b", x, z, contour + 0.4f * Gauss(h, 14), 0.75f + 0.4f * R(h, 12), 0.7f, 0.22f, hard: true, under: 0.5f, maxSlope: 0.7f); return; }
                    if (pick < 0.16f && s.Slope < 0.3f) { Lay("n_scene_brook", x, z, contour, 0.85f + 0.3f * R(h, 12), 0.9f, 0.05f, hard: true, under: 0.2f, maxSlope: 0.4f); return; }
                    Some(h, 1, 2 + (int)(R(h, 10) * 4), x, z, contour, 2.2f, 0.9f, 0.35f, 1.1f, alt < 0.45f ? MossRocks : Rocks, 0.5f, 0.28f, hard: true, under: 0.5f, maxSlope: 1.1f);
                    if (alt < 0.45f) Some(h, 2, 2 + (int)(R(h, 11) * 3), x, z, contour, 2f, 1f, 0.6f, 1.05f, Ferns, 0.4f, maxSlope: 1.1f);
                }
                else if (pick < 0.80f && alt < 0.35f)
                {
                    Note("berge", x, z);
                    // the lush bank
                    float kind = Slow(x, z, 40.0, 11.0, 19.0);
                    var of = kind < 0.42f ? new[] { "n_taro", "n_fern_b" } : kind < 0.5f ? new[] { "n_strelitzia", "n_heliconia" } : kind < 0.58f ? new[] { "n_fern_b", "n_fern_a", "n_treefern" } : new[] { "n_monstera", "n_palm_s", "n_taro" };
                    Some(h, 1, 3 + (int)(R(h, 10) * 5), x, z, contour, 2.8f, 0.9f, 0.7f, 1.2f, of, 0.25f, maxSlope: 1.0f);
                    if (R(h, 11) < 0.5f) Some(h, 2, 2, x, z, contour, 2f, 0.8f, 0.4f, 0.8f, MossSmall, 0.5f, 0.25f, hard: true, under: 0.3f, maxSlope: 1.1f);
                }
                else if (pick < 0.9f && alt < 0.5f) Lay("n_log", x, z, down + 0.9f * (R(h, 12) - 0.5f), 0.7f + 0.4f * R(h, 13), 1f, 0.15f, hard: true, under: 0.4f, maxSlope: 0.6f);
                else Some(h, 1, 3 + (int)(R(h, 10) * 3), x, z, contour, 2.4f, 0.9f, 0.7f, 1.1f, GrassB, 0.4f, 0.05f);
            }

            /// <summary>The sea's edge: stones and weed in the shallows, the wrack line along the top of the sand, creepers and
            /// shrubs behind it, palms leaning out; mangroves where the shore is flat and the forest comes down to it.</summary>
            private void Shore(uint h, double x, double z, Spot s, float draw, float contour, float down)
            {
                float pick = R(h, 9), rich = Slow(x, z, 38.0, 5.0, 13.0);
                bool sandy = s.Slope < 0.3f;
                Sq.Groups++;
                if (s.H < -0.55f)
                {
                    // under water, seen through it
                    if (s.H < -3.6f || draw > 0.45f || rich < 0.42f) return;
                    if (pick < 0.55f) Some(h, 1, 2 + (int)(R(h, 10) * 4), x, z, contour, 2.2f, 1.4f, 0.6f, 1.3f, Coral, 0.7f, 0.05f, under: 6f);
                    else Some(h, 1, 3 + (int)(R(h, 10) * 4), x, z, contour, 1.8f, 1.2f, 0.6f, 1.1f, new[] { "n_kelp" }, 0.3f, 0.02f, under: 6f);
                    if (R(h, 11) < 0.5f) Some(h, 2, 2, x, z, contour, 1.8f, 1.4f, 0.5f, 1.0f, Sea, 0.7f, 0.25f, hard: true, under: 6f);
                    return;
                }
                float forest = VegetationPlacement.RealForests ? VegetationPlacement.ForestReal(x, z, 4f) : VegetationPlacement.ForestMask(x, z);
                if (s.H < 0.45f * _sand + 0.05f)
                {
                    // the water's edge
                    if (s.Slope < 0.045f && forest > 0.55f && Slow(x, z, 160.0, 71.0, 37.0) > 0.60f)
                    {
                        // (a stand of them, their feet in the water: not one on the dry sand)
                        if (draw > 0.6f || s.H > 0.12f) return;
                        Note("mangrove", x, z);
                        var (sn, cs) = MathF.SinCos(contour);
                        for (int i = 0; i < 3 + (int)(R(h, 10) * 5); i++)
                        {
                            uint q = Mix(h, 80 + i);
                            float u = 6.5f * Gauss(q, 1), v = 2.6f * Gauss(q, 3);
                            double px = x + cs * u - sn * v, pz = z + sn * u + cs * v;
                            if (At(_h, px, pz) is < 0.10f and > -0.9f) Lay("n_mangrove", px, pz, R(q, 5) * MathF.Tau, 0.55f + 0.5f * R(q, 6), 0f, 0.03f, hard: true, under: 1.0f);
                        }
                        return;
                    }
                    if (sandy ? draw > 0.14f || rich < 0.5f : draw > 0.7f) return;
                    Note("rochers_mer", x, z);
                    if (!sandy && pick < 0.35f) Lay("n_sea_group", x, z, R(h, 12) * MathF.Tau, 0.7f + 0.6f * R(h, 13), 0.6f, 0.2f, hard: true, under: 1.4f, maxSlope: 1.1f);
                    Some(h, 1, 2 + (int)(R(h, 10) * 4), x, z, contour, 2.6f, 1.3f, 0.45f, 1.2f, Sea, 0.6f, 0.25f, hard: true, under: 1.4f, maxSlope: 1.1f);
                    return;
                }
                if (s.H < 1.25f * _sand && sandy)
                {
                    // the wrack line
                    if (draw > 0.10f + 0.5f * Smooth(0.42f, 0.64f, rich)) return;
                    Note("laisse", x, z);
                    if (pick < 0.50f)
                    {
                        if (!Lay(Drift[(int)(R(h, 12) * 3) % 3], x, z, contour + 0.5f * Gauss(h, 13), 0.6f + 0.6f * R(h, 15), 1f, 0.10f, hard: true)) return;
                        if (R(h, 16) < 0.6f) Some(h, 1, 2, x, z, contour, 2.2f, 0.5f, 0.6f, 1.0f, new[] { "n_shells", "n_drift_b", "n_shells" }, 1f, 0f);
                    }
                    else if (pick < 0.68f) Some(h, 1, 1 + (int)(R(h, 10) * 2), x, z, contour, 1.8f, 0.5f, 0.7f, 1.1f, new[] { "n_shells" }, 1f, 0f);
                    else if (pick < 0.80f) Some(h, 1, 1, x, z, contour, 1.5f, 0.6f, 0.8f, 1.0f, new[] { "n_coconuts" }, 1f, 0f);
                    else if (pick < 0.86f) Lay("n_scene_beach", x, z, contour + (R(h, 12) < 0.5f ? 0f : MathF.PI), 0.9f + 0.2f * R(h, 13), 0.9f, 0.03f, hard: true, maxSlope: 0.3f);
                    else if (pick < 0.90f)
                    {
                        // what the sea brings back
                        string what = R(h, 12) < 0.3f ? "s_barrel_dark" : R(h, 12) < 0.5f ? "s_crate_small" : R(h, 12) < 0.75f ? "h_buoys" : "h_net_pile";
                        Lay(what, x, z, R(h, 13) * MathF.Tau, 0.95f, 1f, what[0] == 's' ? 0.3f : 0.02f, hard: true);
                    }
                    else Some(h, 1, 2 + (int)(R(h, 10) * 3), x, z, contour, 2.4f, 0.7f, 0.5f, 0.9f, Sea, 0.6f, 0.35f, hard: true);
                    return;
                }
                // behind the sand
                if (draw > 0.16f + 0.55f * Smooth(0.40f, 0.62f, rich)) return;
                if (!sandy) { Outcrop(h, x, z, s, Rocks, RockSmall, false, down); return; }
                if (pick < 0.30f) Some(h, 1, 3 + (int)(R(h, 10) * 4), x, z, contour, 3f, 0.9f, 0.8f, 1.5f, Ivy, 1f, 0f);
                else if (pick < 0.52f)
                {
                    Some(h, 1, 2 + (int)(R(h, 10) * 3), x, z, contour, 2.2f, 0.9f, 0.6f, 1.1f, Shrubs, 0.15f);
                    Some(h, 2, 3, x, z, contour, 2.6f, 1.1f, 0.7f, 1.0f, GrassB, 0.6f, 0.05f);
                }
                else if (pick < 0.70f) Some(h, 1, 3 + (int)(R(h, 10) * 5), x, z, contour, 2.8f, 1f, 0.7f, 1.1f, GrassB, 0.6f, 0.05f);
                else if (pick < 0.80f) Some(h, 1, 2 + (int)(R(h, 10) * 2), x, z, contour, 1.8f, 0.9f, 0.6f, 1.1f, new[] { "n_agave" }, 0.4f);
                else if (pick < 0.90f && draw < 0.35f)
                {
                    Note("cocotiers", x, z);
                    // a palm or two leaning to the sea, their nuts at their foot
                    int n = 1 + (int)(R(h, 10) * 2.3f);
                    for (int i = 0; i < n; i++)
                    {
                        uint q = Mix(h, 70 + i);
                        Lay(R(q, 1) < 0.7f ? "n_palm_a" : "n_palm_b", x + 2.4 * Gauss(q, 2), z + 1.8 * Gauss(q, 4), down + 0.7f * Gauss(q, 6), 0.75f + 0.35f * R(q, 8), 0.2f, 0.01f, hard: true, maxSlope: 0.4f);
                    }
                    Lay("n_coconuts", x + 0.8, z + 0.6, R(h, 12) * MathF.Tau, 0.9f, 1f, 0f);
                }
                else Some(h, 1, 1 + (int)(R(h, 10) * 3), x, z, contour, 2f, 1.2f, 0.4f, 1.0f, Rocks, 0.6f, 0.25f, hard: true);
            }

            // -------------------------------------------------------------- what stands alone

            /// <summary>A great tree of its own: a spreading one in a clearing, a flame tree over the grass, a dead one on the
            /// heights; its foot dressed.</summary>
            private void Hero()
            {
                if (HeroDraw(Sq.Ix, Sq.Iz) >= HeroShare) return;
                uint h = Hash(Sq.Ix, Sq.Iz, 0x4E51u);
                for (int t = 0; t < 6; t++)
                {
                    double x = _x0 + (0.12 + 0.76 * R(h, 10 + (uint)t * 2)) * Size, z = _z0 + (0.12 + 0.76 * R(h, 11 + (uint)t * 2)) * Size;
                    var s = Look(x, z);
                    float alt = s.H / Math.Max(1f, _snow);
                    if (!s.Ok || s.Slope > 0.42f || s.H < _sand * 1.5f + 1.5f || s.Wet > 0.1f || !float.IsNegativeInfinity(s.Water) || alt > 0.7f) continue;
                    if (PlaceGrounds.Any && PlaceGrounds.Distance(x, z) < 14.0) continue;
                    float forest = VegetationPlacement.RealForests ? VegetationPlacement.ForestReal(x, z, s.H) : VegetationPlacement.ForestMask(x, z);
                    bool woods = forest > 0.5f;
                    float pick = R(h, 30);
                    string what = alt > 0.42f ? "n_dead_tree" : woods ? pick < 0.75f ? "n_tree_old" : "n_dead_tree" : pick < 0.36f ? "n_tree_flame" : pick < 0.62f ? "n_tree_old" : pick < 0.80f ? "n_tree_square" : pick < 0.90f ? "n_tree_frangipani" : "n_dead_tree";
                    float size = what == "n_tree_old" ? 0.85f + 0.4f * R(h, 31) : 0.85f + 0.3f * R(h, 31);
                    if (!Lay(what, x, z, R(h, 32) * MathF.Tau, size, 0.1f, 0.01f, hard: true, maxSlope: 0.45f)) continue;
                    Note(what == "n_dead_tree" ? "arbre_mort" : woods ? "grand_arbre" : "arbre_seul", x, z);
                    _taken.Add((x, z, 1.6f));
                    // (lianas from its lower boughs, in the lowland forest)
                    if (what == "n_tree_old" && woods && alt < 0.33f)
                        for (int i = 0; i < 1 + (int)(R(h, 33) * 3); i++)
                        {
                            float a = R(h, 34 + (uint)i) * MathF.Tau, d = (2.2f + 1.6f * R(h, 38 + (uint)i)) * size;
                            Lay("n_lianas", x + d * Math.Cos(a), z + d * Math.Sin(a), a + MathF.PI / 2f, 0.8f + 0.3f * R(h, 42 + (uint)i), 0f, 0f, raise: (5.9f + 0.15f * d) * size);
                        }
                    if (what == "n_dead_tree") Some(h, 1, 3, x, z, 0f, 2.2f, 1.8f, 0.5f, 1.0f, Rocks, 0.6f, 0.22f, hard: true);
                    else if (woods) { Some(h, 1, 7, x, z, 0f, 3.2f, 2.6f, 0.7f, 1.2f, Ferns); Some(h, 2, 3, x, z, 0f, 3f, 2.6f, 1f, 1.6f, Litter, 1f, 0f); Some(h, 3, 2, x, z, 0f, 2.6f, 2.4f, 0.6f, 1.1f, MossRocks, 0.6f, 0.2f, hard: true); }
                    else { Some(h, 1, 6, x, z, 0f, 3.2f, 2.8f, 0.8f, 1.2f, Grass, 0.6f, 0.05f); Some(h, 2, 3, x, z, 0f, 3.4f, 2.8f, 0.8f, 1.1f, Flowers, 0.6f, 0.05f); }
                    return;
                }
            }

            /// <summary>A lone site: a ruin the green has taken back, an old camp, an old battery over the sea, stones set up by
            /// those who were here first; on ground level enough, away from the places.</summary>
            private void Site()
            {
                if (!SiteOf(Sq.Ix, Sq.Iz, out double x, out double z, out uint h)) return;
                // the levellest of a few tries round it
                double bx = 0, bz = 0; float best = 1f; Spot bs = default;
                for (int t = 0; t < 14; t++)
                {
                    double px = _x0 + (0.16 + 0.68 * R(h, 40 + (uint)t * 2)) * Size, pz = _z0 + (0.16 + 0.68 * R(h, 41 + (uint)t * 2)) * Size;
                    var s = Look(px, pz);
                    if (!s.Ok || s.H < _sand * 1.5f + 0.8f || s.Wet > 0.1f || !float.IsNegativeInfinity(s.Water) || s.H > 0.62f * _snow) continue;
                    if (PlaceGrounds.Any && PlaceGrounds.Distance(px, pz) < 45.0) continue;
                    float worst = s.Slope;
                    for (int a = 0; a < 6; a++) { var (sn, cs) = Math.SinCos(a * Math.PI / 3); worst = Math.Max(worst, Look(px + 5 * cs, pz + 5 * sn).Slope); }
                    if (worst < best) { best = worst; bx = px; bz = pz; bs = s; }
                }
                if (best > 0.26f) return;
                float forest = VegetationPlacement.RealForests ? VegetationPlacement.ForestReal(bx, bz, bs.H) : VegetationPlacement.ForestMask(bx, bz);
                float rot = R(h, 80) * MathF.Tau, pick = R(h, 81), alt = bs.H / Math.Max(1f, _snow);
                Sq.Groups++;
                if (alt > 0.36f)
                {
                    Note("cairn", bx, bz);
                    // on the heights: a cairn, sighting stones
                    if (pick < 0.55f) { Lay("g_cairn", bx, bz, rot, 1.1f + 0.5f * R(h, 82), 0.2f, 0.03f, hard: true); Some(h, 1, 3, bx, bz, rot, 2f, 1.6f, 0.4f, 0.8f, Rocks, 0.6f, 0.2f, hard: true); }
                    else { Lay("g_sight", bx, bz, rot, 1.2f, 0f, 0.05f, hard: true); Lay("g_sight_low", bx + 3.1 * Math.Cos(rot), bz + 3.1 * Math.Sin(rot), rot + 0.2f, 1.1f, 0f, 0.05f, hard: true); }
                    return;
                }
                if (pick < 0.62f && Noted("ruine", bx, bz)) { Ruin(h, bx, bz, rot, forest); return; }
                if (pick < 0.80f && Noted("camp", bx, bz)) { OldCamp(h, bx, bz, rot, forest > 0.5f); return; }
                if (pick < 0.90f)
                {
                    Note("stele", bx, bz);
                    // stones of those who were here first, sea shells and knotted cords about them
                    Lay("ru_stele", bx, bz, rot, 1.2f, 0f, 0.05f, hard: true);
                    Lay("g_shells", bx + 1.3 * Math.Cos(rot - 1.4), bz + 1.3 * Math.Sin(rot - 1.4), rot, 1f, 1f, 0f);
                    Lay("g_knots", bx + 2.0 * Math.Cos(rot + 1.9), bz + 2.0 * Math.Sin(rot + 1.9), rot + 0.4f, 1f, 0f, 0.02f, hard: true);
                    Some(h, 1, 5, bx, bz, rot, 3f, 2.4f, 0.7f, 1.1f, forest > 0.5f ? Ferns : Grass);
                    return;
                }
                // the Compagnie's marks, left standing
                Lay("g_boundary", bx, bz, rot, 1.15f, 0f, 0.03f, hard: true);
                if (R(h, 83) < 0.6f) Lay("g_placard", bx + 2.4 * Math.Cos(rot + 0.7), bz + 2.4 * Math.Sin(rot + 0.7), rot + 0.3f, 1f, 0f, 0.02f, hard: true);
                Some(h, 1, 4, bx, bz, rot, 2.4f, 2f, 0.8f, 1.1f, GrassB, 0.6f, 0.05f);
            }

            /// <summary>A scene of the shore: a ship's bones thrown up by a storm, guns that watched a landing, an arch the sea has
            /// cut, one leg in the water, or a halt of fishermen, their pirogue drawn up.</summary>
            private void Coast()
            {
                if (!CoastDraw(Sq.Ix, Sq.Iz) || Sq.Groups > 0) return;
                uint h = Hash(Sq.Ix, Sq.Iz, 0xC0A5u);
                float pick = R(h, 1);
                var (what, low, high, steep) = pick < 0.30f ? ("epave", 0.7f, 2.6f, 0.20f) : pick < 0.54f ? ("batterie", 1.8f, 18f, 0.30f) : pick < 0.76f ? ("arche", -0.35f, 0.9f, 0.34f) : ("halte", 0.8f, 3.0f, 0.20f);
                // the levellest of many tries at that height by the sea
                double bx = 0, bz = 0; float best = steep;
                for (int t = 0; t < 40; t++)
                {
                    double px = _x0 + (0.06 + 0.88 * R(h, 40 + (uint)t * 2)) * Size, pz = _z0 + (0.06 + 0.88 * R(h, 41 + (uint)t * 2)) * Size;
                    var s = Look(px, pz);
                    if (!s.Ok || s.H < low || s.H > high || !float.IsNegativeInfinity(s.Water) || !float.IsNegativeInfinity(s.Bank)) continue;
                    if (PlaceGrounds.Any && PlaceGrounds.Distance(px, pz) < 60.0) continue;
                    if (ToSea(px, pz) is not { } sea || what == "arche" && sea.at > 14f) continue;
                    float worst = s.Slope;
                    for (int a = 0; a < 6; a++) { var (sn, cs) = Math.SinCos(a * Math.PI / 3); worst = Math.Max(worst, Look(px + 4 * cs, pz + 4 * sn).Slope); }
                    if (worst < best) { best = worst; bx = px; bz = pz; }
                }
                if (bx == 0 && bz == 0) return;
                float to = ToSea(bx, bz)?.way ?? 0f;
                _tone = 1.15f;
                Sq.Groups++;
                Note(what, bx, bz);
                switch (what)
                {
                    case "epave": OldWreck(h, bx, bz, to + 2.4f + 1.2f * R(h, 2)); break;
                    case "batterie": Battery(h, bx, bz, to); break;
                    case "arche":
                        // (its span from the beach to the sea: one walks along the shore, under it)
                        if (!Lay("n_natural_arch", bx, bz, to + 0.35f * Gauss(h, 3), 1.05f + 0.4f * R(h, 5), 0f, 0.07f, hard: true, under: 0.9f, maxSlope: 0.5f)) break;
                        Some(h, 1, 4, bx + 7 * Math.Cos(to), bz + 7 * Math.Sin(to), to, 4.5f, 3.4f, 0.6f, 1.3f, Sea, 0.4f, 0.2f, hard: true, under: 2.4f);
                        Some(h, 2, 3, bx - 6 * Math.Cos(to), bz - 6 * Math.Sin(to), to, 3f, 3.4f, 0.5f, 0.9f, Rocks, 0.6f, 0.2f, hard: true);
                        break;
                    default: Halt(h, bx, bz, to); break;
                }
            }

            /// <summary>The way to the nearest sea (plan angle) and how far its edge is; null: not within 26 m.</summary>
            private (float way, float at)? ToSea(double x, double z)
            {
                float best = float.MaxValue, way = 0f;
                for (int a = 0; a < 16; a++)
                {
                    float w = a * MathF.Tau / 16f;
                    var (sn, cs) = MathF.SinCos(w);
                    for (float d = 4f; d <= 26f && d < best; d += 4f)
                        if (At(_h, x + d * cs, z + d * sn) < -0.05f) { best = d; way = w; }
                }
                return best < 100f ? (way, best) : null;
            }

            /// <summary>A halt of the sea's people: a pirogue drawn up, its bow to the land, a net drying, a cold hearth, shells.</summary>
            private void Halt(uint h, double x, double z, float to)
            {
                var (sn, cs) = MathF.SinCos(to);
                double X(float u, float v) => x + cs * u - sn * v;
                double Z(float u, float v) => z + sn * u + cs * v;
                // (u to the sea; the pieces' front is their own -z, a quarter turn from their x)
                Lay("b_pirogue_land", X(1.0f, 0f), Z(1.0f, 0f), to + MathF.PI + 0.2f * Gauss(h, 11), 1f, 1f, 0f, hard: true, room: 0.5f);
                if (R(h, 13) < 0.4f) Lay("b_pirogue_land", X(1.4f, 2.8f), Z(1.4f, 2.8f), to + MathF.PI + 0.2f * Gauss(h, 14), 0.85f, 1f, 0f, hard: true, room: 0.4f);
                Lay("h_net_rack", X(-2.6f, -3.6f), Z(-2.6f, -3.6f), to + MathF.PI / 2f + 0.3f, 1f, 0.3f, 0.02f, hard: true, room: 0.5f);
                Lay("g_hearth", X(-4.2f, 1.6f), Z(-4.2f, 1.6f), to, 1f, 0.7f, 0.02f, hard: true);
                Lay("s_bench_log", X(-6.0f, 1.9f), Z(-6.0f, 1.9f), to + MathF.PI / 2f, 1f, 0.5f, 0.03f, hard: true);
                Lay("g_shells", X(-3.0f, 3.9f), Z(-3.0f, 3.9f), to + 1f, 1f, 1f, 0f);
                Lay(R(h, 15) < 0.5f ? "s_basket_coconut" : "s_basket_tall", X(-5.2f, -0.6f), Z(-5.2f, -0.6f), to, 1f, 0.6f, 0.03f, hard: true);
                if (R(h, 16) < 0.5f) Lay("g_traps", X(-1.2f, 5.0f), Z(-1.2f, 5.0f), to + 0.8f, 1f, 0.6f, 0.02f, hard: true);
                if (R(h, 17) < 0.6f) Lay(R(h, 18) < 0.5f ? "g_leanto" : "g_hammock", X(-7.4f, -3.2f), Z(-7.4f, -3.2f), to + MathF.PI / 2f, 1f, 0f, 0.02f, hard: true, maxSlope: 0.3f);
                Some(h, 1, 3, X(-7f, 2f), Z(-7f, 2f), to + MathF.PI / 2f, 4f, 1.6f, 0.7f, 1.0f, GrassB, 0.6f, 0.05f);
            }

            /// <summary>The rest of a building: two walls that met, a chimney, an arch, its stones fallen within, a tree grown
            /// through it.</summary>
            private void Ruin(uint h, double x, double z, float rot, float forest)
            {
                var (sn, cs) = MathF.SinCos(rot);
                double X(float u, float v) => x + cs * u - sn * v;
                double Z(float u, float v) => z + sn * u + cs * v;
                bool L(string n, float u, float v, float a, float s = 1f, float lean = 0f, float sink = 0.05f, bool hard = true) => Lay(n, X(u, v), Z(u, v), rot + a, s, lean, sink, hard, room: 0.6f);
                float pick = R(h, 90);
                if (pick < 0.44f)
                {
                    // a house: its corner, a wall going on, the chimney at the far end, the floor between
                    L("ru_floor", 0.6f, 0.4f, 0f, 1.1f, 0.5f, 0.02f, false);
                    L("ru_corner", -3.4f, -2.6f, 0f);
                    L(R(h, 91) < 0.5f ? "ru_wall_a" : "ru_wall_b", 2.6f, -2.9f, 0f);
                    if (R(h, 92) < 0.7f) L("ru_chimney", 4.4f, 1.2f, MathF.PI / 2f);
                    if (R(h, 93) < 0.6f) L("ru_wall_low", -3.6f, 3.0f, MathF.PI / 2f);
                    L("ru_blocks_a", 1.2f, 1.8f, R(h, 94) * 6f);
                    L("ru_blocks_b", -0.8f, -5.0f, R(h, 95) * 6f);
                }
                else if (pick < 0.60f)
                {
                    L("ru_tower", 0f, 0f, 0f, 1.1f);
                    L("ru_wall_low", 5.4f, -0.8f, 0.1f);
                    L("ru_blocks_a", 1.8f, -4.6f, 1f);
                    L("ru_blocks_b", -4.2f, 2.2f, 2f);
                }
                else if (pick < 0.76f)
                {
                    L("ru_mill", 0f, 0f, 0f, 1.1f);
                    L("ru_wall_b", -0.6f, -5.2f, 0f);
                    L("ru_well", 5.6f, 1.6f, 0f);
                    L("ru_blocks_b", -4.4f, 1.6f, 1.2f);
                }
                else if (pick < 0.90f)
                {
                    L("ru_arch", 0f, 0f, 0f, 1.05f);
                    L("ru_columns", 0.8f, 5.6f, 0f);
                    L("ru_stairs", -5.0f, 1.8f, 0.2f);
                    L("ru_blocks_a", 3.8f, 1.8f, 0.7f);
                }
                else
                {
                    L("ru_well", 0f, 0f, 0f, 1.1f);
                    L("ru_wall_low", -4.0f, -1.2f, 0.3f);
                    L("ru_blocks_a", 2.8f, 2.2f, 0.7f);
                }
                // the green come back: a tree through it, ivy on the ground, ferns or grass against its walls
                uint q = Mix(h, 9);
                Lay(forest > 0.5f ? "n_tree_old" : R(q, 1) < 0.5f ? "n_tree_flame" : "n_tree_square", X(-6.4f, 4.4f), Z(-6.4f, 4.4f), R(q, 2) * 6.28f, 0.8f, 0.1f, 0.01f, hard: true, maxSlope: 0.4f);
                Some(q, 1, 9, x, z, rot, 4.4f, 3.4f, 0.6f, 1.2f, forest > 0.5f ? Ferns : Grass);
                Some(q, 2, 4, x, z, rot, 3.6f, 3.0f, 0.8f, 1.4f, Ivy, 1f, 0f);
                Some(q, 3, 3, x, z, rot, 4.6f, 3.6f, 0.7f, 1.2f, Shrubs, 0.15f);
                Some(q, 4, 3, x, z, rot, 3.4f, 2.8f, 0.7f, 1.2f, forest > 0.5f ? Moss : Flowers, 0.9f, 0f);
            }

            /// <summary>A camp left behind: its shelter, its cold hearth, what was not worth carrying.</summary>
            private void OldCamp(uint h, double x, double z, float rot, bool woods)
            {
                var (sn, cs) = MathF.SinCos(rot);
                double X(float u, float v) => x + cs * u - sn * v;
                double Z(float u, float v) => z + sn * u + cs * v;
                // (the pieces' front is their -z: the shelter's open side to the fire)
                Lay("g_campfire", x, z, rot, 1f, 0.6f, 0.02f, hard: true);
                Lay(R(h, 90) < 0.6f ? "g_leanto" : "g_tent", X(0.2f, 3.6f), Z(0.2f, 3.6f), rot + 0.12f, 1f, 0f, 0.02f, hard: true, maxSlope: 0.3f);
                Lay("s_bench_log", X(-2.3f, -0.3f), Z(-2.3f, -0.3f), rot - 1.45f, 1f, 0.5f, 0.03f, hard: true);
                Lay("s_crate_small", X(2.2f, 2.4f), Z(2.2f, 2.4f), rot + 0.5f, 1f, 0.7f, 0.04f, hard: true);
                if (R(h, 91) < 0.7f) Lay("s_barrel_dark", X(2.9f, 1.5f), Z(2.9f, 1.5f), rot, 1f, 0.6f, 0.05f, hard: true);
                if (R(h, 92) < 0.6f) Lay("s_woodpile", X(-3.2f, 2.8f), Z(-3.2f, 2.8f), rot + 0.4f, 0.7f, 0.5f, 0.03f, hard: true);
                if (R(h, 93) < 0.5f) Lay("g_toolrack", X(4.4f, 3.8f), Z(4.4f, 3.8f), rot - 0.5f, 1f, 0.2f, 0.02f, hard: true);
                if (R(h, 94) < 0.5f) Lay("g_pit", X(-5.6f, -4.0f), Z(-5.6f, -4.0f), rot, 1.1f, 0.9f, 0f, hard: true);
                Some(h, 1, 5, x, z, rot, 5f, 4f, 0.6f, 1.1f, woods ? Ferns : Grass);
            }

            /// <summary>What a storm threw up long ago: a bow standing out of the ground, ribs, a boat stove in.</summary>
            private void OldWreck(uint h, double x, double z, float rot)
            {
                var (sn, cs) = MathF.SinCos(rot);
                double X(float u, float v) => x + cs * u - sn * v;
                double Z(float u, float v) => z + sn * u + cs * v;
                Lay("w_bow", X(1.5f, 0f), Z(1.5f, 0f), rot, 0.95f, 0.1f, 0.02f, hard: true, room: 0.7f);
                Lay("w_ribs", X(-8.5f, 1.2f), Z(-8.5f, 1.2f), rot + 0.15f, 0.9f, 0.3f, 0.06f, hard: true, room: 0.6f);
                if (R(h, 90) < 0.6f) Lay("w_boat", X(-1.5f, -6.5f), Z(-1.5f, -6.5f), rot + 1.2f, 1f, 0.8f, 0.05f, hard: true);
                Lay("w_rudder", X(4.5f, 5f), Z(4.5f, 5f), rot + 2.1f, 1f, 0.8f, 0.05f, hard: true);
                Some(h, 1, 5, x, z, rot, 5f, 3.4f, 0.5f, 1.0f, Drift, 1f, 0.06f, hard: true);
                Some(h, 2, 6, x, z, rot, 5f, 4f, 0.7f, 1.1f, GrassB, 0.6f, 0.05f);
            }

            /// <summary>Guns that watched a landing, their low wall falling.</summary>
            private void Battery(uint h, double x, double z, float rot)
            {
                // turned to the sea: down to the lowest ground round
                float a = rot, low = float.MaxValue;
                for (int i = 0; i < 12; i++) { var (s1, c1) = MathF.SinCos(i * MathF.Tau / 12f); float y = At(_h, x + 26 * c1, z + 26 * s1); if (y < low) { low = y; a = i * MathF.Tau / 12f; } }
                var (sn, cs) = MathF.SinCos(a);
                double X(float u, float v) => x + cs * u - sn * v;
                double Z(float u, float v) => z + sn * u + cs * v;
                // (u to the sea; the pieces' front is their own -z, a quarter turn from their x)
                float face = a + MathF.PI / 2f;
                Lay("ru_wall_low", X(2.6f, -2.9f), Z(2.6f, -2.9f), face, 1f, 0f, 0.08f, hard: true, room: 0.5f);
                Lay("ru_wall_low", X(2.6f, 2.9f), Z(2.6f, 2.9f), face, 1f, 0f, 0.08f, hard: true, room: 0.5f);
                Lay("ru_gun", X(0.2f, -2.4f), Z(0.2f, -2.4f), face + 0.1f, 1.15f, 0.3f, 0.02f, hard: true, room: 0.6f);
                Lay(R(h, 90) < 0.5f ? "ru_gun" : "h_guns", X(0.0f, 2.2f), Z(0.0f, 2.2f), face - 0.35f, 1.1f, 0.5f, 0.03f, hard: true, room: 0.6f);
                Lay("ru_blocks_a", X(3.8f, 0.4f), Z(3.8f, 0.4f), a, 1f, 0.6f, 0.05f, hard: true, room: 0.5f);
                Lay("ru_blocks_b", X(-2.8f, 0.6f), Z(-2.8f, 0.6f), a + 1f, 0.9f, 0.6f, 0.05f, hard: true, room: 0.5f);
                Some(h, 1, 6, x, z, a, 3.6f, 4f, 0.7f, 1.1f, Grass);
                Some(h, 2, 3, x, z, a, 3.4f, 4f, 0.7f, 1.1f, Shrubs, 0.15f);
            }
        }

        /// <summary>What casts a shadow: the rocks, the wood, the ruins, what is taller than a man's waist.</summary>
        public static bool Casts(in KitInst it)
        {
            var p = TownKit.PackItem(it.Piece);
            float top = p.Box.End.Y * it.Xf.Basis.Y.Length();
            return p.Has("tree") || (p.Has("plant") ? top > 1.5f : top > 0.45f);
        }

        /// <summary>What is worth seeing from afar: the trees and the landmarks.</summary>
        public static bool IsFar(MegaPack.Item it, float s) => (it.Has("tree") || it.Has("landmark")) && Math.Max(it.Box.Size.Y, 0.6f * Math.Max(it.Box.Size.X, it.Box.Size.Z)) * s > 3f;

        // ------------------------------------------------------------------ draws

        private static float Smooth(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }

        private static uint Hash(long x, long z, uint seed)
        {
            unchecked
            {
                ulong h = (ulong)x * 0x9E3779B97F4A7C15UL ^ (ulong)z * 0xC2B2AE3D27D4EB4FUL ^ seed * 0x165667B19E3779F9UL;
                h ^= h >> 31; h *= 0xBF58476D1CE4E5B9UL; h ^= h >> 29;
                return (uint)(h >> 16);
            }
        }

        private static uint Mix(uint h, int k)
        {
            unchecked
            {
                h ^= (uint)k * 0x9E3779B1u;
                h ^= h >> 15; h *= 0x2C1B3C6Du; h ^= h >> 12; h *= 0x297A2D39u; h ^= h >> 15;
                return h;
            }
        }

        private static float R(uint h, uint k)
        {
            unchecked
            {
                uint v = h ^ (k * 0x9E3779B9u);
                v ^= v >> 16; v *= 0x7feb352du; v ^= v >> 15; v *= 0x846ca68bu; v ^= v >> 16;
                return (v & 0xFFFFFF) / 16777216f;
            }
        }

        /// <summary>A standard normal number, at most 2.2 from 0 (nothing strays).</summary>
        private static float Gauss(uint h, uint k)
        {
            float u1 = Math.Max(R(h, k), 1e-7f), u2 = R(h, k + 101u);
            return Math.Clamp(MathF.Sqrt(-2f * MathF.Log(u1)) * MathF.Cos(MathF.Tau * u2), -2.2f, 2.2f);
        }
    }
}
