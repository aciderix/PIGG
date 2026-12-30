using System;
using System.Collections.Generic;
using Godot;
using TreasureDigger.Logic.Interiors;
using TreasureDigger.Logic.Settlements;
using NV = System.Numerics.Vector2;

namespace TreasureDigger.World
{
    public static partial class KitAssembler
    {
        private static readonly System.Collections.Concurrent.ConcurrentDictionary<int, Vector3[]> _casters = new();

        /// <summary>A piece's stand-in for the sun's shadow map (WorldManager.ShadowProxies): its farthest level's solid
        /// faces, and a faceted egg for its leaves; null for what casts nothing worth it.</summary>
        internal static Vector3[] CasterFor(int piece)
        {
            if (_casters.TryGetValue(piece, out var c)) return c;
            var it = TownKit.PackItem(piece);
            var size = it?.Box.Size ?? Vector3.Zero;
            bool arch = it != null && it.Family is "arch";
            bool cast = it != null && (arch ? it.Has("balcony") || it.Has("run") || it.Has("awning") || it.Has("canopy") || it.Has("chimney") || it.Name is "a_sunblind" or "a_shut_bahama" or "a_loft" or "a_dormer" || it.Name.StartsWith("a_arch") || it.Name.StartsWith("a_pergola") || it.Name.StartsWith("a_arcade")
                : it.Family is not "climb" && !it.Has("ware") && !it.Has("foot") && Math.Max(size.X, Math.Max(size.Y, size.Z)) > 0.55f && size.Y > 0.22f);
            if (!cast) { _casters[piece] = null; return null; }
            var d = it.Lod(2);
            var res = new List<Vector3>();
            Vector3 lo = new(1e9f, 1e9f, 1e9f), hi = -lo;
            for (int t = 0; t + 2 < d.I.Length; t += 3)
            {
                if (d.Uv2[d.I[t]].X > MegaPack.FloraLayer)
                {
                    for (int e = 0; e < 3; e++) { lo = lo.Min(d.V[d.I[t + e]]); hi = hi.Max(d.V[d.I[t + e]]); }
                    continue;
                }
                for (int e = 0; e < 3; e++) res.Add(d.V[d.I[t + e]]);
            }
            if (hi.X > lo.X && hi.Y - lo.Y > 0.25f)
            {
                // the leaves: an egg of eight sides, a little within their bounds
                Vector3 m = (lo + hi) / 2f, r = (hi - lo) / 2f * 0.80f;
                const int n = 8;
                Vector3 Ring(int i, float y, float k) => m + new Vector3(r.X * k * MathF.Cos(MathF.Tau * i / n), r.Y * y, r.Z * k * MathF.Sin(MathF.Tau * i / n));
                for (int i = 0; i < n; i++)
                {
                    Vector3 a0 = Ring(i, -0.45f, 0.85f), a1 = Ring(i + 1, -0.45f, 0.85f), b0 = Ring(i, 0.45f, 0.85f), b1 = Ring(i + 1, 0.45f, 0.85f);
                    res.AddRange(new[] { a0, a1, b1, a0, b1, b0, b0, b1, m + new Vector3(0, r.Y, 0), a1, a0, m - new Vector3(0, r.Y, 0) });
                }
            }
            return _casters[piece] = res.Count > 0 ? res.ToArray() : null;
        }
    }
}
