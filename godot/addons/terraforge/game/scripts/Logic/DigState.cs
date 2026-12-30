using System;
using System.Collections.Concurrent;
using System.Collections.Generic;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// Hexagonal dig grid (same lattice as the old hexagon tiles: flat-top hexes, axial q / r) and the
    /// dig state of every cell (0 = intact, 1 = turned soil, 2 = hole, 3 = deep hole). Thread safe:
    /// vegetation placement (worker threads) leaves dug cells bare.
    /// </summary>
    public static class DigState
    {
        public const int MaxState = 3;
        public static double S = 1.08;   // centre spacing unit: (1 + gap) * hexR
        public static double HexR = 1.0;
        private static readonly ConcurrentDictionary<(long, long), int> Cells = new();
        public static bool Any => !Cells.IsEmpty;

        public static void Configure(double hexR, double gap) { HexR = hexR; S = (1 + gap) * hexR; Native.DigState_Configure(hexR, gap); }

        public static (double x, double z) Center(long q, long r) => (1.5 * S * q, Math.Sqrt(3.0) * S * (r + q / 2.0));

        /// <summary>Cell containing a world point (cube rounding).</summary>
        public static (long q, long r) CellAt(double x, double z)
        {
            double qf = x / (1.5 * S);
            double rf = z / (Math.Sqrt(3.0) * S) - qf / 2.0;
            double sf = -qf - rf;
            double rq = Math.Round(qf), rr = Math.Round(rf), rs = Math.Round(sf);
            double dq = Math.Abs(rq - qf), dr = Math.Abs(rr - rf), ds = Math.Abs(rs - sf);
            if (dq > dr && dq > ds) rq = -rr - rs;
            else if (dr > ds) rr = -rq - rs;
            return ((long)rq, (long)rr);
        }

        public static int Get(long q, long r) => Cells.TryGetValue((q, r), out var s) ? s : 0;
        public static void Set(long q, long r, int s) { if (s <= 0) Cells.TryRemove((q, r), out _); else Cells[(q, r)] = s; Native.DigState_Set(q, r, s); }
        public static void Clear() { Cells.Clear(); Native.DigState_Clear(); }
        public static IEnumerable<KeyValuePair<(long, long), int>> All => Cells;

        /// <summary>True when a plant at this point would stand in a dug cell (with a small margin).</summary>
        public static bool IsDugAt(double x, double z)
        {
            if (Cells.IsEmpty) return false;
            var (q, r) = CellAt(x, z);
            if (Get(q, r) > 0) return true;
            // Plants just across the edge would lean over the hole.
            var (cx, cz) = Center(q, r);
            double dx = x - cx, dz = z - cz;
            if (dx * dx + dz * dz < HexR * HexR * 0.5) return false;
            var (q2, r2) = CellAt(cx + dx * 1.35, cz + dz * 1.35);
            return (q2 != q || r2 != r) && Get(q2, r2) > 0;
        }
    }
}
