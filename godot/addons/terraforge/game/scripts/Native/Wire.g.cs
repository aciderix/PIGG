// Written by tools/cs2rs (`td2 rust gen`): not to be edited here. The Rust half: rust/td2-core/src/gen/wire.rs.
using System.Runtime.CompilerServices;

namespace TreasureDigger.Logic
{
    public static unsafe partial class Native
    {
        /// <summary>EngineWork.Settings by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineWork_Settings(bool rivers, bool proportions, bool rich, bool climate, bool realForests, bool stands, float treeDensity, bool blendworks)
        {
            var __w = new Out(64);
            __w.Bool(rivers);
            __w.Bool(proportions);
            __w.Bool(rich);
            __w.Bool(climate);
            __w.Bool(realForests);
            __w.Bool(stands);
            __w.F32(treeDensity);
            __w.Bool(blendworks);
            if (!Call(0, ref __w, "EngineWork_Settings", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>KitDoor.Restart by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool KitDoor_Restart(int from)
        {
            var __w = new Out(64);
            __w.I32(from);
            if (!Call(1, ref __w, "KitDoor_Restart", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>EngineCheck.Maths by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineCheck_Maths(int seed, out global::System.Collections.Generic.List<global::TreasureDigger.Logic.EngineCheck.Group> __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.I32(seed);
            if (!Call(2, ref __w, "EngineCheck_Maths", out var __r)) return false;
            try
            {
                __result = G_List_Ref_EngineCheck_Group(ref __r);
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineCheck_Maths", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineCheck.Vectors by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineCheck_Vectors(int seed, out global::System.Collections.Generic.List<global::TreasureDigger.Logic.EngineCheck.Group> __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.I32(seed);
            if (!Call(3, ref __w, "EngineCheck_Vectors", out var __r)) return false;
            try
            {
                __result = G_List_Ref_EngineCheck_Group(ref __r);
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineCheck_Vectors", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineCheck.Draws by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineCheck_Draws(int seed, out global::System.Collections.Generic.List<global::TreasureDigger.Logic.EngineCheck.Group> __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.I32(seed);
            if (!Call(4, ref __w, "EngineCheck_Draws", out var __r)) return false;
            try
            {
                __result = G_List_Ref_EngineCheck_Group(ref __r);
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineCheck_Draws", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineCheck.Texts by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineCheck_Texts(int seed, out global::System.Collections.Generic.List<global::TreasureDigger.Logic.EngineCheck.Group> __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.I32(seed);
            if (!Call(5, ref __w, "EngineCheck_Texts", out var __r)) return false;
            try
            {
                __result = G_List_Ref_EngineCheck_Group(ref __r);
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineCheck_Texts", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineCheck.River by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineCheck_River(double x, double z, out string __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.F64(x);
            __w.F64(z);
            if (!Call(6, ref __w, "EngineCheck_River", out var __r)) return false;
            try
            {
                __result = __r.Str();
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineCheck_River", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineCheck.Rivers by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineCheck_Rivers(int gx, int gz, out global::TreasureDigger.Logic.IslandHydrology __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.I32(gx);
            __w.I32(gz);
            if (!Call(7, ref __w, "EngineCheck_Rivers", out var __r)) return false;
            try
            {
                __result = G_Ref_IslandHydrology(ref __r);
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineCheck_Rivers", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineWork.Species by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineWork_Species(global::System.Collections.Generic.List<global::TreasureDigger.World.VegSpecies> list)
        {
            var __w = new Out(64);
            P_List_Ref_VegSpecies(ref __w, list);
            if (!Call(8, ref __w, "EngineWork_Species", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>TownKit.Take by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool TownKit_Take(global::System.Collections.Generic.Dictionary<string, int> index, global::System.Collections.Generic.List<global::TreasureDigger.World.TownKit.Piece[]> data)
        {
            var __w = new Out(64);
            P_Dict_Str_i32(ref __w, index);
            P_List_Arr_Ref_TownKit_Piece(ref __w, data);
            if (!Call(9, ref __w, "TownKit_Take", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>ForestClimate.Take by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool ForestClimate_Take(double x0, double z0, double cell, int n, byte[] wet)
        {
            var __w = new Out(64);
            __w.F64(x0);
            __w.F64(z0);
            __w.F64(cell);
            __w.I32(n);
            __w.Bulk(wet);
            if (!Call(10, ref __w, "ForestClimate_Take", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>NaturePlacement.KeepClear by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool NaturePlacement_KeepClear((double x, double z)[] pts)
        {
            var __w = new Out(64);
            P_Arr_f64_f64(ref __w, pts);
            if (!Call(11, ref __w, "NaturePlacement_KeepClear", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>PlaceGrounds.Lay by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool PlaceGrounds_Lay(global::TreasureDigger.Logic.PlaceGround g)
        {
            var __w = new Out(64);
            P_Ref_PlaceGround(ref __w, g);
            if (!Call(12, ref __w, "PlaceGrounds_Lay", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>PlaceGrounds.Clear by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool PlaceGrounds_Clear()
        {
            var __w = new Out(64);
            if (!Call(13, ref __w, "PlaceGrounds_Clear", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>PlaceGrounds.KeepDiggable by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool PlaceGrounds_KeepDiggable(global::System.Collections.Generic.IEnumerable<(double x, double z)> pts)
        {
            var __w = new Out(64);
            P_Seq_f64_f64(ref __w, pts);
            if (!Call(14, ref __w, "PlaceGrounds_KeepDiggable", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>SettlementMask.Add by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool SettlementMask_Add(double cx, double cz, double ux, double uz, double halfLength, double halfWidth)
        {
            var __w = new Out(64);
            __w.F64(cx);
            __w.F64(cz);
            __w.F64(ux);
            __w.F64(uz);
            __w.F64(halfLength);
            __w.F64(halfWidth);
            if (!Call(15, ref __w, "SettlementMask_Add", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>SettlementMask.Clear by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool SettlementMask_Clear()
        {
            var __w = new Out(64);
            if (!Call(16, ref __w, "SettlementMask_Clear", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>DigState.Configure by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool DigState_Configure(double hexR, double gap)
        {
            var __w = new Out(64);
            __w.F64(hexR);
            __w.F64(gap);
            if (!Call(17, ref __w, "DigState_Configure", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>DigState.Set by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool DigState_Set(long q, long r, int s)
        {
            var __w = new Out(64);
            __w.I64(q);
            __w.I64(r);
            __w.I32(s);
            if (!Call(18, ref __w, "DigState_Set", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>DigState.Clear by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool DigState_Clear()
        {
            var __w = new Out(64);
            if (!Call(19, ref __w, "DigState_Clear", out var __r)) return false;
            __r.Free();
            return true;
        }

        /// <summary>EngineWork.Node by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineWork_Node(double cx, double cz, double size, int n, int occluder, int slowMs, bool whole, out global::TreasureDigger.World.EngineWork.NodeResult __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.F64(cx);
            __w.F64(cz);
            __w.F64(size);
            __w.I32(n);
            __w.I32(occluder);
            __w.I32(slowMs);
            __w.Bool(whole);
            if (!Call(20, ref __w, "EngineWork_Node", out var __r)) return false;
            try
            {
                __result = G_Ref_EngineWork_NodeResult(ref __r);
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineWork_Node", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineWork.Depths by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineWork_Depths(double minX, double minZ, int res, double cell, out float[] __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.F64(minX);
            __w.F64(minZ);
            __w.I32(res);
            __w.F64(cell);
            if (!Call(21, ref __w, "EngineWork_Depths", out var __r)) return false;
            try
            {
                __result = __r.Bulk<float>();
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineWork_Depths", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineWork.Water by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineWork_Water(int gx, int gz, double ax, double az, out global::TreasureDigger.World.HydroMesh.Result __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.I32(gx);
            __w.I32(gz);
            __w.F64(ax);
            __w.F64(az);
            if (!Call(22, ref __w, "EngineWork_Water", out var __r)) return false;
            try
            {
                __result = G_Ref_HydroMesh_Result(ref __r);
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineWork_Water", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineWork.Plants by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineWork_Plants(int layer, double x0, double z0, double size, double spacing, out global::TreasureDigger.World.VegetationPlacement.Result __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.I32(layer);
            __w.F64(x0);
            __w.F64(z0);
            __w.F64(size);
            __w.F64(spacing);
            if (!Call(23, ref __w, "EngineWork_Plants", out var __r)) return false;
            try
            {
                __result = G_Ref_VegetationPlacement_Result(ref __r);
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineWork_Plants", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineWork.Climate by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineWork_Climate(int gx, int gz, out byte[] __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.I32(gx);
            __w.I32(gz);
            if (!Call(24, ref __w, "EngineWork_Climate", out var __r)) return false;
            try
            {
                __result = __r.Bulk<byte>();
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineWork_Climate", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineWork.Wild by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineWork_Wild(long ix, long iz, out global::TreasureDigger.World.NaturePlacement.Square __result)
        {
            __result = default;
            var __w = new Out(64);
            __w.I64(ix);
            __w.I64(iz);
            if (!Call(25, ref __w, "EngineWork_Wild", out var __r)) return false;
            try
            {
                __result = G_Ref_NaturePlacement_Square(ref __r);
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineWork_Wild", __e); }
            finally { __r.Free(); }
        }

        /// <summary>EngineWork.WildMesh by the Rust engine; false: not done (absent, or it stopped).</summary>
        public static bool EngineWork_WildMesh(global::TreasureDigger.World.KitChunk chunk, int ring, int q, out global::TreasureDigger.World.MeshArrays __result)
        {
            __result = default;
            var __w = new Out(64);
            P_Ref_KitChunk(ref __w, chunk);
            __w.I32(ring);
            __w.I32(q);
            if (!Call(26, ref __w, "EngineWork_WildMesh", out var __r)) return false;
            try
            {
                __result = G_Ref_MeshArrays(ref __r);
                return true;
            }
            catch (System.Exception __e) { return Unread("EngineWork_WildMesh", __e); }
            finally { __r.Free(); }
        }

        private static readonly int[] Sizes = { sizeof(global::TreasureDigger.Logic.CellClassification.CellInfo), sizeof(global::TreasureDigger.Logic.DeltaLobe), sizeof(global::TreasureDigger.Logic.IslandHydrology.Seg), sizeof(global::TreasureDigger.Logic.IslandLocalParams), sizeof(global::TreasureDigger.Logic.IslandSurface), sizeof(global::TreasureDigger.World.KitOpening), sizeof(global::TreasureDigger.World.MegaPack.Level), sizeof(global::TreasureDigger.Logic.MistPoint), sizeof(global::TreasureDigger.Logic.MountainUtils.MountainPreset), sizeof(global::TreasureDigger.Logic.MountainUtils.MountainResult), sizeof(global::TreasureDigger.Logic.TerrainSampler.HydroInfo), sizeof(global::TreasureDigger.World.WalkMap.Tri), sizeof(global::TreasureDigger.Logic.Waterfall), sizeof(global::TreasureDigger.Logic.WorldSeed) };
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Tiles")] private static extern ref global::System.Collections.Generic.List<global::TreasureDigger.World.HydroMesh.Tile> A_HydroMesh_Result_Tiles(global::TreasureDigger.World.HydroMesh.Result o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Falls")] private static extern ref global::System.Collections.Generic.List<global::TreasureDigger.Logic.Waterfall> A_IslandHydrology_Falls(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Lobes")] private static extern ref global::System.Collections.Generic.List<global::TreasureDigger.Logic.DeltaLobe> A_IslandHydrology_Lobes(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Mists")] private static extern ref global::System.Collections.Generic.List<global::TreasureDigger.Logic.MistPoint> A_IslandHydrology_Mists(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Rivers")] private static extern ref global::System.Collections.Generic.List<global::TreasureDigger.Logic.RiverLine> A_IslandHydrology_Rivers(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_bItems")] private static extern ref int[] A_IslandHydrology__bItems(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_bSize")] private static extern ref double A_IslandHydrology__bSize(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_bStart")] private static extern ref int[] A_IslandHydrology__bStart(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_bn")] private static extern ref int A_IslandHydrology__bn(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_falls")] private static extern ref global::TreasureDigger.Logic.Waterfall[] A_IslandHydrology__falls(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_rivAlong")] private static extern ref float[][] A_IslandHydrology__rivAlong(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_rivLevel")] private static extern ref float[][] A_IslandHydrology__rivLevel(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_segs")] private static extern ref global::TreasureDigger.Logic.IslandHydrology.Seg[] A_IslandHydrology__segs(global::TreasureDigger.Logic.IslandHydrology o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Id")] private static extern ref string A_IslandModels_Model_Id(global::TreasureDigger.Logic.IslandModels.Model o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Name")] private static extern ref string A_IslandModels_Model_Name(global::TreasureDigger.Logic.IslandModels.Model o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Type")] private static extern ref string A_IslandModels_Model_Type(global::TreasureDigger.Logic.IslandModels.Model o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "TypeLabel")] private static extern ref string A_IslandModels_Model_TypeLabel(global::TreasureDigger.Logic.IslandModels.Model o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Z")] private static extern ref double A_IslandModels_Model_Z(global::TreasureDigger.Logic.IslandModels.Model o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "ZMax")] private static extern ref double A_IslandModels_Model_ZMax(global::TreasureDigger.Logic.IslandModels.Model o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "ZMin")] private static extern ref double A_IslandModels_Model_ZMin(global::TreasureDigger.Logic.IslandModels.Model o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Geo")] private static extern ref global::TreasureDigger.World.KitGeo A_KitChunk_Geo(global::TreasureDigger.World.KitChunk o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Insts")] private static extern ref global::System.Collections.Generic.List<global::TreasureDigger.World.KitInst> A_KitChunk_Insts(global::TreasureDigger.World.KitChunk o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "QuarterExtra")] private static extern ref float[] A_KitChunk_QuarterExtra(global::TreasureDigger.World.KitChunk o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Centre")] private static extern ref global::System.Collections.Generic.List<global::System.Numerics.Vector2> A_KitGeo_Centre(global::TreasureDigger.World.KitGeo o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "MidOnly")] private static extern ref global::System.Collections.Generic.List<bool> A_KitGeo_MidOnly(global::TreasureDigger.World.KitGeo o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "N")] private static extern ref global::System.Collections.Generic.List<global::Godot.Vector3> A_KitGeo_N(global::TreasureDigger.World.KitGeo o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "NearOnly")] private static extern ref global::System.Collections.Generic.List<bool> A_KitGeo_NearOnly(global::TreasureDigger.World.KitGeo o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Paint")] private static extern ref global::System.Collections.Generic.List<float> A_KitGeo_Paint(global::TreasureDigger.World.KitGeo o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Tint")] private static extern ref global::System.Collections.Generic.List<global::Godot.Color> A_KitGeo_Tint(global::TreasureDigger.World.KitGeo o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Uv")] private static extern ref global::System.Collections.Generic.List<global::Godot.Vector2> A_KitGeo_Uv(global::TreasureDigger.World.KitGeo o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Uv2")] private static extern ref global::System.Collections.Generic.List<global::Godot.Vector2> A_KitGeo_Uv2(global::TreasureDigger.World.KitGeo o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "V")] private static extern ref global::System.Collections.Generic.List<global::Godot.Vector3> A_KitGeo_V(global::TreasureDigger.World.KitGeo o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Openings")] private static extern ref global::System.Collections.Generic.List<global::TreasureDigger.World.KitOpening> A_KitHouse_Openings(global::TreasureDigger.World.KitHouse o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "H")] private static extern ref float[] A_SkeletonRelief_H(global::TreasureDigger.Logic.SkeletonRelief o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "N")] private static extern ref int A_SkeletonRelief_N(global::TreasureDigger.Logic.SkeletonRelief o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_hash")] private static extern ref ulong A_SkeletonRelief__hash(global::TreasureDigger.Logic.SkeletonRelief o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_steep")] private static extern ref float A_TerrainNodeData__steep(global::TreasureDigger.Logic.TerrainNodeData o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Inner")] private static extern ref global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap> A_WalkMap_Inner(global::TreasureDigger.World.WalkMap o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "Open")] private static extern ref global::System.Collections.Generic.HashSet<int> A_WalkMap_Open(global::TreasureDigger.World.WalkMap o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_floorGrid")] private static extern ref global::System.Collections.Generic.Dictionary<(int, int), global::System.Collections.Generic.List<int>> A_WalkMap__floorGrid(global::TreasureDigger.World.WalkMap o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_floors")] private static extern ref global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap.Tri> A_WalkMap__floors(global::TreasureDigger.World.WalkMap o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_near")] private static extern ref global::System.Collections.Generic.List<int> A_WalkMap__near(global::TreasureDigger.World.WalkMap o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_seen")] private static extern ref global::System.Collections.Generic.HashSet<int> A_WalkMap__seen(global::TreasureDigger.World.WalkMap o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_solidGrid")] private static extern ref global::System.Collections.Generic.Dictionary<(int, int), global::System.Collections.Generic.List<int>> A_WalkMap__solidGrid(global::TreasureDigger.World.WalkMap o);
        [UnsafeAccessor(UnsafeAccessorKind.Field, Name = "_solids")] private static extern ref global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap.Solid> A_WalkMap__solids(global::TreasureDigger.World.WalkMap o);

        internal static void P_Arr_Arr_List_f32(ref Out w, global::System.Collections.Generic.List<float>[][] v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Length);
            foreach (var x in v) { P_Arr_List_f32(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<float>[][] G_Arr_Arr_List_f32(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<float>[n][];
            for (int i = 0; i < n; i++) a[i] = G_Arr_List_f32(ref r);
            return a;
        }

        internal static void P_Arr_Arr_f32(ref Out w, float[][] v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Length);
            foreach (var x in v) { w.Bulk(x); }
        }
        internal static float[][] G_Arr_Arr_f32(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new float[n][];
            for (int i = 0; i < n; i++) a[i] = r.Bulk<float>();
            return a;
        }

        internal static void P_Arr_Arr_u8(ref Out w, byte[][] v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Length);
            foreach (var x in v) { w.Bulk(x); }
        }
        internal static byte[][] G_Arr_Arr_u8(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new byte[n][];
            for (int i = 0; i < n; i++) a[i] = r.Bulk<byte>();
            return a;
        }

        internal static void P_Arr_List_f32(ref Out w, global::System.Collections.Generic.List<float>[] v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Length);
            foreach (var x in v) { P_List_f32(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<float>[] G_Arr_List_f32(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<float>[n];
            for (int i = 0; i < n; i++) a[i] = G_List_f32(ref r);
            return a;
        }

        internal static void P_Arr_Ref_TownKit_Piece(ref Out w, global::TreasureDigger.World.TownKit.Piece[] v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Length);
            foreach (var x in v) { P_Ref_TownKit_Piece(ref w, x); }
        }
        internal static global::TreasureDigger.World.TownKit.Piece[] G_Arr_Ref_TownKit_Piece(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::TreasureDigger.World.TownKit.Piece[n];
            for (int i = 0; i < n; i++) a[i] = G_Ref_TownKit_Piece(ref r);
            return a;
        }

        internal static void P_Arr_Str(ref Out w, string[] v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Length);
            foreach (var x in v) { w.Str(x); }
        }
        internal static string[] G_Arr_Str(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new string[n];
            for (int i = 0; i < n; i++) a[i] = r.Str();
            return a;
        }

        internal static void P_Arr_f64_f64(ref Out w, (double x, double z)[] v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Length);
            foreach (var x in v) { P_f64_f64(ref w, x); }
        }
        internal static (double x, double z)[] G_Arr_f64_f64(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new (double x, double z)[n];
            for (int i = 0; i < n; i++) a[i] = G_f64_f64(ref r);
            return a;
        }

        internal static void P_Dict_NVector2_f32(ref Out w, global::System.Collections.Generic.Dictionary<global::System.Numerics.Vector2, float> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var kv in v) { w.Raw(kv.Key); w.F32(kv.Value); }
        }
        internal static global::System.Collections.Generic.Dictionary<global::System.Numerics.Vector2, float> G_Dict_NVector2_f32(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.Dictionary<global::System.Numerics.Vector2, float>(n);
            for (int i = 0; i < n; i++) { var k = r.Raw<global::System.Numerics.Vector2>(); a[k] = r.F32(); }
            return a;
        }

        internal static void P_Dict_NVector2_u8(ref Out w, global::System.Collections.Generic.Dictionary<global::System.Numerics.Vector2, byte> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var kv in v) { w.Raw(kv.Key); w.U8(kv.Value); }
        }
        internal static global::System.Collections.Generic.Dictionary<global::System.Numerics.Vector2, byte> G_Dict_NVector2_u8(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.Dictionary<global::System.Numerics.Vector2, byte>(n);
            for (int i = 0; i < n; i++) { var k = r.Raw<global::System.Numerics.Vector2>(); a[k] = r.U8(); }
            return a;
        }

        internal static void P_Dict_Str_i32(ref Out w, global::System.Collections.Generic.Dictionary<string, int> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var kv in v) { w.Str(kv.Key); w.I32(kv.Value); }
        }
        internal static global::System.Collections.Generic.Dictionary<string, int> G_Dict_Str_i32(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.Dictionary<string, int>(n);
            for (int i = 0; i < n; i++) { var k = r.Str(); a[k] = r.I32(); }
            return a;
        }

        internal static void P_Dict_i32_i32__List_i32(ref Out w, global::System.Collections.Generic.Dictionary<(int, int), global::System.Collections.Generic.List<int>> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var kv in v) { P_i32_i32(ref w, kv.Key); P_List_i32(ref w, kv.Value); }
        }
        internal static global::System.Collections.Generic.Dictionary<(int, int), global::System.Collections.Generic.List<int>> G_Dict_i32_i32__List_i32(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.Dictionary<(int, int), global::System.Collections.Generic.List<int>>(n);
            for (int i = 0; i < n; i++) { var k = G_i32_i32(ref r); a[k] = G_List_i32(ref r); }
            return a;
        }

        internal static void P_HashSet_i32(ref Out w, global::System.Collections.Generic.HashSet<int> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var x in v) { w.I32(x); }
        }
        internal static global::System.Collections.Generic.HashSet<int> G_HashSet_i32(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.HashSet<int>(n);
            for (int i = 0; i < n; i++) a.Add(r.I32());
            return a;
        }

        internal static void P_KitInst(ref Out w, global::TreasureDigger.World.KitInst v)
        {
            w.I32(v.Piece);
            w.Raw(v.Xf);
            w.Raw(v.Tint);
            w.Raw(v.Paint);
            w.F32(v.Base);
            w.F32(v.VOff);
            w.Raw(v.Centre);
            w.I32(v.Door);
            w.U8(v.WorldUv);
            w.F32(v.UOff);
            w.U16(v.Deal);
            w.Bool(v.Leaf);
            P_Ref_KitHouse(ref w, v.House);
            w.U8(v.Skin);
            w.U8(v.Afloat);
            w.Raw(v.WinAt);
            w.Raw(v.WinIn);
            w.U8(v.WinStorey);
        }
        internal static global::TreasureDigger.World.KitInst G_KitInst(ref In r)
        {
            global::TreasureDigger.World.KitInst v = default;
            v.Piece = r.I32();
            v.Xf = r.Raw<global::Godot.Transform3D>();
            v.Tint = r.Raw<global::Godot.Color>();
            v.Paint = r.Raw<global::Godot.Color>();
            v.Base = r.F32();
            v.VOff = r.F32();
            v.Centre = r.Raw<global::System.Numerics.Vector2>();
            v.Door = r.I32();
            v.WorldUv = r.U8();
            v.UOff = r.F32();
            v.Deal = r.U16();
            v.Leaf = r.Bool();
            v.House = G_Ref_KitHouse(ref r);
            v.Skin = r.U8();
            v.Afloat = r.U8();
            v.WinAt = r.Raw<global::System.Numerics.Vector2>();
            v.WinIn = r.Raw<global::System.Numerics.Vector2>();
            v.WinStorey = r.U8();
            return v;
        }

        internal static void P_List_Arr_Ref_TownKit_Piece(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.World.TownKit.Piece[]> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var x in v) { P_Arr_Ref_TownKit_Piece(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.World.TownKit.Piece[]> G_List_Arr_Ref_TownKit_Piece(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<global::TreasureDigger.World.TownKit.Piece[]>(n);
            for (int i = 0; i < n; i++) a.Add(G_Arr_Ref_TownKit_Piece(ref r));
            return a;
        }

        internal static void P_List_Color(ref Out w, global::System.Collections.Generic.List<global::Godot.Color> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<global::Godot.Color> G_List_Color(ref In r)
        {
            return r.BulkList<global::Godot.Color>();
        }

        internal static void P_List_DeltaLobe(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.Logic.DeltaLobe> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.Logic.DeltaLobe> G_List_DeltaLobe(ref In r)
        {
            return r.BulkList<global::TreasureDigger.Logic.DeltaLobe>();
        }

        internal static void P_List_KitInst(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.World.KitInst> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var x in v) { P_KitInst(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.World.KitInst> G_List_KitInst(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<global::TreasureDigger.World.KitInst>(n);
            for (int i = 0; i < n; i++) a.Add(G_KitInst(ref r));
            return a;
        }

        internal static void P_List_KitOpening(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.World.KitOpening> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.World.KitOpening> G_List_KitOpening(ref In r)
        {
            return r.BulkList<global::TreasureDigger.World.KitOpening>();
        }

        internal static void P_List_MistPoint(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.Logic.MistPoint> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.Logic.MistPoint> G_List_MistPoint(ref In r)
        {
            return r.BulkList<global::TreasureDigger.Logic.MistPoint>();
        }

        internal static void P_List_NVector2(ref Out w, global::System.Collections.Generic.List<global::System.Numerics.Vector2> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<global::System.Numerics.Vector2> G_List_NVector2(ref In r)
        {
            return r.BulkList<global::System.Numerics.Vector2>();
        }

        internal static void P_List_Ref_EngineCheck_Group(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.Logic.EngineCheck.Group> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var x in v) { P_Ref_EngineCheck_Group(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.Logic.EngineCheck.Group> G_List_Ref_EngineCheck_Group(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<global::TreasureDigger.Logic.EngineCheck.Group>(n);
            for (int i = 0; i < n; i++) a.Add(G_Ref_EngineCheck_Group(ref r));
            return a;
        }

        internal static void P_List_Ref_HydroMesh_Tile(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.World.HydroMesh.Tile> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var x in v) { P_Ref_HydroMesh_Tile(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.World.HydroMesh.Tile> G_List_Ref_HydroMesh_Tile(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<global::TreasureDigger.World.HydroMesh.Tile>(n);
            for (int i = 0; i < n; i++) a.Add(G_Ref_HydroMesh_Tile(ref r));
            return a;
        }

        internal static void P_List_Ref_RiverLine(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.Logic.RiverLine> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var x in v) { P_Ref_RiverLine(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.Logic.RiverLine> G_List_Ref_RiverLine(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<global::TreasureDigger.Logic.RiverLine>(n);
            for (int i = 0; i < n; i++) a.Add(G_Ref_RiverLine(ref r));
            return a;
        }

        internal static void P_List_Ref_VegSpecies(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.World.VegSpecies> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var x in v) { P_Ref_VegSpecies(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.World.VegSpecies> G_List_Ref_VegSpecies(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<global::TreasureDigger.World.VegSpecies>(n);
            for (int i = 0; i < n; i++) a.Add(G_Ref_VegSpecies(ref r));
            return a;
        }

        internal static void P_List_Ref_WalkMap(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var x in v) { P_Ref_WalkMap(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap> G_List_Ref_WalkMap(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap>(n);
            for (int i = 0; i < n; i++) a.Add(G_Ref_WalkMap(ref r));
            return a;
        }

        internal static void P_List_Str_f64_f64(ref Out w, global::System.Collections.Generic.List<(string what, double x, double z)> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var x in v) { P_Str_f64_f64(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<(string what, double x, double z)> G_List_Str_f64_f64(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<(string what, double x, double z)>(n);
            for (int i = 0; i < n; i++) a.Add(G_Str_f64_f64(ref r));
            return a;
        }

        internal static void P_List_Vector2(ref Out w, global::System.Collections.Generic.List<global::Godot.Vector2> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<global::Godot.Vector2> G_List_Vector2(ref In r)
        {
            return r.BulkList<global::Godot.Vector2>();
        }

        internal static void P_List_Vector3(ref Out w, global::System.Collections.Generic.List<global::Godot.Vector3> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<global::Godot.Vector3> G_List_Vector3(ref In r)
        {
            return r.BulkList<global::Godot.Vector3>();
        }

        internal static void P_List_WalkMap_Solid(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap.Solid> v)
        {
            if (v == null) { w.I32(-1); return; }
            w.I32(v.Count);
            foreach (var x in v) { P_WalkMap_Solid(ref w, x); }
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap.Solid> G_List_WalkMap_Solid(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap.Solid>(n);
            for (int i = 0; i < n; i++) a.Add(G_WalkMap_Solid(ref r));
            return a;
        }

        internal static void P_List_WalkMap_Tri(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap.Tri> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.World.WalkMap.Tri> G_List_WalkMap_Tri(ref In r)
        {
            return r.BulkList<global::TreasureDigger.World.WalkMap.Tri>();
        }

        internal static void P_List_Waterfall(ref Out w, global::System.Collections.Generic.List<global::TreasureDigger.Logic.Waterfall> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<global::TreasureDigger.Logic.Waterfall> G_List_Waterfall(ref In r)
        {
            return r.BulkList<global::TreasureDigger.Logic.Waterfall>();
        }

        internal static void P_List_bool(ref Out w, global::System.Collections.Generic.List<bool> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<bool> G_List_bool(ref In r)
        {
            return r.BulkList<bool>();
        }

        internal static void P_List_f32(ref Out w, global::System.Collections.Generic.List<float> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<float> G_List_f32(ref In r)
        {
            return r.BulkList<float>();
        }

        internal static void P_List_i32(ref Out w, global::System.Collections.Generic.List<int> v)
        {
            w.BulkList(v);
        }
        internal static global::System.Collections.Generic.List<int> G_List_i32(ref In r)
        {
            return r.BulkList<int>();
        }

        internal static void P_Ref_Building(ref Out w, global::TreasureDigger.Logic.Settlements.Building v)
        {
            if (!w.Obj(v)) return;
            w.Raw(v.C);
            w.Raw(v.Dir);
            w.F32(v.W);
            w.F32(v.D);
            w.I32(v.Floors);
            w.F32(v.Level);
            w.I8(v.DoorSlot);
            w.I32((int)v.Kind);
            w.I32((int)v.District);
            w.I32(v.Number);
            w.Bulk(v.Poly);
            w.Bool(v.Stilts);
            w.Bulk(v.Deck);
            w.Bool(v.Ruin);
            P_Ref_Building(ref w, v.Owner);
        }
        internal static global::TreasureDigger.Logic.Settlements.Building G_Ref_Building(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.Logic.Settlements.Building)r.Objs[id];
            var v = new global::TreasureDigger.Logic.Settlements.Building();
            r.Objs.Add(v);
            v.C = r.Raw<global::System.Numerics.Vector2>();
            v.Dir = r.Raw<global::System.Numerics.Vector2>();
            v.W = r.F32();
            v.D = r.F32();
            v.Floors = r.I32();
            v.Level = r.F32();
            v.DoorSlot = r.I8();
            v.Kind = (global::TreasureDigger.Logic.Settlements.BuildingKind)r.I32();
            v.District = (global::TreasureDigger.Logic.Settlements.District)r.I32();
            v.Number = r.I32();
            v.Poly = r.Bulk<global::System.Numerics.Vector2>();
            v.Stilts = r.Bool();
            v.Deck = r.Bulk<global::System.Numerics.Vector2>();
            v.Ruin = r.Bool();
            v.Owner = G_Ref_Building(ref r);
            return v;
        }

        internal static void P_Ref_EngineCheck_Group(ref Out w, global::TreasureDigger.Logic.EngineCheck.Group v)
        {
            if (!w.Obj(v)) return;
            w.Str(v.Name);
            w.Bulk(v.D);
            w.Bulk(v.F);
            P_Arr_Str(ref w, v.S);
        }
        internal static global::TreasureDigger.Logic.EngineCheck.Group G_Ref_EngineCheck_Group(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.Logic.EngineCheck.Group)r.Objs[id];
            var v = new global::TreasureDigger.Logic.EngineCheck.Group();
            r.Objs.Add(v);
            v.Name = r.Str();
            v.D = r.Bulk<double>();
            v.F = r.Bulk<float>();
            v.S = G_Arr_Str(ref r);
            return v;
        }

        internal static void P_Ref_EngineWork_NodeResult(ref Out w, global::TreasureDigger.World.EngineWork.NodeResult v)
        {
            if (!w.Obj(v)) return;
            P_Ref_TerrainNodeData(ref w, v.Data);
            P_Ref_MeshArrays(ref w, v.Arrays);
            w.Bulk(v.OccVertices);
            w.Bulk(v.OccIndices);
            w.Bool(v.Cached);
            w.Bool(v.Stale);
            w.F64(v.SampleMs);
            w.F64(v.MeshMs);
        }
        internal static global::TreasureDigger.World.EngineWork.NodeResult G_Ref_EngineWork_NodeResult(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.EngineWork.NodeResult)r.Objs[id];
            var v = new global::TreasureDigger.World.EngineWork.NodeResult();
            r.Objs.Add(v);
            v.Data = G_Ref_TerrainNodeData(ref r);
            v.Arrays = G_Ref_MeshArrays(ref r);
            v.OccVertices = r.Bulk<global::Godot.Vector3>();
            v.OccIndices = r.Bulk<int>();
            v.Cached = r.Bool();
            v.Stale = r.Bool();
            v.SampleMs = r.F64();
            v.MeshMs = r.F64();
            return v;
        }

        internal static void P_Ref_HydroMesh_Result(ref Out w, global::TreasureDigger.World.HydroMesh.Result v)
        {
            if (!w.Obj(v)) return;
            P_Ref_MeshArrays(ref w, v.Rivers);
            P_Ref_MeshArrays(ref w, v.RiversFar);
            P_Ref_MeshArrays(ref w, v.Lakes);
            P_Ref_MeshArrays(ref w, v.Mist);
            P_Ref_MeshArrays(ref w, v.Pools);
            P_List_Ref_HydroMesh_Tile(ref w, v.Tiles);
        }
        internal static global::TreasureDigger.World.HydroMesh.Result G_Ref_HydroMesh_Result(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.HydroMesh.Result)r.Objs[id];
            var v = new global::TreasureDigger.World.HydroMesh.Result();
            r.Objs.Add(v);
            v.Rivers = G_Ref_MeshArrays(ref r);
            v.RiversFar = G_Ref_MeshArrays(ref r);
            v.Lakes = G_Ref_MeshArrays(ref r);
            v.Mist = G_Ref_MeshArrays(ref r);
            v.Pools = G_Ref_MeshArrays(ref r);
            A_HydroMesh_Result_Tiles(v) = G_List_Ref_HydroMesh_Tile(ref r);
            return v;
        }

        internal static void P_Ref_HydroMesh_Tile(ref Out w, global::TreasureDigger.World.HydroMesh.Tile v)
        {
            if (!w.Obj(v)) return;
            w.F64(v.MinX);
            w.F64(v.MinZ);
            w.F64(v.MaxX);
            w.F64(v.MaxZ);
            P_Ref_MeshArrays(ref w, v.Rivers);
            P_Ref_MeshArrays(ref w, v.RiversFar);
            P_Ref_MeshArrays(ref w, v.Lakes);
            P_Ref_MeshArrays(ref w, v.Mist);
            P_Ref_MeshArrays(ref w, v.Pools);
        }
        internal static global::TreasureDigger.World.HydroMesh.Tile G_Ref_HydroMesh_Tile(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.HydroMesh.Tile)r.Objs[id];
            var v = new global::TreasureDigger.World.HydroMesh.Tile();
            r.Objs.Add(v);
            v.MinX = r.F64();
            v.MinZ = r.F64();
            v.MaxX = r.F64();
            v.MaxZ = r.F64();
            v.Rivers = G_Ref_MeshArrays(ref r);
            v.RiversFar = G_Ref_MeshArrays(ref r);
            v.Lakes = G_Ref_MeshArrays(ref r);
            v.Mist = G_Ref_MeshArrays(ref r);
            v.Pools = G_Ref_MeshArrays(ref r);
            return v;
        }

        internal static void P_Ref_IslandHydrology(ref Out w, global::TreasureDigger.Logic.IslandHydrology v)
        {
            if (!w.Obj(v)) return;
            w.I32(v.ConfluenceFalls);
            w.I32(v.Cascades);
            w.I32(v.Gx);
            w.I32(v.Gz);
            w.I32(v.Epoch);
            w.Bool(v.HasFeatures);
            w.I32(v.N);
            w.F64(v.X0);
            w.F64(v.Z0);
            w.F64(v.Cell);
            w.Bulk(v.Delta);
            w.Bulk(v.Ice);
            w.Bulk(v.Lake);
            w.Bulk(v.LakeLevels);
            w.Bulk(v.Height);
            w.Bulk(v.Rain);
            w.Bulk(v.LakeNear);
            P_List_Ref_RiverLine(ref w, v.Rivers);
            P_List_MistPoint(ref w, v.Mists);
            P_List_Waterfall(ref w, v.Falls);
            P_Arr_f64_f64(ref w, v.SeaMouths);
            P_List_DeltaLobe(ref w, v.Lobes);
            w.F32(v.SnowLine);
            w.F32(v.MaxHeight);
            w.Str(v.Stats);
            w.Str(v.FitStats);
            w.Bulk(A_IslandHydrology__segs(v));
            P_Arr_Arr_f32(ref w, A_IslandHydrology__rivAlong(v));
            P_Arr_Arr_f32(ref w, A_IslandHydrology__rivLevel(v));
            w.Bulk(A_IslandHydrology__falls(v));
            w.Bulk(A_IslandHydrology__bStart(v));
            w.Bulk(A_IslandHydrology__bItems(v));
            w.I32(A_IslandHydrology__bn(v));
            w.F64(A_IslandHydrology__bSize(v));
        }
        internal static global::TreasureDigger.Logic.IslandHydrology G_Ref_IslandHydrology(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.Logic.IslandHydrology)r.Objs[id];
            var v = new global::TreasureDigger.Logic.IslandHydrology();
            r.Objs.Add(v);
            v.ConfluenceFalls = r.I32();
            v.Cascades = r.I32();
            v.Gx = r.I32();
            v.Gz = r.I32();
            v.Epoch = r.I32();
            v.HasFeatures = r.Bool();
            v.N = r.I32();
            v.X0 = r.F64();
            v.Z0 = r.F64();
            v.Cell = r.F64();
            v.Delta = r.Bulk<float>();
            v.Ice = r.Bulk<byte>();
            v.Lake = r.Bulk<ushort>();
            v.LakeLevels = r.Bulk<float>();
            v.Height = r.Bulk<float>();
            v.Rain = r.Bulk<float>();
            v.LakeNear = r.Bulk<byte>();
            A_IslandHydrology_Rivers(v) = G_List_Ref_RiverLine(ref r);
            A_IslandHydrology_Mists(v) = G_List_MistPoint(ref r);
            A_IslandHydrology_Falls(v) = G_List_Waterfall(ref r);
            v.SeaMouths = G_Arr_f64_f64(ref r);
            A_IslandHydrology_Lobes(v) = G_List_DeltaLobe(ref r);
            v.SnowLine = r.F32();
            v.MaxHeight = r.F32();
            v.Stats = r.Str();
            v.FitStats = r.Str();
            A_IslandHydrology__segs(v) = r.Bulk<global::TreasureDigger.Logic.IslandHydrology.Seg>();
            A_IslandHydrology__rivAlong(v) = G_Arr_Arr_f32(ref r);
            A_IslandHydrology__rivLevel(v) = G_Arr_Arr_f32(ref r);
            A_IslandHydrology__falls(v) = r.Bulk<global::TreasureDigger.Logic.Waterfall>();
            A_IslandHydrology__bStart(v) = r.Bulk<int>();
            A_IslandHydrology__bItems(v) = r.Bulk<int>();
            A_IslandHydrology__bn(v) = r.I32();
            A_IslandHydrology__bSize(v) = r.F64();
            return v;
        }

        internal static void P_Ref_IslandModels_Model(ref Out w, global::TreasureDigger.Logic.IslandModels.Model v)
        {
            if (!w.Obj(v)) return;
            w.Str(v.Id);
            w.Str(v.Name);
            w.Str(v.Type);
            w.Str(v.TypeLabel);
            w.F64(v.Z);
            w.F64(v.ZMin);
            w.F64(v.ZMax);
        }
        internal static global::TreasureDigger.Logic.IslandModels.Model G_Ref_IslandModels_Model(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.Logic.IslandModels.Model)r.Objs[id];
            var v = (global::TreasureDigger.Logic.IslandModels.Model)RuntimeHelpers.GetUninitializedObject(typeof(global::TreasureDigger.Logic.IslandModels.Model));
            r.Objs.Add(v);
            A_IslandModels_Model_Id(v) = r.Str();
            A_IslandModels_Model_Name(v) = r.Str();
            A_IslandModels_Model_Type(v) = r.Str();
            A_IslandModels_Model_TypeLabel(v) = r.Str();
            A_IslandModels_Model_Z(v) = r.F64();
            A_IslandModels_Model_ZMin(v) = r.F64();
            A_IslandModels_Model_ZMax(v) = r.F64();
            return v;
        }

        internal static void P_Ref_KitChunk(ref Out w, global::TreasureDigger.World.KitChunk v)
        {
            if (!w.Obj(v)) return;
            w.I32(v.Ix);
            w.I32(v.Iz);
            P_List_KitInst(ref w, v.Insts);
            P_Ref_KitGeo(ref w, v.Geo);
            w.Raw(v.Centre);
            w.I32(v.Buildings);
            P_Dict_NVector2_f32(ref w, v.Extra);
            w.Bulk(v.QuarterExtra);
            w.F32(v.SquareExtra);
            P_Dict_NVector2_u8(ref w, v.Wood);
            w.U8(v.WoodBase);
        }
        internal static global::TreasureDigger.World.KitChunk G_Ref_KitChunk(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.KitChunk)r.Objs[id];
            var v = new global::TreasureDigger.World.KitChunk();
            r.Objs.Add(v);
            v.Ix = r.I32();
            v.Iz = r.I32();
            A_KitChunk_Insts(v) = G_List_KitInst(ref r);
            A_KitChunk_Geo(v) = G_Ref_KitGeo(ref r);
            v.Centre = r.Raw<global::Godot.Vector3>();
            v.Buildings = r.I32();
            v.Extra = G_Dict_NVector2_f32(ref r);
            A_KitChunk_QuarterExtra(v) = r.Bulk<float>();
            v.SquareExtra = r.F32();
            v.Wood = G_Dict_NVector2_u8(ref r);
            v.WoodBase = r.U8();
            return v;
        }

        internal static void P_Ref_KitDoor(ref Out w, global::TreasureDigger.World.KitDoor v)
        {
            if (!w.Obj(v)) return;
            w.I32(v.Id);
            w.I32(v.Piece);
            w.Raw(v.Closed);
            w.F32(v.Swing);
            w.F32(v.Width);
            w.F32(v.Height);
            w.F32(v.Base);
            w.F32(v.VOff);
            w.Raw(v.Tint);
            w.Raw(v.Paint);
            w.Raw(v.Centre);
            w.U8(v.Wood);
            w.I32(v.House);
            w.Bool(v.Gate);
            P_Ref_KitDoor(ref w, v.Pair);
        }
        internal static global::TreasureDigger.World.KitDoor G_Ref_KitDoor(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.KitDoor)r.Objs[id];
            var v = new global::TreasureDigger.World.KitDoor();
            r.Objs.Add(v);
            v.Id = r.I32();
            v.Piece = r.I32();
            v.Closed = r.Raw<global::Godot.Transform3D>();
            v.Swing = r.F32();
            v.Width = r.F32();
            v.Height = r.F32();
            v.Base = r.F32();
            v.VOff = r.F32();
            v.Tint = r.Raw<global::Godot.Color>();
            v.Paint = r.Raw<global::Godot.Color>();
            v.Centre = r.Raw<global::System.Numerics.Vector2>();
            v.Wood = r.U8();
            v.House = r.I32();
            v.Gate = r.Bool();
            v.Pair = G_Ref_KitDoor(ref r);
            return v;
        }

        internal static void P_Ref_KitGeo(ref Out w, global::TreasureDigger.World.KitGeo v)
        {
            if (!w.Obj(v)) return;
            P_List_Vector3(ref w, v.V);
            P_List_Vector3(ref w, v.N);
            P_List_Vector2(ref w, v.Uv);
            P_List_Vector2(ref w, v.Uv2);
            P_List_Color(ref w, v.Tint);
            P_List_NVector2(ref w, v.Centre);
            P_List_f32(ref w, v.Paint);
            P_List_bool(ref w, v.NearOnly);
            P_List_bool(ref w, v.MidOnly);
        }
        internal static global::TreasureDigger.World.KitGeo G_Ref_KitGeo(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.KitGeo)r.Objs[id];
            var v = new global::TreasureDigger.World.KitGeo();
            r.Objs.Add(v);
            A_KitGeo_V(v) = G_List_Vector3(ref r);
            A_KitGeo_N(v) = G_List_Vector3(ref r);
            A_KitGeo_Uv(v) = G_List_Vector2(ref r);
            A_KitGeo_Uv2(v) = G_List_Vector2(ref r);
            A_KitGeo_Tint(v) = G_List_Color(ref r);
            A_KitGeo_Centre(v) = G_List_NVector2(ref r);
            A_KitGeo_Paint(v) = G_List_f32(ref r);
            A_KitGeo_NearOnly(v) = G_List_bool(ref r);
            A_KitGeo_MidOnly(v) = G_List_bool(ref r);
            return v;
        }

        internal static void P_Ref_KitHouse(ref Out w, global::TreasureDigger.World.KitHouse v)
        {
            if (!w.Obj(v)) return;
            w.I32(v.Index);
            P_Ref_Building(ref w, v.B);
            w.Bulk(v.Poly);
            w.Bool(v.Reversed);
            w.I32(v.Front);
            w.F32(v.FloorY);
            w.F32(v.Storey);
            w.F32(v.Psy);
            w.I32(v.Floors);
            w.Bool(v.Wood);
            w.U8(v.Planks);
            w.Raw(v.Tint);
            w.Raw(v.Paint);
            P_List_KitOpening(ref w, v.Openings);
            w.Raw(v.DoorXf);
            w.I32(v.DoorPiece);
            w.I32(v.LeafPiece);
            w.Raw(v.DoorAt);
            w.Raw(v.DoorOut);
            P_Ref_KitDoor(ref w, v.Door);
            w.F32(v.DoorHalf);
            w.F32(v.DoorHeight);
        }
        internal static global::TreasureDigger.World.KitHouse G_Ref_KitHouse(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.KitHouse)r.Objs[id];
            var v = new global::TreasureDigger.World.KitHouse();
            r.Objs.Add(v);
            v.Index = r.I32();
            v.B = G_Ref_Building(ref r);
            v.Poly = r.Bulk<global::System.Numerics.Vector2>();
            v.Reversed = r.Bool();
            v.Front = r.I32();
            v.FloorY = r.F32();
            v.Storey = r.F32();
            v.Psy = r.F32();
            v.Floors = r.I32();
            v.Wood = r.Bool();
            v.Planks = r.U8();
            v.Tint = r.Raw<global::Godot.Color>();
            v.Paint = r.Raw<global::Godot.Color>();
            A_KitHouse_Openings(v) = G_List_KitOpening(ref r);
            v.DoorXf = r.Raw<global::Godot.Transform3D>();
            v.DoorPiece = r.I32();
            v.LeafPiece = r.I32();
            v.DoorAt = r.Raw<global::System.Numerics.Vector2>();
            v.DoorOut = r.Raw<global::System.Numerics.Vector2>();
            v.Door = G_Ref_KitDoor(ref r);
            v.DoorHalf = r.F32();
            v.DoorHeight = r.F32();
            return v;
        }


        internal static void P_Ref_NaturePlacement_Square(ref Out w, global::TreasureDigger.World.NaturePlacement.Square v)
        {
            if (!w.Obj(v)) return;
            w.I64(v.Ix);
            w.I64(v.Iz);
            P_Ref_KitChunk(ref w, v.Chunk);
            P_Ref_WalkMap(ref w, v.Walk);
            P_List_Vector3(ref w, v.Casters);
            w.I32(v.Things);
            w.I32(v.Groups);
            w.I32(v.Tall);
            w.I32(v.Low);
            w.Bool(v.Seen);
            P_List_Str_f64_f64(ref w, v.Notes);
            w.F32(v.Lo);
            w.F32(v.Hi);
        }
        internal static global::TreasureDigger.World.NaturePlacement.Square G_Ref_NaturePlacement_Square(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.NaturePlacement.Square)r.Objs[id];
            var v = new global::TreasureDigger.World.NaturePlacement.Square();
            r.Objs.Add(v);
            v.Ix = r.I64();
            v.Iz = r.I64();
            v.Chunk = G_Ref_KitChunk(ref r);
            v.Walk = G_Ref_WalkMap(ref r);
            v.Casters = G_List_Vector3(ref r);
            v.Things = r.I32();
            v.Groups = r.I32();
            v.Tall = r.I32();
            v.Low = r.I32();
            v.Seen = r.Bool();
            v.Notes = G_List_Str_f64_f64(ref r);
            v.Lo = r.F32();
            v.Hi = r.F32();
            return v;
        }

        internal static void P_Ref_PlaceGround(ref Out w, global::TreasureDigger.Logic.PlaceGround v)
        {
            if (!w.Obj(v)) return;
            w.F64(v.X0);
            w.F64(v.Z0);
            w.F32(v.Cell);
            w.I32(v.W);
            w.I32(v.H);
            P_Arr_Arr_u8(ref w, v.Levels);
            w.Bulk(v.Room);
            w.Bulk(v.Carve);
            w.Bulk(v.Base);
            w.Bulk(v.LevelH);
            w.Str(v.Name);
        }
        internal static global::TreasureDigger.Logic.PlaceGround G_Ref_PlaceGround(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.Logic.PlaceGround)r.Objs[id];
            var v = new global::TreasureDigger.Logic.PlaceGround();
            r.Objs.Add(v);
            v.X0 = r.F64();
            v.Z0 = r.F64();
            v.Cell = r.F32();
            v.W = r.I32();
            v.H = r.I32();
            v.Levels = G_Arr_Arr_u8(ref r);
            v.Room = r.Bulk<byte>();
            v.Carve = r.Bulk<float>();
            v.Base = r.Bulk<float>();
            v.LevelH = r.Bulk<float>();
            v.Name = r.Str();
            return v;
        }

        internal static void P_Ref_RiverForm_Form(ref Out w, global::TreasureDigger.Logic.RiverForm.Form v)
        {
            if (!w.Obj(v)) return;
            w.Bulk(v.WidthK);
            w.Bulk(v.DepthK);
            w.Bulk(v.LevelOff);
            w.Bulk(v.SlopeK);
            w.Bulk(v.Alt);
        }
        internal static global::TreasureDigger.Logic.RiverForm.Form G_Ref_RiverForm_Form(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.Logic.RiverForm.Form)r.Objs[id];
            var v = new global::TreasureDigger.Logic.RiverForm.Form();
            r.Objs.Add(v);
            v.WidthK = r.Bulk<float>();
            v.DepthK = r.Bulk<float>();
            v.LevelOff = r.Bulk<float>();
            v.SlopeK = r.Bulk<float>();
            v.Alt = r.Bulk<float>();
            return v;
        }

        internal static void P_Ref_RiverLine(ref Out w, global::TreasureDigger.Logic.RiverLine v)
        {
            if (!w.Obj(v)) return;
            w.Bulk(v.X);
            w.Bulk(v.Z);
            w.Bulk(v.W);
            w.Bulk(v.Width);
            w.Bulk(v.Slope);
            w.Bulk(v.Foam);
            w.Bulk(v.Along);
            w.Bulk(v.Braid);
            w.Bulk(v.Curv);
            w.Bool(v.Still);
            w.F32(v.JoinWidth);
            P_Ref_RiverLine(ref w, v.JoinTo);
            w.I32(v.JoinK);
            w.I32(v.JoinCell);
            P_Ref_RiverForm_Form(ref w, v.Form);
            w.F32(v.SeaFade);
            w.Bool(v.ToSea);
            w.Bulk(v.Bed);
            w.Bulk(v.Orig);
            w.Bulk(v.FallId);
        }
        internal static global::TreasureDigger.Logic.RiverLine G_Ref_RiverLine(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.Logic.RiverLine)r.Objs[id];
            var v = new global::TreasureDigger.Logic.RiverLine();
            r.Objs.Add(v);
            v.X = r.Bulk<double>();
            v.Z = r.Bulk<double>();
            v.W = r.Bulk<float>();
            v.Width = r.Bulk<float>();
            v.Slope = r.Bulk<float>();
            v.Foam = r.Bulk<float>();
            v.Along = r.Bulk<float>();
            v.Braid = r.Bulk<float>();
            v.Curv = r.Bulk<float>();
            v.Still = r.Bool();
            v.JoinWidth = r.F32();
            v.JoinTo = G_Ref_RiverLine(ref r);
            v.JoinK = r.I32();
            v.JoinCell = r.I32();
            v.Form = G_Ref_RiverForm_Form(ref r);
            v.SeaFade = r.F32();
            v.ToSea = r.Bool();
            v.Bed = r.Bulk<float>();
            v.Orig = r.Bulk<float>();
            v.FallId = r.Bulk<short>();
            return v;
        }

        internal static void P_Ref_SkeletonRelief(ref Out w, global::TreasureDigger.Logic.SkeletonRelief v)
        {
            if (!w.Obj(v)) return;
            w.I32(v.N);
            w.Bulk(v.H);
            w.F64(v.CenterX);
            w.F64(v.CenterZ);
            w.F32(v.MaxHeight);
            w.F64(v.LandRadius);
            w.F64(v.AreaKm2);
            w.I32(v.Centres);
            w.F64(v.HeightTarget);
            w.F64(v.Removed);
            w.F64(v.Seconds);
            w.Str(v.Source);
            w.Bool(v.Rugged);
            w.Bool(v.HasCaldera);
            w.Bool(v.CraterLake);
            w.Bool(v.Spectacle);
            w.I32(v.ValleyLakeCount);
            w.Bool(v.FromGameRelief);
            w.I32(v.GameLakeCount);
            w.I32(v.Piste);
            w.F64(v.QStepUsed);
            P_Ref_IslandModels_Model(ref w, v.Model);
            w.U64(A_SkeletonRelief__hash(v));
            w.I32(v.Flows);
            w.I32(v.Cones);
            w.F64(v.OldRemoved);
            w.F64(v.YoungRemoved);
            w.Str(v.Timings);
            w.I32(v.ErodeSteps1);
            w.I32(v.ErodeSteps2);
            w.I32(v.FlowCalls);
            w.F64(v.FlowSeconds);
            w.F64(v.YoungTopX);
            w.F64(v.YoungTopZ);
        }
        internal static global::TreasureDigger.Logic.SkeletonRelief G_Ref_SkeletonRelief(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.Logic.SkeletonRelief)r.Objs[id];
            var v = (global::TreasureDigger.Logic.SkeletonRelief)RuntimeHelpers.GetUninitializedObject(typeof(global::TreasureDigger.Logic.SkeletonRelief));
            r.Objs.Add(v);
            A_SkeletonRelief_N(v) = r.I32();
            A_SkeletonRelief_H(v) = r.Bulk<float>();
            v.CenterX = r.F64();
            v.CenterZ = r.F64();
            v.MaxHeight = r.F32();
            v.LandRadius = r.F64();
            v.AreaKm2 = r.F64();
            v.Centres = r.I32();
            v.HeightTarget = r.F64();
            v.Removed = r.F64();
            v.Seconds = r.F64();
            v.Source = r.Str();
            v.Rugged = r.Bool();
            v.HasCaldera = r.Bool();
            v.CraterLake = r.Bool();
            v.Spectacle = r.Bool();
            v.ValleyLakeCount = r.I32();
            v.FromGameRelief = r.Bool();
            v.GameLakeCount = r.I32();
            v.Piste = r.I32();
            v.QStepUsed = r.F64();
            v.Model = G_Ref_IslandModels_Model(ref r);
            A_SkeletonRelief__hash(v) = r.U64();
            v.Flows = r.I32();
            v.Cones = r.I32();
            v.OldRemoved = r.F64();
            v.YoungRemoved = r.F64();
            v.Timings = r.Str();
            v.ErodeSteps1 = r.I32();
            v.ErodeSteps2 = r.I32();
            v.FlowCalls = r.I32();
            v.FlowSeconds = r.F64();
            v.YoungTopX = r.F64();
            v.YoungTopZ = r.F64();
            return v;
        }

        internal static void P_Ref_TerrainNodeData(ref Out w, global::TreasureDigger.Logic.TerrainNodeData v)
        {
            if (!w.Obj(v)) return;
            w.F64(v.CenterX);
            w.F64(v.CenterZ);
            w.F64(v.Size);
            w.I32(v.N);
            w.I32(v.Ring);
            w.Bool(v.IsEmpty);
            w.F32(v.MinHeight);
            w.F32(v.MaxHeight);
            w.Bulk(v.Heights);
            w.Bulk(v.Dominant);
            w.Bulk(v.Surfaces);
            w.Raw(v.Default);
            w.Bulk(v.Ice);
            w.Bulk(v.Wet);
            w.Bulk(v.Bar);
            w.Bulk(v.Top);
            w.Bulk(v.Place);
            w.Bool(v.MissingHydro);
            w.Bulk(v.MissingKeys);
            w.F32(A_TerrainNodeData__steep(v));
        }
        internal static global::TreasureDigger.Logic.TerrainNodeData G_Ref_TerrainNodeData(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.Logic.TerrainNodeData)r.Objs[id];
            var v = new global::TreasureDigger.Logic.TerrainNodeData();
            r.Objs.Add(v);
            v.CenterX = r.F64();
            v.CenterZ = r.F64();
            v.Size = r.F64();
            v.N = r.I32();
            v.Ring = r.I32();
            v.IsEmpty = r.Bool();
            v.MinHeight = r.F32();
            v.MaxHeight = r.F32();
            v.Heights = r.Bulk<float>();
            v.Dominant = r.Bulk<byte>();
            v.Surfaces = r.Bulk<global::TreasureDigger.Logic.IslandSurface>();
            v.Default = r.Raw<global::TreasureDigger.Logic.IslandSurface>();
            v.Ice = r.Bulk<byte>();
            v.Wet = r.Bulk<byte>();
            v.Bar = r.Bulk<byte>();
            v.Top = r.Bulk<float>();
            v.Place = r.Bulk<byte>();
            v.MissingHydro = r.Bool();
            v.MissingKeys = r.Bulk<long>();
            A_TerrainNodeData__steep(v) = r.F32();
            return v;
        }

        internal static void P_Ref_TownKit_Piece(ref Out w, global::TreasureDigger.World.TownKit.Piece v)
        {
            if (!w.Obj(v)) return;
            w.Bulk(v.V);
            w.Bulk(v.N);
            w.Bulk(v.T);
            w.Bulk(v.Uv);
            w.Bulk(v.Uv2);
            w.Bulk(v.I);
            w.Raw(v.Box);
        }
        internal static global::TreasureDigger.World.TownKit.Piece G_Ref_TownKit_Piece(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.TownKit.Piece)r.Objs[id];
            var v = new global::TreasureDigger.World.TownKit.Piece();
            r.Objs.Add(v);
            v.V = r.Bulk<global::Godot.Vector3>();
            v.N = r.Bulk<global::Godot.Vector3>();
            v.T = r.Bulk<float>();
            v.Uv = r.Bulk<global::Godot.Vector2>();
            v.Uv2 = r.Bulk<global::Godot.Vector2>();
            v.I = r.Bulk<int>();
            v.Box = r.Raw<global::Godot.Aabb>();
            return v;
        }

        internal static void P_Ref_VegSpecies(ref Out w, global::TreasureDigger.World.VegSpecies v)
        {
            if (!w.Obj(v)) return;
            w.Str(v.Name);
            w.I32(v.Layer);
            P_Arr_Str(ref w, v.Variants);
            w.Str(v.LeafTexture);
            w.Str(v.BarkTexture);
            w.Bool(v.HasLods);
            w.Str(v.BillboardSuffix);
            w.F32(v.Density);
            w.F32(v.ScaleMin);
            w.F32(v.ScaleMax);
            w.F32(v.MaxSlope);
            w.F32(v.MinHeight);
            w.F32(v.MinAltFrac);
            w.F32(v.MaxAltFrac);
            w.F32(v.Forest);
            w.F32(v.SinkDepth);
            w.F32(v.AtlasCells);
            w.I32(v.Habitat);
            w.Bool(v.Prop);
            w.Bulk(v.VSize);
            w.Bulk(v.VHeight);
            w.F32(v.Tilt);
            w.F32(v.Stretch);
            w.F32(v.Roll);
            w.F32(v.Spin);
            w.F32(v.Moss);
            w.Str(v.PropSet);
        }
        internal static global::TreasureDigger.World.VegSpecies G_Ref_VegSpecies(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.VegSpecies)r.Objs[id];
            var v = new global::TreasureDigger.World.VegSpecies();
            r.Objs.Add(v);
            v.Name = r.Str();
            v.Layer = r.I32();
            v.Variants = G_Arr_Str(ref r);
            v.LeafTexture = r.Str();
            v.BarkTexture = r.Str();
            v.HasLods = r.Bool();
            v.BillboardSuffix = r.Str();
            v.Density = r.F32();
            v.ScaleMin = r.F32();
            v.ScaleMax = r.F32();
            v.MaxSlope = r.F32();
            v.MinHeight = r.F32();
            v.MinAltFrac = r.F32();
            v.MaxAltFrac = r.F32();
            v.Forest = r.F32();
            v.SinkDepth = r.F32();
            v.AtlasCells = r.F32();
            v.Habitat = r.I32();
            v.Prop = r.Bool();
            v.VSize = r.Bulk<float>();
            v.VHeight = r.Bulk<float>();
            v.Tilt = r.F32();
            v.Stretch = r.F32();
            v.Roll = r.F32();
            v.Spin = r.F32();
            v.Moss = r.F32();
            v.PropSet = r.Str();
            return v;
        }

        internal static void P_Ref_VegetationPlacement_Result(ref Out w, global::TreasureDigger.World.VegetationPlacement.Result v)
        {
            if (!w.Obj(v)) return;
            P_Arr_Arr_List_f32(ref w, v.Instances);
            w.I32(v.Count);
        }
        internal static global::TreasureDigger.World.VegetationPlacement.Result G_Ref_VegetationPlacement_Result(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.VegetationPlacement.Result)r.Objs[id];
            var v = new global::TreasureDigger.World.VegetationPlacement.Result();
            r.Objs.Add(v);
            v.Instances = G_Arr_Arr_List_f32(ref r);
            v.Count = r.I32();
            return v;
        }

        internal static void P_Ref_WalkMap(ref Out w, global::TreasureDigger.World.WalkMap v)
        {
            if (!w.Obj(v)) return;
            P_List_WalkMap_Solid(ref w, A_WalkMap__solids(v));
            P_List_WalkMap_Tri(ref w, A_WalkMap__floors(v));
            P_Dict_i32_i32__List_i32(ref w, A_WalkMap__solidGrid(v));
            P_Dict_i32_i32__List_i32(ref w, A_WalkMap__floorGrid(v));
            w.I32(v.Owner);
            P_HashSet_i32(ref w, v.Open);
            P_List_Ref_WalkMap(ref w, v.Inner);
            P_HashSet_i32(ref w, A_WalkMap__seen(v));
            P_List_i32(ref w, A_WalkMap__near(v));
        }
        internal static global::TreasureDigger.World.WalkMap G_Ref_WalkMap(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.World.WalkMap)r.Objs[id];
            var v = new global::TreasureDigger.World.WalkMap();
            r.Objs.Add(v);
            A_WalkMap__solids(v) = G_List_WalkMap_Solid(ref r);
            A_WalkMap__floors(v) = G_List_WalkMap_Tri(ref r);
            A_WalkMap__solidGrid(v) = G_Dict_i32_i32__List_i32(ref r);
            A_WalkMap__floorGrid(v) = G_Dict_i32_i32__List_i32(ref r);
            v.Owner = r.I32();
            A_WalkMap_Open(v) = G_HashSet_i32(ref r);
            A_WalkMap_Inner(v) = G_List_Ref_WalkMap(ref r);
            A_WalkMap__seen(v) = G_HashSet_i32(ref r);
            A_WalkMap__near(v) = G_List_i32(ref r);
            return v;
        }

        internal static void P_Ref_WorldParams(ref Out w, global::TreasureDigger.Logic.WorldParams v)
        {
            if (!w.Obj(v)) return;
            w.I32(v.gridSize);
            w.F32(v.oceanRatio);
            w.F32(v.sandbankRatio);
            w.F32(v.islandSeparation);
            w.F32(v.islandDensity);
            w.F32(v.smallIslandRatio);
            w.F32(v.mediumIslandRatio);
            w.F32(v.largeIslandRatio);
            w.F32(v.megaIslandRatio);
            w.F32(v.small_radiusMin);
            w.F32(v.small_radiusMax);
            w.F32(v.small_stepHeightMin);
            w.F32(v.small_stepHeightMax);
            w.F32(v.small_beachScaleMin);
            w.F32(v.small_beachScaleMax);
            w.F32(v.small_heightGainMin);
            w.F32(v.small_heightGainMax);
            w.F32(v.small_bandContrastMin);
            w.F32(v.small_bandContrastMax);
            w.F32(v.small_shoreBlendMin);
            w.F32(v.small_shoreBlendMax);
            w.F32(v.small_noiseAmpMin);
            w.F32(v.small_noiseAmpMax);
            w.F32(v.small_mountainAmpMin);
            w.F32(v.small_mountainAmpMax);
            w.F32(v.small_mountainCountMin);
            w.F32(v.small_mountainCountMax);
            w.F32(v.small_mountainSigmaMin);
            w.F32(v.small_mountainSigmaMax);
            w.F32(v.small_mountainDeformMin);
            w.F32(v.small_mountainDeformMax);
            w.F32(v.small_vegetationHeightMin);
            w.F32(v.small_vegetationHeightMax);
            w.F32(v.medium_radiusMin);
            w.F32(v.medium_radiusMax);
            w.F32(v.medium_stepHeightMin);
            w.F32(v.medium_stepHeightMax);
            w.F32(v.medium_beachScaleMin);
            w.F32(v.medium_beachScaleMax);
            w.F32(v.medium_heightGainMin);
            w.F32(v.medium_heightGainMax);
            w.F32(v.medium_bandContrastMin);
            w.F32(v.medium_bandContrastMax);
            w.F32(v.medium_shoreBlendMin);
            w.F32(v.medium_shoreBlendMax);
            w.F32(v.medium_noiseAmpMin);
            w.F32(v.medium_noiseAmpMax);
            w.F32(v.medium_mountainAmpMin);
            w.F32(v.medium_mountainAmpMax);
            w.F32(v.medium_mountainCountMin);
            w.F32(v.medium_mountainCountMax);
            w.F32(v.medium_mountainSigmaMin);
            w.F32(v.medium_mountainSigmaMax);
            w.F32(v.medium_mountainDeformMin);
            w.F32(v.medium_mountainDeformMax);
            w.F32(v.medium_vegetationHeightMin);
            w.F32(v.medium_vegetationHeightMax);
            w.F32(v.large_radiusMin);
            w.F32(v.large_radiusMax);
            w.F32(v.large_stepHeightMin);
            w.F32(v.large_stepHeightMax);
            w.F32(v.large_beachScaleMin);
            w.F32(v.large_beachScaleMax);
            w.F32(v.large_heightGainMin);
            w.F32(v.large_heightGainMax);
            w.F32(v.large_bandContrastMin);
            w.F32(v.large_bandContrastMax);
            w.F32(v.large_shoreBlendMin);
            w.F32(v.large_shoreBlendMax);
            w.F32(v.large_noiseAmpMin);
            w.F32(v.large_noiseAmpMax);
            w.F32(v.large_mountainAmpMin);
            w.F32(v.large_mountainAmpMax);
            w.F32(v.large_mountainCountMin);
            w.F32(v.large_mountainCountMax);
            w.F32(v.large_mountainSigmaMin);
            w.F32(v.large_mountainSigmaMax);
            w.F32(v.large_mountainDeformMin);
            w.F32(v.large_mountainDeformMax);
            w.F32(v.large_vegetationHeightMin);
            w.F32(v.large_vegetationHeightMax);
            w.F32(v.mega_radiusMin);
            w.F32(v.mega_radiusMax);
            w.F32(v.mega_stepHeightMin);
            w.F32(v.mega_stepHeightMax);
            w.F32(v.mega_beachScaleMin);
            w.F32(v.mega_beachScaleMax);
            w.F32(v.mega_heightGainMin);
            w.F32(v.mega_heightGainMax);
            w.F32(v.mega_bandContrastMin);
            w.F32(v.mega_bandContrastMax);
            w.F32(v.mega_shoreBlendMin);
            w.F32(v.mega_shoreBlendMax);
            w.F32(v.mega_noiseAmpMin);
            w.F32(v.mega_noiseAmpMax);
            w.F32(v.mega_mountainAmpMin);
            w.F32(v.mega_mountainAmpMax);
            w.F32(v.mega_mountainCountMin);
            w.F32(v.mega_mountainCountMax);
            w.F32(v.mega_mountainSigmaMin);
            w.F32(v.mega_mountainSigmaMax);
            w.F32(v.mega_mountainDeformMin);
            w.F32(v.mega_mountainDeformMax);
            w.F32(v.mega_vegetationHeightMin);
            w.F32(v.mega_vegetationHeightMax);
            w.Bool(v.edges);
            w.F32(v.hexR);
            w.F32(v.hexGap);
            w.F32(v.maxSlope);
            w.F32(v.grassThresh);
            w.F32(v.beachGrassBlend);
            w.Bool(v.fractalNoiseEnabled);
            w.I32(v.fractalNoiseOctaves);
            w.F32(v.fractalNoiseScale);
            w.F32(v.fractalNoiseLacunarity);
            w.F32(v.fractalNoisePersistence);
            w.F32(v.fractalNoiseAmplitude);
            w.F32(v.fractalNoiseUnderwaterSmoothness);
            w.Bool(v.ridgedEnabled);
            w.F32(v.ridgedScale);
            w.F32(v.ridgedH);
            w.I32(v.ridgedOctaves);
            w.F32(v.ridgedOffset);
            w.F32(v.ridgedGain);
            w.F32(v.ridgedIntensity);
            w.F32(v.chunkRenderDistance);
        }
        internal static global::TreasureDigger.Logic.WorldParams G_Ref_WorldParams(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (global::TreasureDigger.Logic.WorldParams)r.Objs[id];
            var v = new global::TreasureDigger.Logic.WorldParams();
            r.Objs.Add(v);
            v.gridSize = r.I32();
            v.oceanRatio = r.F32();
            v.sandbankRatio = r.F32();
            v.islandSeparation = r.F32();
            v.islandDensity = r.F32();
            v.smallIslandRatio = r.F32();
            v.mediumIslandRatio = r.F32();
            v.largeIslandRatio = r.F32();
            v.megaIslandRatio = r.F32();
            v.small_radiusMin = r.F32();
            v.small_radiusMax = r.F32();
            v.small_stepHeightMin = r.F32();
            v.small_stepHeightMax = r.F32();
            v.small_beachScaleMin = r.F32();
            v.small_beachScaleMax = r.F32();
            v.small_heightGainMin = r.F32();
            v.small_heightGainMax = r.F32();
            v.small_bandContrastMin = r.F32();
            v.small_bandContrastMax = r.F32();
            v.small_shoreBlendMin = r.F32();
            v.small_shoreBlendMax = r.F32();
            v.small_noiseAmpMin = r.F32();
            v.small_noiseAmpMax = r.F32();
            v.small_mountainAmpMin = r.F32();
            v.small_mountainAmpMax = r.F32();
            v.small_mountainCountMin = r.F32();
            v.small_mountainCountMax = r.F32();
            v.small_mountainSigmaMin = r.F32();
            v.small_mountainSigmaMax = r.F32();
            v.small_mountainDeformMin = r.F32();
            v.small_mountainDeformMax = r.F32();
            v.small_vegetationHeightMin = r.F32();
            v.small_vegetationHeightMax = r.F32();
            v.medium_radiusMin = r.F32();
            v.medium_radiusMax = r.F32();
            v.medium_stepHeightMin = r.F32();
            v.medium_stepHeightMax = r.F32();
            v.medium_beachScaleMin = r.F32();
            v.medium_beachScaleMax = r.F32();
            v.medium_heightGainMin = r.F32();
            v.medium_heightGainMax = r.F32();
            v.medium_bandContrastMin = r.F32();
            v.medium_bandContrastMax = r.F32();
            v.medium_shoreBlendMin = r.F32();
            v.medium_shoreBlendMax = r.F32();
            v.medium_noiseAmpMin = r.F32();
            v.medium_noiseAmpMax = r.F32();
            v.medium_mountainAmpMin = r.F32();
            v.medium_mountainAmpMax = r.F32();
            v.medium_mountainCountMin = r.F32();
            v.medium_mountainCountMax = r.F32();
            v.medium_mountainSigmaMin = r.F32();
            v.medium_mountainSigmaMax = r.F32();
            v.medium_mountainDeformMin = r.F32();
            v.medium_mountainDeformMax = r.F32();
            v.medium_vegetationHeightMin = r.F32();
            v.medium_vegetationHeightMax = r.F32();
            v.large_radiusMin = r.F32();
            v.large_radiusMax = r.F32();
            v.large_stepHeightMin = r.F32();
            v.large_stepHeightMax = r.F32();
            v.large_beachScaleMin = r.F32();
            v.large_beachScaleMax = r.F32();
            v.large_heightGainMin = r.F32();
            v.large_heightGainMax = r.F32();
            v.large_bandContrastMin = r.F32();
            v.large_bandContrastMax = r.F32();
            v.large_shoreBlendMin = r.F32();
            v.large_shoreBlendMax = r.F32();
            v.large_noiseAmpMin = r.F32();
            v.large_noiseAmpMax = r.F32();
            v.large_mountainAmpMin = r.F32();
            v.large_mountainAmpMax = r.F32();
            v.large_mountainCountMin = r.F32();
            v.large_mountainCountMax = r.F32();
            v.large_mountainSigmaMin = r.F32();
            v.large_mountainSigmaMax = r.F32();
            v.large_mountainDeformMin = r.F32();
            v.large_mountainDeformMax = r.F32();
            v.large_vegetationHeightMin = r.F32();
            v.large_vegetationHeightMax = r.F32();
            v.mega_radiusMin = r.F32();
            v.mega_radiusMax = r.F32();
            v.mega_stepHeightMin = r.F32();
            v.mega_stepHeightMax = r.F32();
            v.mega_beachScaleMin = r.F32();
            v.mega_beachScaleMax = r.F32();
            v.mega_heightGainMin = r.F32();
            v.mega_heightGainMax = r.F32();
            v.mega_bandContrastMin = r.F32();
            v.mega_bandContrastMax = r.F32();
            v.mega_shoreBlendMin = r.F32();
            v.mega_shoreBlendMax = r.F32();
            v.mega_noiseAmpMin = r.F32();
            v.mega_noiseAmpMax = r.F32();
            v.mega_mountainAmpMin = r.F32();
            v.mega_mountainAmpMax = r.F32();
            v.mega_mountainCountMin = r.F32();
            v.mega_mountainCountMax = r.F32();
            v.mega_mountainSigmaMin = r.F32();
            v.mega_mountainSigmaMax = r.F32();
            v.mega_mountainDeformMin = r.F32();
            v.mega_mountainDeformMax = r.F32();
            v.mega_vegetationHeightMin = r.F32();
            v.mega_vegetationHeightMax = r.F32();
            v.edges = r.Bool();
            v.hexR = r.F32();
            v.hexGap = r.F32();
            v.maxSlope = r.F32();
            v.grassThresh = r.F32();
            v.beachGrassBlend = r.F32();
            v.fractalNoiseEnabled = r.Bool();
            v.fractalNoiseOctaves = r.I32();
            v.fractalNoiseScale = r.F32();
            v.fractalNoiseLacunarity = r.F32();
            v.fractalNoisePersistence = r.F32();
            v.fractalNoiseAmplitude = r.F32();
            v.fractalNoiseUnderwaterSmoothness = r.F32();
            v.ridgedEnabled = r.Bool();
            v.ridgedScale = r.F32();
            v.ridgedH = r.F32();
            v.ridgedOctaves = r.I32();
            v.ridgedOffset = r.F32();
            v.ridgedGain = r.F32();
            v.ridgedIntensity = r.F32();
            v.chunkRenderDistance = r.F32();
            return v;
        }

        internal static void P_Seq_f64_f64(ref Out w, global::System.Collections.Generic.IEnumerable<(double x, double z)> v)
        {
            if (v == null) { w.I32(-1); return; }
            var a = System.Linq.Enumerable.ToArray(v);
            w.I32(a.Length);
            foreach (var x in a) { P_f64_f64(ref w, x); }
        }
        internal static global::System.Collections.Generic.IEnumerable<(double x, double z)> G_Seq_f64_f64(ref In r)
        {
            int n = r.I32(); if (n < 0) return null;
            var a = new System.Collections.Generic.List<(double x, double z)>(n);
            for (int i = 0; i < n; i++) a.Add(G_f64_f64(ref r));
            return a;
        }

        internal static void P_Str_f64_f64(ref Out w, (string what, double x, double z) v)
        {
            w.Str(v.Item1);
            w.F64(v.Item2);
            w.F64(v.Item3);
        }
        internal static (string what, double x, double z) G_Str_f64_f64(ref In r)
        {
            var x0 = r.Str();
            var x1 = r.F64();
            var x2 = r.F64();
            return (x0, x1, x2);
        }

        internal static void P_WalkMap_Solid(ref Out w, global::TreasureDigger.World.WalkMap.Solid v)
        {
            w.Bulk(v.Poly);
            w.Raw(v.C);
            w.F32(v.R);
            w.F32(v.Y0);
            w.F32(v.Y1);
            w.I32(v.Owner);
        }
        internal static global::TreasureDigger.World.WalkMap.Solid G_WalkMap_Solid(ref In r)
        {
            global::TreasureDigger.World.WalkMap.Solid v = default;
            v.Poly = r.Bulk<global::System.Numerics.Vector2>();
            v.C = r.Raw<global::System.Numerics.Vector2>();
            v.R = r.F32();
            v.Y0 = r.F32();
            v.Y1 = r.F32();
            v.Owner = r.I32();
            return v;
        }

        internal static void P_f64_f64(ref Out w, (double x, double z) v)
        {
            w.F64(v.Item1);
            w.F64(v.Item2);
        }
        internal static (double x, double z) G_f64_f64(ref In r)
        {
            var x0 = r.F64();
            var x1 = r.F64();
            return (x0, x1);
        }

        internal static void P_i32_i32(ref Out w, (int, int) v)
        {
            w.I32(v.Item1);
            w.I32(v.Item2);
        }
        internal static (int, int) G_i32_i32(ref In r)
        {
            var x0 = r.I32();
            var x1 = r.I32();
            return (x0, x1);
        }

    }
}
