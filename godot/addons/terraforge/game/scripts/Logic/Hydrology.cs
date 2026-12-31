using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;

namespace TerraForge.Logic
{
    /// <summary>One river from its source (or a tributary junction) down to the sea, a lake or a junction.</summary>
    public sealed class RiverLine
    {
        public double[] X, Z;     // world meters (Unity orientation)
        public float[] W;         // water surface height
        public float[] Width;     // meters
        public float[] Slope;     // drop per meter, downstream
        public float[] Foam;      // 0..1: rapids, plunge pools
        public float[] Along;     // cumulative distance (m)
        public float[] Braid;     // 0..1: braided reach (wide gravel bed, several threads)
        public float[] Curv;      // signed curvature (1/m, > 0 = turning left)
        public bool Still;        // old arm (oxbow lake): no current
        public float JoinWidth;   // tributary: width of the river it joins (its end fades under it)
        internal RiverLine JoinTo; // tributary: the river it joins and the point there (generation only)
        internal int JoinK;
        internal int JoinCell = -1; // tributary: grid cell of the junction (generation only)
        internal RiverForm.Form Form;   // its pools and riffles, worked out at their first use (RiverForm)
        public float SeaFade;     // mesh only: fade length into the sea
        public bool ToSea;
        // Waterfalls (null on rivers without any): the level the terrain is carved to (the pool under a
        // falling curtain, the floor of the gorge below a fall), the level before the falls were cut (the
        // valley around a gorge keeps its shape), and the fall each point belongs to (-1: none).
        public float[] Bed, Orig;
        public short[] FallId;
        public int Count => X.Length;
    }

    /// <summary>Delta lobe: fan of sediment pushed into the sea at a river mouth.</summary>
    public struct DeltaLobe
    {
        public double Cx, Cz, Tx, Tz;   // centre, seaward axis
        public float Ra, Rc;            // radii along / across the axis
    }

    public struct MistPoint
    {
        public double X, Z;
        public float Y, Size;
    }

    /// <summary>
    /// A waterfall: the river leaves the lip of a rock head wall, falls freely into a round plunge pool,
    /// then runs in the gorge the fall has cut while retreating upstream.
    /// </summary>
    public struct Waterfall
    {
        public double LipX, LipZ;     // centre of the lip
        public double Tx, Tz;         // unit flow direction at the lip
        public double FootX, FootZ;   // where the curtain lands
        public double PoolX, PoolZ;   // plunge pool centre
        public float Top, Bottom;     // water level at the lip / pool level
        public float Width;           // river width at the lip (m)
        public float PoolR;           // plunge pool radius (m)
        public float Reach;           // horizontal distance from the lip to the foot (m)
        public byte Kind;             // FallKind: single fall, hanging tributary, step of a cascade run
        public readonly float Height => Top - Bottom;
        /// <summary>A waterfall people name: a single fall or a hanging tributary, not one step of a cascade run.</summary>
        public readonly bool IsLandmark => Kind != FallKind.CascadeStep;
    }

    public static class FallKind
    {
        public const byte Single = 0, Confluence = 1, CascadeStep = 2;
    }

    /// <summary>
    /// Rivers, lakes, erosion and glaciers of one island, computed once on a regular grid covering it
    /// (see <see cref="Compute"/>) and then queried by the terrain function at any resolution:
    ///  * a smooth height correction (valleys carved by fluvial erosion, U-shaped glacial valleys);
    ///  * a glacier mask;
    ///  * lake surfaces (level per lake);
    ///  * river centre lines (smoothed polylines with water level, width, slope) that carve the river
    ///    beds at full resolution and drive the river meshes and the waterfalls.
    /// Algorithms: Priority-Flood + epsilon (Barnes et al. 2014) for drainage and lakes, implicit
    /// stream-power erosion (Braun &amp; Willett 2013), glacier mass balance around the snowline (ELA) with
    /// ice flux accumulated down the drainage tree.
    /// </summary>
    public sealed class IslandHydrology
    {
        public int ConfluenceFalls;   // falls where a hanging tributary leaps into its river (generation stats)
        public int Cascades;          // small falls in runs down the steepest reaches (generation stats)
        public int Gx, Gz;
        public int Epoch;             // the world it was worked out for (TerrainSampler.Epoch; see HydrologySystem.IsStale)
        public bool HasFeatures;
        public int N;
        public double X0, Z0, Cell;          // cell (i, j) centre = (X0 + (i + 0.5) Cell, Z0 + (j + 0.5) Cell)
        public float[] Delta;                // final - original height (m)
        public byte[] Ice;                   // glacier amount 0..255
        public ushort[] Lake;                // 0 = none, else lake index + 1
        public float[] LakeLevels;
        public float[] Height;               // final grid heights (lake meshes, lake shores)
        public float[] Rain;                 // trial "pluie": rain factor of each cell (island mean 1; null otherwise, and when read from the cache)
        public byte[] LakeNear;              // 255 on and next to lakes, fading over 2 cells
        public readonly List<RiverLine> Rivers = new();
        public readonly List<MistPoint> Mists = new();          // spray puffs (visual only)
        public readonly List<Waterfall> Falls = new();
        public (double x, double z)[] SeaMouths;   // river mouths (built on demand: coasts keep beaches there)
        public readonly List<DeltaLobe> Lobes = new();
        public float SnowLine;
        public float MaxHeight;
        public string Stats = "";
        public string FitStats = "";

        public double MinX => X0;
        public double MinZ => Z0;
        public double MaxX => X0 + N * Cell;
        public double MaxZ => Z0 + N * Cell;

        // River segments + spatial buckets for the bed carving.
        internal struct Seg
        {
            public double Ax, Az, Bx, Bz;
            public float Wa, Wb, Ha, Hb;   // bed water level and half width at both ends
            public float Oa, Ob;           // level before a fall cut its gorge (= Wa, Wb elsewhere)
            public short F;                // waterfall whose curtain / gorge this is (-1: none)
            public float Sl;               // water surface slope
            public float Ka, Kb;           // curvature (point bars / cut banks)
            public float Ba, Bb;           // braiding
            public float Aa, Ab;           // distance along the river
            public int R, K;               // river and point index of A
            // How near its line a point must be to be moved by it, worked out once (Reach): a terrain node asks fifty segments
            // about each of its points, four of which move it.
            public double Mx, Mz;          // its middle
            public float Keep;             // beyond this from the middle, RiverKeep has nothing to say
            public float Self;             // half its length and its bed's: further than this and a radius, RiverDip neither
            public float O, Top;           // the lower and the higher of its two levels
            public float A, C, Lo, Hi, LoT, HiT;   // SampleRivers' widths: its bed, its bars, the valley's least and widest

            /// <summary>Upper bounds, from the segment's middle, of the distances SampleRivers and RiverKeep work out exactly: the widest
            /// beds (RiverForm's), a metre to spare.</summary>
            public void Reach()
            {
                Mx = (Ax + Bx) * 0.5; Mz = (Az + Bz) * 0.5;
                float half = (float)(Math.Sqrt((Bx - Ax) * (Bx - Ax) + (Bz - Az) * (Bz - Az)) * 0.5) + 0.05f;
                float h = Math.Max(Ha, Hb);
                Keep = Math.Max(h * 4f + 30f, h * 2.5f + 80f) + half;
                Self = h + half;
                float hr = Math.Max(h, MinBedHalf) * 1.4f, a = hr * 1.3f, flood = hr * 3f, floodT = flood * (1f - SmoothStep(0.015f, 0.1f, Sl)) + 0.05f;
                O = Math.Min(Wa, Wb); Top = Math.Max(Wa, Wb);
                A = a + 1f + half;
                C = hr * 3.1f + 5f + half;
                Lo = a + 4f + flood; Hi = a + 220f + flood;
                LoT = a + 4f + floodT; HiT = a + 220f + floodT;
            }

            /// <summary>May the segment (not a gorge's) move this point, the ground there at h0? False only where SampleRivers would leave
            /// it alone: past its quick reject's bound (span), or, unless upstream of the segment (the level there is the river's own,
            /// higher), past the walls of the valley (dh: the height to recover, its water at most 1.7 m under the levels, RiverForm).</summary>
            public readonly bool Reaches(double x, double z, float h0)
            {
                double fx = x - Mx, fz = z - Mz, far2 = fx * fx + fz * fz;
                float span = h0 > O ? Math.Min(Math.Max((h0 - O) * 1.8f, Lo), Hi) : Hi;
                double r = Math.Max(A + span, C) + 0.05f;
                if (far2 > r * r) return false;
                if ((x - Ax) * (Bx - Ax) + (z - Az) * (Bz - Az) < 0.0) return true;
                float dh = Math.Max(h0 - O + 1.7f, Top - h0);
                r = Math.Max(A + Math.Min(Math.Max(dh * 1.8f, LoT), HiT), C) + 0.05f;
                return far2 <= r * r;
            }
        }
        private Seg[] _segs = Array.Empty<Seg>();
        private float[][] _rivAlong = Array.Empty<float[]>(), _rivLevel = Array.Empty<float[]>();
        private Waterfall[] _falls = Array.Empty<Waterfall>();
        private const float GorgeWall = 3.2f;   // rise per metre of the gorge walls (~72 deg: light gets in)
        private const float MinBedHalf = 1.6f;  // half width of the narrowest bed cut into the terrain

        /// <summary>
        /// The Blendworks trial's river banks (v124, the player: « et pour le creusage et la forme des berges du coup ? »;
        /// its bank_form.py, docs/research/bank-form.md): the bend intensity from the radius in channel widths (1 at two,
        /// 0 from ten: Hickin and Nanson 1984), banks 1.22 times the depth above the water (a river fills 0.45 of its
        /// bankfull depth: Leopold and Maddock 1953), the outer bank's face from 1:2 up to 85 degrees with the bend, the
        /// pool deepened by up to half the depth and the thalweg shifted toward the outer bank by up to 0.3 of the half
        /// width, the point bar rising from the water at 8 degrees on a gentle bend to 3 on a sharp one over one channel
        /// width, then at 17 degrees (Bridge 2003), classed gravel. Only where the ground is shaped at sampling time: the
        /// rivers computed (and cached) are the same; the terrain nodes cache it apart (GenExperiments.CacheKey).
        /// WorldManager.SetBlendworksTrial sets it and builds the world again; TD_BW=1 from the start.
        /// </summary>
        // The rivers of the Blendworks work (v124: its banks, the form along the course, clear water, banks of varying
        // height): on since v127, the player's « blendworks "on" qui n'est plus en test » ; TD_BW=0 the old rivers (the probes).
        public static volatile bool TrialRivers = System.Environment.GetEnvironmentVariable("TD_BW") != "0";

        /// <summary>The probes (PROBE_XSEC): every segment's say in the ground at one point, written here when set.</summary>
        public static double DbgX = double.NaN, DbgZ = double.NaN;
        public static System.Text.StringBuilder DbgOut;

        /// <summary>Blendworks' bend intensity (bank_form.bend_intensity): 1 for a radius of two channel widths or less, 0
        /// from ten, linear between; the curvature in 1/m, the channel's half width in m.</summary>
        private static float BendIntensity(float kap, float half) =>
            Math.Clamp((10f - 1f / Math.Max(Math.Abs(kap) * 2f * half, 1e-4f)) / 8f, 0f, 1f);
        private const float PoolWall = 5f;      // plunge pool walls (~79 deg): an amphitheatre under the fall
        private int[] _bStart, _bItems;
        private int _bn;
        private double _bSize;

        // ================================================================== queries (thread-safe)

        /// <summary>
        /// Final grid height at a world point, Catmull-Rom bicubic: smooth (bilinear facets on 65 m cells cut
        /// steep slopes into slabs with straight creases). False outside the grid.
        /// </summary>
        public bool GridHeight(double x, double z, out float g)
        {
            g = 0f;
            if (!HasFeatures || Height == null) return false;
            double fx = (x - X0) / Cell - 0.5, fz = (z - Z0) / Cell - 0.5;
            if (fx < 0 || fz < 0 || fx >= N - 1 || fz >= N - 1) return false;
            int i = (int)fx, j = (int)fz;
            float tx = (float)(fx - i), tz = (float)(fz - j);
            float Row(int jj)
            {
                int r = Math.Clamp(jj, 0, N - 1) * N;
                float p0 = Height[r + Math.Max(i - 1, 0)], p1 = Height[r + i], p2 = Height[r + i + 1], p3 = Height[r + Math.Min(i + 2, N - 1)];
                return CatmullRom(p0, p1, p2, p3, tx);
            }
            g = CatmullRom(Row(j - 1), Row(j), Row(j + 1), Row(j + 2), tz);
            return true;
        }

        private static float CatmullRom(float p0, float p1, float p2, float p3, float t)
            => p1 + 0.5f * t * (p2 - p0 + t * (2f * p0 - 5f * p1 + 4f * p2 - p3 + t * (3f * (p1 - p2) + p3 - p0)));

        /// <summary>
        /// Gradient (m/m, Unity x / z) of the bicubic grid surface (<see cref="GridHeight"/>): continuous across cell
        /// edges. The bilinear one (<see cref="GridSlope"/>) jumps at every edge: anything scaled by it on a smooth
        /// surface (ravine depth, cliff height) made steps along straight lines 65 m apart. False outside.
        /// </summary>
        public bool GridGradient(double x, double z, out float gx, out float gz)
        {
            gx = gz = 0f;
            if (!HasFeatures || Height == null) return false;
            double fx = (x - X0) / Cell - 0.5, fz = (z - Z0) / Cell - 0.5;
            if (fx < 1 || fz < 1 || fx >= N - 2 || fz >= N - 2) return false;
            int i = (int)fx, j = (int)fz;
            float tx = (float)(fx - i), tz = (float)(fz - j);
            Span<float> rv = stackalloc float[4];
            Span<float> rd = stackalloc float[4];
            for (int q = 0; q < 4; q++)
            {
                int r = (j - 1 + q) * N;
                float p0 = Height[r + i - 1], p1 = Height[r + i], p2 = Height[r + i + 1], p3 = Height[r + i + 2];
                rv[q] = CatmullRom(p0, p1, p2, p3, tx);
                rd[q] = CatmullRomD(p0, p1, p2, p3, tx);
            }
            gx = CatmullRom(rd[0], rd[1], rd[2], rd[3], tz) / (float)Cell;
            gz = CatmullRomD(rv[0], rv[1], rv[2], rv[3], tz) / (float)Cell;
            return true;
        }

        /// <summary>Smooth minimum (polynomial, blend width k): rounded rims instead of sharp edges.</summary>
        private static float SmoothMin(float a, float b, float k)
        {
            float hh = Math.Max(k - Math.Abs(a - b), 0f) / k;
            return Math.Min(a, b) - hh * hh * k * 0.25f;
        }

        /// <summary>1 inside the grid, fading to 0 over the 6 cells along its edge (where its gradient ends).</summary>
        public float GridEdgeFade(double x, double z)
        {
            double fx = (x - X0) / Cell - 0.5, fz = (z - Z0) / Cell - 0.5;
            double e = Math.Min(Math.Min(fx, fz), Math.Min(N - 2 - fx, N - 2 - fz));
            return SmoothStep(2f, 8f, (float)e);
        }

        /// <summary>Monotone cubic (Hermite, Fritsch-Butland slopes): C1, never beyond its neighbours' range.</summary>
        private static float MonoCubic(float p0, float p1, float p2, float p3, float t)
        {
            float d0 = p1 - p0, d1 = p2 - p1, d2 = p3 - p2;
            float m1 = d0 * d1 <= 0f ? 0f : 2f * d0 * d1 / (d0 + d1);
            float m2 = d1 * d2 <= 0f ? 0f : 2f * d1 * d2 / (d1 + d2);
            float t2 = t * t, t3 = t2 * t;
            return (2f * t3 - 3f * t2 + 1f) * p1 + (t3 - 2f * t2 + t) * m1 + (3f * t2 - 2f * t3) * p2 + (t3 - t2) * m2;
        }

        /// <summary>Grid array at cell (i, j) + (tx, tz), monotone bicubic.</summary>
        private float MonoGrid(float[] a, int i, int j, float tx, float tz)
        {
            int i0 = Math.Max(i - 1, 0), i2 = Math.Min(i + 1, N - 1), i3 = Math.Min(i + 2, N - 1);
            float Row(int jj)
            {
                int r = Math.Clamp(jj, 0, N - 1) * N;
                return MonoCubic(a[r + i0], a[r + i], a[r + i2], a[r + i3], tx);
            }
            return MonoCubic(Row(j - 1), Row(j), Row(j + 1), Row(j + 2), tz);
        }

        private static float CatmullRomD(float p0, float p1, float p2, float p3, float t)
            => 0.5f * (p2 - p0) + t * (2f * p0 - 5f * p1 + 4f * p2 - p3) + 1.5f * t * t * (3f * (p1 - p2) + p3 - p0);

        /// <summary>Gradient (m/m, Unity x / z) of the final grid heights at a world point. False outside.</summary>
        public bool GridSlope(double x, double z, out float gx, out float gz)
        {
            gx = gz = 0f;
            if (!HasFeatures || Height == null) return false;
            double fx = (x - X0) / Cell - 0.5, fz = (z - Z0) / Cell - 0.5;
            if (fx < 1 || fz < 1 || fx >= N - 2 || fz >= N - 2) return false;
            int i = (int)fx, j = (int)fz;
            float tx = (float)(fx - i), tz = (float)(fz - j);
            int c = j * N + i;
            float h00 = Height[c], h10 = Height[c + 1], h01 = Height[c + N], h11 = Height[c + N + 1];
            gx = ((h10 - h00) * (1f - tz) + (h11 - h01) * tz) / (float)Cell;
            gz = ((h01 - h00) * (1f - tx) + (h11 - h10) * tx) / (float)Cell;
            return true;
        }

        /// <summary>Grid values at a world point. False outside the grid.</summary>
        public bool SampleGrid(double x, double z, out float delta, out float ice, out float lakeMask, out float lakeLevel)
            => SampleGrid(x, z, out delta, out ice, out lakeMask, out lakeLevel, out _, out _);

        /// <summary>Also returns the lake-shore weight and the grid height (lakes are defined on it).</summary>
        public bool SampleGrid(double x, double z, out float delta, out float ice, out float lakeMask, out float lakeLevel,
            out float lakeNear, out float gridH)
        {
            delta = 0f; ice = 0f; lakeMask = 0f; lakeLevel = float.NegativeInfinity; lakeNear = 0f; gridH = 0f;
            if (!HasFeatures) return false;
            double fx = (x - X0) / Cell - 0.5, fz = (z - Z0) / Cell - 0.5;
            if (fx < 0 || fz < 0 || fx >= N - 1 || fz >= N - 1) return false;
            int i = (int)fx, j = (int)fz;
            float tx = (float)(fx - i), tz = (float)(fz - j);
            int c = j * N + i;
            float w00 = (1 - tx) * (1 - tz), w10 = tx * (1 - tz), w01 = (1 - tx) * tz, w11 = tx * tz;
            // Smooth (C1) and without overshoot: bilinear drew a crease along every cell edge (a checkerboard of
            // 65 m squares in the light, worst around lakes where filled hollows change the most from cell to cell);
            // Catmull-Rom would raise small levees beside every eroded valley.
            delta = MonoGrid(Delta, i, j, tx, tz);
            int edge = Math.Min(Math.Min(i, j), Math.Min(N - 2 - i, N - 2 - j));
            if (edge < 6) delta *= edge / 6f;
            ice = (Ice[c] * w00 + Ice[c + 1] * w10 + Ice[c + N] * w01 + Ice[c + N + 1] * w11) / 255f;
            if (LakeNear != null)
            {
                lakeNear = (LakeNear[c] * w00 + LakeNear[c + 1] * w10 + LakeNear[c + N] * w01 + LakeNear[c + N + 1] * w11) / 255f;
                // smooth: bilinear facets drew the grid's squares on the shores
                if (lakeNear > 0f) gridH = MonoGrid(Height, i, j, tx, tz);
            }
            if (Lake[c] != 0) { lakeMask += w00; lakeLevel = LakeLevels[Lake[c] - 1]; }
            if (Lake[c + 1] != 0) { lakeMask += w10; lakeLevel = LakeLevels[Lake[c + 1] - 1]; }
            if (Lake[c + N] != 0) { lakeMask += w01; lakeLevel = LakeLevels[Lake[c + N] - 1]; }
            if (Lake[c + N + 1] != 0) { lakeMask += w11; lakeLevel = LakeLevels[Lake[c + N + 1] - 1]; }
            return true;
        }

        /// <summary>
        /// River beds: lowers the terrain into a channel under the water line (never raises it: the water levels
        /// are fitted below the banks, see FitLevelsToBanks), and reports bank wetness and the water level.
        /// </summary>
        public void SampleRivers(double x, double z, ref float h, out float wet, out float waterLevel)
            => SampleRivers(x, z, ref h, out wet, out waterLevel, out _);

        /// <summary>
        /// River beds (see above) with their natural forms: point bars (gravel/sand beaches inside
        /// bends) and steep cut banks outside, braided gravel beds with several threads on medium
        /// slopes, oxbow lakes. <paramref name="bar"/> = exposed gravel / sand (0..1).
        /// </summary>
        public void SampleRivers(double x, double z, ref float h, out float wet, out float waterLevel, out float bar)
            => SampleRivers(x, z, ref h, out wet, out waterLevel, out bar, out _, out _);

        /// <summary>Also the distance to the nearest river centre line in reach and its half width (+inf / 0 if none).</summary>
        public void SampleRivers(double x, double z, ref float h, out float wet, out float waterLevel, out float bar,
            out float riverDist, out float riverHalf)
            => SampleRivers(x, z, ref h, out wet, out waterLevel, out bar, out riverDist, out riverHalf, out _, out _, out _, out _);

        /// <summary>Also the slope of the water over this point (0 = still: oxbow lakes; torrents ~0.1 and more).</summary>
        public void SampleRivers(double x, double z, ref float h, out float wet, out float waterLevel, out float bar, out float waterSlope)
            => SampleRivers(x, z, ref h, out wet, out waterLevel, out bar, out _, out _, out _, out waterSlope, out _, out _);

        /// <summary>
        /// Also, around the gorge below a waterfall, the level under which its walls are rock (the ground as the
        /// valley was before the gorge was cut, less 1.5 m; 0 = no gorge here): a smooth field the terrain shader
        /// cuts the rock band with, per pixel (see terrain_body.gdshaderinc).
        /// </summary>
        public void SampleRiversAndRock(double x, double z, ref float h, out float wet, out float waterLevel, out float bar, out float waterSlope, out float rockLevel)
            => SampleRivers(x, z, ref h, out wet, out waterLevel, out bar, out _, out _, out _, out waterSlope, out rockLevel, out _);

        /// <summary>Also the level of the nearest river's water beside it, out to its banks (-inf beyond: the shader's
        /// band of earth along the waterline is laid out by the height over it).</summary>
        public void SampleRiversAndRock(double x, double z, ref float h, out float wet, out float waterLevel, out float bar, out float waterSlope, out float rockLevel, out float bankLevel)
            => SampleRivers(x, z, ref h, out wet, out waterLevel, out bar, out _, out _, out _, out waterSlope, out rockLevel, out bankLevel);

        /// <summary>Debug: which segment set the bed / bank height at a point (river index, point, levels).</summary>
        public string ExplainRivers(double x, double z, float h0)
        {
            float h = h0;
            SampleRivers(x, z, ref h, out _, out _, out _, out _, out _, out int bs, out _, out _, out _);
            if (bs < 0) return $"untouched ({h0:0.0})";
            ref var s = ref _segs[bs];
            int ri = -1, rk = -1;
            for (int r = 0; r < Rivers.Count && ri < 0; r++)
                for (int k = 0; k < Rivers[r].Count - 1; k++)
                    if (Rivers[r].X[k] == s.Ax && Rivers[r].Z[k] == s.Az) { ri = r; rk = k; break; }
            double vx = s.Bx - s.Ax, vz = s.Bz - s.Az, len2 = vx * vx + vz * vz;
            double tRaw = len2 > 1e-9 ? ((x - s.Ax) * vx + (z - s.Az) * vz) / len2 : 0, t = Math.Clamp(tRaw, 0, 1);
            double dx = x - (s.Ax + vx * t), dz = z - (s.Az + vz * t);
            return $"h0 {h0:0.0} -> {h:0.0} by river {ri} pt {rk} (tRaw {tRaw:0.00}, d {Math.Sqrt(dx * dx + dz * dz):0.0} m, half {s.Ha:0.0}, W {s.Wa:0.0}->{s.Wb:0.0}, O {s.Oa:0.0}, F {s.F}, slope {s.Sl:0.000})";
        }

        /// <summary>The ground at a point shaped by every river's bed and valley but one's (<paramref name="skipR"/>), and the
        /// level of another river's water over it (-inf: none). Hydrology.FitLevelsToValleys and the falls' pools, v148.</summary>
        internal float GroundWithout(double x, double z, float h0, int skipR, out float otherWater)
        {
            float h = h0;
            SampleRivers(x, z, ref h, out _, out otherWater, out _, out _, out _, out _, out _, out _, out _, skipR);
            return h;
        }

        /// <summary>Does another river than <paramref name="skipR"/> run by this point, higher than its side (42 degrees up from the
        /// water there, <paramref name="half"/> wide at <paramref name="level"/>) can hold?</summary>
        internal bool RiverAbove(double x, double z, int skipR, float level, float half)
        {
            if (_bStart == null) return false;
            int bx = (int)((x - X0) / _bSize), bz = (int)((z - Z0) / _bSize);
            if (bx < 0 || bz < 0 || bx >= _bn || bz >= _bn) return false;
            int b = bz * _bn + bx;
            for (int k = _bStart[b]; k < _bStart[b + 1]; k++)
            {
                ref var s = ref _segs[_bItems[k]];
                float up = s.Top - level - 2f;
                if (s.R == skipR || up <= 0f) continue;
                double fx = x - s.Mx, fz = z - s.Mz, far = s.Self * 1.35f + half + 3f + up / 0.9f;
                if (fx * fx + fz * fz > far * far) continue;
                double vx = s.Bx - s.Ax, vz = s.Bz - s.Az;
                double len2 = vx * vx + vz * vz;
                double t = len2 > 1e-9 ? Math.Clamp(((x - s.Ax) * vx + (z - s.Az) * vz) / len2, 0, 1) : 0;
                double dx = x - (s.Ax + vx * t), dz = z - (s.Az + vz * t);
                float d = (float)Math.Sqrt(dx * dx + dz * dz), hs = s.Ha + (s.Hb - s.Ha) * (float)t, W = s.Wa + (s.Wb - s.Wa) * (float)t;
                if (W - level - 2f > 0.9f * Math.Max(0f, d - half - hs - 3f)) return true;
            }
            return false;
        }

        private void SampleRivers(double x, double z, ref float h, out float wet, out float waterLevel, out float bar,
            out float riverDist, out float riverHalf, out int bestSeg, out float waterSlope, out float rockLevel, out float bankLevel,
            int skipR = -1)
        {
            rockLevel = 0f;
            bankLevel = float.NegativeInfinity;
            bestSeg = -1;
            waterSlope = 0f;
            riverDist = float.PositiveInfinity;
            riverHalf = 0f;
            wet = 0f;
            bar = 0f;
            float barBest = 0f;
            waterLevel = float.NegativeInfinity;
            if (_bStart == null) return;
            int bx = (int)((x - X0) / _bSize), bz = (int)((z - Z0) / _bSize);
            if (bx < 0 || bz < 0 || bx >= _bn || bz >= _bn) return;
            int b = bz * _bn + bx;
            int s0 = _bStart[b], s1 = _bStart[b + 1];
            if (s0 == s1) return;
            float h0 = h, best = float.PositiveInfinity, bestDist = float.PositiveInfinity;
            float uBest = float.PositiveInfinity;   // the valley as it was before any gorge was cut (rock level)
            bool gorgeNear = false;
            float nearD = float.PositiveInfinity, nT = 0f, nTRaw = 0f, nHalf = 0f, nHalfRaw = 0f, nW = 0f, nSide = 0f, nDepth = 0f, nReach = 0f, nPb = 0f, nB = 0f, nWB = 0f;
            bool nGorge = false;
            float holdMax = float.NegativeInfinity; int holdR = -1;   // (the banks' hold: the highest water whose bank this is)
            int nI = -1; bool nInner = false;
            Span<int> met = stackalloc int[10];   // waterfalls met (their plunge pools are cut after the beds): a run of
            int nMet = 0;                         // cascades puts many in reach (two were kept: pools went missing)
            int waterR = -1;        // river whose water lies over this point
            float wob = -1f;        // bank wobble noise (same for every segment at this point)
            for (int k = s0; k < s1; k++)
            {
                ref var s = ref _segs[_bItems[k]];
                if (s.R == skipR) continue;
                bool gorge = s.F >= 0;
                if (gorge && nMet < met.Length)
                {
                    bool known = false;
                    for (int q = 0; q < nMet; q++) if (met[q] == s.F) { known = true; break; }
                    if (!known) met[nMet++] = s.F;
                }
                // (left alone below for certain: known before anything is worked out)
                if (!gorge && !s.Reaches(x, z, h0)) continue;
                double vx = s.Bx - s.Ax, vz = s.Bz - s.Az;
                double len2 = vx * vx + vz * vz;
                double tRaw = len2 > 1e-9 ? ((x - s.Ax) * vx + (z - s.Az) * vz) / len2 : 0;
                double t = Math.Clamp(tRaw, 0, 1);
                double dx = x - (s.Ax + vx * t), dz = z - (s.Az + vz * t);
                float d = (float)Math.Sqrt(dx * dx + dz * dz);
                // Quick reject (before the upstream level, the noise...): an upper bound of maxD below. Ground above
                // the segment's water: the walls blend back within x1.8 the height to recover (the upstream level
                // only raises W, which shrinks that height); ground below it: the widest wall.
                {
                    float hrM = Math.Max(Math.Max(s.Ha, s.Hb), MinBedHalf) * (TrialRivers ? 1.4f : 1f), fl = gorge ? 0f : hrM * 3f;   // (RiverForm: riffles up to 1.35 x wider)
                    float wMin = Math.Min(s.Wa, s.Wb), oMin = gorge ? Math.Min(s.Oa, s.Ob) : wMin;
                    float spanB = h0 > oMin ? Math.Min(Math.Max((h0 - oMin) * 1.8f, hrM * 1.3f + 4f + fl), hrM * 1.3f + 220f + fl)
                                            : hrM * 1.3f + 220f + fl;
                    float bound = Math.Max(hrM * 1.3f + spanB, hrM * (TrialRivers ? 3.1f : 2.1f) + 4f) + 1f;
                    if (gorge)
                    {
                        // gorge: its floor (+ jagged outcrops) then walls at least ~56 degrees up to the ground
                        float cutB = Math.Max(s.Oa, s.Ob) - wMin;
                        float wfB = Math.Max(hrM * 1.25f + 1.5f, hrM + cutB * 0.12f) * 1.15f + 2f + 0.1f * cutB
                                  + (GenExperiments.Gorges ? 6f + 0.16f * cutB : 0f);   // (gullies and buttresses)
                        bound = Math.Max(bound, wfB + Math.Max(0f, h0 - wMin + 2f) / (GorgeWall * 0.47f) + 12f);
                    }
                    if (d > bound) continue;
                }
                gorgeNear |= gorge;
                // Behind the head wall the curtain and the gorge do not exist (the river above the lip shapes the
                // ground there): the step stays sharp at the river, and fades out on the valley sides.
                float hw = 1f;
                if (gorge)
                {
                    hw = HeadWallWeight(in _falls[s.F], x, z);
                    // (never over the fall's own bed below the lip: the wider amphitheatre could reach a river bending
                    // away below its pool, the water would float over its uncut bed)
                    if (hw < 1f && tRaw > 0.05 && d < Math.Max(s.Ha, s.Hb) * 1.3f + 2f) hw = 1f;
                }
                float half = s.Ha + (s.Hb - s.Ha) * (float)t;
                // Before a reach's start and past its end its bed is no wider than the reach beyond it: where a river widens
                // at once (24 to 47 m below a step), the round end of the wide bed reached 23 m up beside the narrow one, a
                // dry trench of pebbles cut into its bank under the water drawn there (v126, the player's « tranchée »).
                if (!gorge && (tRaw < 0.0 || tRaw > 1.0))
                {
                    var rl = Rivers[s.R];
                    int kb = tRaw < 0.0 ? s.K - 1 : s.K + 2;
                    if (kb >= 0 && kb < rl.Count)
                    {
                        float hb = 0.5f * rl.Width[kb];
                        double past = tRaw < 0.0 ? -tRaw : tRaw - 1.0;
                        if (hb < half) half = hb + (half - hb) * (float)Math.Clamp(1.0 - past * 4.0, 0.0, 1.0);
                    }
                }
                float W = s.Wa + (s.Wb - s.Wa) * (float)t;
                // Upstream of the segment start the river itself runs higher: there the valley is shaped for the
                // level the river has at that distance upstream, not for the start's level (a cone around the
                // start dug under the reach above: on steep torrents its banks fell below its own water).
                // Beyond the source the source's level is kept (a small funnel at the spring). Gorge segments too: a
                // run of falls down a steep reach dug cones ~100 m up into the reach above (no lip was that close).
                float O = gorge ? s.Oa + (s.Ob - s.Oa) * (float)t : W;   // level the valley was shaped for (before a gorge)
                if (tRaw < 0.0)
                {
                    float up = LevelAt(s.R, s.K, s.Aa - (float)(-tRaw * Math.Sqrt(len2)));
                    if (up > W) W = up;
                    if (W > O) O = W;
                }
                if (!gorge) O = W;
                // The river trial: its form along its course (RiverForm: pools and riffles, steps and pools), the water a
                // little lower across a pool, the bed wider over a riffle, deeper in a pool
                float formD = 1f, formAlt = 0f;
                if (TrialRivers && !gorge)
                {
                    RiverForm.At(Rivers[s.R], s.K, (float)t, out float formW, out formD, out float formOff, out _);
                    W += formOff; O = W;
                    half *= formW;
                    formAlt = RiverForm.Alternate(Rivers[s.R], s.K, (float)t);
                }
                float side = (float)(vx * (z - s.Az) - vz * (x - s.Ax));          // > 0: left of the flow
                float kap = s.Ka + (s.Kb - s.Ka) * (float)t;
                float B = s.Ba + (s.Bb - s.Ba) * (float)t;
                // (Blendworks' banks are drawn from streams a few metres wide: in full up to 24 m, ours again by 40 m, the
                // estuaries; a point bar one channel width long at 3 to 8 degrees rose 5 m on a river 100 m wide, its beach
                // grassed over)
                float wB = TrialRivers ? 1f - SmoothStep(12f, 20f, half) : 0f;
                float pb = (Math.Clamp(Math.Abs(kap) * half * 7f, 0f, 1f) * (1f - wB) + (wB > 0f ? BendIntensity(kap, half) * wB : 0f)) * (1f - B);  // bend sharpness
                bool inner = side * kap > 0f;
                float pbValley = pb; bool innerValley = inner;   // (the valley's walls: the river's own bends only)
                if (formAlt != 0f && wB > 0f)
                {
                    // (the river trial's alternate bars, RiverForm.Alternate: in a straight reach each pool against one bank, a
                    // bar across from it, as in a bend of 6.8 widths' radius, Blendworks' intensity 0.4)
                    kap += formAlt * wB * (1f - SmoothStep(0.1f, 0.4f, pb)) / (13.6f * half);
                    pb = (Math.Clamp(Math.Abs(kap) * half * 7f, 0f, 1f) * (1f - wB) + BendIntensity(kap, half) * wB) * (1f - B);
                    inner = side * kap > 0f;
                }
                float halfRaw = half;
                // Irregular banks: the half width wanders (never a pencil line), see WobbledHalf. The wetness (the colours
                // of the banks: lush grass, earth, pebbles) keeps the finer lace of +-30% at 4 and 8 m: only the ground and
                // the water left it (the player liked the detailed outline of the v73 banks, not the holes in the water).
                float halfWet = half;
                if (d > half * 0.4f)
                {
                    if (wob < 0f) wob = BankWobble(x, z);
                    halfWet = half * (0.75f + 0.6f * wob);
                    half = WobbledHalf(half, wob, x, z);
                }
                // Small streams run in a rocky bed wider than their water: a bed narrower than two terrain cells (2 m)
                // was not drawn, the water poked in and out of the slope.
                half = Math.Max(half, MinBedHalf);
                halfRaw = Math.Max(halfRaw, MinBedHalf);
                halfWet = Math.Max(halfWet, MinBedHalf);
                // The banks blend back to the terrain over a distance that grows with the height to
                // recover (V-shaped valleys, never vertical slot canyons).
                // Flat reaches get a floodplain: a broad, nearly level valley floor around the channel.
                // Walls at most ~40 degrees on average (x1.8 the height to recover), up to 220 m wide: capped at 140 m,
                // deep incisions got near-vertical walls, and narrow torrents sat in pinched notches.
                // (from the raw half width: the bank wobble shapes the bed's edge, not the whole valley wall)
                float flood = gorge ? 0f : halfRaw * 3f * (1f - SmoothStep(0.015f, 0.1f, s.Sl)) * SmoothStep(1f, 6f, W);   // none at the estuary
                float span = Math.Clamp(Math.Abs(h0 - O) * 1.8f, halfRaw * 1.3f + 4f + flood, halfRaw * 1.3f + 220f + flood);
                if (!innerValley) span *= 1f - 0.55f * pbValley;                     // cut bank: steeper
                // (Blendworks: the point bar runs one channel width past the water, then rises at 17 degrees)
                float barK = 1.1f + 0.9f * wB;
                float reach = inner ? half * (1f + barK * pb) : half;
                float reachRaw = inner ? halfRaw * (1f + barK * pb) : halfRaw;
                float maxD = Math.Max(halfRaw * 1.3f + span, reachRaw + 4f);
                // Gorge below a fall: a level floor a little wider than the river between near-vertical walls.
                float cut = O - W, wf = 0f;
                float wallK = GorgeWall;
                if (cut > 0.05f)
                {
                    // (deep gorges get a wider floor: a slot 100 m deep and 20 m wide stayed pitch dark)
                    wf = Math.Max(halfRaw * 1.25f + 1.5f, halfRaw + cut * 0.12f) * (0.85f + 0.3f * TerrainSampler.ValueNoiseD(x / 18.0, z / 18.0, 961u))
                       // jutting and receding rock (a few metres): walls were ruled planes
                       + (2f + 0.1f * cut) * (TerrainSampler.ValueNoiseD(x / 7.0, z / 7.0, 965u) - 0.5f);
                    if (GenExperiments.Gorges)
                    {
                        // Test: gullies cut deeper along joints and ribs between them, buttresses and bays (~30 m):
                        // the walls were planes. Irregular (warped noise), ~8 m wide at least (the mesh's 2 m); taken
                        // along the river, a row of noise for each wall, they run straight up the walls (in place, a 2D
                        // noise wound across them). (A fifth of the wall is gully: see CoastCliffs.)
                        // (the two rows blend across the river, under the curtain: a step in the head wall otherwise)
                        double along = s.Aa + (s.Ab - s.Aa) * t;
                        float across = side / (float)Math.Sqrt(Math.Max(len2, 1e-9));
                        float wRight = SmoothStep(-halfRaw, halfRaw, -across);
                        float Relief(double row)
                        {
                            double aw = along + (TerrainSampler.ValueNoiseD(along / 29.0, row, 971u) - 0.5) * 18.0;
                            float gl = Math.Abs(TerrainSampler.ValueNoiseD(aw / 17.0, row, 975u) - 0.5f);
                            float gully = 1f - SmoothStep(0.015f, 0.06f, gl);
                            float rib = Math.Abs(TerrainSampler.ValueNoiseD(aw / 9.0, row + 20.0, 981u) - 0.5f) * 2f;
                            return gully * (3f + 0.1f * cut) * (0.5f + TerrainSampler.ValueNoiseD(along / 53.0, row, 977u))
                                 - rib * (1.5f + 0.04f * cut)
                                 + (TerrainSampler.ValueNoiseD(along / 31.0, row, 979u) - 0.5f) * (3f + 0.06f * cut);
                        }
                        float relief = wRight <= 0f ? Relief(3.0) : wRight >= 1f ? Relief(9.0) : Relief(3.0) + (Relief(9.0) - Relief(3.0)) * wRight;
                        // None at the head of the gorge, beside the curtain and the pool (v65): widening the gorge there
                        // carved the ground beyond the narrow rim the head wall keeps, which stood as two fins as tall as
                        // the fall on both sides of the water (the player's screenshot of v64, a 20 m step of a run).
                        ref readonly var hf = ref _falls[s.F];
                        double ahead = (x - hf.LipX) * hf.Tx + (z - hf.LipZ) * hf.Tz;
                        wf += relief * SmoothStep(hf.PoolR + 6f, hf.PoolR * 2f + 24f, (float)ahead);
                    }
                    wf = Math.Max(wf, halfRaw * 1.1f + 0.5f);   // (never narrower than the water)
                    // Walls between ~56 and ~69 degrees, changing along the gorge (one even slope over hundreds of
                    // metres read as a canal cut by hand).
                    wallK = GorgeWall * (0.47f + 0.35f * TerrainSampler.ValueNoiseD(x / 37.0, z / 37.0, 963u));
                    maxD = Math.Max(maxD, wf + Math.Max(0f, h0 - W) / wallK + 10f);
                }
                if (d > maxD) continue;
                float depth, target, bankH = 0.8f;
                if (wB > 0f)
                {
                    // Blendworks' section (bank_form.section): across the bed from the thalweg, shifted toward the outer bank,
                    // a parabola as deep as the pool (deepened outside the bend: smoothly across the middle, where theirs
                    // stepped at the centre line); beyond the water the bank's face, 1:2 on a straight reach or the inner
                    // side, as steep as the bend outside (to 85 degrees), up to 1.22 times the depth above the water.
                    float here = (0.5f + half * 0.09f) * formD;
                    float sOut = inner ? -d : d;                       // across, toward the outer bank
                    float shift = 0.3f * pb * half;
                    float deep = here * (1f + 0.5f * pb * SmoothStep(-0.25f * half, 0.25f * half, sOut));
                    float across = sOut >= shift ? (sOut - shift) / Math.Max(half - shift, 0.05f) : (shift - sOut) / (half + shift);
                    across = Math.Min(across, 1f);
                    bankH = 1.22f * here;
                    float face = inner ? 0.5f : 0.5f + (11.43f - 0.5f) * pb;
                    // (but never steeper than the terrain's mesh can draw, its finest cells 2 m: a bank rising in less than
                    // 1.6 m was a row of teeth along the water, its earth stretched down its face, v124)
                    face = Math.Min(face, Math.Max(0.5f, bankH / 1.6f));
                    depth = deep;
                    target = d < half ? O - deep * (1f - across * across) : O + Math.Min(bankH, (d - half) * face);
                    if (wB < 1f)
                    {
                        // (toward the estuaries: ours again)
                        float d0 = (0.5f + half * 0.09f) * formD * (inner ? 1f : 1f + 0.6f * pb);
                        float t0 = d < half ? O - d0 * (1f - (d / half) * (d / half)) : O + 0.8f * Math.Min(1f, (d - half) / (0.25f * half + 0.4f));
                        target = t0 + (target - t0) * wB;
                        depth = d0 + (depth - d0) * wB;
                        bankH = 0.8f + (bankH - 0.8f) * wB;
                    }
                }
                else
                {
                    depth = (0.5f + half * 0.09f) * formD * (inner ? 1f : 1f + 0.6f * pb);   // deeper outside the bend
                    target = d < half
                        ? O - depth * (1f - (d / half) * (d / half))
                        : O + 0.8f * Math.Min(1f, (d - half) / (0.25f * half + 0.4f));   // a clear bank at the waterline
                }
                // Bars are applied once, from the nearest segment (see below): evaluated per segment,
                // the minimum over overlapping segments would merge every thread into one channel.
                if (d < nearD) { nearD = d; nI = _bItems[k]; nT = (float)t; nTRaw = (float)tRaw; nHalfRaw = halfRaw; nHalf = half; nW = W; nSide = side; nDepth = depth; nReach = reach; nInner = inner; nPb = pb; nB = B; nWB = wB; nGorge = gorge; }
                float tt = SmoothStep(Math.Max(halfRaw * 1.3f, reachRaw), Math.Max(halfRaw * 1.3f + span, reachRaw + 4f), d);
                float v = target + (Math.Max(h0, O + bankH) - target) * tt;
                if (v > h0) v = h0;   // the bed is cut into the ground, never built up (no banks raised to hold the water)
                // (The head wall holds back the gorge below, not this valley shaping: shaped for the level before the gorge
                // was cut, it runs on smoothly from the reach above. Held back as well, it printed each fall's drop as a
                // step across the valley side wherever the wall reached: why the wall of cascade steps had to stop 8 m
                // beside the water, and the gorge carved behind that narrow rim left it standing as fins, v65.)
                if (v < uBest) uBest = v;
                if (cut > 0.05f)
                {
                    // Floor, then a scree apron at the foot steepening into the wall (concave), and a rounded rim where
                    // the wall meets the ground above (smooth minimum).
                    float u = d - wf;
                    const float apron = 6f;
                    float g = d < half ? W - depth * (1f - (d / half) * (d / half))
                            : d < wf ? W + 0.3f * (d - half) / Math.Max(wf - half, 0.5f)
                            : W + 0.3f + wallK * (u - apron * (1f - MathF.Exp(-u / apron)));
                    // Rock ledges: the wall steepens and eases in bands (strata), a little out of level.
                    if (d >= wf) { float gr = g - W; g += 0.9f * MathF.Sin(gr * 0.6f + 5f * TerrainSampler.ValueNoiseD(x / 23.0, z / 23.0, 969u)) * SmoothStep(0.5f, 3f, gr); }
                    float vg = SmoothMin(v, g, GenExperiments.Gorges ? 11f : 7f);   // (test: a rounder rim)
                    v = hw < 1f ? v + (Math.Min(vg, v) - v) * hw : vg;
                }
                // Land is never dug below sea level (the sea would show inside the river bed),
                // and the sea floor is never raised (banks at the mouth made sand islands in the sea); offshore the
                // channel fades out within a few metres of depth (it ran on as a straight trench across the lagoon).
                if (h0 > 0f) v = Math.Max(v, Math.Min(h0, 0.05f));
                else v = h0 + (Math.Min(v, h0) - h0) * (1f - SmoothStep(1f, 6f, -h0));
                // (every reach whose bank this point is on, within 3 m of its bed, not the nearest only: at a sharp bend of a
                // steep reach the inner side is nearest to the reach below, while the water drawn there is the one above, 70 cm
                // higher, v126)
                if (!gorge && W > 0.5f && tRaw > -0.05 && tRaw < 1.05 && d > half && d - half <= 3f)
                {
                    float hs = W + 0.05f + 0.35f * SmoothStep(0f, 1.5f, d - half);
                    if (hs > holdMax) { holdMax = hs; holdR = s.R; }
                }
                if (DbgOut != null && Math.Abs(x - DbgX) < 0.01 && Math.Abs(z - DbgZ) < 0.01)
                    DbgOut.AppendLine($"  seg {_bItems[k]} river {s.R} point {s.K}{(gorge ? " gorge" : "")}: t {tRaw:0.00} d {d:0.0} W {W:0.00} O {O:0.00} half {half:0.0} target {target:0.00} tt {tt:0.00} h0 {h0:0.00} -> {v:0.00}");
                if (v < best) { best = v; bestSeg = _bItems[k]; }
                float wv = 1f - SmoothStep(halfWet * 0.9f, halfWet * 2.4f + 2f, d);
                if (wv > wet) wet = wv;
                if (d < half * 1.05f && d < bestDist) { bestDist = d; waterLevel = W; waterSlope = s.Sl; waterR = s.R; }
            }
            // A river's banks hold its water (v125, the player's « eau pas collée à la berge »): just beyond its bed its own
            // banks stand a little above its water, whatever other reaches shaped the valley there, up to the ground as it
            // was and never above it. (A wide estuary's floodplain reached 240 m up a torrent and lowered its banks under
            // its water: the water stopped short of them, over dry ground lower than itself.) Beside the river only (not
            // beyond its ends, in a lake or the sea), out of every other river's water, not in a gorge.
            if (best < float.PositiveInfinity && nI >= 0 && (waterR < 0 || waterR == _segs[nI].R) && !nGorge && !gorgeNear && nW > 0.5f
                && nTRaw > -0.05f && nTRaw < 1.05f)
            {
                // (the bed itself rising to its edge as carved for this reach, from 0.8 of its half width: else a step a metre
                // high stood at the water's edge, too sharp for the mesh)
                float over = nearD - nHalf, u = nearD / Math.Max(nHalf, 0.1f);
                if (u > 0.8f && over < 6f)
                {
                    float hold = over <= 0f ? nW - nDepth * (1f - u * u) : nW + 0.05f + 0.35f * SmoothStep(0f, 1.5f, over);
                    hold = Math.Min(h0, hold);
                    float fade = over <= 0f ? SmoothStep(0.8f, 0.9f, u) : 1f - SmoothStep(3f, 6f, over);
                    if (best < hold) best += (hold - best) * fade;
                }
                // (and beyond the nearest bed, up to the highest water of that river whose bank it is: every reach's bank)
                if (over >= 0f && holdR == _segs[nI].R && holdMax > best) best = Math.Max(best, Math.Min(h0, holdMax));
            }
            if (best < float.PositiveInfinity && nI >= 0)
            {
                ref var s = ref _segs[nI];
                float d = nearD, half = nHalf, W = nW;
                // Point bar: inside the bend the bed shoals into a gently rising gravel / sand beach (not under another
                // river's water: a beach rose between a tributary's mouth and the main river and cut them apart).
                if (nWB > 0f && nInner && nPb > 0.05f && (waterR < 0 || waterR == s.R))
                {
                    // Blendworks' point bar (bank_form.section): the inner bed rises in a straight line from the thalweg to
                    // the water at bar_start, then a bar at 8 degrees (gentle bend) to 3 (sharp) over one channel width, then
                    // 17 degrees, blended in by the bend's intensity; it shoals the bed and lowers the inner bank, never
                    // above the ground; gravel where it stands from just under the water to 40 cm above it.
                    float shift = 0.3f * nPb * half;
                    float b0 = half * (1f - 0.6f * nPb);
                    float past = d - b0;
                    float barSlope = 0.14f + (0.052f - 0.14f) * nPb;
                    float innerT = past <= 0f
                        ? W - nDepth + (d + shift) * nDepth / Math.Max(b0 + shift, 0.05f)
                        : W + 0.06f + Math.Min(past, 2f * half) * barSlope + Math.Max(past - 2f * half, 0f) * 0.3f;   // (just above the water: level with it, slivers of water showed over the bar)
                    // (its 17 degree rise only just past the bar: carried on, it laid the whole inner side of a deep valley back)
                    float wgt = nPb * nWB * (1f - SmoothStep(nReach, nReach + 4f, d));
                    float blended = best + (innerT - best) * wgt;
                    best = Math.Min(d <= half ? blended : Math.Min(best, blended), h0);
                    float rise = best - W;
                    // (the gravel on the bar itself, never beyond its reach: on a flat floodplain as low as the water the colour
                    // spread over every level ground the nearest segment saw, wide square patches, v124)
                    if (d > 0.4f * half)
                        barBest = Math.Max(barBest, nWB * SmoothStep(0.2f, 0.35f, nPb) * SmoothStep(-0.1f, -0.02f, rise) * (1f - SmoothStep(0.3f, 0.45f, rise))
                                                    * (1f - SmoothStep(nReach, nReach + 2.5f, d)));
                }
                if (nWB < 1f && nInner && nPb > 0.05f && (waterR < 0 || waterR == s.R))
                {
                    float b0 = half * (1f - 0.6f * nPb);
                    if (d > b0 && d < nReach)
                    {
                        float u = (d - b0) / Math.Max(nReach - b0, 0.5f);
                        float beach = W + 0.25f + 0.6f * u + 0.15f * TerrainSampler.ValueNoiseD(x / 6.0, z / 6.0, 941u);
                        float wgt = SmoothStep(0f, 0.25f, u) * nPb * (1f - nWB);
                        if (beach > best) best += (beach - best) * wgt;
                        barBest = Math.Max(barBest, wgt * (1f - SmoothStep(0.75f, 1f, u)));
                    }
                }
                // Braided bed: gravel bars everywhere, water in a few wandering threads.
                if (nB > 0.02f && d < nHalfRaw)
                {
                    float along = s.Aa + (s.Ab - s.Aa) * nT;
                    float vs = (nSide > 0f ? 1f : -1f) * d / nHalfRaw;   // raw width: bank wobble must not jitter the threads
                    double uu = along / Math.Max(nHalfRaw * 4.5, 8.0);
                    float th = 0f;
                    for (int i = 0; i < 3; i++)
                    {
                        // Value noise stays near its mean: stretch it so threads spread across the whole bed.
                        float c = Math.Clamp((TerrainSampler.ValueNoiseD(uu, i * 13.7, 931u + (uint)i) - 0.5f) * 4f, -0.85f, 0.85f);
                        float tw = 0.09f + 0.05f * i;
                        th = Math.Max(th, 1f - SmoothStep(tw * 0.5f, tw, Math.Abs(vs - c)));
                    }
                    float gravel = W + 0.35f + 0.45f * TerrainSampler.ValueNoiseD(x / 9.0, z / 9.0, 947u);
                    float bt = gravel + (W - nDepth * 0.8f - gravel) * th;
                    best += (bt - best) * SmoothStep(0.03f, 0.35f, nB);   // gravel wins as soon as the reach braids
                    barBest = Math.Max(barBest, nB * (1f - th));
                }
                if (h0 > 0f) best = Math.Max(best, Math.Min(h0, 0.05f));
            }
            // No river hangs over the valley another reach digs (v161). The walls of a deep valley (up to 220 m out) cut the
            // hillside under the torrents that come down it, a lake's own river the slopes round the lake, the foot of a steep
            // face the reach above it: their water went on in the air, a ribbon 10 to 100 m over the ground (90 places an island,
            // docs/AUDIT.md; the levels lowered to the other rivers' valleys in v148 left out the river's own and the lakes'
            // shores). Each river keeps its bed and its banks, at its nearest point, up to the ground as it was; its side falls
            // away beyond them at 42 degrees to the valley. Not across another river's water at its own level: where they meet.
            if (skipR < 0 && bestSeg >= 0 && best < h0 - 1f)
            {
                const float side = 0.9f;
                float lift = best;
                for (int k = s0; k < s1;)
                {
                    // (a square's segments river by river, in order)
                    int r = _segs[_bItems[k]].R, e = k;
                    bool over1 = false;
                    for (; e < s1 && _segs[_bItems[e]].R == r; e++) over1 |= _segs[_bItems[e]].Top > best + 1f;
                    if (over1)
                    {
                        float near = float.PositiveInfinity, half = 0f, W = 0f;
                        for (int q = k; q < e; q++)
                        {
                            ref var s = ref _segs[_bItems[q]];
                            double fx = x - s.Mx, fz = z - s.Mz, far = near + s.Self;
                            if (fx * fx + fz * fz > far * far) continue;
                            double vx = s.Bx - s.Ax, vz = s.Bz - s.Az;
                            double len2 = vx * vx + vz * vz;
                            double t = len2 > 1e-9 ? Math.Clamp(((x - s.Ax) * vx + (z - s.Az) * vz) / len2, 0, 1) : 0;
                            double dx = x - (s.Ax + vx * t), dz = z - (s.Az + vz * t);
                            float d = (float)Math.Sqrt(dx * dx + dz * dz);
                            if (d >= near) continue;
                            near = d;
                            half = s.Ha + (s.Hb - s.Ha) * (float)t;
                            W = s.Wa + (s.Wb - s.Wa) * (float)t;
                        }
                        if (W + 0.4f - side * Math.Max(0f, near - half * 1.35f - 11f) > best && !(waterR >= 0 && waterR != r && waterLevel > W - 1f))
                        {
                            if (near > half * 0.4f)
                            {
                                if (wob < 0f) wob = BankWobble(x, z);
                                half = WobbledHalf(half, wob, x, z);
                            }
                            half = Math.Max(half, MinBedHalf);
                            float depth = 0.5f + half * 0.09f, over = near - half, u = near / half;
                            // (into a lower river's water, a rock wall rather than a bank: it keeps its own bed)
                            float down = waterR >= 0 && waterR != r ? 4f * Math.Max(0f, over - 1f) : side * Math.Max(0f, over - 3f);
                            float hold = over <= 0f ? W - depth * (1f - u * u) : W + 0.05f + 0.35f * SmoothStep(0f, 1.5f, over) - down;
                            // (its own pools, deeper than that, left as they are: only what is dug well under its bed)
                            float under = (over <= 0f ? W - 2.2f * depth - 0.6f : hold) - best;
                            if (under > 0f) lift = Math.Max(lift, best + (hold - best) * SmoothStep(0f, 1.5f, under));
                        }
                    }
                    k = e;
                }
                if (lift > best) best = Math.Min(h0, lift);
            }
            // Plunge pools: a round basin at the foot of each fall met, walled by the gorge rock.
            if (nMet > 0)
            {
                float hb = best < float.PositiveInfinity ? best : h0;
                bool pool = false;
                for (int q = 0; q < nMet; q++) pool |= Basin(in _falls[met[q]], x, z, ref hb, ref wet, ref waterLevel);
                if (pool) best = h0 > 0f ? Math.Max(hb, Math.Min(h0, 0.05f)) : hb;
            }
            if (best < float.PositiveInfinity) h = best;
            if (gorgeNear) rockLevel = Math.Min(uBest, h0) - 1.5f;
            bar = barBest;
            if (nI >= 0) { riverDist = nearD; riverHalf = nHalfRaw; }
            if (nI >= 0 && nearD < nHalfRaw * 1.5f + 10f) bankLevel = nW;
        }

        /// <summary>
        /// Wobble (0..1) of the banks at a point: the carved bed's edge is at half x (0.75 + 0.6 wobble) (at least
        /// MinBedHalf). The water shader computes the very same thing from the GPU lattice texture (freshwater.gdshader,
        /// NoiseTextures.LatticeNoise is its CPU twin; 4 and 8 m cells divide the floating-origin step), so the water stops
        /// exactly where its bank begins: with a wobble of its own it stopped short of the bed (its rim floating a few
        /// centimetres over a level bottom) or ran on to the ribbon's straight border.
        /// </summary>
        public static float BankWobble(double x, double z)
            => TerraForge.World.NoiseTextures.LatticeNoise(x / 8.0, z / 8.0, 3) * 0.65f
             + TerraForge.World.NoiseTextures.LatticeNoise(x / 4.0 + 37.0, z / 4.0 + 11.0, 3) * 0.35f;

        /// <summary>
        /// The carved bed's half width with its banks' wobble (<paramref name="wob"/> = <see cref="BankWobble"/>): -25% to
        /// +35% at the 4 and 8 m scale on small rivers, but never more than -1.5 to +2.1 m at that scale (at +-30% of the
        /// half width, a river 150 m wide moved its edge by 20 m every few metres: its shallow margin was a lace of water
        /// and land, the player's holes in the water and water that does not reach the banks, v73). Wide rivers wander at
        /// larger scales too, the larger the farther (bays and points: +-8 m at 32 m, +-4 m at 16 m, up to 12% and 6% of
        /// their half width): a detailed outline, not a lace (with the 32 m scale alone it was smooth, the player noticed).
        /// The water shader does the very same (freshwater.gdshader, "Soft banks"), and the ribbon (1.45 x the half width)
        /// holds the widest.
        /// </summary>
        public static float WobbledHalf(float half, float wob, double x, double z)
        {
            float h = half + (0.6f * wob - 0.25f) * Math.Min(half, 6f);
            if (half > 6f)
            {
                float n32 = TerraForge.World.NoiseTextures.LatticeNoise(x / 32.0 + 71.0, z / 32.0 + 23.0, 3);
                float n16 = TerraForge.World.NoiseTextures.LatticeNoise(x / 16.0 + 13.0, z / 16.0 + 57.0, 3);
                h += ((n32 - 0.5f) * 2f * Math.Min(0.12f * half, 8f) + (n16 - 0.5f) * 2f * Math.Min(0.06f * half, 4f))
                     * SmoothStep(6f, 20f, half);
            }
            return h;
        }

        /// <summary>Bed level of river <paramref name="r"/> at distance <paramref name="a"/> along it (searched back from point k).</summary>
        private float LevelAt(int r, int k, float a)
        {
            var al = _rivAlong[r];
            var lv = _rivLevel[r];
            if (a <= 0f) return lv[0];
            // Points are nearly evenly spaced: jump close, then step.
            float ds = al[^1] / Math.Max(1, al.Length - 1);
            int j = Math.Clamp(k - (int)((al[k] - a) / Math.Max(ds, 0.5f)), 0, k);
            while (j > 0 && al[j] > a) j--;
            while (j < k && al[j + 1] <= a) j++;
            if (j >= al.Length - 1) return lv[^1];
            float f = Math.Clamp((a - al[j]) / Math.Max(1e-3f, al[j + 1] - al[j]), 0f, 1f);
            return lv[j] + (lv[j + 1] - lv[j]) * f;
        }

        /// <summary>
        /// How much of the relief the rivers leave around them, 1 = all of it: <paramref name="fineKeep"/> for the fine
        /// detail (floodplains smooth it, from half + 4 m to 4 half + 30 m), <paramref name="ravineKeep"/> for the
        /// ravines (none within 2.5 half + 12 m, all beyond + 80 m). The minimum over every river segment in reach:
        /// taken from the nearest river only, both jumped where the nearest switched between rivers of different
        /// widths (steps of several metres along the line between them).
        /// </summary>
        public void RiverKeep(double x, double z, out float fineKeep, out float ravineKeep)
        {
            fineKeep = 1f;
            ravineKeep = 1f;
            if (_bStart == null) return;
            int bx = (int)((x - X0) / _bSize), bz = (int)((z - Z0) / _bSize);
            if (bx < 0 || bz < 0 || bx >= _bn || bz >= _bn) return;
            int b = bz * _bn + bx;
            for (int k = _bStart[b]; k < _bStart[b + 1]; k++)
            {
                ref var s = ref _segs[_bItems[k]];
                double fx = x - s.Mx, fz = z - s.Mz;
                if (fx * fx + fz * fz > (double)s.Keep * s.Keep) continue;
                double vx = s.Bx - s.Ax, vz = s.Bz - s.Az;
                double len2 = vx * vx + vz * vz;
                double t = len2 > 1e-9 ? Math.Clamp(((x - s.Ax) * vx + (z - s.Az) * vz) / len2, 0, 1) : 0;
                double dx = x - (s.Ax + vx * t), dz = z - (s.Az + vz * t);
                float d = (float)Math.Sqrt(dx * dx + dz * dz);
                float half = s.Ha + (s.Hb - s.Ha) * (float)t;
                if (d < half * 4f + 30f) fineKeep = Math.Min(fineKeep, SmoothStep(half + 4f, half * 4f + 30f, d));
                if (d < half * 2.5f + 80f) ravineKeep = Math.Min(ravineKeep, SmoothStep(half * 2.5f + 12f, half * 2.5f + 80f, d));
            }
        }

        /// <summary>
        /// For coarse terrain meshes: the lowest water level of the rivers passing within <paramref name="radius"/> of a
        /// vertex (its footprint). Vertices tens of metres apart straddle a channel a few metres wide: the mesh drew the
        /// banks over it and hid the water, so far away rivers vanished in their valleys. False if none.
        /// </summary>
        public bool RiverDip(double x, double z, float radius, out float level)
        {
            level = float.PositiveInfinity;
            double bestD2 = double.MaxValue;
            if (_bStart == null) return false;
            int bx = (int)((x - X0) / _bSize), bz = (int)((z - Z0) / _bSize);
            if (bx < 0 || bz < 0 || bx >= _bn || bz >= _bn) return false;
            int b = bz * _bn + bx;
            for (int k = _bStart[b]; k < _bStart[b + 1]; k++)
            {
                ref var s = ref _segs[_bItems[k]];
                if (s.F >= 0) continue;   // falls keep their own shapes
                double fx = x - s.Mx, fz = z - s.Mz, far = radius + s.Self;
                if (fx * fx + fz * fz > far * far) continue;
                double vx = s.Bx - s.Ax, vz = s.Bz - s.Az;
                double len2 = vx * vx + vz * vz;
                double t = len2 > 1e-9 ? Math.Clamp(((x - s.Ax) * vx + (z - s.Az) * vz) / len2, 0, 1) : 0;
                double dx = x - (s.Ax + vx * t), dz = z - (s.Az + vz * t);
                float half = s.Ha + (s.Hb - s.Ha) * (float)t;
                double d2 = dx * dx + dz * dz;
                if (d2 > (radius + half) * (radius + half) || d2 >= bestD2) continue;
                // the level of the nearest river point (the lowest one in reach dug under the water of steep torrents)
                bestD2 = d2;
                level = s.Wa + (s.Wb - s.Wa) * (float)t;
            }
            return level < float.PositiveInfinity;
        }

        /// <summary>Distance to the nearest river centre line within ~250 m and its half width (+inf / 0 if none).</summary>
        public void NearestRiver(double x, double z, out float dist, out float half)
        {
            dist = float.PositiveInfinity;
            half = 0f;
            if (_bStart == null) return;
            int bx = (int)((x - X0) / _bSize), bz = (int)((z - Z0) / _bSize);
            if (bx < 0 || bz < 0 || bx >= _bn || bz >= _bn) return;
            int b = bz * _bn + bx;
            for (int k = _bStart[b]; k < _bStart[b + 1]; k++)
            {
                ref var s = ref _segs[_bItems[k]];
                if (s.F >= 0 && BehindHeadWall(in _falls[s.F], x, z)) continue;
                double vx = s.Bx - s.Ax, vz = s.Bz - s.Az;
                double len2 = vx * vx + vz * vz;
                double t = len2 > 1e-9 ? Math.Clamp(((x - s.Ax) * vx + (z - s.Az) * vz) / len2, 0, 1) : 0;
                double dx = x - (s.Ax + vx * t), dz = z - (s.Az + vz * t);
                float d = (float)Math.Sqrt(dx * dx + dz * dz);
                if (d < dist && d < 250f) { dist = d; half = s.Ha + (s.Hb - s.Ha) * (float)t; }
            }
        }

        /// <summary>
        /// True upstream of a fall's head wall (near the fall only): there the river above the lip shapes
        /// the ground, the curtain / gorge / pool do not. The wall is a horseshoe (its sides further downstream than
        /// its centre), a little ragged, widening out to the gorge's full width: an amphitheatre (v63 for named falls,
        /// v65 for every fall). Capped at 0.6 x the pool radius and stopped beside the river, it let the gorge carve
        /// lobes beside the lip and left the ground between them standing as fins (the player's screenshots).
        /// </summary>
        private static bool BehindHeadWall(in Waterfall f, double x, double z)
        {
            double rx = x - f.LipX, rz = z - f.LipZ;
            double a = rx * f.Tx + rz * f.Tz;
            double lat = -rx * f.Tz + rz * f.Tx, l = Math.Abs(lat);
            double R = Math.Max(f.PoolR, 4f);
            if (a < -(f.PoolR + 70.0) || l > HeadReach(in f)) return false;
            double wall = l <= R ? 0.6 * l * l / R : 0.6 * R + 1.2 * (l - R);
            if (a > wall + 2.0) return false;
            // (No buttresses any more (v65). Jutting downstream beside the curtain further than the rim beside them, they
            // stood as fins as tall as the fall on both sides of the water, the gorge carved on their outer side too: the
            // player's screenshots of v62 and v64. The rim is ragged by the dither below; the gorge walls get their
            // gullies and ribs from the gorge relief.)
            double row = f.LipX * 0.0013 + f.LipZ * 0.0017;
            if (a < wall - 1.0) return true;
            if (a > wall + 1.0) return false;
            return a < wall + 1.6 * (TerrainSampler.ValueNoiseD(lat / 4.0, row + 7.0, 971u) - 0.5);
        }

        /// <summary>How far beside the river a fall's gorge reaches at its head: the floor beside the curtain, then walls
        /// climbing the whole drop (the steepest the gorge walls get is ~56 degrees), and a margin.</summary>
        private static double HeadReach(in Waterfall f)
        {
            float H = Math.Max(0f, f.Height), hr = Math.Max(f.Width * 0.5f, MinBedHalf);
            float wf = Math.Max(hr * 1.25f + 1.5f, hr + H * 0.12f) * 1.15f + 2f + 0.1f * H + (GenExperiments.Gorges ? 6f + 0.16f * H : 0f);
            return wf + H / (GorgeWall * 0.47f) + 12f;
        }

        /// <summary>
        /// How much a fall's own gorge (curtain, gorge, pool) cuts the ground at a point: 0 behind its head wall (the step
        /// stays sharp), 1 elsewhere, fading out over 8 m at the far edge of the amphitheatre. (The valley shaping of
        /// those segments always applies: see SampleRivers.)
        /// </summary>
        private static float HeadWallWeight(in Waterfall f, double x, double z)
        {
            double rx = x - f.LipX, rz = z - f.LipZ;
            double a = rx * f.Tx + rz * f.Tz;
            if (a < -(f.PoolR + 40.0)) return 1f;
            float lat = (float)Math.Abs(-rx * f.Tz + rz * f.Tx);
            float latLim = (float)HeadReach(in f);
            if (lat > latLim) return 1f;
            if (!BehindHeadWall(in f, x, z)) return 1f;
            return SmoothStep(latLim - 8f, latLim, lat);
        }

        /// <summary>Ragged radius of a fall's plunge pool at a point (the pool water disc follows it).</summary>
        public static float PoolRadiusAt(in Waterfall f, double x, double z)
            => f.PoolR * (0.85f + 0.3f * TerrainSampler.ValueNoiseD(x / 7.0, z / 7.0, 967u));

        /// <summary>Plunge pool basin (round, walled) unless behind the head wall. True if it lowered h.</summary>
        private static bool Basin(in Waterfall f, double x, double z, ref float h, ref float wet, ref float waterLevel)
        {
            double dx = x - f.PoolX, dz = z - f.PoolZ;
            float dc = (float)Math.Sqrt(dx * dx + dz * dz);
            if (dc > f.PoolR * 1.15f + Math.Max(0f, h - f.Bottom) / PoolWall + 1f) return false;
            float r = PoolRadiusAt(in f, x, z);
            if (dc > r + Math.Max(0f, h - f.Bottom) / PoolWall + 1f) return false;
            if (BehindHeadWall(in f, x, z)) return false;
            float depth = 1.5f + f.PoolR * 0.06f;
            float g = dc < r ? f.Bottom - depth * (1f - (dc / r) * (dc / r)) : f.Bottom + 0.3f + (dc - r) * PoolWall;
            if (dc < r)
            {
                wet = 1f;
                if (f.Bottom > waterLevel) waterLevel = f.Bottom;
            }
            if (g >= h) return false;
            h = g;
            return true;
        }

        /// <summary>Delta lobes: raise the shallow sea floor into a low sandy fan at some river mouths.</summary>
        public void SampleDeltas(double x, double z, ref float h)
        {
            if (Lobes.Count == 0 || h > 1.5f) return;
            foreach (var l in Lobes)
            {
                double dx = x - l.Cx, dz = z - l.Cz;
                double a = dx * l.Tx + dz * l.Tz, c = -dx * l.Tz + dz * l.Tx;
                float e = (float)Math.Sqrt((a / l.Ra) * (a / l.Ra) + (c / l.Rc) * (c / l.Rc));
                if (e > 1.4f) continue;
                float n = TerrainSampler.ValueNoiseD(x / 45.0, z / 45.0, 953u) * 0.7f + TerrainSampler.ValueNoiseD(x / 13.0, z / 13.0, 957u) * 0.3f;
                float en = e + 0.35f * (n - 0.5f);
                float land = 1f - SmoothStep(0.7f, 1.05f, en);
                if (land <= 0f) continue;
                float surf = 0.15f + 0.9f * (1f - Math.Min(en, 1f)) + 0.2f * n;
                float v = h + (surf - h) * land;
                if (v > h) h = v;
            }
        }

        private static float SmoothStep(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }

        // ================================================================== computation

        private static readonly int[] DX = { 1, -1, 0, 0, 1, 1, -1, -1 };
        private static readonly int[] DZ = { 0, 0, 1, -1, 1, -1, 1, -1 };

        public const int MaxGrid = 768;
        public const double MinCell = 20.0;

        /// <summary>Full computation for one island (seconds for a 40 km island; run off the main thread).</summary>
        public static IslandHydrology Compute(TerrainSampler.CellIsland isl, int parallelism)
        {
            var sw = System.Diagnostics.Stopwatch.StartNew();
            var hy = new IslandHydrology { Gx = isl.Gx, Gz = isl.Gz };
            double R = isl.RadiusWorld;
            double extent = 2.0 * Math.Min(R * 1.3 * isl.Stretch, isl.Bound * TerrainSampler.HScale);
            double cell = Math.Max(extent / MaxGrid, MinCell);
            int n = Math.Max(16, (int)Math.Ceiling(extent / cell));
            if (isl.Relief != null)
            {
                // (trial "squelette": the grid on the relief's own 60 m cells, an even count of them about its centre, so
                // its narrow valleys are resolved; on 83 m cells the rivers ran beside their valley floors and 73 % of
                // their points had to be brought down to the banks, by up to 36 m)
                cell = SkeletonRelief.Step;
                n = Math.Min(isl.Relief.N - 4, (int)Math.Ceiling(extent / cell) / 2 * 2 + 2);
            }
            extent = n * cell;
            hy.N = n; hy.Cell = cell;
            hy.X0 = isl.CenterX - extent / 2;
            hy.Z0 = isl.CenterZ - extent / 2;
            hy.SnowLine = HydrologySystem.SnowLine(isl.CenterX, isl.CenterZ);

            // ---- 1. original heights + ownership ----
            HydrologySystem.ThrowIfStale(isl);
            var field = TerrainSampler.GetField(hy.X0, hy.Z0, hy.X0 + extent, hy.Z0 + extent);
            // (the ground of one world only: an island of the world before, laid out on its own grid, sampled the new
            // world's ground, and its rivers were given to the new world's island; v136)
            foreach (var fi in field.Islands) if (fi.Epoch != isl.Epoch) throw new StaleWorldException();
            int self = Array.IndexOf(field.Islands, isl);
            if (self < 0)
            {
                // Same island, other cache instance (made twice at once): match by cell.
                for (int k = 0; k < field.Islands.Length; k++)
                    if (field.Islands[k].Gx == isl.Gx && field.Islands[k].Gz == isl.Gz) { self = k; break; }
            }
            // Every cell sampled, with the relief the grid can resolve (TerrainSampler.SampleHydroBase): the rivers
            // follow the crests and valleys of a few hundred metres. Sampled every other cell and interpolated, they
            // crossed valleys the grid had not seen and flew over them.
            var h = new float[n * n];
            var own = new bool[n * n];
            var po = new ParallelOptions { MaxDegreeOfParallelism = Math.Max(1, parallelism) };
            Parallel.For(0, n, po, j =>
            {
                for (int i = 0; i < n; i++)
                {
                    h[j * n + i] = TerrainSampler.SampleHydroBase(field, hy.X0 + (i + 0.5) * cell, hy.Z0 + (j + 0.5) * cell, out int dom);
                    own[j * n + i] = dom == self;
                }
            });
            HydrologySystem.ThrowIfStale(isl);
            float maxH = 0f;
            for (int c = 0; c < h.Length; c++) if (own[c] && h[c] > maxH) maxH = h[c];
            hy.MaxHeight = maxH;
            if (maxH < 60f)
            {
                hy.Stats = $"flat island ({maxH:0} m), no hydrology";
                return hy;
            }
            var baseH = (float[])h.Clone();
            // Trial "pluie" (OrographicRain): the rain the trade wind brings, from the relief; the flow accumulation
            // weights each cell with it (discharge instead of drained area) for the erosion, the river starts and widths.
            float[] rain = OrographicRain.On ? OrographicRain.Compute(baseH, own, n, cell, parallelism) : null;
            hy.Rain = rain;
            long tBase = sw.ElapsedMilliseconds;

            // ---- 2. drainage, lakes ----
            // Flow directions turned a little this way and that (see DinfReceiver): smooth field, ~650 and ~260 m.
            var bend = new float[n * n];
            Parallel.For(0, n, po, j =>
            {
                for (int i = 0; i < n; i++)
                {
                    double x = hy.X0 + (i + 0.5) * cell, z = hy.Z0 + (j + 0.5) * cell;
                    bend[j * n + i] = BendAmount * (2f * TerrainSampler.ValueNoiseD(x / 650.0, z / 650.0, 1201u) - 1f)
                                    + BendAmount * 0.45f * (2f * TerrainSampler.ValueNoiseD(x / 260.0, z / 260.0, 1203u) - 1f);
                }
            });
            CellSize = (float)cell;
            var (filled, receiver, order) = PriorityFlood(h, n, bend);
            int maxLakes = (int)Math.Clamp(2 + R / 1800.0, 2, 14);
            float minArea = (float)Math.Clamp(R * R * 2.0e-9, 0.08, 0.5);
            var lakes = SelectLakes(h, filled, own, n, cell, 9f, minArea, maxLakes, out var lakeLevels, out var lakeId);
            for (int c = 0; c < h.Length; c++) if (lakeId[c] == 0 && filled[c] > h[c]) h[c] = filled[c];

            long tLakes = sw.ElapsedMilliseconds;
            // ---- 3. stream-power erosion ----
            // (trial "vallees", second version: the erosion grows faster with the drained area, A^0.65 instead of A^0.5,
            // its strength set to the same at 1 km² and twice as many passes: the big rivers wear their lower reaches down
            // much more than the streams their upper ones, and the profiles grow concave (at steady state theta = m/n).
            // The first version, three times as many passes at A^0.5, cut everywhere alike: theta 0.20 -> 0.22, real 0.32.)
            // (trial "squelette": the relief comes eroded, its valleys calibrated on the real islands; cut again here, they
            // went twice as deep)
            int iterations = isl.Relief != null ? 0 : GenExperiments.Valleys ? 16 : 8;
            float mExp = GenExperiments.Valleys ? 0.65f : 0.5f;
            float kEro = GenExperiments.Valleys ? 4e-3f * MathF.Pow(1e6f, 0.5f - 0.65f) : 4e-3f;
            float[] area = null;
            for (int it = 0; it < iterations; it++)
            {
                HydrologySystem.ThrowIfStale(isl);   // (seconds a pass on a phone: a world made again stops it)
                if (it % 3 == 0) (filled, receiver, order) = PriorityFlood(h, n, bend);
                area = FlowAccumulation(receiver, order, cell, rain);
                foreach (int c in order)
                {
                    int r = receiver[c];
                    if (r < 0 || h[c] <= 0f || lakeId[c] != 0) continue;
                    float dist = (float)(Diagonal(c, r, n) ? cell * 1.41421 : cell);
                    float f = kEro * MathF.Pow(area[c], mExp) / dist;
                    float hr = Math.Max(lakeId[r] != 0 ? lakeLevels[lakeId[r] - 1] : h[r], 0f);
                    float nh = (h[c] + f * hr) / (1f + f);
                    h[c] = Math.Max(nh, hr + 0.01f);
                }
            }
            (filled, receiver, order) = PriorityFlood(h, n, bend);
            area = FlowAccumulation(receiver, order, cell, rain);

            long tEro = sw.ElapsedMilliseconds;
            // ---- 4. glaciers ----
            var ice = new byte[n * n];
            float iceKm2 = 0f;
            if (maxH > hy.SnowLine + 100f)
            {
                var flux = GlacierFlux(h, receiver, order, hy.SnowLine);
                var thick = Blur(Blur(flux, n, 2), n, 2);
                var iceAmt = new float[n * n];
                for (int c = n; c < h.Length - n; c++)
                {
                    if (thick[c] < 6f || !own[c] || c % n == 0 || c % n == n - 1) continue;
                    float sx = (h[c + 1] - h[c - 1]) / (float)(2 * cell), sz = (h[c + n] - h[c - n]) / (float)(2 * cell);
                    if (MathF.Sqrt(sx * sx + sz * sz) > 1.0f) continue;
                    iceAmt[c] = thick[c];
                    ice[c] = (byte)Math.Clamp(40f + MathF.Sqrt(thick[c]) * 14f, 0f, 255f);
                    iceKm2 += (float)(cell * cell / 1e6);
                }
                CarveGlacialValleys(h, iceAmt, n);
            }

            // ---- 5. height correction ----
            hy.Delta = new float[n * n];
            for (int c = 0; c < h.Length; c++) hy.Delta[c] = baseH[c] > 0f || h[c] > 0f ? h[c] - baseH[c] : 0f;
            hy.Ice = ice;
            hy.Lake = lakeId;
            hy.LakeLevels = lakeLevels;
            hy.Height = h;
            hy.HasFeatures = true;
            if (lakeLevels.Length > 0)
            {
                // Around lakes the terrain follows the grid the lakes were computed on (the full-resolution
                // relief differs by a few metres: the water would spill out of its basin).
                // Weight from the true (round) distance to the lake: rings of square steps drew a checkerboard of
                // terraces around every lake.
                var near = new byte[n * n];
                for (int c = 0; c < near.Length; c++)
                {
                    if (lakeId[c] == 0) continue;
                    int x = c % n, z = c / n;
                    for (int dz = -5; dz <= 5; dz++)
                        for (int dx = -5; dx <= 5; dx++)
                        {
                            int nx = x + dx, nz = z + dz;
                            if (nx < 0 || nz < 0 || nx >= n || nz >= n) continue;
                            float d = MathF.Sqrt(dx * dx + dz * dz);
                            byte v = (byte)Math.Round(255f * (1f - SmoothStep(1f, 4.8f, d)));
                            int k = nz * n + nx;
                            if (v > near[k]) near[k] = v;
                        }
                }
                hy.LakeNear = near;
            }

            // ---- 6. rivers ----
            HydrologySystem.ThrowIfStale(isl);
            BuildRivers(hy, h, own, receiver, order, area, lakeId, lakeLevels, field, parallelism);
            hy.BuildSegments();
            double km = 0;
            int oxbows = 0; double braidKm = 0;
            foreach (var r in hy.Rivers)
            {
                km += r.Along[^1] / 1000.0;
                if (r.Still) oxbows++;
                for (int k = 1; k < r.Count; k++) if (r.Braid[k] > 0.5f) braidKm += (r.Along[k] - r.Along[k - 1]) / 1000.0;
            }
            hy.Stats = $"grid {n}^2 @ {cell:0} m, {lakeLevels.Length} lakes, {km:0} km rivers, {oxbows} old arms, {hy.Lobes.Count} deltas, {braidKm:0.0} km braided, {hy.Falls.Count} falls ({hy.ConfluenceFalls} at confluences, {hy.Cascades} small in runs), ice {iceKm2:0.0} km2, snowline {hy.SnowLine:0} m, {sw.ElapsedMilliseconds} ms (base {tBase}, lakes {tLakes - tBase}, erosion {tEro - tLakes}, rest {sw.ElapsedMilliseconds - tEro}); {hy.FitStats}";
            return hy;
        }

        internal static float BendAmount = 0.6f;   // radians (dev: PROBE env can change it)

        private static bool Diagonal(int a, int b, int n) => (a % n != b % n) && (a / n != b / n);

        private static (float[] filled, int[] receiver, int[] order) PriorityFlood(float[] h, int n, float[] bend)
        {
            var filled = new float[h.Length];
            var receiver = new int[h.Length];
            var done = new bool[h.Length];
            var order = new int[h.Length];
            int cnt = 0;
            var pq = new PriorityQueue<int, float>(h.Length / 4);
            for (int i = 0; i < h.Length; i++)
            {
                int x = i % n, z = i / n;
                if (h[i] <= 0f || x == 0 || z == 0 || x == n - 1 || z == n - 1)
                {
                    filled[i] = h[i];
                    receiver[i] = -1;
                    done[i] = true;
                    pq.Enqueue(i, h[i]);
                }
            }
            const float eps = 0.001f;
            while (pq.TryDequeue(out int c, out _))
            {
                order[cnt++] = c;
                int cx = c % n, cz = c / n;
                for (int k = 0; k < 8; k++)
                {
                    int nx = cx + DX[k], nz = cz + DZ[k];
                    if (nx < 0 || nz < 0 || nx >= n || nz >= n) continue;
                    int nb = nz * n + nx;
                    if (done[nb]) continue;
                    done[nb] = true;
                    receiver[nb] = c;
                    filled[nb] = Math.Max(h[nb], filled[c] + eps);
                    pq.Enqueue(nb, filled[nb]);
                }
            }
            // Flow direction: the true steepest descent (D-infinity, Tarboton 1997: steepest of the 8 triangular
            // facets around the cell, at any angle), then one of the facet's two cells drawn in proportion to how close
            // that angle is to each of them (fixed per cell). Plain steepest descent between the 8 neighbours (D8)
            // only knows 8 directions: rivers ran dead straight north-south or at 45 degrees for kilometres, and the
            // erosion carved those lines into the valleys. Drawn this way, a path keeps the slope's real direction on
            // average and wanders a little around it.
            for (int k = 0; k < cnt; k++)
            {
                int c = order[k];
                if (receiver[c] < 0) continue;
                int pick = DinfReceiver(filled, n, c, bend == null ? 0f : bend[c]);
                if (pick >= 0) receiver[c] = pick;
            }
            return (filled, receiver, order);
        }

        // Facets around a cell: cardinal neighbour e1, then the diagonal e2 next to it (Tarboton's order).
        private static readonly int[] F1X = { 1, 0, 0, -1, -1, 0, 0, 1 }, F1Z = { 0, 1, 1, 0, 0, -1, -1, 0 };
        private static readonly int[] F2X = { 1, 1, -1, -1, -1, -1, 1, 1 }, F2Z = { 1, 1, 1, 1, -1, -1, -1, -1 };

        // The 8 neighbours by angle (counter-clockwise from +x).
        private static readonly int[] AX = { 1, 1, 0, -1, -1, -1, 0, 1 }, AZ = { 0, 1, 1, 1, 0, -1, -1, -1 };

        /// <summary>
        /// D-infinity receiver drawn between the two cells of the steepest facet; -1 if none is lower. The flow angle is
        /// first turned by <paramref name="bend"/> (radians, a smooth field): on a uniform slope every path ran parallel and
        /// straight down for kilometres; turned a little this way and that over a few hundred metres, the paths (and the
        /// valleys the erosion digs along them) wind like real ones. Never uphill: if the turned direction does not
        /// lead lower, the straight one is kept.
        /// </summary>
        [ThreadStatic] private static float CellSize;

        private static int DinfReceiver(float[] filled, int n, int c, float bend)
        {
            int cx = c % n, cz = c / n;
            float e0 = filled[c];
            float bestS = 0f, bestR = 0f; int bestF = -1;
            for (int f = 0; f < 8; f++)
            {
                int x1 = cx + F1X[f], z1 = cz + F1Z[f], x2 = cx + F2X[f], z2 = cz + F2Z[f];
                if (x1 < 0 || z1 < 0 || x1 >= n || z1 >= n || x2 < 0 || z2 < 0 || x2 >= n || z2 >= n) continue;
                float e1 = filled[z1 * n + x1], e2 = filled[z2 * n + x2];
                float s1 = e0 - e1, s2 = e1 - e2;   // (cell size cancels out)
                float s, r;                         // r = facet angle: 0 toward e1, 1 toward e2 (computed for the best)
                if (s2 <= 0f) { s = s1; r = 0f; }
                else if (s2 >= s1) { s = (e0 - e2) / 1.41421f; r = 1f; }
                else { s = MathF.Sqrt(s1 * s1 + s2 * s2); r = -1f; }
                if (s > bestS) { bestS = s; bestR = r < 0f ? MathF.Atan(s2 / s1) / (MathF.PI / 4f) : r; bestF = f; }
            }
            if (bestF < 0) return -1;
            uint hsh = (uint)c * 0x9E3779B1u + 0x632BE5ABu;
            hsh ^= hsh >> 16; hsh *= 0x7feb352du; hsh ^= hsh >> 15; hsh *= 0x846ca68bu; hsh ^= hsh >> 16;
            float u = (hsh & 0xFFFFFF) / 16777216f;
            // Only where the slope is gentle: across a steep slope the turned path ran along the hillside, its lower
            // bank far below its water (the levels then had to be cut down by tens of metres).
            if (bend != 0f) bend *= Math.Clamp(1f - bestS / CellSize / 0.14f, 0.12f, 1f);
            if (bend != 0f)
            {
                // flow angle in eighths of a turn: e1's direction, toward e2 by the facet angle
                int e1Dir = bestF switch { 0 => 0, 1 => 2, 2 => 2, 3 => 4, 4 => 4, 5 => 6, 6 => 6, _ => 8 };
                float ang = e1Dir + ((bestF & 1) == 0 ? bestR : -bestR) + bend / (MathF.PI / 4f);
                float fl = MathF.Floor(ang);
                int k0 = ((int)fl % 8 + 8) % 8, k1 = (k0 + 1) % 8;
                int kk = u < ang - fl ? k1 : k0;
                int tx = cx + AX[kk], tz = cz + AZ[kk];
                if (tx >= 0 && tz >= 0 && tx < n && tz < n && filled[tz * n + tx] < e0) return tz * n + tx;
            }
            int a = (cz + F1Z[bestF]) * n + cx + F1X[bestF], b = (cz + F2Z[bestF]) * n + cx + F2X[bestF];
            int first = u < bestR ? b : a, other = first == a ? b : a;
            if (filled[first] < e0) return first;
            if (filled[other] < e0) return other;
            return -1;
        }

        /// <summary>Drained area of each cell (m²); with a rain factor per cell, the area weighted by the rain (the
        /// discharge, in m² of island-mean rain).</summary>
        private static float[] FlowAccumulation(int[] receiver, int[] order, double cell, float[] rain = null)
        {
            var area = new float[receiver.Length];
            float a0 = (float)(cell * cell);
            if (rain == null) Array.Fill(area, a0);
            else for (int c = 0; c < area.Length; c++) area[c] = a0 * rain[c];
            for (int k = order.Length - 1; k >= 0; k--)
            {
                int c = order[k];
                int r = receiver[c];
                if (r >= 0) area[r] += area[c];
            }
            return area;
        }

        private static bool[] SelectLakes(float[] h, float[] filled, bool[] own, int n, double cell, float minDepth, float minAreaKm2,
            int maxLakes, out float[] levels, out ushort[] lakeId)
        {
            var candidates = new List<(List<int> cells, float level)>();
            var seen = new bool[h.Length];
            var stack = new Stack<int>();
            for (int i = 0; i < h.Length; i++)
            {
                if (seen[i] || !(filled[i] > 0f && filled[i] - h[i] > 0.05f)) continue;
                var region = new List<int>();
                float deepest = 0f;
                int owned = 0;
                stack.Push(i); seen[i] = true;
                while (stack.Count > 0)
                {
                    int c = stack.Pop();
                    region.Add(c);
                    if (own[c]) owned++;
                    deepest = Math.Max(deepest, filled[c] - h[c]);
                    int x = c % n, z = c / n;
                    for (int k = 0; k < 4; k++)
                    {
                        int nx = x + DX[k], nz = z + DZ[k];
                        if (nx < 0 || nz < 0 || nx >= n || nz >= n) continue;
                        int nb = nz * n + nx;
                        if (!seen[nb] && filled[nb] > 0f && filled[nb] - h[nb] > 0.05f) { seen[nb] = true; stack.Push(nb); }
                    }
                }
                if (deepest >= minDepth && region.Count * cell * cell / 1e6 >= minAreaKm2 && owned * 2 > region.Count)
                {
                    float level = 0f;
                    foreach (int c in region) level = Math.Max(level, filled[c]);
                    candidates.Add((region, level));
                }
            }
            candidates.Sort((a, b) => b.cells.Count.CompareTo(a.cells.Count));
            int count = Math.Min(maxLakes, candidates.Count);
            levels = new float[count];
            lakeId = new ushort[h.Length];
            var keep = new bool[h.Length];
            for (int k = 0; k < count; k++)
            {
                levels[k] = candidates[k].level;
                foreach (int c in candidates[k].cells) { keep[c] = true; lakeId[c] = (ushort)(k + 1); }
            }
            return keep;
        }

        private static float[] GlacierFlux(float[] h, int[] receiver, int[] order, float ela)
        {
            var flux = new float[h.Length];
            const float gradient = 0.006f;
            for (int k = order.Length - 1; k >= 0; k--)
            {
                int c = order[k];
                if (h[c] <= 0f) continue;
                float b = gradient * (h[c] - ela);
                if (b < 0f) b *= 3f * (1f + 0.5f * MathF.Sqrt(flux[c]));
                flux[c] = Math.Max(0f, flux[c] + b);
                int r = receiver[c];
                if (r >= 0 && flux[c] > 0f) flux[r] += flux[c];
            }
            return flux;
        }

        private static void CarveGlacialValleys(float[] h, float[] ice, int n)
        {
            var src = (float[])h.Clone();
            const int rad = 3;
            for (int j = rad; j < n - rad; j++)
                for (int i = rad; i < n - rad; i++)
                {
                    int c = j * n + i;
                    if (ice[c] <= 0f) continue;
                    float sum = 0f; int cnt = 0;
                    for (int dz = -rad; dz <= rad; dz++)
                        for (int dx = -rad; dx <= rad; dx++) { sum += src[c + dz * n + dx]; cnt++; }
                    float depth = MathF.Min(60f, MathF.Sqrt(ice[c]) * 0.8f);
                    h[c] = src[c] + (sum / cnt - src[c]) * 0.7f - depth;
                }
        }

        private static float[] Blur(float[] src, int n, int rad)
        {
            var tmp = new float[src.Length];
            var dst = new float[src.Length];
            for (int j = 0; j < n; j++)
                for (int i = 0; i < n; i++)
                {
                    float s = 0; int c = 0;
                    for (int d = -rad; d <= rad; d++) { int x = i + d; if (x < 0 || x >= n) continue; s += src[j * n + x]; c++; }
                    tmp[j * n + i] = s / c;
                }
            for (int j = 0; j < n; j++)
                for (int i = 0; i < n; i++)
                {
                    float s = 0; int c = 0;
                    for (int d = -rad; d <= rad; d++) { int z = j + d; if (z < 0 || z >= n) continue; s += tmp[z * n + i]; c++; }
                    dst[j * n + i] = s / c;
                }
            return dst;
        }

        // ------------------------------------------------------------------ rivers

        public const float RiverAreaKm2 = 0.9f;

        public static float RiverWidth(float areaM2) => 1.2f + 6f * MathF.Pow(areaM2 / 1e6f, 0.45f);

        private static void BuildRivers(IslandHydrology hy, float[] h, bool[] own, int[] receiver, int[] order, float[] area,
            ushort[] lakeId, float[] lakeLevels, TerrainSampler.Field field, int parallelism)
        {
            int n = hy.N;
            float thr = RiverAreaKm2 * 1e6f;
            var isRiver = new bool[h.Length];
            for (int c = 0; c < h.Length; c++)
                isRiver[c] = area[c] >= thr && h[c] > 0f && lakeId[c] == 0 && own[c] && receiver[c] >= 0;

            // Water level: terrain on the river cells, lake levels, sea = 0; never rising downstream.
            var wl = new float[h.Length];
            for (int c = 0; c < h.Length; c++)
                wl[c] = lakeId[c] != 0 ? lakeLevels[lakeId[c] - 1] : Math.Max(h[c], 0f);
            foreach (int c in order)
            {
                int r = receiver[c];
                if (r >= 0 && wl[c] < wl[r]) wl[c] = wl[r];
            }

            // Main stem of every confluence = donor with the largest drained area.
            var mainDonor = new int[h.Length];
            Array.Fill(mainDonor, -1);
            for (int c = 0; c < h.Length; c++)
            {
                if (!isRiver[c]) continue;
                int r = receiver[c];
                if (r >= 0 && isRiver[r] && (mainDonor[r] < 0 || area[c] > area[mainDonor[r]])) mainDonor[r] = c;
            }

            // Sources prolonged upstream as thin rivulets, along the biggest donor while it drains a quarter of the
            // river threshold: on gentle slopes the threshold is reached far down, and a stream appeared full width in
            // a meadow a few hundred metres from the sea. (Extensions only lengthen rivers: no new tributaries.)
            var upDonor = new int[h.Length];
            Array.Fill(upDonor, -1);
            float extThr = thr * 0.25f;
            for (int c = 0; c < h.Length; c++)
            {
                int r = receiver[c];
                if (r < 0 || area[c] < extThr || h[c] <= 0f || lakeId[c] != 0 || !own[c]) continue;
                if (upDonor[r] < 0 || area[c] > area[upDonor[r]]) upDonor[r] = c;
            }

            // Main stems (each becomes one line), numbered first: a river's meanders stay away from its neighbours.
            var stemId = new int[h.Length];
            Array.Fill(stemId, -1);
            int stems = 0;
            for (int c = 0; c < h.Length; c++)
            {
                if (!isRiver[c]) continue;
                int r = receiver[c];
                if (r >= 0 && isRiver[r] && mainDonor[r] == c) continue;
                for (int u = c; u >= 0; u = mainDonor[u]) stemId[u] = stems;
                stems++;
            }
            var stemLine = new RiverLine[stems];

            var cells = new List<int>();
            var junctionEnds = new List<RiverLine>();
            int stemNo = -1;
            for (int c = 0; c < h.Length; c++)
            {
                if (!isRiver[c]) continue;
                int r = receiver[c];
                bool start = !(r >= 0 && isRiver[r]) || mainDonor[r] != c;
                if (!start) continue;
                stemNo++;
                // Walk upstream along the main stem, then reverse (downstream order).
                cells.Clear();
                int u = c;
                while (u >= 0) { cells.Add(u); u = mainDonor[u]; }
                cells.Reverse();
                // Lake outlet: start at the lake.
                int src = cells[0];
                int sx = src % n, sz = src / n;
                bool fromLake = false;
                for (int k = 0; k < 8; k++)
                {
                    int nx = sx + DX[k], nz = sz + DZ[k];
                    if (nx < 0 || nz < 0 || nx >= n || nz >= n) continue;
                    int nb = nz * n + nx;
                    if (lakeId[nb] != 0 && receiver[nb] == src)
                    {
                        cells.Insert(0, nb); fromLake = true;
                        // One more cell into the lake: the ribbon (and its start fade) begins well inside
                        // the lake, so lake water and river water overlap instead of leaving a dry gap.
                        int nx2 = nx + DX[k], nz2 = nz + DZ[k];
                        if (nx2 >= 0 && nz2 >= 0 && nx2 < n && nz2 < n && lakeId[nz2 * n + nx2] != 0) cells.Insert(0, nz2 * n + nx2);
                        break;
                    }
                }
                if (!fromLake)
                {
                    var ext = new List<int>();
                    int e = upDonor[cells[0]];
                    while (e >= 0 && ext.Count < 40 && !isRiver[e]) { ext.Add(e); e = upDonor[e]; }
                    if (ext.Count > 0) { ext.Reverse(); cells.InsertRange(0, ext); }
                }
                if (r >= 0)
                {
                    cells.Add(r);   // junction, lake shore or sea
                    // Ending in a lake or the sea: continue one cell into the water (same reason).
                    if (lakeId[r] != 0 || h[r] <= 0f)
                    {
                        int a1 = cells[cells.Count - 2], a2 = r;
                        int ddx = a2 % n - a1 % n, ddz = a2 / n - a1 / n;
                        int ex = a2 % n + ddx, ez = a2 / n + ddz;
                        if (ex >= 0 && ez >= 0 && ex < n && ez < n)
                        {
                            int e2 = ez * n + ex;
                            if ((lakeId[r] != 0 && lakeId[e2] == lakeId[r]) || (h[r] <= 0f && h[e2] <= 0f)) cells.Add(e2);
                        }
                    }
                }
                if (cells.Count < 3) continue;
                var line = MakeLine(hy, cells, wl, area, h, !fromLake, stemId, stemNo);
                hy.Rivers.Add(line);
                stemLine[stemNo] = line;
                if (r >= 0 && isRiver[r]) { line.JoinCell = r; junctionEnds.Add(line); }
            }
            SnapJunctions(hy, junctionEnds, stemId, stemLine);
            FitLevelsToBanks(hy, field, parallelism);
            // AddDeltas(hy);   // disabled: distributary ribbons crossed the main channel / dunes (not good enough yet)

            hy.BuildSegments();
            FitLevelsToValleys(hy, field, parallelism);
            hy.BuildSegments();   // (the old arms and the falls ask the ground of the levels as they now are)
            if (AddOldArms(hy, field) > 0) hy.BuildSegments();
            AddFalls(hy, junctionEnds, field);
        }

        // ------------------------------------------------------------------ waterfalls

        private const float FallMinDrop = 12f, FallMaxDrop = 90f, FallMaxRun = 260f, FallMinSlope = 0.09f;
        private const double FallSpacing = 450.0, GrandSpacing = 1500.0;
        private const int MaxFalls = 32, GrandFalls = 4, MaxConfluenceFalls = 24, MaxCascades = 2500;
        private const float CascadeMinSlope = 0.45f;   // below: rapids with breaking ledges (water shader), no geometry
        private const float ConfluenceMinDrop = 8f;

        /// <summary>
        /// Real waterfalls. Erosion leaves smooth river profiles (steep creeks, never a step): where a fall stands, the
        /// drop is gathered into one near-vertical fall (CutFall). The water leaves the lip of a rock head wall, falls
        /// freely (parabola) into a round plunge pool, then runs in the gorge the fall has cut while retreating upstream;
        /// the gorge fades out where the original river comes back down to its level. Where the falls stand: since v145,
        /// where the geology puts them (AddGeologicalFalls); TD_GEN=chutesvieilles, as before (AddFallsOld: a few grand
        /// falls 1.5 km apart, falls of drawn heights 450 m apart, steps down every steep reach).
        /// </summary>
        private static void AddFalls(IslandHydrology hy, List<RiverLine> tribs, TerrainSampler.Field field)
        {
            if (GenExperiments.OldFalls) { AddFallsOld(hy, tribs); return; }
            AddGeologicalFalls(hy, tribs, field);
        }

        /// <summary>
        /// The rivers' levels against the valleys the other rivers dig (v148, the player's capture at 3208, -26832: a torrent
        /// coming down the side of a deep valley ran 18 m above the ground, its cascade step and plunge pool hanging in the
        /// air). FitLevelsToBanks fits the levels to the relief; the beds and valleys the rivers carve when the ground is
        /// sampled (SampleRivers: V-shaped walls up to 220 m out from a deep river) then lowered the hillside under the
        /// streams coming down to them. As a stream graded to the valley it runs into: where the other rivers' valleys leave
        /// its banks lower than its water, it is lowered to them (never below another river's water it runs into) and runs no
        /// higher downstream, the cut spread upstream over a graded reach. Before the falls are placed, which then go only
        /// where the ground holds them.
        /// </summary>
        private static void FitLevelsToValleys(IslandHydrology hy, TerrainSampler.Field field, int parallelism)
        {
            var po = new ParallelOptions { MaxDegreeOfParallelism = Math.Max(1, parallelism) };
            int nr = hy.Rivers.Count;
            var caps = new float[nr][];
            // (every cap first, read from the levels as they are; then applied: the result does not depend on the threads)
            Parallel.For(0, nr, po, ri =>
            {
                var r = hy.Rivers[ri];
                int m = r.Count;
                if (r.Still || m < 3) return;
                float floor = LakeEnd(hy, r);
                float[] cap = null;
                for (int k = 0; k < m; k++)
                {
                    float w = r.W[k];
                    if (w < 1f) continue;   // estuary: the sea's level
                    int a = Math.Max(0, k - 1), b = Math.Min(m - 1, k + 1);
                    double tx = r.X[b] - r.X[a], tz = r.Z[b] - r.Z[a], tl = Math.Sqrt(tx * tx + tz * tz);
                    if (tl < 1e-6) continue;
                    double nx = -tz / tl, nz = tx / tl;
                    double db = r.Width[k] * 0.5 * 1.35 + 1.0;   // just beyond the water ribbon's edge (as FitLevelsToBanks)
                    float margin = 0.1f + (Math.Clamp(0.3f + 0.012f * r.Width[k], 0.3f, 0.75f) - 0.1f) * SmoothStep(0.6f, 2f, w);
                    float c = float.MaxValue;
                    for (int sg = -1; sg <= 1; sg += 2)
                    {
                        double x = r.X[k] + nx * sg * db, z = r.Z[k] + nz * sg * db;
                        if (!BankGround(hy, field, x, z, out float hb, out float lake) || hb <= 0.5f) { c = float.MaxValue; break; }
                        float g = hy.GroundWithout(x, z, hb, ri, out float other);
                        if (!float.IsNegativeInfinity(other)) g = Math.Max(g, other);   // (it runs into that water there)
                        c = Math.Min(c, Math.Max(g - margin, lake));
                    }
                    if (c == float.MaxValue) continue;
                    if (c < w - 0.5f)
                    {
                        if (cap == null) { cap = new float[m]; Array.Fill(cap, float.MaxValue); }
                        cap[k] = Math.Max(c, Math.Min(w, floor));
                    }
                }
                caps[ri] = cap;
            });
            int lowered = 0, points = 0; float worst = 0f;
            // the levels under their caps, never higher downstream, on a graded profile: no reach steeper than 1.5x its former
            // slope (+2 %), the cut eats back upstream
            static void Grade(RiverLine r, float[] w0)
            {
                int m = r.Count;
                for (int k = 1; k < m; k++) if (r.W[k] > r.W[k - 1]) r.W[k] = r.W[k - 1];
                for (int k = m - 2; k >= 0; k--)
                {
                    int a = Math.Max(0, k - 2), b = Math.Min(m - 1, k + 2);
                    float s0 = Math.Max(0f, (w0[a] - w0[b]) / Math.Max(1f, r.Along[b] - r.Along[a]));
                    float lim = r.W[k + 1] + Math.Max(s0 * 1.5f, s0 + 0.02f) * (r.Along[k + 1] - r.Along[k]);
                    if (r.W[k] > lim) r.W[k] = lim;
                }
            }
            for (int ri = 0; ri < nr; ri++)
            {
                var cap = caps[ri];
                if (cap == null) continue;
                var r = hy.Rivers[ri];
                int m = r.Count;
                var w0 = (float[])r.W.Clone();
                for (int k = 0; k < m; k++) if (cap[k] < r.W[k]) r.W[k] = cap[k];
                Grade(r, w0);
                for (int k = 0; k < m; k++)
                {
                    float dr = w0[k] - r.W[k];
                    if (dr > 0.5f) { points++; if (dr > worst) worst = dr; }
                }
                lowered++;
            }
            // (v161) A river runs no higher than the end of a stream that joins it: fitted each to its own banks, a side stream
            // came in up to 33 m under the river it ran into, which passed over it in the air. The river is cut down to it, and
            // so on down the network.
            int cutTo = 0;
            for (int pass = 0; pass < 12; pass++)
            {
                bool any = false;
                foreach (var t in hy.Rivers)
                {
                    if (t.JoinTo == null || t.JoinK >= t.JoinTo.Count) continue;
                    var into = t.JoinTo;
                    float[] w0 = null;
                    float w = Math.Max(t.W[^1], 0.05f);
                    if (into.W[t.JoinK] > w + 0.05f) { w0 = (float[])into.W.Clone(); into.W[t.JoinK] = w; }
                    // (and as far up as their beds lie one over the other)
                    for (int q = t.Count - 2; q > 0 && Beside(t, q, out int k, out float on); q--)
                    {
                        w = Math.Max(t.W[q], 0.05f);
                        if (into.W[k] + (into.W[k + 1] - into.W[k]) * on <= w + 0.05f) continue;
                        w0 ??= (float[])into.W.Clone();
                        into.W[k] = Math.Min(into.W[k], w);
                        into.W[k + 1] = Math.Min(into.W[k + 1], w);
                    }
                    if (w0 == null) continue;
                    Grade(into, w0);
                    any = true;
                    cutTo++;
                }
                if (!any) break;
            }
            // Tributaries end at the (possibly lowered) level of the river they join.
            foreach (var t in hy.Rivers) MeetLevel(t);
            foreach (var r in hy.Rivers)
            {
                FinishLine(r);
                for (int k = 0; k < r.Count; k++) r.Foam[k] = Math.Clamp((r.Slope[k] - 0.1f) * 2f, 0f, 0.5f);
                RiverForm.Forget(r);   // (its form was read with the levels before)
            }
            hy.FitStats += $"; to the other rivers' valleys: {lowered} rivers, {points} points lowered > 0.5 m (at most {worst:0} m); {cutTo} cut down to a side stream";
        }

        /// <summary>Does the bed of a side stream lie over the river's it joins at its point <paramref name="q"/>? Where along that river:
        /// between its points <paramref name="k"/> and the next, <paramref name="on"/> of the way. Its last 200 m.</summary>
        private static bool Beside(RiverLine t, int q, out int k, out float on)
        {
            var into = t.JoinTo;
            k = 0; on = 0f;
            if (t.Along[t.Count - 1] - t.Along[q] > 200f) return false;
            double near = double.MaxValue; float half = 0f;
            for (int i = Math.Max(0, t.JoinK - 30); i + 1 < into.Count && i <= t.JoinK + 30; i++)
            {
                double vx = into.X[i + 1] - into.X[i], vz = into.Z[i + 1] - into.Z[i], len2 = vx * vx + vz * vz;
                double u = len2 > 1e-9 ? Math.Clamp(((t.X[q] - into.X[i]) * vx + (t.Z[q] - into.Z[i]) * vz) / len2, 0, 1) : 0;
                double dx = t.X[q] - (into.X[i] + vx * u), dz = t.Z[q] - (into.Z[i] + vz * u), d = dx * dx + dz * dz;
                if (d >= near) continue;
                near = d; k = i; on = (float)u;
                half = (into.Width[i] + (into.Width[i + 1] - into.Width[i]) * (float)u) * 0.5f;
            }
            half = half * 1.2f + t.Width[q] * 0.5f + 1f;
            return near < half * half;
        }

        /// <summary>A side stream's level where it runs into its river: the river's, from where its bed comes over the river's on (v161:
        /// from its last point alone, on the river's middle, its water ran in over the river's, up to 8 m above it).</summary>
        private static void MeetLevel(RiverLine t)
        {
            var into = t.JoinTo;
            int last = t.Count - 1;
            if (into == null || t.JoinK >= into.Count) return;
            t.W[last] = Math.Min(t.W[last], into.W[t.JoinK]);
            for (int q = last - 1; q > 0 && Beside(t, q, out int k, out float on); q--)
            {
                float w = into.W[k] + (into.W[k + 1] - into.W[k]) * on;
                if (t.W[q] > w) t.W[q] = Math.Max(w, t.W[q + 1]);
            }
        }

        private const int GeoHangingFalls = 60, GeoHeadFalls = 30, GeoBedFalls = 150, GeoLowSteps = 400;
        private const float GeoLowStepSlope = 0.6f, GeoHeadReach = 1500f, GeoHeadMinDrop = 25f, GeoHeadMaxDrop = 160f;

        /// <summary>
        /// The waterfalls where the real islands have them (docs/essais/phase3.md sections 3.3 to 3.5; the player: « les
        /// cascades [...] somme toute artificielles dans leur placement et leur création (aspect géologique) »). On the real
        /// islands' surveys, their steps of 30 m and more stand at valley heads, at the end of hanging side streams, on sea
        /// cliffs and along the valleys where a river cuts through a hard lava bed; the game drew 1 700 steps down every steep
        /// reach of the Île Mère and 32 falls of drawn heights, 450 m apart:
        ///  * hanging side streams (up to 60): a side stream reaching a river that runs far below it leaps from the edge of
        ///    the main valley (its last 60 m as before, or its last 200 m plunging into a much deeper valley);
        ///  * the heads of the big valleys (the main stems reaching the sea 6 m wide or more, or 8 km long): their tallest drop
        ///    in their first 1.5 km gathered into one fall at the head wall, 25 to 160 m;
        ///  * hard lava beds: two to four per island, lying under its relief smoothed over 1.5 km at depths taken from how deep
        ///    its rivers run under that relief (between the 20th and the 60th percentiles: high in the valleys, where the real
        ///    islands' falls stand, 21 to 35 % of their height), 15 to 50 m thick, the thickness
        ///    wavering along the bed over a few kilometres: where a river cutting down reaches a bed, it falls by the bed's
        ///    thickness; at the same depth everywhere, neighbouring valleys have alike falls;
        ///  * on the steepest reaches only (60 % and more over 30 m), a few low steps (3 to 10 m, 40 to 150 m apart); white
        ///    water on the shader everywhere else.
        /// Never across a tributary junction, a lake or a glacier, nor within 120 m of another fall.
        /// </summary>
        private static void AddGeologicalFalls(IslandHydrology hy, List<RiverLine> tribs, TerrainSampler.Field field)
        {
            var index = new Dictionary<RiverLine, int>();
            for (int i = 0; i < hy.Rivers.Count; i++) index[hy.Rivers[i]] = i;
            // A plunge pool needs banks (v148, the player: « quitte à ne pas placer de cascade si ça peut pas l'être
            // naturellement »): round where the water lands, but where it flows on, the ground (and the valleys the other
            // rivers dig) must rise to the pool's level; a fall whose pool would spill over a hillside is not placed.
            int refused = 0;
            bool Held(RiverLine l, int p, int e, bool cascade)
            {
                int ri = index[l];
                float wTop = l.W[p], wBot = l.W[e];
                float H = Math.Max(2f, wTop - wBot), width = l.Width[p];
                float v0 = Math.Clamp(1.4f + width * 0.09f, 1.4f, 4f);
                float xLand = Math.Min(v0 * MathF.Sqrt(2f * H / 9.81f), (l.Along[e] - l.Along[p]) * 0.5f);
                float poolMin = width * 0.8f + 4f;   // (as CutFall)
                float poolR = cascade ? Math.Clamp(0.2f * H + 0.65f * width + 2f, width * 0.6f + 2.5f, Math.Max(18f, width * 0.6f + 2.5f))
                                      : Math.Min(Math.Max(0.28f * H + 0.8f * width + 3f, poolMin), Math.Max(40f, poolMin));
                int a0 = Math.Max(0, p - 2), b0 = Math.Min(l.Count - 1, p + 2);
                double tx = l.X[b0] - l.X[a0], tz = l.Z[b0] - l.Z[a0], tl = Math.Max(1e-6, Math.Sqrt(tx * tx + tz * tz));
                tx /= tl; tz /= tl;
                double px = l.X[p] + tx * (xLand + 0.25 * poolR), pz = l.Z[p] + tz * (xLand + 0.25 * poolR);
                // the way the water flows on: toward the river a pool's width below the foot
                int q = p;
                while (q + 1 < l.Count && l.Along[q] - l.Along[p] < xLand + poolR * 1.25f) q++;
                double ox = l.X[q] - px, oz = l.Z[q] - pz, ol = Math.Sqrt(ox * ox + oz * oz);
                if (ol < 1e-3) { ox = tx; oz = tz; } else { ox /= ol; oz /= ol; }
                for (int i = 0; i < 8; i++)
                {
                    double ang = i * Math.PI / 4.0, dx = Math.Cos(ang), dz = Math.Sin(ang);
                    if (dx * ox + dz * oz > 0.64) continue;   // (within 50 degrees of the outflow)
                    double x = px + dx * 0.85 * poolR, z = pz + dz * 0.85 * poolR;
                    if (!BankGround(hy, field, x, z, out float hb, out float lake) || hb <= 0.5f) continue;
                    float g = hy.GroundWithout(x, z, hb, ri, out float other);
                    if (!float.IsNegativeInfinity(other)) g = Math.Max(g, other);
                    if (Math.Max(g, lake) < wBot - 1f) { refused++; return false; }
                }
                // nor where another river runs beside it far above its gorge (v161): a side stream's fall, 50 m from where it joins a
                // steep river, dug its pool under that river's bed, left 15 to 60 m up in the air
                if (hy.RiverAbove(px, pz, ri, wBot, poolR)) { refused++; return false; }
                for (int k = p + 1; k <= e; k++)
                    if (hy.RiverAbove(l.X[k], l.Z[k], ri, Math.Min(l.W[k], wBot + 0.012f * (l.Along[e] - l.Along[k])), l.Width[k] * 0.5f)) { refused++; return false; }
                return true;
            }
            var joins = new List<(double x, double z)>();
            foreach (var t in tribs) joins.Add((t.X[t.Count - 1], t.Z[t.Count - 1]));
            bool Wet(double x, double z) => hy.SampleGrid(x, z, out _, out float ice, out float lm, out _) && (lm > 0.02f || ice > 0.1f);
            var lips = new List<(double x, double z)>();
            bool Crowded(double x, double z, double d)
            {
                foreach (var f in lips) if ((f.x - x) * (f.x - x) + (f.z - z) * (f.z - z) < d * d) return true;
                return false;
            }

            // ---- hanging side streams (the rule before v145, more of them)
            foreach (var t in tribs)
            {
                if (hy.ConfluenceFalls >= GeoHangingFalls || t.Still || t.Count < 8 || t.FallId != null) continue;
                int last = t.Count - 1;
                if (t.Width[last] < 0.8f) continue;
                // (a steep drop over its last 60 m, as before; or, the levels fitted to the banks having smoothed the
                // junction, a side stream plunging over its last 200 m into a valley far deeper than its own: the fall
                // stands back from the junction, its gorge down to it)
                int p = -1;
                for (int pass = 0; pass < 2 && p < 0; pass++)
                {
                    float reach = pass == 0 ? 60f : 200f, minDrop = pass == 0 ? ConfluenceMinDrop : 15f, minSlope = pass == 0 ? 0.15f : 0.12f;
                    int q = last;
                    while (q > 0 && t.Along[last] - t.Along[q] < reach) q--;
                    float run = t.Along[last] - t.Along[q];
                    float dropAll = t.W[q] - t.W[last];
                    if (dropAll < minDrop || dropAll < minSlope * run) continue;
                    float back = pass == 0 ? Math.Clamp(0.35f * dropAll + t.JoinWidth * 0.5f + 2f, 8f, 45f) : run;
                    int pp = last;
                    while (pp > 2 && t.Along[last] - t.Along[pp] < back) pp--;
                    if (pp >= 2 && t.W[pp] - t.W[last] >= ConfluenceMinDrop) p = pp;
                }
                if (p < 0) continue;
                double lx = t.X[p], lz = t.Z[p];
                if (Wet(lx, lz) || Wet(t.X[last], t.Z[last]) || Crowded(lx, lz, 150.0) || !Held(t, p, last, false)) continue;
                var cf = CutFall(t, p, last, (short)hy.Falls.Count);
                cf.Kind = FallKind.Confluence;
                hy.Falls.Add(cf);
                hy.Mists.Add(new MistPoint { X = cf.FootX, Z = cf.FootZ, Y = cf.Bottom, Size = Math.Clamp(cf.Width * 0.9f + cf.Height * 0.12f, 6f, 20f) });
                lips.Add((lx, lz));
                hy.ConfluenceFalls++;
            }

            // ---- the relief smoothed over 1.5 km, and how deep the rivers run under it
            int n = hy.N;
            var S = new float[n * n];
            for (int c = 0; c < S.Length; c++) S[c] = Math.Max(hy.Height[c], 0f);
            int rad = Math.Max(2, (int)Math.Round(1500.0 / hy.Cell / 1.7));   // (three box passes: about a Gaussian of 1.5 km)
            for (int pass = 0; pass < 3; pass++) BoxBlurRows(S, n, rad, true);
            for (int pass = 0; pass < 3; pass++) BoxBlurRows(S, n, rad, false);
            float SAt(double x, double z)
            {
                double fx = Math.Clamp((x - hy.X0) / hy.Cell - 0.5, 0.0, n - 1.001), fz = Math.Clamp((z - hy.Z0) / hy.Cell - 0.5, 0.0, n - 1.001);
                int i = (int)fx, j = (int)fz;
                float tx = (float)(fx - i), tz = (float)(fz - j);
                int k = j * n + i;
                float a = S[k] + (S[k + 1] - S[k]) * tx, b = S[k + n] + (S[k + n + 1] - S[k + n]) * tx;
                return a + (b - a) * tz;
            }
            var depths = new List<float>();
            foreach (var line in hy.Rivers)
            {
                if (line.Still) continue;
                for (int k = 0; k < line.Count; k += 3)
                {
                    float d = SAt(line.X[k], line.Z[k]) - line.W[k];
                    if (d > 5f && line.W[k] > 10f) depths.Add(d);
                }
            }
            depths.Sort();
            uint seed = (uint)(hy.Gx * 73856093) ^ (uint)(hy.Gz * 19349663) ^ 0x5bd1e995u;
            float U(uint salt) => (FallHash(seed ^ (salt * 0x9E3779B1u)) & 0xFFFFFF) / 16777216f;
            int nb = 2 + Math.Min(2, (int)(U(1) * 3f));
            var beds = new List<(float depth, float thick, uint salt)>();
            if (depths.Count > 50)
                for (int b = 0; b < nb; b++)
                {
                    float q = 0.2f + 0.4f * b / (nb - 1) + (U(10u + (uint)b) - 0.5f) * 0.08f;
                    float depth = depths[(int)(Math.Clamp(q, 0.15f, 0.7f) * (depths.Count - 1))];
                    beds.Add((depth, 15f + 35f * U(20u + (uint)b), 30u + (uint)b));
                }
            float Thick(int b, double x, double z) => beds[b].thick * (0.7f + 0.6f * FallNoise(x / 2500.0, z / 2500.0, seed ^ beds[b].salt));

            // ---- candidates: the heads of the big valleys, then where a river reaches a bed
            var cands = new List<(RiverLine line, int p, int e, float score)>();
            foreach (var line in hy.Rivers)
            {
                if (line.Still || line.Count < 12) continue;
                float total = line.Along[line.Count - 1];
                if (!((line.ToSea && line.Width[line.Count - 1] >= 6f) || total >= 8000f)) continue;
                int bp = -1, be = -1;
                float bd = 0f;
                for (int p = 2; p < line.Count - 2 && line.Along[p] <= GeoHeadReach; p++)
                {
                    if (line.Along[p] < 40f || line.W[p] < 20f || line.Braid[p] > 0.05f) continue;
                    int e = p;
                    while (e + 1 < line.Count && line.Along[e + 1] - line.Along[p] <= FallMaxRun && line.W[p] - line.W[e] < GeoHeadMaxDrop) e++;
                    float drop = line.W[p] - line.W[e], run = line.Along[e] - line.Along[p];
                    if (drop > bd && drop >= GeoHeadMinDrop && drop >= 0.15f * run && total - line.Along[e] > 40f) { bd = drop; bp = p; be = e; }
                }
                if (bp >= 0) cands.Add((line, bp, be, 1000f + bd));
            }
            foreach (var line in hy.Rivers)
            {
                if (line.Still || line.Count < 12 || beds.Count == 0) continue;
                float total = line.Along[line.Count - 1];
                float iPrev = SAt(line.X[0], line.Z[0]) - line.W[0];
                for (int p = 1; p < line.Count - 2; p++)
                {
                    float iHere = SAt(line.X[p], line.Z[p]) - line.W[p];
                    for (int b = 0; b < beds.Count; b++)
                    {
                        float d = beds[b].depth;
                        if (!(iPrev < d && iHere >= d)) continue;
                        if (line.Along[p] < 80f || line.W[p] < 15f || line.Width[p] < 1.2f || line.Braid[p] > 0.05f) continue;
                        float target = Thick(b, line.X[p], line.Z[p]);
                        int e = p;
                        while (e + 1 < line.Count && line.Along[e + 1] - line.Along[p] <= FallMaxRun && line.W[p] - line.W[e] < target) e++;
                        float drop = line.W[p] - line.W[e], run = line.Along[e] - line.Along[p];
                        if (drop < Math.Max(10f, 0.6f * target) || drop < FallMinSlope * run || total - line.Along[e] < 40f) continue;
                        cands.Add((line, p, e, drop));
                    }
                    iPrev = iHere;
                }
            }
            cands.Sort((a, b) => b.score.CompareTo(a.score));
            var chosen = new Dictionary<RiverLine, List<(int p, int e)>>();
            bool Pick(RiverLine l, int p, int e, double spacing)
            {
                double lx = l.X[p], lz = l.Z[p];
                if (Crowded(lx, lz, spacing)) return false;
                if (chosen.TryGetValue(l, out var same))
                    foreach (var (p0, e0) in same) if (p <= e0 + 2 && p0 <= e + 2) return false;
                int up = p;
                while (up > 0 && l.Along[p] - l.Along[up] < 60f) up--;
                if (Wet(lx, lz) || Wet(l.X[up], l.Z[up]) || Wet(l.X[e], l.Z[e])) return false;
                for (int k = p; k <= e; k++)
                {
                    float r = l.Width[k] + 30f;
                    foreach (var j in joins)
                        if ((j.x - l.X[k]) * (j.x - l.X[k]) + (j.z - l.Z[k]) * (j.z - l.Z[k]) < r * r) return false;
                }
                if (!Held(l, p, e, false)) return false;
                if (!chosen.TryGetValue(l, out var lst)) chosen[l] = lst = new List<(int, int)>();
                lst.Add((p, e));
                lips.Add((lx, lz));
                return true;
            }
            int nHead = 0, nBed = 0;
            foreach (var c in cands)
            {
                bool head = c.score >= 1000f;
                if (head ? nHead >= GeoHeadFalls : nBed >= GeoBedFalls) continue;
                if (Pick(c.line, c.p, c.e, 120.0)) { if (head) nHead++; else nBed++; }
            }
            // (cut river by river, each from downstream up: the indices of the falls still to cut stay valid)
            foreach (var line in hy.Rivers)
            {
                if (!chosen.TryGetValue(line, out var lst)) continue;
                lst.Sort((a, b) => b.p.CompareTo(a.p));
                foreach (var (p, e) in lst)
                {
                    var f = CutFall(line, p, e, (short)hy.Falls.Count);
                    hy.Falls.Add(f);
                    float size = Math.Clamp(f.Width * 0.9f + f.Height * 0.12f, 8f, 26f);
                    hy.Mists.Add(new MistPoint { X = f.FootX, Z = f.FootZ, Y = f.Bottom, Size = size });
                    hy.Mists.Add(new MistPoint { X = f.PoolX + f.Tx * f.PoolR * 0.45, Z = f.PoolZ + f.Tz * f.PoolR * 0.45, Y = f.Bottom, Size = size * 0.7f });
                }
            }

            // ---- the steepest reaches only: a few low steps, irregular, far apart (white water on the rest)
            var steps = new List<(RiverLine line, int p, int e, float score)>();
            foreach (var line in hy.Rivers)
            {
                if (line.Still || line.Count < 12) continue;
                float total = line.Along[line.Count - 1];
                long seedL = (long)Math.Floor(line.X[0]) * 83492791L ^ (long)Math.Floor(line.Z[0]) * 2654435761L;
                float Rnd(int k, int salt) => (FallHash((uint)(seedL ^ (long)k * 0x9E3779B1L ^ (long)salt * 0x85EBCA77L)) & 0xFFFFFF) / 16777216f;
                bool FallNear(int a, int b)
                {
                    if (line.FallId == null) return false;
                    for (int q = Math.Max(0, a - 6); q <= Math.Min(line.Count - 1, b + 6); q++) if (line.FallId[q] >= 0) return true;
                    return false;
                }
                int k = 0;
                while (k < line.Count - 2)
                {
                    int k30 = k;
                    while (k30 < line.Count - 1 && line.Along[k30] - line.Along[k] < 30f) k30++;
                    float run30 = line.Along[k30] - line.Along[k];
                    float sl = run30 > 1f ? (line.W[k] - line.W[k30]) / run30 : 0f;
                    if (sl < GeoLowStepSlope || line.Width[k] < 3f || line.W[k] < 20f || line.Along[k] < 60f || total - line.Along[k] < 60f || FallNear(k, k30))
                    { k++; continue; }
                    float target = Math.Clamp(sl * (5f + 8f * Rnd(k, 1) * Rnd(k, 1)), 3f, 10f);
                    int e = k;
                    while (e + 1 < line.Count && line.W[k] - line.W[e] < target && line.Along[e + 1] - line.Along[k] <= 40f) e++;
                    bool ok = line.W[k] - line.W[e] >= 2.5f && e > k && !FallNear(k, e) && total - line.Along[e] > 40f
                              && !Wet(line.X[k], line.Z[k]) && !Wet(line.X[e], line.Z[e]) && !Crowded(line.X[k], line.Z[k], 60.0);
                    for (int q = k; q <= e + 1 && q < line.Count && ok; q++)
                    {
                        float rr = line.Width[q] * 0.5f + 12f;
                        foreach (var j in joins)
                            if ((j.x - line.X[q]) * (j.x - line.X[q]) + (j.z - line.Z[q]) * (j.z - line.Z[q]) < rr * rr) { ok = false; break; }
                    }
                    if (ok) steps.Add((line, k, e, sl * MathF.Sqrt(line.Width[k])));
                    float gap = 40f + 110f * Rnd(k, 2) * Rnd(k, 2);
                    int nk = Math.Max(e + 1, k + 1);
                    while (nk < line.Count - 1 && line.Along[nk] - line.Along[e] < gap) nk++;
                    k = nk;
                }
            }
            steps.Sort((a, b) => b.score.CompareTo(a.score));
            var byLine = new Dictionary<RiverLine, List<(int p, int e)>>();
            int nSteps = 0;
            foreach (var c in steps)
            {
                if (nSteps >= GeoLowSteps) break;
                if (!Held(c.line, c.p, c.e, true)) continue;
                if (!byLine.TryGetValue(c.line, out var lst)) byLine[c.line] = lst = new List<(int, int)>();
                lst.Add((c.p, c.e));
                nSteps++;
            }
            foreach (var line in hy.Rivers)
            {
                if (!byLine.TryGetValue(line, out var picks)) continue;
                picks.Sort((a, b) => b.p.CompareTo(a.p));
                foreach (var (p, e) in picks)
                {
                    var f = CutFall(line, p, e, (short)hy.Falls.Count, true);
                    hy.Falls.Add(f);
                    if (f.Height >= 6f)
                        hy.Mists.Add(new MistPoint { X = f.FootX, Z = f.FootZ, Y = f.Bottom, Size = Math.Clamp(f.Width * 0.7f + f.Height * 0.1f, 5f, 12f) });
                }
            }
            hy.Cascades = nSteps;
            hy.FitStats += $"; fall places left out, their pool not held: {refused}";
        }

        /// <summary>A box blur of radius <paramref name="r"/> cells along the rows (or the columns), in place.</summary>
        private static void BoxBlurRows(float[] a, int n, int r, bool rows)
        {
            // (two threads at most: the island's rivers are worked out while the game runs, on a phone's few fast cores)
            Parallel.For(0, n, new ParallelOptions { MaxDegreeOfParallelism = 2 }, line =>
            {
                var buf = new float[n];
                for (int i = 0; i < n; i++) buf[i] = rows ? a[line * n + i] : a[i * n + line];
                double acc = 0;
                int cnt = 0;
                for (int i = 0; i <= Math.Min(r, n - 1); i++) { acc += buf[i]; cnt++; }
                for (int i = 0; i < n; i++)
                {
                    float v = (float)(acc / cnt);
                    if (rows) a[line * n + i] = v; else a[i * n + line] = v;
                    int add = i + r + 1, rem = i - r;
                    if (add < n) { acc += buf[add]; cnt++; }
                    if (rem >= 0) { acc -= buf[rem]; cnt--; }
                }
            });
        }

        private static uint FallHash(uint h)
        {
            h ^= h >> 16; h *= 0x7feb352du; h ^= h >> 15; h *= 0x846ca68bu; h ^= h >> 16;
            return h;
        }

        /// <summary>Smooth value noise in 0..1 (cell size 1), the same for a seed.</summary>
        private static float FallNoise(double x, double z, uint seed)
        {
            int ix = (int)Math.Floor(x), iz = (int)Math.Floor(z);
            float tx = (float)(x - ix), tz = (float)(z - iz);
            tx = tx * tx * (3f - 2f * tx); tz = tz * tz * (3f - 2f * tz);
            float V(int a, int b) => (FallHash(seed ^ (uint)(a * 374761393) ^ (uint)(b * 668265263)) & 0xFFFF) / 65535f;
            float v0 = V(ix, iz) + (V(ix + 1, iz) - V(ix, iz)) * tx, v1 = V(ix, iz + 1) + (V(ix + 1, iz + 1) - V(ix, iz + 1)) * tx;
            return v0 + (v1 - v0) * tz;
        }

        /// <summary>The waterfalls as they were placed before v145 (TD_GEN=chutesvieilles, the probes' before / after).</summary>
        private static void AddFallsOld(IslandHydrology hy, List<RiverLine> tribs)
        {
            var joins = new List<(double x, double z)>();
            foreach (var t in tribs) joins.Add((t.X[t.Count - 1], t.Z[t.Count - 1]));
            bool Wet(double x, double z) => hy.SampleGrid(x, z, out _, out float ice, out float lm, out _) && (lm > 0.02f || ice > 0.1f);

            // Hanging tributaries: a side stream reaching a river that runs far below it (a deep main valley, or a
            // level cut down to fit its banks) plunged down a steep chute over its last metres. It leaps instead: a
            // fall from the edge of the main valley into a pool beside the river, as side valleys do.
            var confLips = new List<(double x, double z)>();
            foreach (var t in tribs)
            {
                if (confLips.Count >= MaxConfluenceFalls || t.Still || t.Count < 8 || t.FallId != null) continue;
                int last = t.Count - 1;
                int q = last;
                while (q > 0 && t.Along[last] - t.Along[q] < 60f) q--;
                float run = t.Along[last] - t.Along[q];
                float dropAll = t.W[q] - t.W[last];
                if (dropAll < ConfluenceMinDrop || dropAll < 0.15f * run || t.Width[last] < 0.8f) continue;
                // The lip where the stream reaches the main valley's wall, about half the drop's wall width away.
                float back = Math.Clamp(0.35f * dropAll + t.JoinWidth * 0.5f + 2f, 8f, 45f);
                int p = last;
                while (p > 2 && t.Along[last] - t.Along[p] < back) p--;
                if (p < 2 || t.W[p] - t.W[last] < ConfluenceMinDrop) continue;
                double lx = t.X[p], lz = t.Z[p];
                if (Wet(lx, lz) || Wet(t.X[last], t.Z[last])) continue;
                bool crowded = false;
                foreach (var c in confLips) if ((c.x - lx) * (c.x - lx) + (c.z - lz) * (c.z - lz) < 150.0 * 150.0) { crowded = true; break; }
                if (crowded) continue;
                var cf = CutFall(t, p, last, (short)hy.Falls.Count);
                cf.Kind = FallKind.Confluence;
                hy.Falls.Add(cf);
                hy.Mists.Add(new MistPoint { X = cf.FootX, Z = cf.FootZ, Y = cf.Bottom, Size = Math.Clamp(cf.Width * 0.9f + cf.Height * 0.12f, 6f, 20f) });
                confLips.Add((lx, lz));
            }
            hy.ConfluenceFalls = confLips.Count;
            var grand = new List<(RiverLine line, int p, int e, float score)>();
            var varied = new List<(RiverLine line, int p, int e, float score)>();
            foreach (var line in hy.Rivers)
            {
                if (line.Still || line.Count < 12) continue;
                float total = line.Along[line.Count - 1];
                long seedL = (long)Math.Floor(line.X[0]) * 73856093L ^ (long)Math.Floor(line.Z[0]) * 19349663L;
                for (int p = 2; p < line.Count - 2; p++)
                {
                    if (line.Along[p] < 80f || total - line.Along[p] < 140f) continue;
                    if (line.W[p] < 20f || line.Width[p] < 2.5f || line.Braid[p] > 0.05f) continue;
                    float wf = 0.4f + 0.6f * Math.Min(1f, line.Width[p] / 10f);
                    uint hsh = (uint)(seedL ^ (long)p * 83492791L);
                    hsh ^= hsh >> 16; hsh *= 0x7feb352du; hsh ^= hsh >> 15; hsh *= 0x846ca68bu; hsh ^= hsh >> 16;
                    float u1 = (hsh & 0xFFFF) / 65536f, u2 = (hsh >> 16) / 65536f;
                    // Grand fall: as much drop as the reach gives. Varied fall: a drawn height, mostly modest.
                    float target = FallMinDrop * MathF.Pow(FallMaxDrop / FallMinDrop, u1 * u1);
                    for (int tier = 0; tier < 2; tier++)
                    {
                        float maxDrop = tier == 0 ? FallMaxDrop : target;
                        int e = p;
                        while (e + 1 < line.Count && line.Along[e + 1] - line.Along[p] <= FallMaxRun && line.W[p] - line.W[e] < maxDrop) e++;
                        float drop = line.W[p] - line.W[e], run = line.Along[e] - line.Along[p];
                        if (drop < FallMinDrop || drop < FallMinSlope * run || total - line.Along[e] < 40f) continue;
                        if (tier == 0) { if (line.Width[p] >= 5f) grand.Add((line, p, e, drop * wf)); }
                        else varied.Add((line, p, e, wf * (0.5f + u2)));
                    }
                }
            }
            grand.Sort((a, b) => b.score.CompareTo(a.score));
            varied.Sort((a, b) => b.score.CompareTo(a.score));
            var chosen = new Dictionary<RiverLine, List<(int p, int e)>>();
            var lips = new List<(double x, double z)>();
            bool Pick((RiverLine line, int p, int e, float score) c, double spacing)
            {
                var l = c.line;
                double lx = l.X[c.p], lz = l.Z[c.p];
                foreach (var f in lips)
                    if ((f.x - lx) * (f.x - lx) + (f.z - lz) * (f.z - lz) < spacing * spacing) return false;
                foreach (var f in confLips)
                    if ((f.x - lx) * (f.x - lx) + (f.z - lz) * (f.z - lz) < 150.0 * 150.0) return false;
                if (chosen.TryGetValue(l, out var same))
                    foreach (var (p0, e0) in same) if (c.p <= e0 + 2 && p0 <= c.e + 2) return false;
                int up = c.p;
                while (up > 0 && l.Along[c.p] - l.Along[up] < 60f) up--;
                if (Wet(lx, lz) || Wet(l.X[up], l.Z[up]) || Wet(l.X[c.e], l.Z[c.e])) return false;
                for (int k = c.p; k <= c.e; k++)
                {
                    float r = l.Width[k] + 30f;
                    foreach (var j in joins)
                        if ((j.x - l.X[k]) * (j.x - l.X[k]) + (j.z - l.Z[k]) * (j.z - l.Z[k]) < r * r) return false;
                }
                if (!chosen.TryGetValue(l, out var lst)) chosen[l] = lst = new List<(int, int)>();
                lst.Add((c.p, c.e));
                lips.Add((lx, lz));
                return true;
            }
            int nGrand = 0;
            foreach (var c in grand) { if (nGrand >= GrandFalls) break; if (Pick(c, GrandSpacing)) nGrand++; }
            foreach (var c in varied) { if (lips.Count >= MaxFalls) break; Pick(c, FallSpacing); }
            // Cut them river by river (in river order: deterministic), each from downstream up so the indices
            // of the falls still to cut stay valid.
            foreach (var line in hy.Rivers)
            {
                if (!chosen.TryGetValue(line, out var lst)) continue;
                lst.Sort((a, b) => b.p.CompareTo(a.p));
                foreach (var (p, e) in lst)
                {
                    var f = CutFall(line, p, e, (short)hy.Falls.Count);
                    hy.Falls.Add(f);
                    float size = Math.Clamp(f.Width * 0.9f + f.Height * 0.12f, 8f, 26f);
                    hy.Mists.Add(new MistPoint { X = f.FootX, Z = f.FootZ, Y = f.Bottom, Size = size });
                    hy.Mists.Add(new MistPoint { X = f.PoolX + f.Tx * f.PoolR * 0.45, Z = f.PoolZ + f.Tz * f.PoolR * 0.45, Y = f.Bottom, Size = size * 0.7f });
                }
            }

            // Steep reaches: a smooth chute of white water down a 20-50 % slope read as a water slide. A run of small
            // falls instead, each into its pool with a short level run below it, and stretches of rapids between
            // them; drop and gap drawn for each (mostly 4-7 m, a few up to 12 m; 0-35 m of rapids): irregular, not
            // a flight of terraces. Never across a junction (the tributary would hang) nor next to another fall.
            // Candidates on every line first, then the most "water slide" ones kept (steepest, widest): an island asks for
            // thousands, the count is capped.
            var cands = new List<(RiverLine line, int p, int e, float score)>();
            foreach (var line in hy.Rivers)
            {
                if (line.Still || line.Count < 12) continue;
                float total = line.Along[line.Count - 1];
                long seedL = (long)Math.Floor(line.X[0]) * 83492791L ^ (long)Math.Floor(line.Z[0]) * 2654435761L;
                float Rnd(int k, int salt)
                {
                    uint hh = (uint)(seedL ^ (long)k * 0x9E3779B1L ^ (long)salt * 0x85EBCA77L);
                    hh ^= hh >> 16; hh *= 0x7feb352du; hh ^= hh >> 15; hh *= 0x846ca68bu; hh ^= hh >> 16;
                    return (hh & 0xFFFFFF) / 16777216f;
                }
                bool FallNear(int a, int b)
                {
                    if (line.FallId == null) return false;
                    for (int q = Math.Max(0, a - 3); q <= Math.Min(line.Count - 1, b + 3); q++) if (line.FallId[q] >= 0) return true;
                    return false;
                }
                int k = 0;
                while (k < line.Count - 2)
                {
                    int k30 = k;
                    while (k30 < line.Count - 1 && line.Along[k30] - line.Along[k] < 30f) k30++;
                    float run30 = line.Along[k30] - line.Along[k];
                    float sl = run30 > 1f ? (line.W[k] - line.W[k30]) / run30 : 0f;
                    if (sl < CascadeMinSlope || line.Width[k] < 3f || line.W[k] < 20f || line.Along[k] < 60f || total - line.Along[k] < 60f || FallNear(k, k30))
                    { k++; continue; }
                    float u1 = Rnd(k, 1), u2 = Rnd(k, 2);
                    // Steeper reaches, taller steps (a 80 % slope dropped 12 m in one segment: no room for a fall).
                    float target = Math.Clamp(sl * (20f + 40f * u1 * u1), 6f, 45f);
                    int e = k;
                    while (e + 1 < line.Count && line.W[k] - line.W[e] < target && line.Along[e + 1] - line.Along[k] <= 90f) e++;
                    bool okc = line.W[k] - line.W[e] >= 3.5f && e > k && !FallNear(k, e) && total - line.Along[e] > 40f
                               && !Wet(line.X[k], line.Z[k]) && !Wet(line.X[e], line.Z[e]);
                    // Fairly straight from 40 m above the lip to the end of the step: the gorge below a fall cut into the
                    // banks of the reach above it where the torrent bent back alongside.
                    if (okc)
                    {
                        int k0 = k;
                        while (k0 > 0 && line.Along[k] - line.Along[k0] < 40f) k0--;
                        double ax = line.X[k] - line.X[k0], az = line.Z[k] - line.Z[k0];
                        double bx = line.X[e] - line.X[k], bz = line.Z[e] - line.Z[k];
                        double la = Math.Sqrt(ax * ax + az * az), lb = Math.Sqrt(bx * bx + bz * bz);
                        okc = la > 1e-3 && lb > 1e-3 && (ax * bx + az * bz) / (la * lb) > 0.9;   // < ~25 degrees
                    }
                    // (a step must not span a junction: the tributary would hang above the lowered pool)
                    for (int q = k; q <= e + 1 && q < line.Count && okc; q++)
                    {
                        float rr = line.Width[q] * 0.5f + 12f;
                        foreach (var j in joins)
                            if ((j.x - line.X[q]) * (j.x - line.X[q]) + (j.z - line.Z[q]) * (j.z - line.Z[q]) < rr * rr) { okc = false; break; }
                    }
                    if (okc)
                        foreach (var c in confLips)
                            if ((c.x - line.X[k]) * (c.x - line.X[k]) + (c.z - line.Z[k]) * (c.z - line.Z[k]) < 30.0 * 30.0) { okc = false; break; }
                    if (!okc) { k = Math.Max(k + 1, e); continue; }
                    float run = Math.Max(1f, line.Along[e] - line.Along[k]);
                    float stepSl = Math.Min((line.W[k] - line.W[e]) / run, 1.5f);
                    if (stepSl < CascadeMinSlope * 0.9f) { k = Math.Max(k + 1, e); continue; }
                    cands.Add((line, k, e, stepSl * stepSl * MathF.Sqrt(line.Width[k])));   // the steepest first
                    float gap = 10f + 50f * u2 * u2;
                    int nk = e + 1;
                    while (nk < line.Count - 1 && line.Along[nk] - line.Along[e] < gap) nk++;
                    k = nk;
                }
            }
            cands.Sort((a, b) => b.score.CompareTo(a.score));
            var byLine = new Dictionary<RiverLine, List<(int p, int e)>>();
            int nCasc = 0;
            foreach (var c in cands)
            {
                if (nCasc >= MaxCascades) break;
                if (!byLine.TryGetValue(c.line, out var lst)) byLine[c.line] = lst = new List<(int, int)>();
                lst.Add((c.p, c.e));
                nCasc++;
            }
            foreach (var line in hy.Rivers)   // river order: deterministic
            {
                if (!byLine.TryGetValue(line, out var picks)) continue;
                picks.Sort((a, b) => b.p.CompareTo(a.p));   // downstream first: the indices upstream stay valid
                foreach (var (p, e) in picks)
                {
                    var f = CutFall(line, p, e, (short)hy.Falls.Count, true);
                    hy.Falls.Add(f);
                    if (f.Height >= 8f)
                        hy.Mists.Add(new MistPoint { X = f.FootX, Z = f.FootZ, Y = f.Bottom, Size = Math.Clamp(f.Width * 0.7f + f.Height * 0.1f, 5f, 14f) });
                }
            }
            hy.Cascades = nCasc;
        }

        /// <summary>
        /// Gathers the drop of points p..e of a river into one fall at p: lip, free-falling curtain (water
        /// level on a parabola, bed at the pool level), then the gorge floor, nearly level, down to e.
        /// </summary>
        private static Waterfall CutFall(RiverLine line, int p, int e, short id, bool cascade = false)
        {
            const float FloorSlope = 0.012f;
            int n = line.Count;
            var w0 = line.Orig ?? (float[])line.W.Clone();
            var bed = line.Bed ?? (float[])line.W.Clone();
            var ids = line.FallId;
            if (ids == null) { ids = new short[n]; Array.Fill(ids, (short)-1); }
            float wTop = line.W[p], alongP = line.Along[p], alongE = line.Along[e], wE = line.W[e];
            float Interp(float[] a, float s)
            {
                int k = p;
                while (k + 1 < n && line.Along[k + 1] < s) k++;
                if (k + 1 >= n) return a[n - 1];
                float t = Math.Clamp((s - line.Along[k]) / Math.Max(1e-3f, line.Along[k + 1] - line.Along[k]), 0f, 1f);
                return a[k] + (a[k + 1] - a[k]) * t;
            }
            float Floor(float s) => Math.Min(Interp(line.W, s), wE + FloorSlope * (alongE - s));

            int a0 = Math.Max(0, p - 2), b0 = Math.Min(n - 1, p + 2);
            double tx = line.X[b0] - line.X[a0], tz = line.Z[b0] - line.Z[a0];
            double tl = Math.Max(1e-6, Math.Sqrt(tx * tx + tz * tz)); tx /= tl; tz /= tl;
            float width = line.Width[p];
            float v0 = Math.Clamp(1.4f + width * 0.09f, 1.4f, 4f);   // speed over the lip (m/s)
            float xLand = 4f, wBot = wTop, H = 2f;
            for (int it = 0; it < 3; it++)
            {
                wBot = Floor(alongP + xLand);
                H = Math.Max(2f, wTop - wBot);
                xLand = Math.Min(v0 * MathF.Sqrt(2f * H / 9.81f), (alongE - alongP) * 0.5f);
            }
            float poolMin = width * 0.8f + 4f;   // wider than the river, whatever its size
            float poolR = cascade ? Math.Clamp(0.2f * H + 0.65f * width + 2f, width * 0.6f + 2.5f, Math.Max(18f, width * 0.6f + 2.5f))   // small step: a modest pool
                                  : Math.Min(Math.Max(0.28f * H + 0.8f * width + 3f, poolMin), Math.Max(40f, poolMin));
            double lipX = line.X[p], lipZ = line.Z[p];
            int nc = Math.Clamp((int)(H / 5f), 5, 12);

            int cap = n + nc;
            var X = new List<double>(cap); var Z = new List<double>(cap); var W = new List<float>(cap); var Wd = new List<float>(cap);
            var Fo = new List<float>(cap); var Br = new List<float>(cap); var Bd = new List<float>(cap); var Og = new List<float>(cap);
            var Id = new List<short>(cap);
            void Add(double x, double z, float w, float wd, float fo, float br, float bd, float og, short i)
            {
                X.Add(x); Z.Add(z); W.Add(w); Wd.Add(wd); Fo.Add(fo); Br.Add(br); Bd.Add(bd); Og.Add(og); Id.Add(i);
            }
            for (int k = 0; k < p; k++)
            {
                float up = alongP - line.Along[k];   // the river quickens toward the lip
                float fo = up < 30f ? Math.Max(line.Foam[k], 0.45f * (1f - up / 30f)) : line.Foam[k];
                Add(line.X[k], line.Z[k], line.W[k], line.Width[k], fo, line.Braid[k], bed[k], w0[k], ids[k]);
            }
            Add(lipX, lipZ, wTop, width, Math.Max(line.Foam[p], 0.5f), 0f, wTop, w0[p], id);
            // The curtain: free fall from the lip (distance grows with t, the drop with t^2), spreading a little.
            for (int i = 1; i <= nc; i++)
            {
                float u = (float)i / nc;
                float xo = xLand * u, yo = H * u * u;
                Add(lipX + tx * xo, lipZ + tz * xo, wTop - yo, width * (1f + 0.3f * u), 1f, 0f, wBot, Interp(w0, alongP + xo), id);
            }
            // Below the foot: the gorge, then the river as it was.
            float footS = alongP + xLand;
            int k1 = p + 1;
            while (k1 < n && line.Along[k1] <= footS + 1.5f) k1++;
            for (int k = k1; k < n; k++)
            {
                bool g = k <= e;
                float lvl = g ? Floor(line.Along[k]) : line.W[k];
                // (a small step's white water settles within its pool: calm blue water between the steps of a run)
                float fo = Math.Max(line.Foam[k], Math.Max(0f, 1f - (line.Along[k] - footS) / (cascade ? poolR + 5f : poolR * 2f + 15f)));
                Add(line.X[k], line.Z[k], lvl, line.Width[k], fo, g ? 0f : line.Braid[k], g ? lvl : bed[k], w0[k], g ? id : ids[k]);
            }
            int m = X.Count;
            line.X = X.ToArray(); line.Z = Z.ToArray(); line.W = W.ToArray(); line.Width = Wd.ToArray();
            line.Foam = Fo.ToArray(); line.Braid = Br.ToArray(); line.Bed = Bd.ToArray(); line.Orig = Og.ToArray(); line.FallId = Id.ToArray();
            line.Slope = new float[m]; line.Along = new float[m]; line.Curv = new float[m];
            FinishLine(line);
            RiverForm.Forget(line);   // (the falls' pools asked the ground with the river as it was)
            return new Waterfall
            {
                LipX = lipX, LipZ = lipZ, Tx = tx, Tz = tz,
                FootX = lipX + tx * xLand, FootZ = lipZ + tz * xLand,
                PoolX = lipX + tx * (xLand + 0.25 * poolR), PoolZ = lipZ + tz * (xLand + 0.25 * poolR),
                Top = wTop, Bottom = wBot, Width = width, PoolR = poolR, Reach = xLand,
                Kind = cascade ? FallKind.CascadeStep : FallKind.Single,
            };
        }

        private static RiverLine MakeLine(IslandHydrology hy, List<int> cells, float[] wl, float[] area, float[] h, bool spring, int[] stemId, int myStem)
        {
            int n = hy.N;
            int m = cells.Count;
            var px = new double[m]; var pz = new double[m]; var pw = new float[m]; var pa = new float[m];
            for (int k = 0; k < m; k++)
            {
                int c = cells[k];
                px[k] = hy.X0 + (c % n + 0.5) * hy.Cell;
                pz[k] = hy.Z0 + (c / n + 0.5) * hy.Cell;
                pw[k] = wl[c];
                pa[k] = area[c];
            }
            // The last point is the junction / lake / sea: keep its area from the stream itself.
            // Cells in the lake / sea (start and end extensions) take the width of the nearest river cell.
            {
                bool W_(int c) => hy.Lake[c] != 0 || h[c] <= 0f;
                int fl = 0; while (fl < m - 1 && W_(cells[fl])) fl++;
                int ll = m - 1; while (ll > 0 && W_(cells[ll])) ll--;
                for (int k = 0; k < fl; k++) pa[k] = pa[fl];
                for (int k = ll + 1; k < m; k++) pa[k] = Math.Min(pa[ll] * 1.05f, Math.Max(pa[k], pa[ll]));
                for (int k = ll + 1; k < m; k++) if (h[cells[k]] <= 0f) pw[k] = 0f;
            }
            // Chaikin smoothing (twice), endpoints kept: removes the grid zigzag.
            for (int pass = 0; pass < 2; pass++)
            {
                int mm = px.Length;
                var nx = new double[2 * mm - 2]; var nz = new double[2 * mm - 2]; var nw = new float[2 * mm - 2]; var na = new float[2 * mm - 2];
                int o = 0;
                nx[o] = px[0]; nz[o] = pz[0]; nw[o] = pw[0]; na[o] = pa[0]; o++;
                for (int k = 0; k < mm - 1; k++)
                {
                    if (k > 0) { nx[o] = px[k] * 0.75 + px[k + 1] * 0.25; nz[o] = pz[k] * 0.75 + pz[k + 1] * 0.25; nw[o] = pw[k] * 0.75f + pw[k + 1] * 0.25f; na[o] = pa[k] * 0.75f + pa[k + 1] * 0.25f; o++; }
                    if (k < mm - 2) { nx[o] = px[k] * 0.25 + px[k + 1] * 0.75; nz[o] = pz[k] * 0.25 + pz[k + 1] * 0.75; nw[o] = pw[k] * 0.25f + pw[k + 1] * 0.75f; na[o] = pa[k] * 0.25f + pa[k + 1] * 0.75f; o++; }
                }
                nx[o] = px[mm - 1]; nz[o] = pz[mm - 1]; nw[o] = pw[mm - 1]; na[o] = pa[mm - 1]; o++;
                Array.Resize(ref nx, o); Array.Resize(ref nz, o); Array.Resize(ref nw, o); Array.Resize(ref na, o);
                px = nx; pz = nz; pw = nw; pa = na;
            }

            // Uniform resampling (meanders need regular points).
            var len = new double[px.Length];
            for (int k = 1; k < px.Length; k++) len[k] = len[k - 1] + Math.Sqrt((px[k] - px[k - 1]) * (px[k] - px[k - 1]) + (pz[k] - pz[k - 1]) * (pz[k] - pz[k - 1]));
            double total = len[^1];
            double ds = Math.Clamp(hy.Cell * 0.25, 6.0, 16.0);
            int cnt = Math.Max(2, (int)Math.Ceiling(total / ds) + 1);
            var rx = new double[cnt]; var rz = new double[cnt]; var rw = new float[cnt]; var ra = new float[cnt]; var rs = new float[cnt];
            int seg = 0;
            for (int k = 0; k < cnt; k++)
            {
                double t = total * k / (cnt - 1);
                while (seg < px.Length - 2 && len[seg + 1] < t) seg++;
                double l0 = len[seg], l1 = len[seg + 1];
                double f = l1 > l0 ? Math.Clamp((t - l0) / (l1 - l0), 0, 1) : 0;
                rx[k] = px[seg] + (px[seg + 1] - px[seg]) * f;
                rz[k] = pz[seg] + (pz[seg + 1] - pz[seg]) * f;
                rw[k] = pw[seg] + (pw[seg + 1] - pw[seg]) * (float)f;
                ra[k] = pa[seg] + (pa[seg + 1] - pa[seg]) * (float)f;
                rs[k] = (float)t;
            }

            // ---- along the grid path: slope, width, braided reaches ----
            uint seed = (uint)((long)Math.Floor(rx[0]) * 73856093 ^ (long)Math.Floor(rz[0]) * 19349663);
            float Rand(uint k) { uint v = (seed + k * 0x9E3779B9u); v ^= v >> 16; v *= 0x7feb352du; v ^= v >> 15; v *= 0x846ca68bu; v ^= v >> 16; return (v & 0xFFFFFF) / 16777216f; }
            float totalA = (float)total;
            float ph4 = Rand(4) * MathF.Tau;
            bool toSea = h[cells[m - 1]] <= 0f;
            bool endsInWater = toSea || hy.Lake[cells[m - 1]] != 0;
            var slA = new float[cnt]; var wA = new float[cnt]; var brA = new float[cnt]; var psiA = new float[cnt];
            for (int k = 0; k < cnt; k++)
            {
                int a = Math.Max(0, k - 4), b = Math.Min(cnt - 1, k + 4);
                float sl = Math.Max(0f, (rw[a] - rw[b]) / Math.Max(1f, rs[b] - rs[a]));
                slA[k] = sl;
                // Steep: narrow and deep (gorges, step pools). Flat: wide and shallow.
                float slopeF = 1.4f - 0.85f * SmoothStep(0.01f, 0.2f, sl);
                float w = RiverWidth(ra[k]) * slopeF
                        * (1f + 0.3f * Vn1(rs[k] / 85f + ph4 * 10f) + 0.12f * Vn1(rs[k] / 23f + ph4 * 31f));
                // Estuary: the river opens out over its last few hundred metres before the sea.
                if (toSea)
                {
                    // (at the sea's level only: a river on a ledge 15 m over the shore opened to 160 m, then down a rapid to the beach,
                    // its water folded over the trees, v161)
                    float f = (1f - SmoothStep(0f, 250f + 10f * w, totalA - rs[k])) * (1f - SmoothStep(0.03f, 0.12f, sl)) * (1f - SmoothStep(2f, 6f, rw[k]));
                    w += (Math.Max(w * 2.6f, w + 14f) - w) * f;
                }
                // Springs: a trickle that widens over the first few hundred meters.
                if (spring) w *= 0.12f + 0.88f * SmoothStep(0f, 350f + w * 8f, rs[k]);
                // No braided reaches any more: their threads were narrower than the terrain mesh (a mosaic of square
                // puddles on orange gravel) and the river ballooned to three times its width for a hundred metres.
                // A single channel with gravel beaches inside its bends (point bars) instead.
                brA[k] = 0f;
                wA[k] = Math.Max(w, 0.6f);   // (a trickle at the source; its bed is cut wider, see MinBedHalf)
                int a3 = Math.Max(0, k - 3), b3 = Math.Min(cnt - 1, k + 3);
                psiA[k] = MathF.Atan2((float)(rz[b3] - rz[a3]), (float)(rx[b3] - rx[a3]));
            }

            // ---- room on the valley floor, each side of the grid path ----
            // As far as the ground stays within a couple of metres of the water (bicubic grid, the relief the river
            // was traced on), never into a lake or the sea, and less than half way to another river.
            var roomP = new float[cnt]; var roomN = new float[cnt];
            for (int k = 0; k < cnt; k++)
            {
                float tol = 2f + 0.12f * wA[k], tolLow = 1f + 0.1f * wA[k];
                double nx = -Math.Sin(psiA[k]), nz = Math.Cos(psiA[k]);
                for (int side = 0; side < 2; side++)
                {
                    double sg = side == 0 ? 1.0 : -1.0;
                    float room = 0f;
                    for (float d = 4f; d <= 260f; d += d < 40f ? 4f : 8f)
                    {
                        double x = rx[k] + nx * sg * d, z = rz[k] + nz * sg * d;
                        int ci = (int)((x - hy.X0) / hy.Cell), cj = (int)((z - hy.Z0) / hy.Cell);
                        if (ci < 0 || cj < 0 || ci >= n || cj >= n) break;
                        int cc = cj * n + ci;
                        if (stemId[cc] >= 0 && stemId[cc] != myStem) { room = Math.Min(room, d * 0.45f); break; }
                        if (hy.Lake[cc] != 0 || h[cc] <= 0f) break;
                        // (nor down a slope: lower ground beside the path is another valley or the hillside below)
                        if (!hy.GridHeight(x, z, out float g) || g > rw[k] + tol || g < rw[k] - tolLow) break;
                        room = d;
                    }
                    if (side == 0) roomP[k] = room; else roomN[k] = room;
                }
            }
            {
                var sp = (float[])roomP.Clone(); var sn = (float[])roomN.Clone();
                for (int k = 0; k < cnt; k++)
                {
                    float a1 = 0f, a2 = 0f; int c = 0;
                    for (int q = Math.Max(0, k - 3); q <= Math.Min(cnt - 1, k + 3); q++) { a1 += sp[q]; a2 += sn[q]; c++; }
                    roomP[k] = Math.Min(sp[k] * 1.5f + 4f, a1 / c);
                    roomN[k] = Math.Min(sn[k] * 1.5f + 4f, a2 / c);
                }
            }

            // ---- the channel: irregular meanders winding around the grid path ----
            // "Disturbed periodic" bends (Ferguson 1976): the direction of the channel is a damped oscillator (its
            // wavelength ~11 widths) driven by a smooth random push, so each bend gets its own size, shape and lean -
            // a sine (even a drifting one) drew a row of identical S. It swings around the valley's direction by
            // ~55 degrees (RMS) on flat floodplains, ~25 on hillsides and ~14 in torrents, with a slower, wider
            // wandering on top. Steered along the grid path, gently pulled back toward the middle of the room on the
            // floor and firmly away from its edges (confined bends where the valley is narrow).
            var outX = new List<double>(cnt * 2); var outZ = new List<double>(cnt * 2); var outA = new List<float>(cnt * 2);
            outX.Add(rx[0]); outZ.Add(rz[0]); outA.Add(0f);
            double cx = rx[0], cz = rz[0], ex = rx[cnt - 1], ez = rz[cnt - 1];
            float ai = 0f, sinceOut = 0f;
            float x1 = 0f, v1 = 0f, ms1 = 0.12f, f1 = Rand(1) * 50f;   // bends: oscillator state, rate, mean square, push phase
            float x2 = 0f, v2 = 0f, ms2 = 0.12f, f2 = Rand(2) * 50f;   // slow wandering
            float sd1 = Rand(5) * 100f, sd2 = Rand(6) * 100f, sd3 = Rand(7) * 100f, sd4 = Rand(3) * 100f;
            const float step = 2.5f;
            int guard = (int)(total * 4 / step) + 2000;
            for (int it = 0; it < guard; it++)
            {
                int ia = Math.Min((int)ai, cnt - 2); float fa = Math.Clamp(ai - ia, 0f, 1f);
                double qx = rx[ia] + (rx[ia + 1] - rx[ia]) * fa, qz = rz[ia] + (rz[ia + 1] - rz[ia]) * fa;
                float psi = LerpAngle(psiA[ia], psiA[ia + 1], fa);
                float cs = MathF.Cos(psi), sn = MathF.Sin(psi);
                float y = (float)(-(cx - qx) * sn + (cz - qz) * cs);   // > 0: left of the path
                float aDist = rs[ia] + (rs[ia + 1] - rs[ia]) * fa, rem = totalA - aDist;
                float width = wA[ia] + (wA[ia + 1] - wA[ia]) * fa;
                float sl = slA[ia] + (slA[ia + 1] - slA[ia]) * fa;
                float br = brA[ia] + (brA[ia + 1] - brA[ia]) * fa;
                float rp = Math.Max(0f, roomP[ia] + (roomP[ia + 1] - roomP[ia]) * fa - width * 0.5f - 2f);
                float rn = Math.Max(0f, roomN[ia] + (roomN[ia + 1] - roomN[ia]) * fa - width * 0.5f - 2f);
                float H = (rp + rn) * 0.5f, yc = (rp - rn) * 0.5f;
                // Even in a narrow V a torrent swings a little from one foot of the slope to the other (it cuts its
                // bends into them): a few metres, about its half width.
                float aMin = 3f + 0.5f * width;
                if (H < aMin) { H = aMin; yc = 0f; }
                float lam1 = Math.Max(11f * width, 45f + 160f * Math.Min(sl, 0.25f)) * (1f + 0.2f * Vn1(f1 * 0.37f + sd1));
                float om1 = (0.32f + 0.28f * (1f - SmoothStep(0.03f, 0.2f, sl)) + 0.65f * (1f - SmoothStep(0.003f, 0.035f, sl)))
                          * Math.Clamp(0.65f + 0.5f * Vn1(f1 * 0.29f + sd2), 0.3f, 1.15f) * (1f - 0.85f * br);
                om1 *= Math.Clamp(H / Math.Max(om1 * lam1 / MathF.Tau * 0.85f, 0.1f), 0.15f, 1f);
                float lam2 = Math.Max(lam1 * 4.5f, 250f) * (1f + 0.3f * Vn1(f2 * 0.31f + sd3));
                float om2 = 0.2f * (1f - 0.85f * br);
                om2 *= Math.Clamp(H / Math.Max(om2 * lam2 / MathF.Tau * 0.9f, 0.1f), 0f, 1f);
                // the oscillators (damping: steeper reaches more irregular); each normalised by its running RMS
                {
                    float k1 = MathF.Tau / lam1, h1 = 0.36f + 0.26f * SmoothStep(0.02f, 0.15f, sl);
                    f1 += step / (lam1 * 0.3f);
                    float push = Vn1(f1 + sd4) + 0.5f * Vn1(f1 * 2.13f + sd2);
                    v1 += (k1 * k1 * (push - x1) - 2f * h1 * k1 * v1) * step;
                    x1 += v1 * step;
                    ms1 += (x1 * x1 - ms1) * Math.Min(1f, step / (5f * lam1));
                    float k2 = MathF.Tau / lam2;
                    f2 += step / (lam2 * 0.3f);
                    float push2 = Vn1(f2 + sd3) + 0.5f * Vn1(f2 * 2.07f + sd1);
                    v2 += (k2 * k2 * (push2 - x2) - 1.1f * k2 * v2) * step;
                    x2 += v2 * step;
                    ms2 += (x2 * x2 - ms2) * Math.Min(1f, step / (4f * lam2));
                }
                float Lf = Math.Clamp(0.7f * lam1, 50f, 250f);
                float fade = SmoothStep(0f, spring ? Lf : Lf * 0.35f, aDist) * SmoothStep(0f, Lf, rem);
                float th = (om1 * 0.75f * x1 / MathF.Sqrt(ms1 + 1e-4f) + om2 * 0.75f * x2 / MathF.Sqrt(ms2 + 1e-4f)) * fade;
                float yt = yc * fade;
                float u = (y - yt) / Math.Max(H, 1.5f);
                float wall = Math.Max(0f, Math.Abs(u) - 0.7f);
                th -= 0.75f * (y - yt) / lam1 + MathF.Sign(u) * wall * wall * 6f;
                float heading = psi + Math.Clamp(th, -1.45f, 1.45f);
                if (rem < Lf)   // the last stretch heads for the end point (junction, mouth, lake)
                    heading = LerpAngle(heading, MathF.Atan2((float)(ez - cz), (float)(ex - cx)), 1f - SmoothStep(0f, Lf, rem));
                cx += step * MathF.Cos(heading); cz += step * MathF.Sin(heading);
                sinceOut += step;
                // where along the grid path (projection, never backwards)
                float bestD = float.MaxValue, bestA = ai;
                for (int k = Math.Max(0, ia - 1); k <= Math.Min(cnt - 2, ia + 8); k++)
                {
                    double vx = rx[k + 1] - rx[k], vz = rz[k + 1] - rz[k];
                    double vl = Math.Max(1e-9, vx * vx + vz * vz);
                    double t = Math.Clamp(((cx - rx[k]) * vx + (cz - rz[k]) * vz) / vl, 0.0, 1.0);
                    double dx = cx - (rx[k] + vx * t), dz = cz - (rz[k] + vz * t);
                    float d2 = (float)(dx * dx + dz * dz);
                    if (d2 < bestD) { bestD = d2; bestA = k + (float)t; }
                }
                if (bestA > ai) ai = bestA;
                double de = (ex - cx) * (ex - cx) + (ez - cz) * (ez - cz);
                if (ai >= cnt - 1.001f || de < step * step * 1.5) break;
                float dsOut = Math.Clamp(lam1 * 0.35f / (1f + 6f * om1 * fade), 4f, 16f);
                if (sinceOut >= dsOut) { outX.Add(cx); outZ.Add(cz); outA.Add(ai); sinceOut = 0f; }
            }
            {
                int lo = outX.Count - 1;
                double dl = (outX[lo] - ex) * (outX[lo] - ex) + (outZ[lo] - ez) * (outZ[lo] - ez);
                if (lo > 0 && dl < 2.0 * 2.0) { outX.RemoveAt(lo); outZ.RemoveAt(lo); outA.RemoveAt(lo); }
                outX.Add(ex); outZ.Add(ez); outA.Add(cnt - 1);
            }
            // A bend come back over the river itself: cut at its neck, as rivers do (v161: the water crossed itself a metre higher).
            for (int i = 0; i + 3 < outX.Count; i++)
                for (int j = Math.Min(outX.Count - 2, i + 80); j >= i + 2; j--)   // (the longest bend first)
                {
                    double ux = outX[i + 1] - outX[i], uz = outZ[i + 1] - outZ[i], vx = outX[j + 1] - outX[j], vz = outZ[j + 1] - outZ[j];
                    double den = ux * vz - uz * vx;
                    if (Math.Abs(den) < 1e-9) continue;
                    double wx = outX[j] - outX[i], wz = outZ[j] - outZ[i], at = (wx * vz - wz * vx) / den, on = (wx * uz - wz * ux) / den;
                    if (at < 0 || at > 1 || on < 0 || on > 1) continue;
                    outX[i + 1] = outX[i] + ux * at; outZ[i + 1] = outZ[i] + uz * at; outA[i + 1] = outA[i] + (outA[j + 1] - outA[i]) * 0.5f;
                    if (j > i + 1) { outX.RemoveRange(i + 2, j - i - 1); outZ.RemoveRange(i + 2, j - i - 1); outA.RemoveRange(i + 2, j - i - 1); }
                    break;
                }

            int cnt2 = outX.Count;
            var line = new RiverLine
            {
                X = outX.ToArray(), Z = outZ.ToArray(), W = new float[cnt2],
                Width = new float[cnt2], Slope = new float[cnt2], Foam = new float[cnt2], Along = new float[cnt2],
                Braid = new float[cnt2], Curv = new float[cnt2], ToSea = toSea,
            };
            float Ax(float[] arr, float a)
            {
                int i = Math.Min((int)a, cnt - 2); float f = Math.Clamp(a - i, 0f, 1f);
                return arr[i] + (arr[i + 1] - arr[i]) * f;
            }
            for (int k = 0; k < cnt2; k++)
            {
                line.W[k] = Ax(rw, outA[k]);
                line.Width[k] = Ax(wA, outA[k]);
                line.Braid[k] = Ax(brA, outA[k]);
                if (k > 0)
                {
                    double dx = line.X[k] - line.X[k - 1], dz = line.Z[k] - line.Z[k - 1];
                    line.Along[k] = line.Along[k - 1] + (float)Math.Sqrt(dx * dx + dz * dz);
                }
            }
            for (int k = 0; k < cnt2; k++)
            {
                int a = k, b = k;
                while (a > 0 && line.Along[k] - line.Along[a] < 12f) a--;
                while (b < cnt2 - 1 && line.Along[b] - line.Along[k] < 12f) b++;
                float run = Math.Max(1f, line.Along[b] - line.Along[a]);
                line.Slope[k] = Math.Max(0f, (line.W[a] - line.W[b]) / run);
                line.Foam[k] = Math.Clamp((line.Slope[k] - 0.1f) * 2f, 0f, 0.5f);
            }
            return line;
        }

        private static float LerpAngle(float a, float b, float t)
        {
            float d = b - a;
            while (d > MathF.PI) d -= MathF.Tau;
            while (d < -MathF.PI) d += MathF.Tau;
            return a + d * t;
        }

        private static void ComputeCurvature(RiverLine r)
        {
            int cnt = r.Count;
            if (r.Still) { r.Curv = new float[cnt]; return; }   // (still water lays no gravel inside its bends)
            var raw = new float[cnt];
            for (int k = 2; k < cnt - 2; k++)
            {
                double ax = r.X[k] - r.X[k - 2], az = r.Z[k] - r.Z[k - 2];
                double bx = r.X[k + 2] - r.X[k], bz = r.Z[k + 2] - r.Z[k];
                double cross = ax * bz - az * bx, dot = ax * bx + az * bz;
                float ds = Math.Max(1f, (r.Along[k + 2] - r.Along[k - 2]) * 0.5f);
                raw[k] = (float)Math.Atan2(cross, dot) / ds;
            }
            r.Curv ??= new float[cnt];
            for (int k = 0; k < cnt; k++)
            {
                float s = 0f; int c = 0;
                for (int q = Math.Max(0, k - 3); q <= Math.Min(cnt - 1, k + 3); q++) { s += raw[q]; c++; }
                r.Curv[k] = s / c * SmoothStep(4f, 12f, Math.Min(k, cnt - 1 - k));   // no bars at junction kinks
            }
        }

        private static RiverLine NewLine(int cnt) => new RiverLine
        {
            X = new double[cnt], Z = new double[cnt], W = new float[cnt], Width = new float[cnt], Slope = new float[cnt],
            Foam = new float[cnt], Along = new float[cnt], Braid = new float[cnt], Curv = new float[cnt],
        };

        private static void FinishLine(RiverLine l)
        {
            for (int k = 1; k < l.Count; k++)
            {
                double dx = l.X[k] - l.X[k - 1], dz = l.Z[k] - l.Z[k - 1];
                l.Along[k] = l.Along[k - 1] + (float)Math.Sqrt(dx * dx + dz * dz);
            }
            for (int k = 0; k < l.Count; k++)
            {
                int a = Math.Max(0, k - 2), b = Math.Min(l.Count - 1, k + 2);
                l.Slope[k] = Math.Max(0f, (l.W[a] - l.W[b]) / Math.Max(1f, l.Along[b] - l.Along[a]));
            }
        }

        private float GridH(double x, double z, out int lake)
        {
            int i = Math.Clamp((int)((x - X0) / Cell), 0, N - 1), j = Math.Clamp((int)((z - Z0) / Cell), 0, N - 1);
            lake = Lake[j * N + i];
            return Height[j * N + i];
        }

        /// <summary>
        /// Old arms (oxbow lakes): a bend the river has cut off at its neck, left beside it as still water, silting up. Of the bends of
        /// the lowland rivers that have room outside them, the few best of the island: on level ground, well inland (towns stand by the
        /// river mouths), far from one another. (Until v161 arcs of a circle stamped 10 m beside a bend, up to six on every island,
        /// with a river's gravel, their water at the river's level whatever the ground: the player's « fers à cheval ».) Their number.
        /// </summary>
        private static int AddOldArms(IslandHydrology hy, TerrainSampler.Field field)
        {
            const int most = 3;
            const double apart = 2000.0;
            var flowing = new List<(RiverLine r, double x0, double z0, double x1, double z1)>();
            foreach (var o in hy.Rivers)
            {
                double a0 = double.MaxValue, b0 = double.MaxValue, a1 = double.MinValue, b1 = double.MinValue;
                for (int j = 0; j < o.Count; j++) { a0 = Math.Min(a0, o.X[j]); a1 = Math.Max(a1, o.X[j]); b0 = Math.Min(b0, o.Z[j]); b1 = Math.Max(b1, o.Z[j]); }
                flowing.Add((o, a0, b0, a1, b1));
            }
            var found = new List<(float score, RiverLine arm)>();
            foreach (var r in hy.Rivers)
                for (int k = 6; k < r.Count - 6; k++)
                {
                    float kap = Math.Abs(r.Curv[k]), w = r.Width[k];
                    if (r.Slope[k] > 0.012f || r.W[k] < 2f || r.W[k] > 200f || w < 7f || w > 45f || r.Braid[k] > 0.1f) continue;   // lowland floodplains only
                    if (kap * w < 0.03f || kap < Math.Abs(r.Curv[k - 1]) || kap < Math.Abs(r.Curv[k + 1])) continue;   // the outside of a bend, at its top
                    float sea = SeaWithin(hy, r.X[k], r.Z[k], 1300.0);
                    if (sea < 500f) continue;
                    var arm = OldArm(hy, field, flowing, r, k, out float level);
                    if (arm != null) found.Add((level * (0.3f + 0.7f * SmoothStep(500f, 1200f, sea)), arm));
                }
            found.Sort((a, b) => a.score != b.score ? b.score.CompareTo(a.score) : a.arm.X[0].CompareTo(b.arm.X[0]));
            var placed = new List<(double x, double z)>();
            foreach (var (_, arm) in found)
            {
                if (placed.Count >= most) break;
                double x = arm.X[arm.Count / 2], z = arm.Z[arm.Count / 2];
                bool close = false;
                foreach (var p in placed) if ((p.x - x) * (p.x - x) + (p.z - z) * (p.z - z) < apart * apart) { close = true; break; }
                if (close) continue;
                placed.Add((x, z));
                hy.Rivers.Add(arm);
            }
            return placed.Count;
        }

        /// <summary>How far the sea is from a point, as the grid has it (far, where there is none within reach).</summary>
        private static float SeaWithin(IslandHydrology hy, double x, double z, double far)
        {
            int n = hy.N, r = (int)Math.Ceiling(far / hy.Cell), ci = (int)((x - hy.X0) / hy.Cell), cj = (int)((z - hy.Z0) / hy.Cell);
            double best = far * far;
            for (int j = Math.Max(0, cj - r); j <= Math.Min(n - 1, cj + r); j++)
                for (int i = Math.Max(0, ci - r); i <= Math.Min(n - 1, ci + r); i++)
                {
                    int c = j * n + i;
                    if (hy.Height[c] > 0f || hy.Lake[c] != 0) continue;
                    double dx = hy.X0 + (i + 0.5) * hy.Cell - x, dz = hy.Z0 + (j + 0.5) * hy.Cell - z;
                    best = Math.Min(best, dx * dx + dz * dz);
                }
            return (float)Math.Sqrt(best);
        }

        /// <summary>
        /// The old arm outside the bend of a river at its point <paramref name="k"/>, null where there is no room for one. Its course is a
        /// bend as rivers draw them: its direction swings from one side to the other along it (Langbein and Leopold's curve, θ = ω cos u,
        /// ω from an open crescent to a loop almost shut), leaning and fattened as real ones are (Kinoshita), a little irregular; its neck
        /// lies on the river. Its two ends, silted up, stop a few metres from the bank; it is narrower than the river, more so toward its
        /// ends and here and there. Its water stands under both its banks all along, about the level of the river's.
        /// </summary>
        /// <param name="level">how level the ground is there: 1 a plain, 0 as uneven as an arm bears</param>
        private static RiverLine OldArm(IslandHydrology hy, TerrainSampler.Field field, List<(RiverLine r, double x0, double z0, double x1, double z1)> flowing,
            RiverLine r, int k, out float level)
        {
            level = 0f;
            double tx = r.X[k + 1] - r.X[k - 1], tz = r.Z[k + 1] - r.Z[k - 1], tl = Math.Sqrt(tx * tx + tz * tz);
            if (tl < 1e-6) return null;
            tx /= tl; tz /= tl;
            double sgn = r.Curv[k] > 0f ? -1.0 : 1.0;                 // left normal = (-tz, tx); the outside, opposite to the turn
            double nx = -tz * sgn, nz = tx * sgn;
            uint seed = (uint)((long)Math.Floor(r.X[k] * 2.0) * 73856093 ^ (long)Math.Floor(r.Z[k] * 2.0) * 19349663);
            float Rand(uint q) { uint v = (seed + q * 0x9E3779B9u); v ^= v >> 16; v *= 0x7feb352du; v ^= v >> 15; v *= 0x846ca68bu; v ^= v >> 16; return (v & 0xFFFFFF) / 16777216f; }
            float w = r.Width[k], own = Math.Clamp(w * (0.55f + 0.25f * Rand(1)), 6f, 26f), gap = 4f + 5f * Rand(7);
            float len = Math.Max(110f, w * (10f + 5f * Rand(2)));
            float om = 1.55f + 0.55f * Rand(3), om3 = om * om * om, js = (Rand(4) - 0.5f) * 0.07f, jf = 0.01f * Rand(5), sd = Rand(6) * 100f, sw = Rand(8) * 100f;
            int pts = Math.Max(24, (int)(len / 4f));
            float ds = len / (pts - 1);
            // the bend, along the river (a) and away from it (b), then turned so that its two ends lie along the river
            var pa = new double[pts]; var pb = new double[pts];
            double a = 0, b = 0;
            for (int q = 0; q < pts; q++)
            {
                pa[q] = a; pb[q] = b;
                float u = MathF.PI * (q + 0.5f) / (pts - 1);
                float th = om * MathF.Cos(u) + om3 * (js * MathF.Sin(3f * u) + jf * MathF.Cos(3f * u)) + 0.35f * Vn1(sd + u * 1.6f) * MathF.Sin(u);
                a += ds * MathF.Cos(th); b += ds * MathF.Sin(th);
            }
            double ea = pa[pts - 1], eb = pb[pts - 1], el = Math.Sqrt(ea * ea + eb * eb);
            if (el < 1.0) return null;
            var x = new double[pts]; var z = new double[pts]; var half = new float[pts]; var clear = new float[pts];
            for (int q = 0; q < pts; q++)
            {
                double along = (pa[q] * ea + pb[q] * eb) / el - el * 0.5, away = (pb[q] * ea - pa[q] * eb) / el + w * 0.35;
                x[q] = r.X[k] + tx * along + nx * away; z[q] = r.Z[k] + tz * along + nz * away;
                float s = (float)q / (pts - 1);
                half[q] = 0.5f * own * (0.8f + 0.25f * Vn1(sw + s * len / 26f)) * (0.35f + 0.65f * MathF.Sqrt(Math.Max(0f, MathF.Sin(MathF.PI * s))));
            }
            // how far its water is from any river's (the reaches about it, once)
            double mx = x[pts / 2], mz = z[pts / 2], far = 0;
            for (int q = 0; q < pts; q++) far = Math.Max(far, Math.Sqrt((x[q] - mx) * (x[q] - mx) + (z[q] - mz) * (z[q] - mz)));
            far += 60.0;
            var near = new List<(RiverLine o, int j)>();
            foreach (var (o, x0, z0, x1, z1) in flowing)
            {
                if (mx < x0 - far || mx > x1 + far || mz < z0 - far || mz > z1 + far) continue;
                for (int j = 0; j < o.Count - 1; j++)
                {
                    double reach = far + 0.5 * Math.Max(o.Width[j], o.Width[j + 1]) + (o.Along[j + 1] - o.Along[j]);
                    if (Math.Abs(o.X[j] - mx) < reach && Math.Abs(o.Z[j] - mz) < reach) near.Add((o, j));
                }
            }
            for (int q = 0; q < pts; q++)
            {
                double best = 60.0;
                foreach (var (o, j) in near)
                {
                    double vx = o.X[j + 1] - o.X[j], vz = o.Z[j + 1] - o.Z[j], l2 = vx * vx + vz * vz;
                    double t = l2 > 1e-9 ? Math.Clamp(((x[q] - o.X[j]) * vx + (z[q] - o.Z[j]) * vz) / l2, 0.0, 1.0) : 0.0;
                    double dx = x[q] - (o.X[j] + vx * t), dz = z[q] - (o.Z[j] + vz * t);
                    best = Math.Min(best, Math.Sqrt(dx * dx + dz * dz) - 0.5 * Math.Max(o.Width[j], o.Width[j + 1]));
                }
                clear[q] = (float)best - half[q];
            }
            int q0 = 0, q1 = pts - 1;
            while (q0 < q1 && clear[q0] < gap) q0++;
            while (q1 > q0 && clear[q1] < gap) q1--;
            if ((q1 - q0) * ds < Math.Max(70f, 0.6f * len)) return null;
            for (int q = q0; q <= q1; q++) if (clear[q] < gap) return null;
            // the ground its banks are on (as the rivers have shaped it), a dry one all along; its water under it
            float lo = float.MaxValue, hi = float.MinValue;
            for (int q = q0; q <= q1; q += 2)
            {
                int p0 = Math.Max(q0, q - 1), p1 = Math.Min(q1, q + 1);
                double ux = x[p1] - x[p0], uz = z[p1] - z[p0], ul = Math.Max(1e-6, Math.Sqrt(ux * ux + uz * uz)), off = half[q] * 1.35 + 1.5;
                for (int side = -1; side <= 1; side++)
                {
                    double gx = x[q] - uz / ul * off * side, gz = z[q] + ux / ul * off * side;
                    if (!BankGround(hy, field, gx, gz, out float g, out float lake) || !float.IsNegativeInfinity(lake)) return null;
                    g = hy.GroundWithout(gx, gz, g, -1, out float other);
                    if (!float.IsNegativeInfinity(other)) return null;
                    if (side != 0) lo = Math.Min(lo, g);
                    hi = Math.Max(hi, g);
                }
                if (hi - lo > 3f) return null;
            }
            float water = Math.Min(lo - 0.35f, r.W[k] + 0.4f);
            if (water < Math.Max(1.2f, r.W[k] - 1.2f) || hi - water > 3f) return null;
            level = 1f - (hi - water - 0.35f) / 2.65f;
            var l = NewLine(q1 - q0 + 1);
            for (int q = q0; q <= q1; q++)
            {
                // (its ends run out where they are cut)
                float end = Math.Min(q - q0, q1 - q) * ds, fine = SmoothStep(-6f, 24f, end);
                l.X[q - q0] = x[q]; l.Z[q - q0] = z[q]; l.W[q - q0] = water; l.Width[q - q0] = 2f * half[q] * fine;
            }
            l.Still = true;
            FinishLine(l);
            return l;
        }

        /// <summary>
        /// Deltas: on flat coasts, the widest rivers split into distributaries that fan out over a low
        /// sandy lobe pushed into the sea.
        /// </summary>
        private static void AddDeltas(IslandHydrology hy)
        {
            var cands = new List<RiverLine>();
            foreach (var r in hy.Rivers)
            {
                if (!r.ToSea || r.Still || r.Count < 30) continue;
                int e = r.Count - 1;
                float wMouth = r.Width[e - 3];
                if (wMouth < 16f) continue;
                int u = e; while (u > 0 && r.Along[e] - r.Along[u] < 800f) u--;
                float slope = (r.W[u] - r.W[e]) / Math.Max(1f, r.Along[e] - r.Along[u]);
                if (slope > 0.012f) continue;
                cands.Add(r);
            }
            cands.Sort((a, b) => b.Width[b.Count - 4].CompareTo(a.Width[a.Count - 4]));
            for (int ci = 0; ci < Math.Min(2, cands.Count); ci++)
            {
                var r = cands[ci];
                int e = r.Count - 1;
                int u = e; while (u > 0 && r.Along[e] - r.Along[u] < 200f) u--;
                double tx = r.X[e] - r.X[u], tz = r.Z[e] - r.Z[u], tl = Math.Sqrt(tx * tx + tz * tz);
                if (tl < 1) continue;
                tx /= tl; tz /= tl;
                float wRiver = r.Width[Math.Max(0, e - 40)];
                float lb = Math.Clamp(wRiver * 10f, 300f, 800f);
                float R = lb * 0.9f;
                var lobe = new DeltaLobe { Cx = r.X[e] + tx * R * 0.3, Cz = r.Z[e] + tz * R * 0.3, Tx = tx, Tz = tz, Ra = R * 0.85f, Rc = R * 1.1f };
                hy.Lobes.Add(lobe);
                int kb = e; while (kb > 0 && r.Along[e] - r.Along[kb] < lb) kb--;
                // Main channel crosses the lobe to its edge.
                double ex = lobe.Cx + tx * lobe.Ra * 0.95, ez = lobe.Cz + tz * lobe.Ra * 0.95;
                foreach (float ang in new[] { -0.6f, 0.55f, 0f })
                {
                    double ca = Math.Cos(ang), sa = Math.Sin(ang);
                    double dx = tx * ca - tz * sa, dz = tx * sa + tz * ca;
                    double rad = ang == 0f ? lobe.Ra * 0.95 : Math.Sqrt(Math.Pow(lobe.Ra * ca, 2) + Math.Pow(lobe.Rc * sa, 2)) * 0.95;
                    double fx = lobe.Cx + dx * rad, fz = lobe.Cz + dz * rad;
                    double sx = ang == 0f ? r.X[e] : r.X[kb], sz = ang == 0f ? r.Z[e] : r.Z[kb];
                    float sw = ang == 0f ? r.W[e] : r.W[kb];
                    double len = Math.Sqrt((fx - sx) * (fx - sx) + (fz - sz) * (fz - sz));
                    double c1x = sx + tx * len * 0.5, c1z = sz + tz * len * 0.5;
                    int pts = Math.Max(10, (int)(len / 10));
                    var l = NewLine(pts);
                    for (int q = 0; q < pts; q++)
                    {
                        double tq = (double)q / (pts - 1), it = 1 - tq;
                        double wob = Math.Sin(tq * Math.PI * 3 + ang * 7) * wRiver * 0.8 * Math.Sin(tq * Math.PI);
                        l.X[q] = it * it * sx + 2 * it * tq * c1x + tq * tq * fx - tz * wob;
                        l.Z[q] = it * it * sz + 2 * it * tq * c1z + tq * tq * fz + tx * wob;
                        l.W[q] = sw * (float)(1 - tq) + 0.05f;
                        l.Width[q] = (ang == 0f ? r.Width[e - 3] * 0.6f : wRiver * 0.5f) * (0.8f + 0.5f * (float)tq);
                    }
                    l.ToSea = true;
                    FinishLine(l);
                    hy.Rivers.Add(l);
                }
            }
        }

        /// <summary>Smooth 1D value noise in [-1, 1].</summary>
        private static float Vn1(float x)
        {
            float fl = MathF.Floor(x);
            int i = (int)fl;
            float f = x - fl;
            f = f * f * (3f - 2f * f);
            static float H(int v) { uint u = (uint)v * 0x9E3779B1u; u ^= u >> 15; u *= 0x85EBCA77u; u ^= u >> 13; return (u & 0xFFFFFF) / 8388608f - 1f; }
            return H(i) + (H(i + 1) - H(i)) * f;
        }

        /// <summary>Tributaries end exactly on the (meandering) river they join.</summary>
        /// <summary>The ground at a river's bank before any river dug it, as the terrain gives it (round the lakes, their shore's:
        /// TerrainSampler.LakeShore), and the level of the lake's water over it (-inf: none). False outside the island's grid. The levels
        /// were not fitted at all near a lake: the rivers ran down to it up to 25 m over the hillside, in the air (v161).</summary>
        private static bool BankGround(IslandHydrology hy, TerrainSampler.Field field, double x, double z, out float ground, out float lake)
        {
            ground = 0f; lake = float.NegativeInfinity;
            if (!hy.SampleGrid(x, z, out float delta, out _, out float lm, out float ll, out float ln, out float gh)) return false;
            ground = TerrainSampler.SampleHydroBase(field, x, z, out _) + delta;
            if (ln > 0f) ground = TerrainSampler.LakeShore(ground, ln, gh, ll);
            if (lm > 0.1f && ll > ground) lake = ll;
            return true;
        }

        /// <summary>The level a river must not be fitted under: the lake's it runs into, or the sea's (0.3 m).</summary>
        private static float LakeEnd(IslandHydrology hy, RiverLine r)
        {
            int e = r.Count - 1;
            return hy.SampleGrid(r.X[e], r.Z[e], out _, out _, out float lm, out float ll) && lm > 0.4f ? Math.Max(ll, 0.3f) : 0.3f;
        }

        /// <summary>
        /// The water never stands above the ground at its banks. The levels come from the grid (40-65 m cells);
        /// the banks are on the full-resolution relief, a few metres off here and there (and the grid holds the
        /// water up behind the sills of hollows it filled). Where a bank, just beyond the water's edge, is lower
        /// than the water, the river is lowered to it and runs no higher downstream: it cuts its bed through the
        /// ground ahead, as rivers breach sills, instead of being held up by raised banks. The cut is spread
        /// upstream over a graded reach (a sudden step would be a weir in a lowland river).
        /// </summary>
        private static void FitLevelsToBanks(IslandHydrology hy, TerrainSampler.Field field, int parallelism)
        {
            var po = new ParallelOptions { MaxDegreeOfParallelism = Math.Max(1, parallelism) };
            int total = 0, lowered1 = 0, lowered5 = 0, lowered20 = 0;
            float maxDrop = 0f; double maxX = 0, maxZ = 0;
            var gate = new object();
            Parallel.ForEach(hy.Rivers, po, r =>
            {
                int m = r.Count;
                if (r.Still || m < 3) return;
                var w0 = (float[])r.W.Clone();
                float floor = LakeEnd(hy, r);
                bool lowered = false;
                for (int k = 0; k < m; k++)
                {
                    float w = r.W[k];
                    if (w < 1f) continue;   // estuary: the sea's level
                    int a = Math.Max(0, k - 1), b = Math.Min(m - 1, k + 1);
                    double tx = r.X[b] - r.X[a], tz = r.Z[b] - r.Z[a], tl = Math.Sqrt(tx * tx + tz * tz);
                    if (tl < 1e-6) continue;
                    double nx = -tz / tl, nz = tx / tl;
                    double db = r.Width[k] * 0.5 * 1.35 + 1.0;   // just beyond the water ribbon's edge
                    // The water runs a little below its banks (30-75 cm, a few cm at the sea): 10 cm under a flat
                    // floodplain looked like a sheet laid on the ground.
                    float margin = 0.1f + (Math.Clamp(0.3f + 0.012f * r.Width[k], 0.3f, 0.75f) - 0.1f) * SmoothStep(0.6f, 2f, w);
                    float cap = float.MaxValue;
                    for (int sg = -1; sg <= 1; sg += 2)
                    {
                        double x = r.X[k] + nx * sg * db, z = r.Z[k] + nz * sg * db;
                        // (the sea at a mouth; a lake keeps its level, its shores follow the grid)
                        if (!BankGround(hy, field, x, z, out float hb, out float lake) || hb <= 0.5f) { cap = float.MaxValue; break; }
                        cap = Math.Min(cap, Math.Max(hb - margin, lake));
                    }
                    if (cap < w) { r.W[k] = Math.Max(cap, Math.Min(w, floor)); lowered = true; }
                }
                if (!lowered) { lock (gate) total += m; return; }
                for (int k = 1; k < m; k++) if (r.W[k] > r.W[k - 1]) r.W[k] = r.W[k - 1];
                // Graded profile: no reach steeper than 1.5x its former slope (+2 %).
                for (int k = m - 2; k >= 0; k--)
                {
                    int a = Math.Max(0, k - 2), b = Math.Min(m - 1, k + 2);
                    float s0 = Math.Max(0f, (w0[a] - w0[b]) / Math.Max(1f, r.Along[b] - r.Along[a]));
                    float lim = r.W[k + 1] + Math.Max(s0 * 1.5f, s0 + 0.02f) * (r.Along[k + 1] - r.Along[k]);
                    if (r.W[k] > lim) r.W[k] = lim;
                }
                int low = 0, low5 = 0, low20 = 0, mk = 0; float md = 0f;
                for (int k = 0; k < m; k++)
                {
                    float dr = w0[k] - r.W[k];
                    if (dr > 1f) low++;
                    if (dr > 5f) low5++;
                    if (dr > 20f) low20++;
                    if (dr > md) { md = dr; mk = k; }
                }
                lock (gate)
                {
                    total += m; lowered1 += low; lowered5 += low5; lowered20 += low20;
                    if (md > maxDrop) { maxDrop = md; maxX = r.X[mk]; maxZ = r.Z[mk]; }
                }
            });
            double pc(int v) => total > 0 ? 100.0 * v / total : 0;
            hy.FitStats = $"levels fitted to the banks: river points lowered > 1 m {pc(lowered1):0.0}%, > 5 m {pc(lowered5):0.0}%, > 20 m {pc(lowered20):0.0}% (max {maxDrop:0} m at {maxX:0},{maxZ:0})";
            // Tributaries end at the (possibly lowered) level of the river they join.
            foreach (var t in hy.Rivers)
                if (t.JoinTo != null && t.W[^1] > t.JoinTo.W[t.JoinK]) t.W[^1] = t.JoinTo.W[t.JoinK];
            foreach (var r in hy.Rivers)
            {
                FinishLine(r);
                for (int k = 0; k < r.Count; k++) r.Foam[k] = Math.Clamp((r.Slope[k] - 0.1f) * 2f, 0f, 0.5f);
            }
        }

        private static void SnapJunctions(IslandHydrology hy, List<RiverLine> tribs, int[] stemId, RiverLine[] stemLine)
        {
            // The river each one flows into: the one whose main stem holds the junction cell (else the nearest one).
            var targetOf = new Dictionary<RiverLine, RiverLine>();
            foreach (var t in tribs)
            {
                var tg = t.JoinCell >= 0 && stemId[t.JoinCell] >= 0 ? stemLine[stemId[t.JoinCell]] : null;
                targetOf[t] = tg == t ? null : tg;
            }
            // Rivers nearer the sea first: a tributary may be shortened where it meets its own river, and the streams
            // joining it must then meet what is left of it (they were snapped to points it had lost).
            int Depth(RiverLine t)
            {
                int d = 0;
                for (var cur = targetOf[t]; cur != null && d < 64 && targetOf.TryGetValue(cur, out var nx); cur = nx) d++;
                return d;
            }
            var ordered = new List<(int d, int i, RiverLine t)>();
            for (int i = 0; i < tribs.Count; i++) ordered.Add((Depth(tribs[i]), i, tribs[i]));
            ordered.Sort((a, b) => a.d != b.d ? a.d.CompareTo(b.d) : a.i.CompareTo(b.i));
            foreach (var (_, _, t) in ordered)
            {
                RiverLine target = targetOf[t];
                // Both rivers wind: the tributary meets the other one where it first touches its channel (it must
                // not cross it to reach the junction cell), searched over its last kilometre.
                if (target != null)
                {
                    int lastT = t.Count - 1;
                    double minX = double.MaxValue, maxX = double.MinValue, minZ = double.MaxValue, maxZ = double.MinValue;
                    int q0 = lastT;
                    while (q0 > 0 && t.Along[lastT] - t.Along[q0] < 1000f) q0--;
                    for (int q = q0; q <= lastT; q++)
                    {
                        minX = Math.Min(minX, t.X[q]); maxX = Math.Max(maxX, t.X[q]); minZ = Math.Min(minZ, t.Z[q]); maxZ = Math.Max(maxZ, t.Z[q]);
                    }
                    var near = new List<int>();
                    for (int k = 0; k < target.Count; k++)
                        if (target.X[k] > minX - 60 && target.X[k] < maxX + 60 && target.Z[k] > minZ - 60 && target.Z[k] < maxZ + 60) near.Add(k);
                    int cut = -1;
                    for (int q = q0; q < lastT && cut < 0 && near.Count > 0; q++)
                    {
                        foreach (int k in near)
                        {
                            double dx = target.X[k] - t.X[q], dz = target.Z[k] - t.Z[q];
                            double reach = target.Width[k] * 0.5 + 2.0;
                            if (dx * dx + dz * dz < reach * reach) { cut = q; break; }
                        }
                    }
                    if (cut > 1 && cut < lastT) Truncate(t, cut + 1);
                }
                int last = t.Count - 1;
                double ex = t.X[last], ez = t.Z[last];
                double best = double.MaxValue; double bx = ex, bz = ez; float bw = t.W[last], jw = 0f;
                RiverLine br = null; int bk = 0;
                foreach (var r in hy.Rivers)
                {
                    if (r == t || (target != null && r != target)) continue;
                    for (int k = 0; k < r.Count; k++)
                    {
                        double dx = r.X[k] - ex, dz = r.Z[k] - ez;
                        double d = dx * dx + dz * dz;
                        if (d < best) { best = d; bx = r.X[k]; bz = r.Z[k]; bw = r.W[k]; jw = r.Width[k]; br = r; bk = k; }
                    }
                }
                if (br == null || best > (target != null ? 400.0 * 400.0 : 80.0 * 80.0)) continue;
                t.JoinTo = br; t.JoinK = bk;
                double mx = bx - ex, mz = bz - ez;
                // The end eases over to the other river along a stretch that grows with the gap.
                float lb = (float)Math.Clamp(Math.Sqrt(best) * 2.5 + 30.0, 40.0, 300.0);
                for (int q = last; q >= 0 && t.Along[last] - t.Along[q] < lb; q--)
                {
                    double f = 1.0 - SmoothStep(0f, lb, t.Along[last] - t.Along[q]);
                    t.X[q] += mx * f;
                    t.Z[q] += mz * f;
                }
                t.W[last] = Math.Min(Math.Max(t.W[last], bw), t.W[Math.Max(0, last - 1)]);
                t.JoinWidth = jw;
                FinishLine(t);
            }
            // Water never rises downstream (the current would seem to flow uphill).
            foreach (var r in hy.Rivers)
                for (int k = 1; k < r.Count; k++)
                    if (r.W[k] > r.W[k - 1]) r.W[k] = r.W[k - 1];
        }

        /// <summary>Keeps the first <paramref name="count"/> points of a line (generation, before falls and bars).</summary>
        private static void Truncate(RiverLine l, int count)
        {
            Array.Resize(ref l.X, count); Array.Resize(ref l.Z, count); Array.Resize(ref l.W, count);
            Array.Resize(ref l.Width, count); Array.Resize(ref l.Slope, count); Array.Resize(ref l.Foam, count);
            Array.Resize(ref l.Along, count); Array.Resize(ref l.Braid, count); Array.Resize(ref l.Curv, count);
        }

        /// <summary>
        /// The rivers' levels against the final ground (without the river beds): the coast as the sea cut it back, the
        /// floodplains smoothed, the deltas. The levels come from the grid (40-65 m cells), fitted to the banks of the
        /// full-resolution relief before those were applied (FitLevelsToBanks): near the sea a river could run above its
        /// banks and over the sea (v75: 1.2 m above the sea where the cut-back coast now is, 0.6 m over the sea beyond, a
        /// sheet of fresh water hanging over the sea and the beach, the player's screenshot from under it at 4721, -30477;
        /// 1.5 to 3.4 m over a channel whose banks were 1 to 3 m high). In the lowlands (below 8 m) the water comes down to
        /// its lowest bank (+8 cm) over the last 1.5 km before the sea; at a mouth, to the sea's level at the coast, at a
        /// gentle grade (1.5 %) over the last stretch of land, and on the sea beyond; never higher downstream. Rivers
        /// reaching the sea only (inland FitLevelsToBanks holds). Run before the hydrology is published, after every load or computation (idempotent: it only
        /// lowers, to a ground the levels do not shape), so that the beds, the water's surface, the banks' colours and
        /// the camera's "under the water" all read the same levels. The cache keeps the levels before this pass.
        /// </summary>
        public void FitToFinalGround(TerrainSampler.CellIsland isl, int parallelism = 1)
        {
            if (!HasFeatures || Rivers.Count == 0) return;
            HydrologySystem.Stage(this, isl);
            try
            {
                var field = TerrainSampler.GetField(MinX, MinZ, MaxX, MaxZ);
                float Ground(double x, double z) => TerrainSampler.Sample(field, x, z, true, out _, out _, false);
                var changed = new HashSet<RiverLine>();
                var gate = new object();
                // (rivers in parallel, each worker thread staging the hydrology for its own samples)
                var po = new ParallelOptions { MaxDegreeOfParallelism = Math.Max(1, parallelism) };
                Parallel.ForEach(Rivers, po, () => { HydrologySystem.Stage(this, isl); return 0; }, (r, st, acc) =>
                {
                    int m = r.Count;
                    if (r.Still || !r.ToSea || m < 3) return acc;
                    var cap = new float[m];
                    Array.Fill(cap, float.MaxValue);
                    // The coast: from the mouth back, the first point whose whole width is on land. (The coast crosses a
                    // wide river at a slant: at its centre line still on land, a 100 m wide river already lay over the
                    // sea along one side, its water 0.4 to 0.8 m above it.)
                    int kc = -1;
                    for (int k = m - 1; k >= 0 && r.W[k] < 30f; k--)
                    {
                        int a2 = Math.Max(0, k - 1), b2 = Math.Min(m - 1, k + 1);
                        double tx = r.X[b2] - r.X[a2], tz = r.Z[b2] - r.Z[a2], tl = Math.Sqrt(tx * tx + tz * tz);
                        double nx = tl > 1e-6 ? -tz / tl : 0, nz = tl > 1e-6 ? tx / tl : 0;
                        float hw = r.Width[k] * 0.5f;
                        bool land = true;
                        for (int q = -2; q <= 2 && land; q++)
                            land = Ground(r.X[k] + nx * hw * 0.45 * q, r.Z[k] + nz * hw * 0.45 * q) > 0.04f;
                        if (land) { kc = k; break; }
                    }
                    if (kc < 0) return acc;
                    float coast = kc < m - 1 ? r.Along[kc + 1] : r.Along[kc];
                    // How high the water stands where the coast is now (between the last point on land and the first at
                    // sea): that much is taken off at the coast, less and less upstream (over 100 m, longer for more: no
                    // steeper than about 1.5 %), the reach beyond on the sea. A hanging valley over a cut coast (more
                    // than 3 m) falls down it instead (HydroMesh.Fallen).
                    if (kc < m - 1)
                    {
                        float excess = r.W[kc + 1] - 0.05f;
                        if (excess > 0.02f && excess <= 3f)
                        {
                            float len = Math.Max(100f, excess / 0.01f);
                            for (int k = 0; k < m; k++)
                            {
                                if (k > kc) { cap[k] = 0.05f; continue; }
                                float dd = coast - r.Along[k];
                                if (dd >= len) continue;
                                cap[k] = r.W[k] - excess * (1f - SmoothStep(0f, len, dd));
                            }
                        }
                    }
                    // (the banks over the last 1.5 km before the sea only: further up, FitLevelsToBanks holds)
                    for (int k = 0; k < m; k++)
                    {
                        if (r.FallId != null && r.FallId[k] >= 0) continue;
                        if (coast - r.Along[k] > 1500f) continue;
                        float w = Math.Min(r.W[k], cap[k]);
                        if (w > 8f || w <= 0.1f) continue;
                        int a = Math.Max(0, k - 1), b = Math.Min(m - 1, k + 1);
                        double tx = r.X[b] - r.X[a], tz = r.Z[b] - r.Z[a], tl = Math.Sqrt(tx * tx + tz * tz);
                        if (tl < 1e-6) continue;
                        double nx = -tz / tl, nz = tx / tl;
                        float off = r.Width[k] * 0.5f, low = float.MaxValue;
                        bool lake = false;
                        for (int sg = -1; sg <= 1; sg += 2)
                        {
                            // just past the water's own wobbling edge; not a bank: another river's water, the sea (the
                            // coast is graded above), a lake or its shore (lakes keep their level, as in FitLevelsToBanks)
                            double px = r.X[k] + nx * sg * (off + 3.0), pz = r.Z[k] + nz * sg * (off + 3.0);
                            double d = Math.Max(off, WobbledHalf(off, BankWobble(px, pz), px, pz)) + 2.5;
                            double bx = r.X[k] + nx * sg * d, bz = r.Z[k] + nz * sg * d;
                            if (SampleGrid(bx, bz, out _, out _, out float lmk, out _, out float lnk, out _) && (lmk > 0f || lnk > 0.2f)) { lake = true; break; }
                            float g = Ground(bx, bz);
                            if (g <= 0f) continue;
                            float hh = g;
                            SampleRivers(bx, bz, ref hh, out _, out float wl);
                            if (!float.IsNegativeInfinity(wl) && wl > g + 0.05f && g > 0.05f) continue;
                            low = Math.Min(low, g);
                        }
                        if (!lake && low < float.MaxValue) cap[k] = Math.Min(cap[k], Math.Max(low + 0.08f, 0.05f));
                    }
                    bool any = false;
                    for (int k = 0; k < m; k++)
                    {
                        if (r.FallId != null && r.FallId[k] >= 0) continue;
                        float c = cap[k];
                        if (k > 0 && !(r.FallId != null && r.FallId[k - 1] >= 0)) c = Math.Min(c, r.W[k - 1]);   // never higher downstream
                        if (r.W[k] > c + 0.005f) { r.W[k] = c; any = true; }
                        if (r.Bed != null && r.Bed[k] > r.W[k]) r.Bed[k] = r.W[k];
                    }
                    if (any) lock (gate) changed.Add(r);
                    return acc;
                }, acc => HydrologySystem.Unstage());
                HydrologySystem.Stage(this, isl);   // (this thread may have run a partition: staged again)
                if (changed.Count == 0) return;
                foreach (var r in changed)
                {
                    FinishLine(r);
                    for (int k = 0; k < r.Count; k++) r.Foam[k] = Math.Clamp((r.Slope[k] - 0.1f) * 2f, 0f, 0.5f);
                }
                BuildSegments();
            }
            finally { HydrologySystem.Unstage(); }
        }

        internal void BuildSegments()
        {
            var segs = new List<Seg>();
            foreach (var r in Rivers) ComputeCurvature(r);
            _rivAlong = new float[Rivers.Count][];
            _rivLevel = new float[Rivers.Count][];
            for (int ri = 0; ri < Rivers.Count; ri++)
            {
                var r = Rivers[ri];
                _rivAlong[ri] = r.Along;
                _rivLevel[ri] = r.Bed ?? r.W;
                for (int k = 0; k < r.Count - 1; k++)
                {
                    float wa = r.Bed?[k] ?? r.W[k], wb = r.Bed?[k + 1] ?? r.W[k + 1];
                    segs.Add(new Seg
                    {
                        R = ri, K = k,
                        Ax = r.X[k], Az = r.Z[k], Bx = r.X[k + 1], Bz = r.Z[k + 1],
                        Wa = wa, Wb = wb, Ha = r.Width[k] * 0.5f, Hb = r.Width[k + 1] * 0.5f,
                        Oa = r.Orig?[k] ?? wa, Ob = r.Orig?[k + 1] ?? wb,
                        F = r.FallId != null ? r.FallId[k] : (short)-1,
                        Sl = (r.Slope[k] + r.Slope[k + 1]) * 0.5f,
                        Ka = r.Curv[k], Kb = r.Curv[k + 1],
                        Ba = r.Braid[k], Bb = r.Braid[k + 1],
                        Aa = r.Along[k], Ab = r.Along[k + 1],
                    });
                }
            }
            _segs = segs.ToArray();
            for (int i = 0; i < _segs.Length; i++) _segs[i].Reach();
            _falls = Falls.ToArray();
            _bSize = Cell * 2;
            _bn = (int)Math.Ceiling(N * Cell / _bSize);
            var counts = new int[_bn * _bn + 1];
            void Range(in Seg s, out int x0, out int x1, out int z0, out int z1)
            {
                double pad = Math.Max(s.Ha, s.Hb) * 5.6 + 240;   // the widest valley wall (see SampleRivers) and its floodplain
                x0 = Math.Max(0, (int)((Math.Min(s.Ax, s.Bx) - pad - X0) / _bSize));
                x1 = Math.Min(_bn - 1, (int)((Math.Max(s.Ax, s.Bx) + pad - X0) / _bSize));
                z0 = Math.Max(0, (int)((Math.Min(s.Az, s.Bz) - pad - Z0) / _bSize));
                z1 = Math.Min(_bn - 1, (int)((Math.Max(s.Az, s.Bz) + pad - Z0) / _bSize));
            }
            for (int i = 0; i < _segs.Length; i++)
            {
                Range(_segs[i], out int x0, out int x1, out int z0, out int z1);
                for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) counts[z * _bn + x]++;
            }
            var start = new int[_bn * _bn + 1];
            for (int b = 0; b < _bn * _bn; b++) start[b + 1] = start[b] + counts[b];
            var fill = (int[])start.Clone();
            var items = new int[start[_bn * _bn]];
            for (int i = 0; i < _segs.Length; i++)
            {
                Range(_segs[i], out int x0, out int x1, out int z0, out int z1);
                for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) items[fill[z * _bn + x]++] = i;
            }
            _bItems = items;
            _bStart = start;
        }
    }

    /// <summary>The world was made again while an island's rivers were worked out for it (see HydrologySystem.IsStale): the
    /// computation stops, nothing of it is kept.</summary>
    public sealed class StaleWorldException : Exception
    {
        public StaleWorldException() : base("world made again") { }
    }

    /// <summary>
    /// Registry and background computation of <see cref="IslandHydrology"/>. The terrain function asks for
    /// an island's hydrology without ever blocking: missing data is queued (nearest island first) and
    /// computed on a dedicated low-priority thread; <see cref="Completed"/> tells the world which areas to
    /// rebuild.
    /// </summary>
    public static class HydrologySystem
    {
        public static bool Enabled { get; private set; }
        public static volatile bool Boost;
        public static int Version { get; private set; }
        public static double CamX, CamZ;

        public static readonly System.Collections.Concurrent.ConcurrentQueue<IslandHydrology> Completed = new();
        private static readonly System.Collections.Concurrent.ConcurrentDictionary<(int, int), IslandHydrology> Done = new();
        private static readonly object Lock = new();
        private static readonly List<TerrainSampler.CellIsland> Queue = new();
        // The world (TerrainSampler.Epoch) of the island each cell's rivers were asked for: an island of an older world
        // never keeps the newer one's request out (v136: a terrain piece still being built for the world before asked
        // for its island's rivers after the reset; they were worked out on that island's grid with the new world's
        // ground, and the new world's own island was never queued).
        private static readonly Dictionary<(int, int), int> Requested = new();
        private static readonly List<TerrainSampler.CellIsland> _current = new();
        private static readonly List<Thread> Workers = new();
        private static bool _stopping;
        private static readonly AutoResetEvent Signal = new(false);

        /// <summary>Islands below this radius (m) get no rivers.</summary>
        public const double MinRadius = 900.0;

        /// <summary>Dev: TD_DIAG=1 tells when something made for a world is dropped because the world was made again.</summary>
        public static readonly bool Diag = Environment.GetEnvironmentVariable("TD_DIAG") == "1";

        /// <summary>Rivers worked out for a world made again meanwhile, dropped (neither kept on the disk nor used).</summary>
        public static int StatStaleDropped;

        /// <summary>Dev: TD_SLOW_HYDRO=ms waits that long before keeping each island's rivers (a slow phone: the « Relief »
        /// button pressed meanwhile, see dev/HydroProbe PROBE_TOGGLES).</summary>
        private static readonly int SlowHydroMs = int.TryParse(Environment.GetEnvironmentVariable("TD_SLOW_HYDRO"), out int sh) ? sh : 0;

        // A reset invalidates queued islands but a running job may still be
        // inside the native library. Join every caller before Godot unloads it.
        public static void Shutdown()
        {
            Thread[] threads;
            lock (Lock)
            {
                _stopping = true;
                Reset(false);
                threads = Workers.ToArray();
            }
            TerrainSampler.Invalidate();
            Signal.Set();
            foreach (var thread in threads) thread.Join();
            lock (Lock)
            {
                Workers.Clear();
                _stopping = false;
            }
        }

        public static void Reset(bool enabled)
        {
            lock (Lock)
            {
                Version++;
                Enabled = enabled;
                Queue.Clear();
                Requested.Clear();
                Done.Clear();
                while (Completed.TryDequeue(out _)) { }
            }
        }

        /// <summary>The island belongs to a world made again since (see TerrainSampler.Invalidate): its rivers are neither
        /// asked for, nor kept, nor given to the new world's island.</summary>
        public static bool IsStale(TerrainSampler.CellIsland isl) => isl.Epoch != TerrainSampler.Epoch;

        /// <summary>Stops the computation of an island whose world was made again (see <see cref="StaleWorldException"/>).</summary>
        public static void ThrowIfStale(TerrainSampler.CellIsland isl)
        {
            if (IsStale(isl)) throw new StaleWorldException();
        }

        /// <summary>Non-blocking: the island's hydrology if computed, otherwise queues it and returns null.</summary>
        // The hydrology being finished on this thread, before it is published (IslandHydrology.FitToFinalGround samples
        // the final terrain, which asks for the island's hydrology).
        [ThreadStatic] private static IslandHydrology _staged;
        [ThreadStatic] private static int _stagedGx, _stagedGz;

        internal static void Stage(IslandHydrology hy, TerrainSampler.CellIsland isl) { _staged = hy; _stagedGx = isl.Gx; _stagedGz = isl.Gz; }
        internal static void Unstage() => _staged = null;

        public static IslandHydrology TryGet(TerrainSampler.CellIsland isl)
        {
            if (_staged != null && isl.Gx == _stagedGx && isl.Gz == _stagedGz) return _staged;
            var hy = isl.Hydro;
            if (hy != null) return hy;
            if (!Enabled || isl.RadiusWorld < MinRadius) return null;
            // (an island of a world made again since, still held by a terrain piece being built for it: nothing asked)
            if (IsStale(isl)) return null;
            if (Done.TryGetValue((isl.Gx, isl.Gz), out hy) && hy.Epoch == isl.Epoch) { isl.Hydro = hy; return hy; }
            if (Interlocked.Exchange(ref isl.HydroRequested, 1) == 0)
            {
                lock (Lock)
                {
                    if (_stopping || !Enabled) return null;
                    var cell = (isl.Gx, isl.Gz);
                    if (!IsStale(isl) && (!Requested.TryGetValue(cell, out int asked) || asked != isl.Epoch))
                    {
                        Requested[cell] = isl.Epoch;
                        Queue.RemoveAll(q => q.Gx == isl.Gx && q.Gz == isl.Gz);   // (an older world's island of that cell)
                        Queue.Add(isl);
                    }
                    if (Workers.Count == 0)
                    {
                        // Two islands at a time on 4+ cores (the erosion pass is sequential).
                        int threads = Environment.ProcessorCount >= 4 ? 2 : 1;
                        for (int t = 0; t < threads; t++)
                        {
                            var th = new Thread(Loop) { IsBackground = true, Priority = ThreadPriority.BelowNormal, Name = $"Hydrology{t}" };
                            th.Start();
                            Workers.Add(th);
                        }
                    }
                }
                Signal.Set();
            }
            return null;
        }

        public static bool WillHaveHydrology(TerrainSampler.CellIsland isl) => Enabled && isl.RadiusWorld >= MinRadius;

        /// <summary>Queued or running islands whose area comes within <paramref name="radius"/> of a point.</summary>
        public static int PendingNear(double x, double z, double radius)
        {
            int count = 0;
            // (an island of a world made again since, still being worked out, is waited for by nothing)
            lock (Lock)
            {
                foreach (var isl in Queue) if (!IsStale(isl) && Dist(isl, x, z) < radius) count++;
                foreach (var c in _current) if (!IsStale(c) && Dist(c, x, z) < radius) count++;
            }
            return count;
        }

        /// <summary>True while an island that can shape this rectangle is still queued or computing.</summary>
        public static bool AnyPendingInRect(double minX, double minZ, double maxX, double maxZ)
        {
            lock (Lock)
            {
                foreach (var isl in Queue) if (!IsStale(isl) && Overlaps(isl, minX, minZ, maxX, maxZ)) return true;
                foreach (var c in _current) if (!IsStale(c) && Overlaps(c, minX, minZ, maxX, maxZ)) return true;
                return false;
            }
        }

        /// <summary>The rectangles of the queued and running islands (minX, minZ, maxX, maxZ), taken once: callers that
        /// test many rectangles in a frame test them against this copy instead of taking the lock each time.</summary>
        public static void PendingRects(List<(double, double, double, double)> into)
        {
            into.Clear();
            lock (Lock)
            {
                foreach (var isl in Queue) { if (IsStale(isl)) continue; double r = isl.Bound * TerrainSampler.HScale; into.Add((isl.CenterX - r, isl.CenterZ - r, isl.CenterX + r, isl.CenterZ + r)); }
                foreach (var c in _current) { if (IsStale(c)) continue; double r = c.Bound * TerrainSampler.HScale; into.Add((c.CenterX - r, c.CenterZ - r, c.CenterX + r, c.CenterZ + r)); }
            }
        }

        public static bool AnyIn(List<(double, double, double, double)> rects, double minX, double minZ, double maxX, double maxZ)
        {
            foreach (var (a, b, c, d) in rects) if (c >= minX && a <= maxX && d >= minZ && b <= maxZ) return true;
            return false;
        }

        private static bool Overlaps(TerrainSampler.CellIsland isl, double minX, double minZ, double maxX, double maxZ)
        {
            double r = isl.Bound * TerrainSampler.HScale;
            return isl.CenterX + r >= minX && isl.CenterX - r <= maxX && isl.CenterZ + r >= minZ && isl.CenterZ - r <= maxZ;
        }

        public static IslandHydrology Get(int gx, int gz) => Done.TryGetValue((gx, gz), out var h) ? h : null;

        public static int PendingCount
        {
            get
            {
                lock (Lock)
                {
                    int count = 0;
                    foreach (var isl in Queue) if (!IsStale(isl)) count++;
                    foreach (var c in _current) if (!IsStale(c)) count++;
                    return count;
                }
            }
        }

        private static double Dist(TerrainSampler.CellIsland isl, double x, double z)
        {
            double dx = isl.CenterX - x, dz = isl.CenterZ - z;
            return Math.Max(0, Math.Sqrt(dx * dx + dz * dz) - isl.RadiusWorld * 1.3);
        }

        private static TerrainSampler.CellIsland _exclusive;   // island computed alone, on every core

        private static void Loop()
        {
            while (true)
            {
                // Initial load: nothing else to do, all cores; in game: a third of them (no frame hitches).
                int par = Boost ? Math.Max(1, Environment.ProcessorCount / 2) : Math.Clamp(Environment.ProcessorCount / 4, 1, 2);
                TerrainSampler.CellIsland job = null;
                int version;
                bool exclusive = false;
                lock (Lock)
                {
                    if (_stopping) return;
                    version = Version;
                    // (islands of a world made again while they waited: dropped)
                    for (int i = Queue.Count - 1; i >= 0; i--)
                        if (IsStale(Queue[i])) { Forget(Queue[i]); Queue.RemoveAt(i); }
                    if (_exclusive == null)
                    {
                        int best = -1;
                        double bestD = double.MaxValue;
                        for (int i = 0; i < Queue.Count; i++)
                        {
                            double d = Dist(Queue[i], CamX, CamZ);
                            if (d < bestD) { bestD = d; best = i; }
                        }
                        if (best >= 0)
                        {
                            job = Queue[best]; Queue.RemoveAt(best);
                            // Initial load, the island under the camera, nothing else running: it alone holds the
                            // loading screen, so it gets every core (a second island beside it only slowed it).
                            if (Boost && bestD <= 0.0 && _current.Count == 0) { _exclusive = job; exclusive = true; }
                            _current.Add(job);
                        }
                    }
                }
                if (job == null) { Signal.WaitOne(_exclusive != null ? 100 : 500); continue; }
                if (exclusive) par = Environment.ProcessorCount;
                try { RunJob(job, version, par); }
                finally
                {
                    if (exclusive) { lock (Lock) _exclusive = null; Signal.Set(); }
                }
            }
        }

        /// <summary>Under the lock: the cell's request forgotten if it was this island's (another world's island of the
        /// same cell asks again).</summary>
        private static void Forget(TerrainSampler.CellIsland isl)
        {
            var cell = (isl.Gx, isl.Gz);
            if (Requested.TryGetValue(cell, out int asked) && asked == isl.Epoch) Requested.Remove(cell);
        }

        private static void RunJob(TerrainSampler.CellIsland job, int version, int par)
        {
            IslandHydrology hy = null;
            try
            {
                if (IsStale(job)) return;   // (its world made again while it waited)
                // The cache file named now, in the island's own world (named when saved, after the world was made again
                // meanwhile, the rivers worked out for the old world were kept under the new world's name; v136).
                string file = HydroCache.PathFor(job);
                // (by the Rust engine: read or worked out, kept on the disk, fitted to the ground, then handed over whole)
                if (Native.Hydro(job, par, out var made, out bool read, out double readMs, out double fitMs))
                {
                    hy = made;
                    if (SlowHydroMs > 0) Thread.Sleep(SlowHydroMs);
                    if (read) Godot.GD.Print($"[hydro] island ({job.Gx},{job.Gz}) from cache in {readMs:0} ms, fitted to the final ground in {fitMs:0} ms (Rust)");
                    return;
                }
                var swc = System.Diagnostics.Stopwatch.StartNew();
                try { hy = HydroCache.TryLoad(job, file); } catch { hy = null; }
                bool fromCache = hy != null;
                if (hy == null)
                {
                    long tc = System.Diagnostics.Stopwatch.GetTimestamp();
                    try { hy = IslandHydrology.Compute(job, par); Native.Note("rivières", false, tc); }
                    catch (StaleWorldException) { hy = null; return; }
                    catch (Exception e)
                    {
                        Godot.GD.PrintErr($"Hydrology failed for island ({job.Gx},{job.Gz}): {e}");
                        hy = new IslandHydrology { Gx = job.Gx, Gz = job.Gz };
                        file = null;
                    }
                    if (SlowHydroMs > 0) Thread.Sleep(SlowHydroMs);   // (dev: a slow phone, the world made again meanwhile)
                    // (saved before the final-ground pass: the cache keeps the simulation's own levels, the pass runs again
                    // on every load; never when the world was made again meanwhile)
                    if (file != null && version == Version && !IsStale(job))
                    {
                        try { HydroCache.Save(job, hy, file); } catch (Exception e) { Godot.GD.PrintErr($"[hydro] cache save failed: {e.Message}"); }
                    }
                }
                if (IsStale(job)) return;
                long tl = swc.ElapsedMilliseconds;
                try { hy.FitToFinalGround(job, par); } catch (Exception e) { Godot.GD.PrintErr($"[hydro] fit to final ground failed: {e.Message}"); }
                if (fromCache) Godot.GD.Print($"[hydro] island ({job.Gx},{job.Gz}) from cache in {tl} ms, fitted to the final ground in {swc.ElapsedMilliseconds - tl} ms");
            }
            finally
            {
                lock (Lock)
                {
                    _current.Remove(job);
                    if (hy != null && version == Version && !IsStale(job))
                    {
                        hy.Epoch = job.Epoch;
                        Done[(job.Gx, job.Gz)] = hy;
                        job.Hydro = hy;
                        Completed.Enqueue(hy);
                    }
                    else
                    {
                        Forget(job);
                        StatStaleDropped++;
                        if (Diag) Godot.GD.Print($"[diag] rivers of ({job.Gx},{job.Gz}) for world {job.Epoch} dropped: the world is now {TerrainSampler.Epoch}");
                    }
                }
            }
        }

        /// <summary>
        /// Climatic snowline (glacier equilibrium-line altitude): ~2300 m around the start (summits of the
        /// big islands are glaciated, like Patagonia / New Zealand) rising to tropical values (>4500 m,
        /// no ice) in other regions of the world.
        /// </summary>
        public static float SnowLine(double x, double z)
        {
            float t = TerrainSampler.ValueNoiseD(x / 260000.0, z / 260000.0, 97u);
            float tropical = TerrainSampler.SmoothStepF(0.35f, 0.7f, t);
            double d = Math.Sqrt(x * x + z * z);
            tropical *= TerrainSampler.SmoothStepF(60000f, 160000f, (float)d);
            return 2300f + tropical * 2600f;
        }
    }
}
