using System;
using System.Collections.Generic;
using Godot;
using TreasureDigger.Logic;
using TreasureDigger.Logic.Settlements;

namespace TreasureDigger.World
{
    /// <summary>
    /// What the game asks its engine (<see cref="EngineWork"/>): the Rust one if it is there and wanted (Native), else, or if it stops on
    /// an error, this C#. A town's pieces stay in the engine that built it (KitPlace.Rust): asked of that one.
    /// </summary>
    public static class WorldEngine
    {
        /// <summary>A job by this C#, counted for the report.</summary>
        private static T Cs<T>(string what, Func<T> f)
        {
            long t = System.Diagnostics.Stopwatch.GetTimestamp();
            try { return f(); }
            finally { Native.Note(what, false, t); }
        }
        public static EngineWork.NodeResult Node(double cx, double cz, double size, int n, int occluder, int slowMs, bool whole) =>
            Native.On && Native.EngineWork_Node(cx, cz, size, n, occluder, slowMs, whole, out var r) ? r : Cs("Node", () => EngineWork.Node(cx, cz, size, n, occluder, slowMs, whole));

        public static float[] Depths(double minX, double minZ, int res, double cell) =>
            Native.On && Native.EngineWork_Depths(minX, minZ, res, cell, out var r) ? r : Cs("Depths", () => EngineWork.Depths(minX, minZ, res, cell));

        public static HydroMesh.Result Water(IslandHydrology hy, double ax, double az) =>
            Native.On && Native.EngineWork_Water(hy.Gx, hy.Gz, ax, az, out var r) && r != null ? r : Cs("Water", () => HydroMesh.Build(hy, ax, az));

        public static VegetationPlacement.Result Plants(List<VegSpecies> species, int layer, double x0, double z0, double size, double spacing) =>
            Native.On && Native.EngineWork_Plants(layer, x0, z0, size, spacing, out var r) && r != null ? r : Cs("Plants", () => VegetationPlacement.Place(species, layer, x0, z0, size, spacing));

        public static byte[] Climate(IslandHydrology hy) =>
            Native.On && Native.EngineWork_Climate(hy.Gx, hy.Gz, out var r) && r != null ? r : Cs("Climate", () => ForestClimate.Work(hy));

        public static NaturePlacement.Square Wild(long ix, long iz) => Native.On && Native.EngineWork_Wild(ix, iz, out var r) ? r : Cs("Wild", () => EngineWork.Wild(ix, iz));

        public static MeshArrays WildMesh(KitChunk chunk, int ring, int q) =>
            Native.On && Native.EngineWork_WildMesh(chunk, ring, q, out var r) ? r : Cs("WildMesh", () => EngineWork.WildMesh(chunk, ring, q));

        public static void Settings()
        {
            if (Native.Present)
                Native.EngineWork_Settings(IslandHydrology.TrialRivers, RealProportions.On, RichDecor.On, ForestClimate.On, VegetationPlacement.RealForests, VegetationPlacement.Stands,
                    VegetationPlacement.TreeDensity, WorldManager.BlendworksTrial);
        }

        /// <summary>The plants' species, once their meshes are read.</summary>
        public static void Species(List<VegSpecies> list)
        {
            EngineWork.Species(list);
            if (Native.Present) Native.EngineWork_Species(list);
        }
    }
}
