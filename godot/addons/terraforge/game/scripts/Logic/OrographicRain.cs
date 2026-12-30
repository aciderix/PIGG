using System;
using System.Threading.Tasks;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// The rain of an island (trial "pluie", TD_GEN=pluie; docs/essais/phase3.md, section 2). The trade wind from the
    /// east-north-east (the swell's: CoastCliffs) brings sea air that rains out where the relief lifts it. On the real
    /// high islands of the trades (CHELSA V2.1, docs/essais/reel/pluie.json), the windward side gets 1.3 to 3 times the
    /// leeward side's rain on the big islands, most of it falls between 500 and 1 000 m, and the summits above the
    /// trade-wind inversion (near 2 000 m) are dry.
    ///
    /// The same model as tools/reel/pluie_modele.py, which fits its constants on the real islands: a column of sea air
    /// is carried downwind across the hydrology grid, cell after cell from the upwind sea.
    ///  * Where the wind climbs the relief (smoothed over <see cref="Smooth"/> m), the air condenses
    ///    q × Lift × climbed slope × vapour(height): the vapour thins out with height and is cut above the inversion.
    ///  * The condensed water falls <see cref="Drift"/> km further downwind (the time drops take to form and fall:
    ///    Smith and Barstad 2004).
    ///  * Showers fall everywhere (q × Showers), damped where the air comes down (rain shadow) and above the inversion.
    ///  * The column loses <see cref="Dry"/> of its water for each unit of rain it makes, and fills up again over the sea.
    ///
    /// Returned as a factor of the island's mean rain on land (mean 1). The flow accumulation weights each cell with it
    /// (discharge instead of drained area), so the erosion, the river starts and the river widths follow the rain.
    /// </summary>
    public static class OrographicRain
    {
        public static readonly bool On = GenExperiments.Flags.Contains("pluie");
        /// <summary>Where the wind comes from (unit vector, x east, z north): the trades, from the east-north-east.</summary>
        public const float FromX = 0.93f, FromZ = 0.37f;

        // Constants fitted on the real islands (tools/reel/pluie_modele.py calibre, docs/essais/reel/pluie_modele.json:
        // 65 trade-wind high islands, the big high ones weighing more; 30 November).
        public static float Showers = 0.8487f, Lift = 18.08f, VapourScale = 3303f, Inversion = 1317f, InvCut = 0f, Dry = 0.009933f;
        public static float SeaRefill = 25f, Drift = 13.11f, Smooth = 5295f, Shadow = 0.08009f, ShadowSlope = 0.01935f;

        /// <summary>The rain factor of every cell of an n × n grid (cell (i, j) at x = i, z = j; heights in metres).</summary>
        public static float[] Compute(float[] h, bool[] own, int n, double cell, int parallelism = 1)
        {
            // relief seen by the wind: three box blurs (about a Gaussian of sigma Smooth / 2)
            var hs = new float[n * n];
            for (int c = 0; c < hs.Length; c++) hs[c] = Math.Max(h[c], 0f);
            double sigma = Math.Max(0.5, Smooth / cell / 2.0);
            int rad = Math.Max(1, (int)Math.Round((Math.Sqrt(1.0 + 4.0 * sigma * sigma) - 1.0) / 2.0));
            for (int pass = 0; pass < 3; pass++) hs = BoxBlur(hs, n, rad, parallelism);

            // the slope the wind climbs, along its way (toward -From)
            float tx = -FromX, tz = -FromZ;
            float tl = MathF.Sqrt(tx * tx + tz * tz);
            tx /= tl; tz /= tl;
            var climb = new float[n * n];
            float inv2 = (float)(1.0 / (2.0 * cell));
            for (int j = 0; j < n; j++)
                for (int i = 0; i < n; i++)
                {
                    int il = Math.Max(i - 1, 0), ir = Math.Min(i + 1, n - 1), jd = Math.Max(j - 1, 0), ju = Math.Min(j + 1, n - 1);
                    float gx = (hs[j * n + ir] - hs[j * n + il]) * inv2 * (2f / Math.Max(1, ir - il));
                    float gz = (hs[ju * n + i] - hs[jd * n + i]) * inv2 * (2f / Math.Max(1, ju - jd));
                    climb[j * n + i] = tx * gx + tz * gz;
                }

            // the sweep: along x (the wind's main direction), rows shifted by r per column
            var rain = new float[n * n];
            bool alongX = Math.Abs(tx) >= Math.Abs(tz);
            float main = alongX ? tx : tz, side = alongX ? tz : tx;
            float r = side / Math.Abs(main);
            float dl = (float)(cell * Math.Sqrt(1.0 + r * r) / 1000.0);
            float aDrift = Math.Min(1f, dl / Drift), aSea = Math.Min(1f, dl / SeaRefill);
            var qPrev = new float[n];
            var fPrev = new float[n];
            var q = new float[n];
            var f = new float[n];
            Array.Fill(qPrev, 1f);
            int start = main > 0 ? 0 : n - 1, stepK = main > 0 ? 1 : -1;
            for (int k = 0, a = start; k < n; k++, a += stepK)
            {
                for (int b = 0; b < n; b++)
                {
                    float qUp, fUp;
                    if (k == 0) { qUp = 1f; fUp = 0f; }
                    else
                    {
                        // upwind point in the previous line: b - r (beyond the grid: open sea)
                        float src = b - r;
                        int b0 = (int)MathF.Floor(src);
                        float t = src - b0;
                        qUp = Lerp(Get(qPrev, b0, n, 1f), Get(qPrev, b0 + 1, n, 1f), t);
                        fUp = Lerp(Get(fPrev, b0, n, 0f), Get(fPrev, b0 + 1, n, 0f), t);
                    }
                    int c = alongX ? b * n + a : a * n + b;
                    float z = hs[c], s = climb[c];
                    bool sea = h[c] <= 0f;
                    float vap = MathF.Exp(-z / VapourScale) * (1f - InvCut * SmoothStep(Inversion - 300f, Inversion + 900f, z));
                    float cond = sea ? 0f : qUp * Lift * Math.Max(s, 0f) * vap;
                    float shadow = 1f - Shadow * SmoothStep(0f, ShadowSlope, -s);
                    float show = qUp * Showers * shadow * (1f - 0.5f * SmoothStep(Inversion, Inversion + 1500f, z));
                    float fall = fUp + (cond - fUp) * aDrift;
                    rain[c] = show + fall;
                    float qn = Math.Max(qUp * (1f - Math.Min(0.95f, Dry * (cond + show) * dl)), 0.02f);
                    q[b] = sea ? qUp + (1f - qUp) * aSea : qn;
                    f[b] = fall;
                }
                (qPrev, q) = (q, qPrev);
                (fPrev, f) = (f, fPrev);
            }

            // as a factor of the island's mean rain on land
            double sum = 0; long cnt = 0;
            for (int c = 0; c < rain.Length; c++)
                if (own[c] && h[c] > 0f) { sum += rain[c]; cnt++; }
            float mean = cnt > 0 ? (float)(sum / cnt) : 1f;
            if (mean <= 1e-9f) mean = 1f;
            for (int c = 0; c < rain.Length; c++) rain[c] /= mean;
            return rain;
        }

        /// <summary>The rain factor at a world point of an island's hydrology grid (bilinear; 1 off the grid).</summary>
        public static float At(float[] rain, int n, double x0, double z0, double cell, double x, double z)
        {
            if (rain == null) return 1f;
            double fx = (x - x0) / cell - 0.5, fz = (z - z0) / cell - 0.5;
            int i = (int)Math.Floor(fx), j = (int)Math.Floor(fz);
            if (i < 0 || j < 0 || i >= n - 1 || j >= n - 1) return 1f;
            float tx = (float)(fx - i), tz = (float)(fz - j);
            return Lerp(Lerp(rain[j * n + i], rain[j * n + i + 1], tx), Lerp(rain[(j + 1) * n + i], rain[(j + 1) * n + i + 1], tx), tz);
        }

        private static float Get(float[] a, int k, int n, float outside) => k < 0 || k >= n ? outside : a[k];

        private static float Lerp(float a, float b, float t) => a + (b - a) * t;

        private static float SmoothStep(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }

        private static float[] BoxBlur(float[] src, int n, int rad, int parallelism)
        {
            var tmp = new float[src.Length];
            var dst = new float[src.Length];
            var po = new ParallelOptions { MaxDegreeOfParallelism = Math.Max(1, parallelism) };
            Parallel.For(0, n, po, j =>
            {
                double s = 0; int c = 0;
                for (int d = 0; d <= rad && d < n; d++) { s += src[j * n + d]; c++; }
                for (int i = 0; i < n; i++)
                {
                    tmp[j * n + i] = (float)(s / c);
                    int add = i + rad + 1, rem = i - rad;
                    if (add < n) { s += src[j * n + add]; c++; }
                    if (rem >= 0) { s -= src[j * n + rem]; c--; }
                }
            });
            Parallel.For(0, n, po, i =>
            {
                double s = 0; int c = 0;
                for (int d = 0; d <= rad && d < n; d++) { s += tmp[d * n + i]; c++; }
                for (int j = 0; j < n; j++)
                {
                    dst[j * n + i] = (float)(s / c);
                    int add = j + rad + 1, rem = j - rad;
                    if (add < n) { s += tmp[add * n + i]; c++; }
                    if (rem >= 0) { s -= tmp[rem * n + i]; c--; }
                }
            });
            return dst;
        }
    }
}
