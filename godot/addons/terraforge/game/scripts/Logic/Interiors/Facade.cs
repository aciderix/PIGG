using System;
using TreasureDigger.Logic.Settlements;
using NV = System.Numerics.Vector2;

namespace TreasureDigger.Logic.Interiors
{
    /// <summary>What an opening of a facade is.</summary>
    public enum OpeningKind { None, Door, Window, Shop, Balcony }

    /// <summary>
    /// The openings of a building's facades, shared by its outside (KitAssembler.Building lays its pieces by them) and
    /// its inside (InteriorPlanner: a window seen from inside is the facade's, the door the street's): on each wall
    /// Openings(...) of them spread evenly, a half spacing from each end (opening i centred at len (i + 0.5) / w), the
    /// door in the middle of the street front, the same on every storey.
    /// </summary>
    public static class Facade
    {
        /// <summary>How many openings a wall has: one every 2.9 m at most (a 6 m wall: two), the door among them on the
        /// street front; none on another wall under 3.6 m.</summary>
        public static int Openings(bool front, float len)
        {
            if (len < 2.2f) return 0;
            if (front) return Math.Max(1, (int)(len / 2.9f));
            return len < 3.6f ? 0 : Math.Max(1, (int)(len / 2.9f));
        }

        /// <summary>Opening i of w along a wall of length len: its centre's distance from the wall's start.</summary>
        public static float Centre(float len, int i, int w) => len * (i + 0.5f) / w;

        /// <summary>Which of the w openings of its street front is a building's door: the middle one (right of the middle on an even
        /// count), or where the kit found one could come to it (Building.DoorSlot).</summary>
        public static int Door(Building b, int w) => b.DoorSlot >= 0 && b.DoorSlot < w ? b.DoorSlot : w / 2;

        /// <summary>The kind of opening i of w on a wall at a storey (as KitAssembler.OpeningPiece picks its piece):
        /// the door in the middle of the street front (the one right of the middle on an even count), shops beside it
        /// at the docks and in the lower town, a balcony over the door of a front of three or more in town, windows
        /// elsewhere; a warehouse's carriage door in the middle of its ground floor front, arcades beside it (v98).</summary>
        public static OpeningKind Kind(Building b, bool front, int i, int w, int storey, bool wood)
        {
            int mid = Door(b, w);
            if (wood) return storey == 0 && front && i == mid ? OpeningKind.Door : OpeningKind.Window;
            if (b.Kind == BuildingKind.Warehouse) return storey == 0 ? (front ? (i == mid ? OpeningKind.Door : OpeningKind.Shop) : OpeningKind.Window) : OpeningKind.Window;
            if (b.Kind == BuildingKind.Landmark) return storey == 0 && front && i == mid ? OpeningKind.Door : OpeningKind.Window;
            if (storey == 0)
            {
                if (!front) return OpeningKind.Window;
                if (i == mid) return OpeningKind.Door;
                return b.District is District.Docks or District.LowerTown ? OpeningKind.Shop : OpeningKind.Window;
            }
            if (front && storey == 1 && (b.District is District.Town or District.HighTown) && w >= 3 && w % 2 == 1 && i == mid) return OpeningKind.Balcony;
            return OpeningKind.Window;
        }

        /// <summary>The hole an opening's piece cuts in its 2 m module: (x0, x1) across it, (sill, head) up it, in
        /// metres of a module and a storey of 3 m (2.6 for wood) unstretched (tools/kit/town_kit.py: m_window, m_door,
        /// m_shop, m_balcony, w_window, w_door; a warehouse's door, wide: m_wide_doorway).</summary>
        public static (float x0, float x1, float sill, float head) Hole(OpeningKind k, bool wood, bool wide = false)
        {
            if (wood) return k == OpeningKind.Door ? (0.55f, 1.45f, 0f, 2.0f) : (0.6f, 1.4f, 1.0f, 1.8f);
            if (wide && k == OpeningKind.Door) return (0.15f, 1.85f, 0f, 2.75f);
            return k switch
            {
                OpeningKind.Door => (0.45f, 1.55f, 0f, 2.35f),
                OpeningKind.Shop => (0.2f, 1.8f, 0f, 2.3f),
                OpeningKind.Balcony => (0.5f, 1.5f, 0f, 2.3f),
                _ => (0.55f, 1.45f, 0.9f, 2.3f),
            };
        }

        /// <summary>A hash of a point, a building's centre: its tint, paint and hearth (KitAssembler), its inside's seed.</summary>
        public static uint Hash(NV p)
        {
            uint h = (uint)(int)MathF.Round(p.X * 7.31f) * 0x9E3779B1u ^ (uint)(int)MathF.Round(p.Y * 3.17f) * 0x85EBCA77u;
            h ^= h >> 15; h *= 0x2C1B3C6Du; h ^= h >> 12;
            return h;
        }

        /// <summary>Whether a house has a hearth, a chimney over it: two masonry houses in three (the others cook in a
        /// kitchen out in their yard, for the heat and the fire). Where its plan finds no wall for it, none either.</summary>
        public static bool HasHearth(Building b) => b.Kind == BuildingKind.House && !Storeys(b).wood && Hash(b.C) % 3 != 0;

        /// <summary>A building's storeys as the kit lays them: how many (1 to 4; wood 1 or 2), how tall (3 m; wood 2.6;
        /// a landmark 4.8), and whether it is of wood (planks, thatch).</summary>
        public static (int floors, float storey, bool wood) Storeys(Building b)
        {
            bool wood = b.Stilts || b.Kind is BuildingKind.Hut or BuildingKind.Shed || b.District == District.Slums;
            int floors = Math.Clamp(b.Floors, 1, wood ? 2 : 4);
            // (as the kit lays the walls: 3.3 m a storey in the trial « bâtiments », RealProportions.StoreyOf; v158: the
            // inside kept 3 m, its ceiling across the windows of an upper floor, the player's v157 capture « plafond
            // étage plus bas que fenêtre »)
            float storey = wood ? 2.6f : b.Kind == BuildingKind.Landmark ? 4.8f
                : Settlements.RealProportions.StoreyOf(b.Kind, b.District) is > 0f and var rst ? rst : 3f;
            return (floors, storey, wood);
        }
    }
}
