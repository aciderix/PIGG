using System;
using System.Collections.Generic;
using System.Numerics;

namespace TreasureDigger.Logic.Settlements
{
    /// <summary>The places a settlement can be: the great port; a fishing village of the colony; a Cheminant village
    /// on stilts over its lagoon; a smugglers' lair clinging to the rocks of a cove; a dig camp of the Ligue; a
    /// Cheminant fishing camp on a beach; the ruined fort of the Company by a lake; an abandoned plantation; a
    /// Cheminant village on stilts filling the hollow of a narrow cove.</summary>
    public enum SettlementKind { Port, Village, Camp, Stilts, Lair, FishCamp, Fort, Plantation, Cove }

    /// <summary>Ways: quay, main road, street, lane, path; boardwalks on piles (over water or a slope), stairs, rope
    /// bridges.</summary>
    public enum RoadClass { Quay, Main, Street, Lane, Path, Boardwalk, Stairs, RopeBridge }

    public enum BuildingKind { House, Warehouse, Landmark, Hut, Tent, Shed, Tower, Shelter }

    /// <summary>Quarters of a town, each with its own buildings: warehouses at the docks, tall terraced houses in
    /// the lower town, mansions with gardens up the slope, huts in the slums, scattered houses in the outskirts.</summary>
    public enum District { Town, Docks, LowerTown, HighTown, Slums, Outskirts }

    public sealed class Road
    {
        public RoadClass Class;
        public float Width;
        public bool Implicit;   // a street between two blocks: drawn by the gap between them
        public bool Bridge;     // laid to cross a river (SettlementBridges.Crossings)
        public readonly List<Vector2> Pts = new();
        // Walkways set at a height (m above the sea): the lair's galleries along the contour lines, their rope bridges
        // and stairs (from Level at the first point to LevelTo at the last). NaN: on the ground.
        public float Level = float.NaN, LevelTo = float.NaN;
        // Heights as laid on the game's ground, one per point (null: from the ground): a path's graded profile, a
        // ground stair's steps (SettlementMeshes.GradePaths, PathSteps, FixStairs).
        public float[] Ys;
    }

    /// <summary>
    /// A building: a rectangle (centre, unit direction of its facade along its street, width along it, depth
    /// across), or a convex polygon cut from its block (Poly, counter-clockwise; C, Dir, W, D then describe its
    /// bounding rectangle for roofs and lookups).
    /// </summary>
    public sealed class Building
    {
        public Vector2 C, Dir;
        public float W, D;
        public int Floors = 1;
        public float Level = float.NaN;   // the floor's height (m above the sea) of a house on a gallery (the lair); NaN: its ground
        public sbyte DoorSlot = -1;       // which of its front's openings the street door is (Facade.Door); -1: the middle one
        public BuildingKind Kind;
        public District District;
        public int Number;   // landmarks: number in the legend (0: none)
        public Vector2[] Poly;
        public bool Stilts;  // raised on piles: over the water, or over the slope it clings to
        public Vector2[] Deck;   // a house on piles: the deck round it as laid on the game's ground (SettlementMeshes.FitStiltDecks), or null
        public bool Ruin;    // roofless walls
        // the building this one is part of (a fort's corner towers, v103): its parts hand over between their levels of
        // detail with it, as one (WorldManager.Kit), the towers came near and turned to the kit before the fort they stand on
        public Building Owner;

        public Vector2[] Corners(float grow = 0f)
        {
            if (Poly != null)
            {
                if (grow == 0f) return Poly;
                var g = new Vector2[Poly.Length];
                for (int i = 0; i < Poly.Length; i++)
                {
                    var d = Poly[i] - C;
                    float l = d.Length();
                    g[i] = l > 1e-4f ? Poly[i] + d / l * grow : Poly[i];
                }
                return g;
            }
            var n = new Vector2(-Dir.Y, Dir.X);
            float hw = W / 2f + grow, hd = D / 2f + grow;
            return new[] { C - Dir * hw - n * hd, C + Dir * hw - n * hd, C + Dir * hw + n * hd, C - Dir * hw + n * hd };
        }
    }

    public sealed class Pier
    {
        public readonly List<Vector2> Pts = new();
        public float Width;
        public bool THead;
        public float Water = float.NaN;   // the surface it stands over, on the game's water (PlaceFit); NaN: the place's
        // As built, worked out once on the game's ground (SettlementMeshes.LayPiers): its line, its deck's height, its flights
        // down to the ground. Null: not yet.
        public List<Vector2> Line;
        public float Deck;
        public List<(Vector2 a, float ya, Vector2 b, float yb)> Flights;
    }

    /// <summary>
    /// A stretch of the port's quay as built, on the game's ground (PlaceFit): its line, the way to the sea, its face out in the
    /// water, its back, its top. The quay's way goes on past it on the ground, paved, where no quay can stand (the high bank of a
    /// river's mouth, no water before it).
    /// </summary>
    public sealed class QuayLine
    {
        public List<Vector2> Pts;
        public Vector2[] Nrm, Face, Back;
        public float[] Top;
    }

    /// <summary>
    /// A bridge where a way crosses a river (the player's v92: "pas de pont", a street of the port running into its
    /// river): straight from bank to bank, set on the game's water when the place is built (SettlementMeshes.FindBridges).
    /// Stone arches for a street, a deck of planks on posts for a lane or a path.
    /// </summary>
    public sealed class Bridge
    {
        public Vector2 A, B;     // its ends on the banks (plan frame)
        public float Ya, Yb;     // the ground at its ends
        public float Top;        // its deck over the water
        public float Width;
        public float Water;      // the river's surface under it
        public float Bed;        // the lowest ground under it
        public float W0, W1;     // from A along it (m): where the water starts and ends
        public bool Stone;
        /// <summary>How it climbs from the banks to its top: a ramp of 1 in 6 (stone), steps of 18 cm for 30 (wood).</summary>
        public float Climb => Stone ? 1f / 6f : 0.6f;

        /// <summary>Its deck's height at s metres from A: up from the banks (Climb) to its top over the water.</summary>
        public float DeckAt(float s)
        {
            float len = Vector2.Distance(A, B);
            float t = len > 1e-3f ? Math.Clamp(s / len, 0f, 1f) : 0f;
            float bank = Ya + (Yb - Ya) * t;
            float slope = Climb;
            float off = s < W0 ? W0 - s : s > W1 ? s - W1 : 0f;
            return Math.Max(bank, Top - off * slope);
        }
    }

    public sealed class Wall
    {
        public readonly List<Vector2> Pts = new();
        public bool Closed;
        public float Width = 2.5f;
        public bool Ruined;  // broken, with gaps and rubble
        public sbyte Inside; // the side of its line the town is on: 1 its left, -1 its right, 0 not told
        public bool Fence;   // a wooden fence or palisade rather than masonry
    }

    public sealed class Prop
    {
        public Vector2 P;
        public float Angle;   // radians, 0 = east
        public float Size;
        public string Kind;   // boat, ship, fire, crates, racks, wreck, slip, well, pirogue, nets, palm, lantern,
                              // hole, spoil, grid, table, tools, flag, barrow, sieve, cairn, stone, rubble, pen
        public int Number;    // landmark number in the legend (0: none)
        // A boat's or a pirogue's on the game's water (PlaceFit): 0 not told, 1 afloat, 2 drawn up ashore; what it floats on
        public byte Lies;
        public float Y = float.NaN;
    }

    /// <summary>
    /// The plan of a settlement in its own frame: metres, x east, y north, centred on (OriginX, OriginZ) of the world.
    /// </summary>
    public sealed class SettlementPlan
    {
        public SettlementKind Kind;
        public string Name;
        public double OriginX, OriginZ;
        public float Radius;      // half size of the square the plan covers
        public float TownRadius;  // reach of the built area
        public TerrainGrid Grid;
        public readonly List<Road> Roads = new();
        public readonly List<Building> Buildings = new();
        public readonly List<List<Vector2>> Plazas = new();
        public readonly List<Pier> Piers = new();
        public readonly List<Bridge> Bridges = new();
        public readonly List<Wall> Walls = new();
        public List<QuayLine> QuayLines;                                  // its quays as built (PlaceFit); null: not fitted
        public readonly List<Vector2[]> Fields = new();
        public readonly List<Prop> Props = new();
        public readonly List<(int number, string name)> Legend = new();
        public readonly List<(string name, Vector2 p)> DistrictLabels = new();
        public readonly List<Vector2[]> TownCells = new();                // the built area, paved between the blocks
        public readonly List<(Vector2[] poly, District d)> Blocks = new(); // blocks (yards and gardens behind the houses)
        public List<int> OpenYards;                                        // the yards' walls left out (their number in SettlementMeshes.YardRuns): Outdoors.Yards
        public readonly List<(Vector2[] poly, Vector2 furrow, int crop)> Plots = new();   // farmland round a town: fields, the way their furrows run, the crop
        public readonly List<Vector2[]> Woods = new();                     // woods and copses round a town
        public readonly List<Vector2[]> Decks = new();                     // wooden platforms on piles: landings, terraces
        public readonly List<Vector2[]> Gardens = new();                   // kitchen gardens behind the houses
        public readonly List<(Vector2 c, float r)> Clearings = new();       // ground cleared of trees (camps, digs)
        public string Log = "";
        /// <summary>(dev, TD_LOTLOG=1) What became of each lot of the town's quarters: built, yard, too small, unfit, sliver,
        /// court (the back of a court lot left to its courtyard), back (one built again on its own street).</summary>
        public List<(Vector2[] poly, string what)> LotLog;
    }
}
