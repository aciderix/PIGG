using System.Collections.Generic;
using NV = System.Numerics.Vector2;

namespace TerraForge.Logic.Interiors
{
    /// <summary>What a room is for (its furniture follows).</summary>
    public enum RoomKind { Hall, Salle, Cuisine, Chambre, Boutique, Reserve, Halle, Bureau, Nef, Piece, Palier, Grenier }

    /// <summary>
    /// The inside of a building (docs/INTERIEURS.md), in its own frame: x along its length (Building.Dir), y across,
    /// the origin at its first corner (Building.Corners()[0]); a point of the plan is Origin + Ax x + Ay y. Heights
    /// from the building's floor (the kit's floorY). Made by InteriorPlanner, from the building and its facade.
    /// </summary>
    public sealed class InteriorPlan
    {
        public float W, D;            // its outside, along x and y
        public float Wall;            // the outer walls' thickness (0.4 masonry, 0.1 planks)
        public bool Wood;
        public float Storey;          // floor to floor
        public int Floors;
        public int Front;             // the edge of the street door (Outline's edge Front: Outline[Front] to Outline[Front + 1])
        public NV[] Outline;          // its outside, counter-clockwise (the footprint), in its frame
        public NV Origin, Ax, Ay;     // its frame in the plan
        public readonly List<Hole> Openings = new();
        public readonly List<Hole> Blocked = new();   // the openings a partition meets all the same (v112): the kit leaves them out
        public readonly List<StoreyPlan> Storeys = new();
        public Flue Flue;             // its hearth's flue, up through the house to the chimney on its roof (null: no hearth)
        public string Kind = "";      // what the planner made of it (house, shop, warehouse, church, hut...)
        public readonly List<string> Notes = new();

        /// <summary>A point of its frame in the plan's.</summary>
        public NV ToPlan(NV p) => Origin + Ax * p.X + Ay * p.Y;
    }

    /// <summary>A hearth's flue: P the middle of its stack in the plan (the chimney on the roof stands over it), Along
    /// the way of the wall it is against (the stack's long side), from storey Storey (the hearth's) up.</summary>
    public sealed class Flue
    {
        public NV P, Along;
        public int Storey;
    }

    /// <summary>An opening of the facade (Facade): on edge Edge of the outline, its centre At metres from the edge's
    /// start, Width across, from Sill to Head over its storey's floor.</summary>
    public sealed class Hole
    {
        public int Edge, Storey, Index;   // Index: its place among its wall's openings (Facade.Centre's i)
        public float At, Width, Sill, Head;
        public OpeningKind Kind;
    }

    public sealed class StoreyPlan
    {
        public int Index;
        public float Floor;            // its floor's height over the ground floor's
        public float Clear;            // floor to ceiling
        public readonly List<Room> Rooms = new();
        public readonly List<Partition> Walls = new();
        public readonly List<Item> Items = new();
        public Flight Up;              // the stair up from it (null on the top storey)
        public NV[] Well;              // the opening in its floor over the stair from the storey below (null on the ground floor)
        public readonly List<(NV a, NV b)> Rails = new();   // round the well
    }

    public sealed class Room
    {
        public RoomKind Kind;
        public NV[] Poly;              // counter-clockwise
        public NV Centre
        {
            get { var c = NV.Zero; foreach (var q in Poly) c += q; return c / Poly.Length; }
        }
    }

    /// <summary>A partition from A to B (its middle line); a door in it DoorAt metres from A (its centre), or none
    /// (-1); the door's leaf hinged on the A side if HingeA, opening toward the left of A to B if SwingLeft.</summary>
    public sealed class Partition
    {
        public NV A, B;
        public float DoorAt = -1f;
        public bool HingeA = true, SwingLeft = true;
        public string Tag = "";        // what laid it (hall, split, wing, office), for the checks (terraforge interiors --stats)
    }

    /// <summary>A straight flight up one storey: Foot the middle of its first step's front edge, Dir up it (unit),
    /// Width across, Run along it, Rise up; a ladder where Ladder.</summary>
    public sealed class Flight
    {
        public NV Foot, Dir;
        public float Width, Run, Rise;
        public bool Ladder;
        public NV[] Footprint()
        {
            var n = new NV(-Dir.Y, Dir.X) * (Width / 2f);
            var e = Foot + Dir * Run;
            return new[] { Foot - n, Foot + n, e + n, e - n };
        }
    }

    /// <summary>A piece of furniture: the kit's piece, where (its origin), Facing (unit: the way its front looks, its
    /// back against a wall for the pieces made so), its footprint W across and D deep, the room it is in, and the
    /// colour of its cloth (toile: 0 the house's paint, 1 undyed linen, 2 ochre, 3 red, 4 blue).</summary>
    public sealed class Item
    {
        public string Piece;
        public NV P, Facing;
        public float W, D;
        public float Y;                // over the storey's floor (a lantern: from the ceiling)
        public RoomKind Room;
        public int Cloth;
        public bool Back;              // P is the middle of its back, against a wall (else its centre)
    }
}
