using System;
using System.Collections.Generic;
using System.Threading;
using Godot;
using TreasureDigger.Logic;
using TreasureDigger.Logic.Settlements;

namespace TreasureDigger.World
{
    /// <summary>
    /// The background threads' work, each job a function of its inputs and of the world as it is set: what both engines run, this
    /// C# and the Rust carried over from it (docs/RUST.md; <see cref="WorldEngine"/> asks the Rust one first). Nothing here touches
    /// Godot's scene. What a job makes that only other jobs read (a town's pieces by the hundred thousand) stays in the engine that
    /// made it, under a number.
    /// </summary>
    public static class EngineWork
    {
        // ------------------------------------------------------------------ terrain

        public sealed class NodeResult
        {
            public TerrainNodeData Data;
            public MeshArrays Arrays;
            public Vector3[] OccVertices;       // its relief as an occluder (TerrainNodeMesh.Occluder)
            public int[] OccIndices;
            public bool Cached, Stale;          // read from the disk; built for a world made again meanwhile (not kept there)
            public double SampleMs, MeshMs;
        }

        /// <summary>A terrain node: its ground read from the disk or worked out, the places' paths and ground, its mesh.</summary>
        /// <param name="occluder">its relief as an occluder, every such vertex (0: none)</param>
        /// <param name="slowMs">dev: a slow phone, the world made again meanwhile (TD_SLOW_NODES)</param>
        /// <param name="whole">its samples kept with it (dev probes): the game needs its bounds only, once its mesh is made</param>
        public static NodeResult Node(double cx, double cz, double size, int n, int occluder, int slowMs, bool whole)
        {
            var res = new NodeResult();
            long t0 = System.Diagnostics.Stopwatch.GetTimestamp();
            // The world noted and the cache file named before anything is read; kept only if the world was not made
            // again meanwhile (v136: a node built for the other relief, saved under the new world's name once the
            // « Relief » button had been pressed, came back from the disk as a rectangle with walls of water).
            int epoch = TerrainSampler.Epoch;
            string file = NodeCache.PathFor(cx, cz, size, n);
            var data = NodeCache.TryLoad(file);
            res.Cached = data != null;
            if (data == null)
            {
                data = TerrainBuilders.BuildNode(cx, cz, size, n);
                if (slowMs > 0) Thread.Sleep(slowMs);
                // (cached as the ground was; the places' paths cut into it afterwards, then their ground painted on it,
                // which fades out on the cliffs: v89)
                if (TerrainSampler.Epoch == epoch) NodeCache.Save(data, file);
                else res.Stale = true;
            }
            TerrainBuilders.CarvePlaces(data);
            TerrainBuilders.PaintPlaces(data);
            res.SampleMs = System.Diagnostics.Stopwatch.GetElapsedTime(t0).TotalMilliseconds;
            long t1 = System.Diagnostics.Stopwatch.GetTimestamp();
            if (!data.IsEmpty)
            {
                res.Arrays = TerrainNodeMesh.Build(data);
                if (occluder > 0) (res.OccVertices, res.OccIndices) = TerrainNodeMesh.Occluder(res.Arrays, n, occluder);
            }
            res.MeshMs = System.Diagnostics.Stopwatch.GetElapsedTime(t1).TotalMilliseconds;
            if (!whole) data.KeepBounds();
            res.Data = data;
            return res;
        }


        /// <summary>The sea's depth map (TerrainHeightField).</summary>
        public static float[] Depths(double minX, double minZ, int res, double cell) => TerrainBuilders.BuildHeightMap(minX, minZ, res, cell);

        /// <summary>An island's rivers, lakes and falls as meshes (null: this engine has not worked out its rivers).</summary>
        public static HydroMesh.Result Water(int gx, int gz, double ax, double az)
        {
            var hy = HydrologySystem.Get(gx, gz);
            return hy == null ? null : HydroMesh.Build(hy, ax, az);
        }

        // ------------------------------------------------------------------ plants, props, the wild

        private static List<VegSpecies> _species;
        /// <summary>The species as the game has set them (their meshes read).</summary>
        public static void Species(List<VegSpecies> list) => _species = list;

        /// <summary>A square of plants or of natural props; null until the species are known.</summary>
        public static VegetationPlacement.Result Plants(int layer, double x0, double z0, double size, double spacing) =>
            _species == null ? null : VegetationPlacement.Place(_species, layer, x0, z0, size, spacing);

        /// <summary>The trees' climate: the start island's wetness (ForestClimate).</summary>
        public static byte[] Climate(int gx, int gz)
        {
            var hy = HydrologySystem.Get(gx, gz);
            return hy == null ? null : ForestClimate.Work(hy);
        }

        /// <summary>What the mega pack lays in a 64 m square of the wild.</summary>
        public static NaturePlacement.Square Wild(long ix, long iz) => NaturePlacement.Place(ix, iz);

        /// <summary>A ring's mesh of such a square (WorldManager.RichNature).</summary>
        public static MeshArrays WildMesh(KitChunk chunk, int ring, int q) => KitMesher.Build(chunk, 1, ring == 0 ? q : -1, NatLevel(ring));

        /// <summary>The level each piece takes in a ring, -1 left out of it.</summary>
        private static Func<KitInst, int> NatLevel(int ring)
        {
            static bool Tall(in KitInst it, out MegaPack.Item p) { p = TownKit.PackItem(it.Piece); return NaturePlacement.IsFar(p, it.Xf.Basis.Y.Length()); }
            return ring switch
            {
                0 => it => Tall(it, out _) ? -1 : 0,
                1 => it => Tall(it, out var p) ? -1 : p.Triangles(1) > 0 ? 1 : 2,
                // (what is small as well as near is gone before the third ring)
                2 => it => Tall(it, out var p) || p.Has("small") || p.Triangles(2) == 0 ? -1 : 2,
                _ => it => Tall(it, out _) ? ring - 3 : -1,
            };
        }

        // ------------------------------------------------------------------ settings

        /// <summary>The game's settings the work depends on (both engines' own copies).</summary>
        public static void Settings(bool rivers, bool proportions, bool rich, bool climate, bool realForests, bool stands, float treeDensity, bool blendworks)
        {
            IslandHydrology.TrialRivers = rivers;
            RealProportions.On = proportions;
            RichDecor.On = rich;
            ForestClimate.On = climate;
            VegetationPlacement.RealForests = realForests;
            VegetationPlacement.Stands = stands;
            VegetationPlacement.TreeDensity = treeDensity;
            WorldManager.BlendworksTrial = blendworks;
        }
    }
}
