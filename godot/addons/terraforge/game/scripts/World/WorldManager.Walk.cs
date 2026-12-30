using System;
using Godot;
using NV = System.Numerics.Vector2;

namespace TreasureDigger.World
{
    /// <summary>
    /// On foot in the places (CameraController's walk mode): the houses, town walls, towers, yards' walls, wells and
    /// crates stop the walker, who slides along them; the piers, decks, the quay's top, the galleries, stairs, rope
    /// bridges and door steps carry them (each place's WalkMap, recorded as its meshes were built).
    /// </summary>
    public partial class WorldManager
    {
        /// <summary>The walker's radius and height (m). (0.4 m: with the walk mode's near plane at 15 cm, no wall comes
        /// within the camera's near corners; at 0.3 m with the near plane at 30 cm, one saw through walls, v84.)</summary>
        public const float WalkerRadius = 0.4f, WalkerHeight = 1.7f;

        /// <summary>The highest floor one steps up onto from where one's feet are (a pier's deck from the beach is 1.3 m).</summary>
        public const float WalkStepUp = 1.4f;

        /// <summary>
        /// From <paramref name="from"/> to <paramref name="to"/> on foot (Godot frame; the height is left as it is), the
        /// feet at <paramref name="feet"/>: in steps of 25 cm at most, each pushed out of the places' solids.
        /// </summary>
        public Vector3 WalkMove(Vector3 from, Vector3 to, float feet)
        {
            var d = to - from;
            d.Y = 0f;
            float len = d.Length();
            if (len < 1e-5f || _nat.Count == 0) return to;
            int n = Math.Max(1, (int)MathF.Ceiling(len / 0.25f));
            var p = from;
            bool wasInside = InsideSolid(p, feet);
            for (int i = 0; i < n; i++)
            {
                var q = PushOut(p + d / n, feet);
                // a step that would end inside a solid (pushed between two houses, into a corner) is not taken;
                // out of one (a house that appeared round the walker), every step is
                if (!wasInside && InsideSolid(q, feet)) break;
                p = q;
            }
            p.Y = to.Y;
            return p;
        }

        private bool InsideSolid(Vector3 p, float feet)
        {
            double wx = p.X + OriginX, wz = -p.Z + OriginZ;
            foreach (var (walk, q, _, _) in NatureWalks(wx, wz)) if (walk.Inside(q, feet, WalkerHeight)) return true;
            return false;
        }

        private Vector3 PushOut(Vector3 p, float feet)
        {
            double wx = p.X + OriginX, wz = -p.Z + OriginZ;
            bool moved = false;
            foreach (var (walk, at, ax, az) in NatureWalks(wx, wz))
            {
                var q = at;
                if (!walk.PushOut(ref q, feet, WalkerHeight, WalkerRadius)) continue;
                wx = ax + q.X; wz = az + q.Y;
                moved = true;
                break;
            }
            return moved ? new Vector3((float)(wx - OriginX), p.Y, (float)(-(wz - OriginZ))) : p;
        }

        /// <summary>
        /// The ground under someone on foot whose feet are at <paramref name="feet"/>: the terrain (dug cells
        /// included), or a floor of the places no more than a step above the feet (one walks under a gallery 3 m up,
        /// onto a pier from the beach).
        /// </summary>
        public bool TryGetWalkHeight(Vector3 p, float feet, out float height)
        {
            bool ok = TryGetTerrainHeight(p, out height);
            return ok;
        }
    }
}
