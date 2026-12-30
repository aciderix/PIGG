using System;
using NV = System.Numerics.Vector2;

namespace TreasureDigger.Logic.Settlements
{
    /// <summary>
    /// The « décor riche » (docs/MEGAPACK.md): the places dressed with the mega pack: the houses' walls, openings, balconies,
    /// roofs varied house by house, things stood against their walls, on the squares, along the quays, in the yards and the
    /// camps; boats that are boats. What a building is made of comes from its place alone (the same near, far and inside).
    /// Switched in game by the HUD's « Décor » button (WorldManager.SetRichDecor: the places made again); TD_RICH=0: off.
    /// </summary>
    public static class RichDecor
    {
        public static bool On = Environment.GetEnvironmentVariable("TD_RICH") != "0";

        /// <summary>A draw from a point of a plan and a number: the same near and far.</summary>
        public static uint Draw(NV c, uint salt)
        {
            uint h = (uint)(int)MathF.Floor(c.X * 4f) * 0x9E3779B1u ^ (uint)(int)MathF.Floor(c.Y * 4f) * 0x85EBCA77u ^ salt * 0xC2B2AE3Du;
            h ^= h >> 15; h *= 0x2C1B3C6Du; h ^= h >> 12; h *= 0x297A2D39u; h ^= h >> 15;
            return h;
        }

        /// <summary>A masonry house's walls: 0 its plaster, 1 bare rubble, 2 its plaster worn down to the rubble in places.
        /// The rich quarters keep their walls up; the docks, the lower town and the country let them go.</summary>
        public static int Skin(BuildingKind kind, District district, SettlementKind place, NV c)
        {
            if (!On || kind is not (BuildingKind.House or BuildingKind.Warehouse)) return 0;
            uint r = Draw(c, 11) % 100;
            var (rubble, worn) = kind == BuildingKind.Warehouse ? (45u, 40u) : place != SettlementKind.Port ? (28u, 40u) : district switch
            {
                District.HighTown => (4u, 10u), District.Town => (12u, 30u), District.LowerTown => (20u, 42u), District.Docks => (30u, 42u), District.Outskirts => (28u, 38u), _ => (10u, 40u),
            };
            return r < rubble ? 1 : r < rubble + worn ? 2 : 0;
        }

        /// <summary>A landmark that is a public building, not a church (the plan's legend): 1 the Bureau des Séquestres, 2 the
        /// sale room, 3 a fort, 4 another; 0: none of them.</summary>
        public static int Office(SettlementPlan plan, Building b)
        {
            if (!On || b.Kind != BuildingKind.Landmark || plan == null) return 0;
            string name = null;
            foreach (var (n, s) in plan.Legend) if (n == b.Number) { name = s; break; }
            if (name == null) return plan.Kind == SettlementKind.Fort ? 3 : 0;
            return name.Contains("glise") || name.Contains("hapelle") ? 0 : name.Contains("Bureau") ? 1 : name.Contains("ventes") ? 2 : name.Contains("Fort") || name.Contains("fort") ? 3 : 4;
        }

        /// <summary>What grows in a field or a kitchen garden, by its middle ("": fallow); crop: the plan's own number for a
        /// ploughed field (SettlementPlan.Plots: 4, gone back to grass), else -1.</summary>
        public static string Crop(SettlementKind place, NV[] field, bool garden, int crop = -1)
        {
            if (!On || field == null || field.Length < 3 || crop >= 4) return "";
            if (crop >= 0) return place == SettlementKind.Plantation ? crop switch { 0 or 1 => "canne", 2 => "taro", _ => Draw(Middle(field), 192) % 2 == 0 ? "bananiers" : "orangers" }
                : crop switch { 0 => "taro", 1 => "courges", 2 => "canne", _ => Draw(Middle(field), 192) % 3 == 0 ? "orangers" : "bananiers" };
            uint r = Draw(Middle(field), 190) % 100;
            if (garden) return r < 31 ? "taro" : r < 54 ? "courges" : r < 85 ? "feuilles" : r < 92 ? "bananiers" : "";
            if (place == SettlementKind.Plantation) return r < 52 ? "canne" : r < 62 ? "taro" : r < 70 ? "courges" : r < 80 ? "bananiers" : r < 85 ? "orangers" : "";
            return r < 20 ? "canne" : r < 40 ? "taro" : r < 53 ? "courges" : r < 66 ? "bananiers" : r < 73 ? "orangers" : "";
        }

        public static NV Middle(NV[] f)
        {
            var c = NV.Zero;
            foreach (var q in f) c += q;
            return c / f.Length;
        }

        /// <summary>The way a field is hoed: along its furrows, else its longest side (u), across (v), and how far it runs from
        /// its middle.</summary>
        public static (NV u, NV v, NV cen, float u0, float u1, float v0, float v1) Grain(NV[] f, NV furrow = default)
        {
            var cen = Middle(f);
            NV u = new(1f, 0f);
            float best = 0f;
            if (furrow.LengthSquared() > 1e-6f) u = NV.Normalize(furrow);
            else for (int e = 0; e < f.Length; e++) { var d = f[(e + 1) % f.Length] - f[e]; if (d.Length() > best) { best = d.Length(); u = d / best; } }
            var v = new NV(-u.Y, u.X);
            float u0 = float.MaxValue, u1 = float.MinValue, v0 = float.MaxValue, v1 = float.MinValue;
            foreach (var q in f) { float a = NV.Dot(q - cen, u), c = NV.Dot(q - cen, v); u0 = Math.Min(u0, a); u1 = Math.Max(u1, a); v0 = Math.Min(v0, c); v1 = Math.Max(v1, c); }
            return (u, v, cen, u0, u1, v0, v1);
        }

        public static bool Within(NV[] f, NV q)
        {
            bool inside = false;
            for (int i = 0, j = f.Length - 1; i < f.Length; j = i++)
                if ((f[i].Y > q.Y) != (f[j].Y > q.Y) && q.X < (f[j].X - f[i].X) * (q.Y - f[i].Y) / (f[j].Y - f[i].Y) + f[i].X) inside = !inside;
            return inside;
        }

        /// <summary>A hut's walls: 0 planks (the kit's), 1 plaited palm, 2 logs, 3 lapped boards, painted.</summary>
        public static int Hut(BuildingKind kind, District district, SettlementKind place, bool stilts, NV c)
        {
            if (!On) return 0;
            uint r = Draw(c, 23) % 100;
            var (mat, logs, lap) = stilts || place is SettlementKind.Stilts or SettlementKind.FishCamp ? (46u, 14u, 14u) : district == District.Slums ? (14u, 8u, 38u)
                : place is SettlementKind.Lair or SettlementKind.Cove ? (12u, 30u, 18u) : (16u, 36u, 14u);
            return r < mat ? 1 : r < mat + logs ? 2 : r < mat + logs + lap ? 3 : 0;
        }
    }
}
