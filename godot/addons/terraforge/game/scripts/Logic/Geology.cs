using System;
using System.Collections.Generic;
using System.Runtime.CompilerServices;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// The rock of an island (experiment "geo", TD_GEN=geo; see docs/recherches/criques.md): where the sea finds it
    /// weak, the coast falls back into bays, coves and narrow inlets; where it is hard, it stands out in headlands.
    /// A volcanic island is built of lava flows that ran down from the summit to the sea: bands radiating from it,
    /// so across the coast, massive basalt (hard) alternating with scoria, ash and weathered flows (soft), a few
    /// hundred metres wide where they meet the sea. Dykes (lava that set in radial fissures) are harder than the
    /// rock round them, but their contacts are jointed and weak. Faults cut straight across the island, a crushed
    /// and weak zone a few tens of metres wide. Worked out per island from its hydrology grid (the summit) and its
    /// position (the seed); sampled on demand, a few noises and a dozen lines per point.
    /// </summary>
    public sealed class Geology
    {
        public double Cx, Cz;          // the summit
        public double Radius;          // summit to the farthest coast (m)
        public float BandK;            // lava flow bands per radian (about 350 m wide at the coast)
        public readonly List<Line> Dykes = new();
        public readonly List<Line> Faults = new();
        private uint _seed;

        /// <summary>A dyke (a ray from the summit, from R0 to R1) or a fault (a straight line through a point).</summary>
        public sealed class Line
        {
            public double X0, Z0, Dx, Dz;   // a point and a unit direction
            public double R0, R1;           // dykes: the stretch along the ray (distance from the summit)
            public float Half;              // half width of the core (dykes) or of the crushed zone (faults)
        }

        private static readonly ConditionalWeakTable<IslandHydrology, Geology> Cache = new();

        public static Geology Get(IslandHydrology hy)
        {
            if (hy == null || hy.Height == null) return null;
            return Cache.GetValue(hy, Build);
        }

        private static Geology Build(IslandHydrology hy)
        {
            int n = hy.N;
            var g = new Geology();
            // the summit: the highest cell of the grid
            float best = float.MinValue; int bc = 0;
            for (int c = 0; c < n * n; c++) if (hy.Height[c] > best) { best = hy.Height[c]; bc = c; }
            g.Cx = hy.X0 + (bc % n + 0.5) * hy.Cell;
            g.Cz = hy.Z0 + (bc / n + 0.5) * hy.Cell;
            double rmax = 0;
            for (int c = 0; c < n * n; c++)
            {
                if (hy.Height[c] <= 0f) continue;
                double x = hy.X0 + (c % n + 0.5) * hy.Cell - g.Cx, z = hy.Z0 + (c / n + 0.5) * hy.Cell - g.Cz;
                rmax = Math.Max(rmax, Math.Sqrt(x * x + z * z));
            }
            g.Radius = Math.Max(2000.0, rmax);
            g._seed = Hash((uint)(int)Math.Round(hy.X0), (uint)(int)Math.Round(hy.Z0));
            g.BandK = (float)(g.Radius * 0.75 / 350.0);
            var rng = new Random((int)(g._seed & 0x7fffffff));
            // Dykes: radial, from part way down the flanks, some to the coast and beyond (a rift has more of them on
            // one side: a preferred bearing).
            double rift = rng.NextDouble() * Math.PI * 2;
            int dykes = 7 + rng.Next(0, 6);
            for (int k = 0; k < dykes; k++)
            {
                double a = rng.NextDouble() < 0.6 ? rift + (rng.NextDouble() - 0.5) * 0.9 + (rng.Next(2) == 0 ? 0 : Math.PI) : rng.NextDouble() * Math.PI * 2;
                g.Dykes.Add(new Line
                {
                    X0 = g.Cx, Z0 = g.Cz, Dx = Math.Cos(a), Dz = Math.Sin(a),
                    R0 = g.Radius * (0.15 + 0.35 * rng.NextDouble()), R1 = g.Radius * (0.85 + 0.35 * rng.NextDouble()),
                    Half = (float)(4.0 + 3.5 * rng.NextDouble()),
                });
            }
            // Faults: straight, across the island.
            int faults = 2 + rng.Next(0, 3);
            for (int k = 0; k < faults; k++)
            {
                double a = rng.NextDouble() * Math.PI;
                double off = (rng.NextDouble() - 0.5) * g.Radius;
                g.Faults.Add(new Line
                {
                    X0 = g.Cx - Math.Sin(a) * off, Z0 = g.Cz + Math.Cos(a) * off, Dx = Math.Cos(a), Dz = Math.Sin(a),
                    Half = (float)(12.0 + 10.0 * rng.NextDouble()),
                });
            }
            return g;
        }

        /// <summary>
        /// How weak the rock is at a point: 0 (hard: massive basalt, a dyke's core) to 1 (soft: scoria and ash, a fault's
        /// crushed zone, a dyke's jointed contact). <paramref name="dyke"/>: 1 inside a dyke's core.
        /// </summary>
        public float Weakness(double x, double z, out float dyke) => Sample(x, z, out _, out _, out dyke);

        /// <summary>
        /// The rock at a point: <paramref name="band"/> 0 (a hard lava flow) to 1 (a soft one), <paramref name="line"/> the
        /// weakness of a fault's crushed zone or a dyke's jointed contact (0 to 1), <paramref name="dyke"/> 1 inside a
        /// dyke's core. Returns the overall weakness (see <see cref="Weakness"/>).
        /// </summary>
        public float Sample(double x, double z, out float band, out float line, out float dyke)
        {
            dyke = 0f; line = 0f;
            double dx = x - Cx, dz = z - Cz;
            double r = Math.Sqrt(dx * dx + dz * dz);
            double th = Math.Atan2(dz, dx);
            // Lava flow bands: they meander as they run down (the bearing wobbles with the distance), sharp contacts.
            // (the wobble taken on the position and the bands on a noise periodic round the summit: on the bearing
            // itself both jumped where it wraps round, west of the summit, a straight seam)
            double thw = th + 0.05 * (TerrainSampler.ValueNoiseD(x / 900.0, z / 900.0, _seed ^ 0x1234u) - 0.5)
                            + 0.015 * (TerrainSampler.ValueNoiseD(x / 220.0, z / 220.0, _seed ^ 0x4321u) - 0.5);
            double turn = (thw / (2.0 * Math.PI)) + 1.0;   // > 0
            int p1 = Math.Max(3, (int)Math.Round(2.0 * Math.PI * BandK)), p2 = Math.Max(5, (int)Math.Round(2.0 * Math.PI * BandK * 2.7));
            float f = Periodic(turn * p1, p1, _seed ^ 0x5151u) * 0.8f + Periodic(turn * p2, p2, _seed ^ 0x7373u) * 0.2f;
            float soft = SmoothStep(0.44f, 0.56f, f);
            band = soft;
            float weak = 0.18f + 0.64f * soft;
            foreach (var fl in Faults)
            {
                double px = x - fl.X0, pz = z - fl.Z0;
                double d = Math.Abs(px * fl.Dz - pz * fl.Dx);
                if (d < fl.Half)
                {
                    float fw = 1f - SmoothStep(fl.Half * 0.5f, fl.Half, (float)d);
                    line = Math.Max(line, fw);
                    weak = Math.Max(weak, 0.7f + 0.3f * fw);
                }
            }
            foreach (var dk in Dykes)
            {
                double px = x - dk.X0, pz = z - dk.Z0;
                double along = px * dk.Dx + pz * dk.Dz;
                if (along < dk.R0 || along > dk.R1) continue;
                double d = Math.Abs(px * dk.Dz - pz * dk.Dx);
                if (d > dk.Half + 16f) continue;
                if (d < dk.Half) { dyke = Math.Max(dyke, 1f - SmoothStep(dk.Half * 0.6f, dk.Half, (float)d)); weak = Math.Min(weak, 0.05f + 0.9f * (1f - dyke)); }
                else
                {
                    float cw = 1f - SmoothStep(dk.Half + 4f, dk.Half + 16f, (float)d);   // the jointed contact
                    line = Math.Max(line, cw * 0.8f);
                    weak = Math.Max(weak, 0.92f * cw);
                }
            }
            return weak;
        }

        /// <summary>Smooth value noise along a circle of <paramref name="period"/> lattice steps (0..1).</summary>
        private static float Periodic(double t, int period, uint seed)
        {
            double fl = Math.Floor(t);
            int i0 = (int)(((long)fl % period + period) % period), i1 = (i0 + 1) % period;
            float a = (Hash((uint)i0, seed) & 0xffffu) / 65535f, b = (Hash((uint)i1, seed) & 0xffffu) / 65535f;
            float f = (float)(t - fl);
            f = f * f * (3f - 2f * f);
            return a + (b - a) * f;
        }

        private static uint Hash(uint a, uint b)
        {
            uint h = a * 0x9E3779B1u ^ (b + 0x7F4A7C15u) * 0x85EBCA77u;
            h ^= h >> 15; h *= 0x2C1B3C6Du; h ^= h >> 12; h *= 0x297A2D39u; h ^= h >> 15;
            return h;
        }

        private static float SmoothStep(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }
    }
}
