using System;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// The form of a river along its course (v124, the river trial; the player: « nos rivières sont de simples canaux lisses,
    /// droits, continus et vides qui se fondent pas dans le décor, aucune variation [...] comme des canaux artificiels »).
    /// A river is never the same from one stretch to the next: pools and riffles alternate every 5 to 7 channel widths on
    /// the gentle reaches (Leopold, Wolman and Miller 1964; Keller and Melhorn 1978), steps and pools every 1.5 to 3 widths
    /// on the steep ones (Chin 1999; Montgomery and Buffington 1997), at irregular intervals. A riffle is wider and shallow,
    /// the water dropping fast over it and breaking white; a pool is narrower and deep, its water almost level and dark.
    /// The mean slope is kept: the water drops 88 % of a cycle's fall over its riffle (or step), the rest across its pool.
    /// In a straight reach each pool lies against one bank, a bar across from it, one side then the other (Alternate).
    /// Nothing changes in the falls, their pools, the lakes and braided reaches, and it fades in over a cycle from a river's
    /// two ends (its source, a confluence, a lake, the sea), where its water must meet another's.
    /// The form is worked out at the river's own points and drawn straight between them, as its water's ribbon is: the
    /// terrain's carving (IslandHydrology.SampleRivers), the ribbon (HydroMesh) and the stones in the water (PropPlacement)
    /// read it alike, so the water fills the bed it is drawn in, with no point added to the ribbon (a first version followed
    /// the steps of the torrents with ribbons of 3 to 7 times the points: +60 % triangles and 150 MB more on the reference
    /// views). A cycle is therefore never shorter than three spacings of those points. Only with IslandHydrology.TrialRivers.
    /// </summary>
    public static class RiverForm
    {
        internal sealed class Form
        {
            public float[] WidthK, DepthK, LevelOff, SlopeK, Alt;
        }

        /// <summary>A river's form, worked out at its first use and kept with it (handed over with it to the other engine: read from the
        /// levels before the last fit to the ground, it is not worked out again after it).</summary>
        private static Form Of(RiverLine r)
        {
            var f = r.Form;
            if (f == null) r.Form = f = Build(r);
            return f;
        }

        /// <summary>A river's form worked out again at its next use: the generation changed its points (its levels fitted to
        /// the other rivers' valleys, a fall cut into it), after the ground was already asked with its form (v148).</summary>
        public static void Forget(RiverLine r) => r.Form = null;

        private static float Smooth(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }

        /// <summary>A cycle's length (m) at point k: 6 channel widths on gentle reaches, 2.2 on steep ones, 8 m at least, and
        /// at least three and a fifth of the spacing of the line's points there (each riffle and each pool on a point).</summary>
        private static float Lambda(RiverLine r, int k)
        {
            float lam = Math.Max(Math.Max(r.Width[k], 3f) * (6f + (2.2f - 6f) * Smooth(0.02f, 0.045f, Math.Max(r.Slope[k], 0f))), 8f);
            float sp = 0f;
            if (k > 0) sp = Math.Max(sp, r.Along[k] - r.Along[k - 1]);
            if (k + 1 < r.Count) sp = Math.Max(sp, r.Along[k + 1] - r.Along[k]);
            return Math.Max(lam, 3.2f * sp);
        }

        private static Form Build(RiverLine r)
        {
            int n = r.Count;
            var f = new Form { WidthK = new float[n], DepthK = new float[n], LevelOff = new float[n], SlopeK = new float[n], Alt = new float[n] };
            Array.Fill(f.WidthK, 1f); Array.Fill(f.DepthK, 1f); Array.Fill(f.SlopeK, 1f);
            if (n < 3 || r.Still) return f;
            var lam = new float[n]; var phase = new float[n];
            for (int k = 0; k < n; k++) lam[k] = Lambda(r, k);
            // the cycles at irregular intervals (0.75 to 1.25 of their length), each river its own start
            uint seed = (uint)(BitConverter.DoubleToInt64Bits(r.X[0]) ^ BitConverter.DoubleToInt64Bits(r.Z[0]) * 31);
            float sv = (seed % 1000u) / 1000f;
            phase[0] = sv;
            for (int k = 1; k < n; k++)
            {
                float ds = r.Along[k] - r.Along[k - 1];
                float rate = (0.75f + 0.5f * TerrainSampler.ValueNoiseD(r.Along[k] / (2.0 * lam[k]), sv * 97.0, 991u)) / lam[k];
                phase[k] = phase[k - 1] + ds * rate;
            }
            // none in the falls, braided reaches, lakes; faded in over a cycle from them and from the two ends
            var near = new float[n];
            float last = float.NegativeInfinity;
            for (int k = 0; k < n; k++)
            {
                bool hard = (r.FallId != null && r.FallId[k] >= 0) || r.Braid[k] > 0.3f;
                if (hard) last = r.Along[k];
                near[k] = r.Along[k] - last;
            }
            last = float.PositiveInfinity;
            for (int k = n - 1; k >= 0; k--)
            {
                bool hard = (r.FallId != null && r.FallId[k] >= 0) || r.Braid[k] > 0.3f;
                if (hard) last = r.Along[k];
                near[k] = Math.Min(near[k], last - r.Along[k]);
            }
            for (int k = 0; k < n; k++)
            {
                float lk = lam[k];
                float w = Smooth(0f, lk, r.Along[k] - r.Along[0]) * Smooth(0f, lk, r.Along[n - 1] - r.Along[k]) * Smooth(0.5f * lk, 1.5f * lk, near[k]);
                if (w <= 0f) continue;
                float u = phase[k] - MathF.Floor(phase[k]);
                float S = Math.Max(r.Slope[k], 0f);
                float rEnd = 0.42f - 0.17f * Smooth(0.02f, 0.045f, S);   // (a step is short, a riffle longer)
                float riffle = Smooth(0f, 0.08f, u) * (1f - Smooth(rEnd - 0.1f, rEnd, u));
                float pool = Smooth(rEnd + 0.04f, rEnd + 0.16f, u) * (1f - Smooth(0.86f, 0.98f, u));
                f.WidthK[k] = 1f + w * (0.35f * riffle - 0.2f * pool);
                f.DepthK[k] = 1f + w * (-0.5f * riffle + 0.5f * pool);
                float drop = Math.Min(S * lk, 1.6f);   // (the cycle's fall: a step of 1.6 m at most)
                float stepped = 0.88f * Smooth(0.03f, rEnd, u) + 0.12f * u;
                f.LevelOff[k] = Math.Min(0f, w * drop * (u - stepped));
                // the pools' bars, one side then the other
                float poolA = Smooth(rEnd - 0.04f, rEnd + 0.14f, u) * (1f - Smooth(0.86f, 0.99f, u));
                f.Alt[k] = ((long)MathF.Floor(phase[k]) & 1) == 0 ? w * poolA : -w * poolA;
            }
            // the slope's factor: of the water as it is drawn, straight from point to point, its level lowered across the pools
            for (int k = 0; k < n; k++)
            {
                int a = Math.Max(k - 1, 0), b = Math.Min(k + 1, n - 1);
                float ds = r.Along[b] - r.Along[a], S = Math.Max(r.Slope[k], 0f);
                if (ds < 1e-3f || S < 1e-4f) continue;
                f.SlopeK[k] = Math.Clamp((S + (f.LevelOff[a] - f.LevelOff[b]) / ds) / S, 0.05f, 6f);
            }
            return f;
        }

        /// <summary>
        /// The form at point k of the river (t of the way to point k + 1): its width's and depth's factors, how far its water
        /// lies under the level traced by the hydrology (m, 0 or less), and its local slope's factor (steep over a riffle,
        /// almost level across a pool). All 1, 1, 0, 1 without the trial.
        /// </summary>
        public static void At(RiverLine r, int k, float t, out float widthK, out float depthK, out float levelOff, out float slopeK)
        {
            widthK = 1f; depthK = 1f; levelOff = 0f; slopeK = 1f;
            if (!IslandHydrology.TrialRivers || r == null || r.Count < 2) return;
            var f = Of(r);
            k = Math.Clamp(k, 0, r.Count - 1);
            int k1 = Math.Min(k + 1, r.Count - 1);
            t = Math.Clamp(t, 0f, 1f);
            widthK = f.WidthK[k] + (f.WidthK[k1] - f.WidthK[k]) * t;
            depthK = f.DepthK[k] + (f.DepthK[k1] - f.DepthK[k]) * t;
            levelOff = f.LevelOff[k] + (f.LevelOff[k1] - f.LevelOff[k]) * t;
            slopeK = f.SlopeK[k] + (f.SlopeK[k1] - f.SlopeK[k]) * t;
        }

        /// <summary>
        /// Which side a pool's bar stands on at point k (t of the way to k + 1): +1 the left (the pool against the right
        /// bank), -1 the right, 0 over the riffles. In a straight reach the deepest water swings from one bank to the other
        /// from pool to pool, the riffle between them crossing over, and a bar of gravel stands across from each pool
        /// (alternate bars: Leopold and Wolman 1957; the flow bends inside its channel). The carving makes it a bend of the
        /// flow (IslandHydrology.SampleRivers).
        /// </summary>
        public static float Alternate(RiverLine r, int k, float t)
        {
            if (!IslandHydrology.TrialRivers || r == null || r.Count < 2) return 0f;
            var f = Of(r);
            k = Math.Clamp(k, 0, r.Count - 1);
            int k1 = Math.Min(k + 1, r.Count - 1);
            return f.Alt[k] + (f.Alt[k1] - f.Alt[k]) * Math.Clamp(t, 0f, 1f);
        }

        private static int Index(RiverLine r, float along)
        {
            int lo = 0, hi = r.Count - 1;
            while (hi - lo > 1)
            {
                int mid = (lo + hi) >> 1;
                if (r.Along[mid] <= along) lo = mid; else hi = mid;
            }
            return lo;
        }

        /// <summary>The same at a distance along the river (a ribbon run on into the water: its own points).</summary>
        public static void AtAlong(RiverLine r, float along, out float widthK, out float depthK, out float levelOff, out float slopeK)
        {
            widthK = 1f; depthK = 1f; levelOff = 0f; slopeK = 1f;
            if (!IslandHydrology.TrialRivers || r == null || r.Count < 2) return;
            if (along <= r.Along[0] || along >= r.Along[r.Count - 1]) return;
            int lo = Index(r, along), hi = lo + 1;
            float seg = Math.Max(r.Along[hi] - r.Along[lo], 1e-4f);
            At(r, lo, (along - r.Along[lo]) / seg, out widthK, out depthK, out levelOff, out slopeK);
        }

        /// <summary>
        /// Over a stretch of the river (a ribbon drawn far away through one point in four: HydroMesh): the widest width and
        /// the highest water there, so that the water reaches the bed's edges wherever its points fall (the terrain hides it
        /// where the bed is narrower), and the mean depth and slope.
        /// </summary>
        public static void Span(RiverLine r, float along0, float along1, out float widthK, out float depthK, out float levelOff, out float slopeK)
        {
            AtAlong(r, along0, out widthK, out depthK, out levelOff, out slopeK);
            if (!IslandHydrology.TrialRivers || r == null || r.Count < 2 || along1 <= along0) return;
            AtAlong(r, along1, out float w1, out float d1, out float o1, out float s1);
            widthK = Math.Max(widthK, w1); levelOff = Math.Max(levelOff, o1);
            float dSum = depthK + d1, sSum = slopeK + s1;
            int cnt = 2;
            var f = Of(r);
            for (int k = Index(r, along0) + 1; k < r.Count && r.Along[k] < along1; k++)
            {
                widthK = Math.Max(widthK, f.WidthK[k]); levelOff = Math.Max(levelOff, f.LevelOff[k]);
                dSum += f.DepthK[k]; sSum += f.SlopeK[k]; cnt++;
            }
            depthK = dSum / cnt; slopeK = sSum / cnt;
        }
    }
}
