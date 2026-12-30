using System;

namespace TreasureDigger.Logic.Settlements
{
    /// <summary>
    /// Trial "batiments" (TD_GEN=batiments; docs/essais/phase3.md, section 2.3): the storeys of the houses drawn the way
    /// the real houses of the French islands built before 1800 have them (Mérimée base, read through POP:
    /// docs/essais/reel/pop.json, pop_batiments.jsonl).
    ///  * In town (44 houses): ground floor only 15 %, one storey above it 63 %, two 22 %.
    ///  * Outside the towns (83 houses): ground floor only 63 %, one storey above 37 %.
    /// Otherwise (and for warehouses, huts, towers...) the rule's even range. One draw from the plan's random sequence either
    /// way, so the rest of the plan is the same.
    /// </summary>
    public static class RealProportions
    {
        // (phase 5, docs/essais/phase5.md) switched in game as well: the HUD's « Bâtiments » button
        // (WorldManager.SetBuildingsTrial: the places made again)
        public static bool On = GenExperiments.Flags.Contains("batiments");
        private static readonly float[] Town = { 0.15f, 0.63f, 0.22f };     // 1, 2, 3 floors
        private static readonly float[] Country = { 0.63f, 0.37f };

        /// <summary>(phase 5, docs/essais/phase5.md) A town house's storey in the trial: 3.3 m, as the real ones (BDNB: the
        /// French ports' houses built before 1800, their height over their storeys), against the kit's 3 m (its pieces
        /// stretched up, as a church's). 0: the kit's own.</summary>
        public static float StoreyOf(BuildingKind kind, District district) =>
            On && kind == BuildingKind.House && district is District.Town or District.LowerTown or District.HighTown ? 3.3f : 0f;

        /// <summary>(phase 5) A town house with a balcony at each opening of its first floor's front (« balcons filants »:
        /// balconies on 20 % of the islands' old houses, galleries on 43 %, Mérimée): one town house in three, by its
        /// place (the same near and far, the same at each building of the place).</summary>
        public static bool Balconies(BuildingKind kind, District district, System.Numerics.Vector2 c)
        {
            if (!On || kind != BuildingKind.House || district is not (District.Town or District.LowerTown)) return false;
            uint h = (uint)(int)MathF.Floor(c.X * 4f) * 0x9E3779B1u ^ (uint)(int)MathF.Floor(c.Y * 4f) * 0x85EBCA77u;
            h ^= h >> 15; h *= 0x2C1B3C6Du; h ^= h >> 12;
            return h % 100 < 33;
        }

        /// <summary>(phase 5 step 2c) A town house whose storeys over the ground floor are of timber, clad in boards, over its
        /// masonry ground floor (wood in 61 % of the islands' old houses, plastered rubble in 87 %, Mérimée: both, most of
        /// the time): one town house in two, by its place (the same near and far).</summary>
        public static bool TimberUpper(BuildingKind kind, District district, System.Numerics.Vector2 c)
        {
            if (!On || kind != BuildingKind.House || district is not (District.Town or District.LowerTown or District.HighTown)) return false;
            uint h = (uint)(int)MathF.Floor(c.X * 4f) * 0x85EBCA77u ^ (uint)(int)MathF.Floor(c.Y * 4f) * 0xC2B2AE3Du;
            h ^= h >> 13; h *= 0x27D4EB2Fu; h ^= h >> 16;
            return h % 100 < 50;
        }

        // TD_NOGALLERY=1 (dev): the trial without its galleries (the probes' before and after)
        private static readonly bool NoGalleries = Environment.GetEnvironmentVariable("TD_NOGALLERY") == "1";

        /// <summary>(phase 5 step 2d) A house with a covered gallery along its front (Galleries.Of: where it has room):
        /// a village's or an outskirts' house in two (galleries on 54 % of the islands' old country houses, Mérimée), by
        /// its place (the same near and far). Not in the town's streets: its houses stand on them (balconies there,
        /// Balconies).</summary>
        public static bool Gallery(BuildingKind kind, District district, SettlementKind place, System.Numerics.Vector2 c)
        {
            if (!On || NoGalleries || kind != BuildingKind.House) return false;
            if (place != SettlementKind.Village && !(place == SettlementKind.Port && district == District.Outskirts)) return false;
            uint h = (uint)(int)MathF.Floor(c.X * 4f) * 0x27D4EB2Fu ^ (uint)(int)MathF.Floor(c.Y * 4f) * 0x165667B1u;
            h ^= h >> 15; h *= 0x85EBCA77u; h ^= h >> 13;
            return h % 100 < 55;
        }

        /// <summary>(v158) A house's roof of wooden shingles (the islands' roofs before 1850, Mérimée: shingles or tiles,
        /// never sheet iron): -1 for tiles, else which of the six, 0 the freshest to 5 the oldest (the kit's layers 20..25).
        /// The player, choosing them: « un peu de variété, et des textures plus fraîches quartiers riches et moins
        /// quartiers pauvres »: in the high town the fresh and the brown, in the town the three freshest, in the lower town
        /// and at the docks the middling, in the outskirts and the villages the four oldest; shingles on a third of the
        /// town's houses, two in three outside it, more on those with a timber floor. By the house's place (the same near
        /// and far).</summary>
        public static int Shingles(BuildingKind kind, District district, SettlementKind place, System.Numerics.Vector2 c)
        {
            if (!On || kind != BuildingKind.House || district == District.Slums) return -1;
            bool country = place == SettlementKind.Village || district == District.Outskirts;
            uint h = (uint)(int)MathF.Floor(c.X * 4f) * 0x9E3779B1u ^ (uint)(int)MathF.Floor(c.Y * 4f) * 0x27D4EB2Fu;
            h ^= h >> 16; h *= 0x7FEB352Du; h ^= h >> 15;
            int share = country ? 65 : district switch { District.HighTown => 35, District.LowerTown => 45, District.Docks => 30, _ => 40 };
            if (TimberUpper(kind, district, c)) share += 20;
            if (h % 100 >= share) return -1;
            int[] kinds = country ? new[] { 2, 3, 4, 5 } : district switch
            {
                District.HighTown => new[] { 0, 1 },
                District.LowerTown => new[] { 1, 2, 3 },
                District.Docks => new[] { 2, 3, 4 },
                _ => new[] { 0, 1, 2 },
            };
            return kinds[(h >> 8) % (uint)kinds.Length];
        }

        public static int Floors(Random rng, int fMin, int fMax, BuildingKind kind, District district)
        {
            if (!On || kind != BuildingKind.House) return rng.Next(fMin, fMax + 1);
            var p = district == District.Outskirts ? Country : Town;
            double u = rng.NextDouble(), acc = 0.0;
            for (int k = 0; k < p.Length; k++)
            {
                acc += p[k];
                if (u < acc) return k + 1;
            }
            return p.Length;
        }
    }
}
