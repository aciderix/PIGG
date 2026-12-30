using System;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// Ground taken by settlements (buildings, quays, streets): no vegetation there. Oriented rectangles in world
    /// meters (x east, z north), read from the worker threads (the array is replaced, never changed in place).
    /// </summary>
    public static class SettlementMask
    {
        private readonly struct Rect
        {
            public readonly double Cx, Cz, Ux, Uz, HalfL, HalfW;
            public Rect(double cx, double cz, double ux, double uz, double halfL, double halfW)
            {
                Cx = cx; Cz = cz; Ux = ux; Uz = uz; HalfL = halfL; HalfW = halfW;
            }
        }

        private static readonly object Lock = new();
        private static Rect[] _rects = Array.Empty<Rect>();

        /// <summary>A rectangle centred on (cx, cz), its length along the unit direction (ux, uz).</summary>
        public static void Add(double cx, double cz, double ux, double uz, double halfLength, double halfWidth)
        {
            lock (Lock)
            {
                var a = new Rect[_rects.Length + 1];
                Array.Copy(_rects, a, _rects.Length);
                a[^1] = new Rect(cx, cz, ux, uz, halfLength, halfWidth);
                _rects = a;
            }
            Native.SettlementMask_Add(cx, cz, ux, uz, halfLength, halfWidth);
        }

        public static void Clear()
        {
            lock (Lock) _rects = Array.Empty<Rect>();
            Native.SettlementMask_Clear();
        }

        public static bool Blocks(double x, double z)
        {
            var a = _rects;
            foreach (var r in a)
            {
                double dx = x - r.Cx, dz = z - r.Cz;
                double along = dx * r.Ux + dz * r.Uz, across = -dx * r.Uz + dz * r.Ux;
                if (Math.Abs(along) <= r.HalfL && Math.Abs(across) <= r.HalfW) return true;
            }
            return false;
        }
    }
}
