using System.Collections.Generic;

namespace TreasureDigger.Logic.Settlements
{
    /// <summary>
    /// What the settlement generator reads from a world. No engine and no game type behind it: the generator can
    /// be packaged on its own, with another world plugged in. Prepare is called before an area is sampled (a
    /// source may build its caches there).
    /// </summary>
    public interface ITerrainSource
    {
        void Prepare(double minX, double minZ, double maxX, double maxZ);

        /// <summary>Ground height in metres (sea level 0) at a world point (x east, z north); water: 0 land, 1 sea,
        /// 2 river or lake; missing: the data is not ready yet (sample again later).</summary>
        float Sample(double x, double z, out byte water, out bool missing);
    }

    /// <summary>An island at a coarse scale, for choosing where its settlements go.</summary>
    public sealed class IslandRelief
    {
        public int N;
        public double X0, Z0, Cell;   // cell centre (X0 + (i + 0.5) Cell, Z0 + (j + 0.5) Cell)
        public float[] H;             // heights, sea level 0
        public bool[] Lake;
        public readonly List<(double x, double z)> RiverMouths = new();
        public readonly List<(double x, double z)> RiverPoints = new();   // along rivers at least 3 m wide
        public ITerrainSource Fine;   // the full-resolution relief (sites are checked on it)
        public readonly List<CliffCove> CliffCoves = new();   // coves bitten into cliffed coasts (the most bitten first)
    }

    /// <summary>
    /// A cove the sea has bitten into a cliffed coast: walls on three sides (the world says where; the smugglers' lair
    /// and the stilt village of La Paume want one).
    /// </summary>
    public sealed class CliffCove
    {
        public double MouthX, MouthZ;   // the middle of the mouth
        public double SeaX, SeaZ;       // unit vector out to sea
        public double BackX, BackZ;     // the foot of the wall at the back
        public float Length, Width;     // mouth to back, wall to wall halfway in (m)
        public float Top;               // the tallest wall round it (m)
        public float Depth;             // water depth halfway in (m; below 0: a dry bench)
        public float Shallow;           // share of its floor under 0.4 to 3.6 m of water
        public bool Round;              // round, walls all round it but a narrow entrance
        public double CenterX, CenterZ; // the middle of the cove
        public readonly List<(double x, double z, float top)> Stacks = new();
        public string Note = "";
    }
}
