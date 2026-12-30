using System;
using System.Collections.Generic;
using NV = System.Numerics.Vector2;

namespace TreasureDigger.World
{
    /// <summary>
    /// What a place offers to someone on foot (worker thread, then read on the main thread): the solids that stop them
    /// (houses, town walls and towers, the yards' walls, wells and crates; each a convex polygon or a circle in the
    /// plan's frame, between two heights) and the floors they can walk on above the ground (piers, decks, the quay's
    /// top, galleries, stairs, rope bridges, door steps; triangles with their heights). Recorded by the builders of the
    /// place's meshes as they lay the very surfaces drawn (SettlementMeshes, KitAssembler), so that one walks on what
    /// one sees. Plan frame: x east, y north, metres; heights in metres above the sea.
    /// </summary>
    public sealed class WalkMap
    {
        internal struct Solid
        {
            public NV[] Poly;      // convex, counter-clockwise; null for a circle
            public NV C;
            public float R;
            public float Y0, Y1;
            public int Owner;      // the building it is (its index in the plan), -1 for none
        }

        internal struct Tri
        {
            public NV A, B, C;
            public float Ya, Yb, Yc;
        }

        private const float Cell = 8f;
        private readonly List<Solid> _solids = new();
        private readonly List<Tri> _floors = new();
        private readonly Dictionary<(int, int), List<int>> _solidGrid = new();
        private readonly Dictionary<(int, int), List<int>> _floorGrid = new();

        public int Solids => _solids.Count;
        public int Floors => _floors.Count;

        /// <summary>Recording: the building whose solids are being recorded (its index in the plan), -1 for none.</summary>
        public int Owner = -1;
        /// <summary>Main thread: the buildings one has gone into, their own solids lifted (their insides stand in for
        /// them, in <see cref="Inner"/>).</summary>
        public readonly HashSet<int> Open = new();
        /// <summary>Main thread: insides laid over this map, in its frame (WorldManager.Interiors).</summary>
        public readonly List<WalkMap> Inner = new();

        // ---------------------------------------------------------------- recording (worker thread)

        /// <summary>A convex polygon (any winding) standing from y0 to y1.</summary>
        public void Block(NV[] poly, float y0, float y1)
        {
            if (poly == null || poly.Length < 3) return;
            var p = (NV[])poly.Clone();
            if (Area(p) < 0f) Array.Reverse(p);
            var lo = p[0];
            var hi = p[0];
            foreach (var q in p) { lo = NV.Min(lo, q); hi = NV.Max(hi, q); }
            Index(_solidGrid, _solids.Count, lo, hi);
            _solids.Add(new Solid { Poly = p, Y0 = y0, Y1 = y1, Owner = Owner });
        }

        /// <summary>A round solid (a tower, a well).</summary>
        public void Round(NV c, float r, float y0, float y1)
        {
            Index(_solidGrid, _solids.Count, c - new NV(r, r), c + new NV(r, r));
            _solids.Add(new Solid { C = c, R = r, Y0 = y0, Y1 = y1, Owner = Owner });
        }

        /// <summary>A wall from a to b: from <paramref name="left"/> to <paramref name="right"/> metres either side of
        /// its line (left of the way from a to b, right of it), from y0 to y1.</summary>
        public void Band(NV a, NV b, float left, float right, float y0, float y1)
        {
            float len = NV.Distance(a, b);
            if (len < 0.05f) return;
            var d = (b - a) / len;
            var n = new NV(-d.Y, d.X);   // left
            Block(new[] { a + n * left, a - n * right, b - n * right, b + n * left }, y0, y1);
        }

        /// <summary>A floor triangle (its corners' heights).</summary>
        public void Floor(NV a, float ya, NV b, float yb, NV c, float yc)
        {
            var lo = NV.Min(a, NV.Min(b, c));
            var hi = NV.Max(a, NV.Max(b, c));
            Index(_floorGrid, _floors.Count, lo, hi);
            _floors.Add(new Tri { A = a, B = b, C = c, Ya = ya, Yb = yb, Yc = yc });
        }

        /// <summary>A floor quad, its corners in order round it.</summary>
        public void Floor(NV a, float ya, NV b, float yb, NV c, float yc, NV d, float yd)
        {
            Floor(a, ya, b, yb, c, yc);
            Floor(a, ya, c, yc, d, yd);
        }

        /// <summary>A flat convex floor.</summary>
        public void Floor(NV[] poly, float y)
        {
            if (poly == null || poly.Length < 3) return;
            for (int k = 1; k + 1 < poly.Length; k++) Floor(poly[0], y, poly[k], y, poly[k + 1], y);
        }

        private static void Index(Dictionary<(int, int), List<int>> grid, int i, NV lo, NV hi)
        {
            int x0 = (int)MathF.Floor(lo.X / Cell), x1 = (int)MathF.Floor(hi.X / Cell);
            int y0 = (int)MathF.Floor(lo.Y / Cell), y1 = (int)MathF.Floor(hi.Y / Cell);
            if ((long)(x1 - x0 + 1) * (y1 - y0 + 1) > 4096) return;   // (nothing that large: a mistake)
            for (int y = y0; y <= y1; y++)
                for (int x = x0; x <= x1; x++)
                {
                    if (!grid.TryGetValue((x, y), out var l)) grid[(x, y)] = l = new List<int>(4);
                    l.Add(i);
                }
        }

        private static float Area(NV[] p)
        {
            float a = 0f;
            for (int i = 0, j = p.Length - 1; i < p.Length; j = i++) a += p[j].X * p[i].Y - p[i].X * p[j].Y;
            return a / 2f;
        }

        // ---------------------------------------------------------------- queries (main thread)

        /// <summary>
        /// Someone of radius <paramref name="r"/> whose feet are at <paramref name="feet"/>, their head
        /// <paramref name="height"/> above, at p: moved out of the solids their body meets (a few passes, so that they
        /// slide along walls and into corners without going through). True if they were moved.
        /// </summary>
        public bool PushOut(ref NV p, float feet, float height, float r)
        {
            bool moved = false;
            for (int pass = 0; pass < 4; pass++)
            {
                bool any = PushOnce(ref p, feet, height, r);
                foreach (var w in Inner) any |= w.PushOnce(ref p, feet, height, r);
                if (!any) break;
                moved = true;
            }
            return moved;
        }

        private bool PushOnce(ref NV p, float feet, float height, float r)
        {
                bool any = false;
                foreach (int i in Near(_solidGrid, p, r))
                {
                    var s = _solids[i];
                    if (s.Owner >= 0 && Open.Contains(s.Owner)) continue;
                    if (feet >= s.Y1 - 0.05f || feet + height <= s.Y0 + 0.05f) continue;
                    if (s.Poly == null)
                    {
                        var d = p - s.C;
                        float l = d.Length(), need = s.R + r;
                        if (l >= need) continue;
                        p = l > 1e-4f ? s.C + d / l * need : s.C + new NV(need, 0f);
                        any = true;
                        continue;
                    }
                    if (Escape(s.Poly, p, r, out var q)) { p = q; any = true; }
                }
                return any;
        }

        /// <summary>Is p inside a solid (by more than 5 cm) at those heights?</summary>
        public bool Inside(NV p, float feet, float height)
        {
            foreach (var w in Inner) if (w.Inside(p, feet, height)) return true;
            foreach (int i in Near(_solidGrid, p, 0.05f))
            {
                var s = _solids[i];
                if (s.Owner >= 0 && Open.Contains(s.Owner)) continue;
                if (feet >= s.Y1 - 0.05f || feet + height <= s.Y0 + 0.05f) continue;
                if (s.Poly == null) { if (NV.Distance(p, s.C) < s.R - 0.05f) return true; continue; }
                bool inside = true;
                for (int k = 0, j = s.Poly.Length - 1; k < s.Poly.Length; j = k++)
                {
                    var a = s.Poly[j];
                    var e = s.Poly[k] - a;
                    float el = e.Length();
                    if (el < 1e-5f) continue;
                    if (NV.Dot(p - a, new NV(e.Y, -e.X) / el) > -0.05f) { inside = false; break; }
                }
                if (inside) return true;
            }
            return false;
        }

        /// <summary>Out of a convex polygon by the shortest way, to <paramref name="r"/> from it; false if already clear.</summary>
        private static bool Escape(NV[] poly, NV p, float r, out NV q)
        {
            q = p;
            bool inside = true;
            float best = float.MaxValue;
            NV bestPt = p, bestOut = NV.Zero;
            for (int i = 0, j = poly.Length - 1; i < poly.Length; j = i++)
            {
                var a = poly[j];
                var b = poly[i];
                var e = b - a;
                float el = e.Length();
                if (el < 1e-5f) continue;
                var outw = new NV(e.Y, -e.X) / el;   // counter-clockwise: right of each edge is out
                if (NV.Dot(p - a, outw) > 0f) inside = false;
                float t = Math.Clamp(NV.Dot(p - a, e) / (el * el), 0f, 1f);
                var c = a + e * t;
                float d = NV.Distance(p, c);
                if (d < best) { best = d; bestPt = c; bestOut = outw; }
            }
            if (inside)
            {
                q = bestPt + bestOut * r;
                return true;
            }
            if (best >= r) return false;
            var dir = p - bestPt;
            float dl = dir.Length();
            q = dl > 1e-5f ? bestPt + dir / dl * r : bestPt + bestOut * r;
            return true;
        }

        /// <summary>The highest floor under p no higher than <paramref name="maxY"/>; NaN where there is none.</summary>
        public float FloorAt(NV p, float maxY)
        {
            float best = float.NaN;
            foreach (var w in Inner)
            {
                float f = w.FloorAt(p, maxY);
                if (!float.IsNaN(f) && (float.IsNaN(best) || f > best)) best = f;
            }
            if (!_floorGrid.TryGetValue(((int)MathF.Floor(p.X / Cell), (int)MathF.Floor(p.Y / Cell)), out var l)) return best;
            foreach (int i in l)
            {
                var t = _floors[i];
                var v0 = t.B - t.A;
                var v1 = t.C - t.A;
                var v2 = p - t.A;
                float den = v0.X * v1.Y - v1.X * v0.Y;
                if (MathF.Abs(den) < 1e-8f) continue;
                float u = (v2.X * v1.Y - v1.X * v2.Y) / den;
                float v = (v0.X * v2.Y - v2.X * v0.Y) / den;
                const float e = -1e-4f;
                if (u < e || v < e || u + v > 1f - e) continue;
                float y = t.Ya + (t.Yb - t.Ya) * u + (t.Yc - t.Ya) * v;
                if (y > maxY) continue;
                if (float.IsNaN(best) || y > best) best = y;
            }
            return best;
        }

        private readonly HashSet<int> _seen = new();
        private readonly List<int> _near = new();

        private List<int> Near(Dictionary<(int, int), List<int>> grid, NV p, float r)
        {
            _seen.Clear();
            _near.Clear();
            int x0 = (int)MathF.Floor((p.X - r) / Cell), x1 = (int)MathF.Floor((p.X + r) / Cell);
            int y0 = (int)MathF.Floor((p.Y - r) / Cell), y1 = (int)MathF.Floor((p.Y + r) / Cell);
            for (int y = y0; y <= y1; y++)
                for (int x = x0; x <= x1; x++)
                    if (grid.TryGetValue((x, y), out var l))
                        foreach (int i in l) if (_seen.Add(i)) _near.Add(i);
            return _near;
        }

        // ---------------------------------------------------------------- the probes' picture

        /// <summary>For a top view (dev): each solid's outline and each floor triangle, in the plan frame.</summary>
        public IEnumerable<(NV[] poly, bool solid, float y)> Shapes()
        {
            foreach (var s in _solids)
            {
                if (s.Poly != null) { yield return (s.Poly, true, s.Y1); continue; }
                var c = new NV[12];
                for (int k = 0; k < 12; k++) c[k] = s.C + new NV(MathF.Cos(k * MathF.Tau / 12f), MathF.Sin(k * MathF.Tau / 12f)) * s.R;
                yield return (c, true, s.Y1);
            }
            foreach (var t in _floors) yield return (new[] { t.A, t.B, t.C }, false, (t.Ya + t.Yb + t.Yc) / 3f);
        }
    }
}
