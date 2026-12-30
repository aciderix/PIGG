using System;
using System.Collections.Generic;
using System.Text.Json;
using Godot;
using TerraForge.Logic;

namespace TerraForge.World
{
    /// <summary>
    /// Phase 2 of the trial plan (v130, docs/essais/phase2.md): the far trees as impostors. On the Mali-G57 the far trees
    /// cost by their vertices (at the player's v129 spot, 3,368 far maples covered 9,760 pixels but 182,000 vertices): each
    /// tree's crossed planes (16 to 54 vertices) become one quad turned toward the camera with the baked view nearest to
    /// the direction it is seen from, and a horizontal quad with the view from above (8 vertices, one layer of pixels;
    /// foliage_impostor.gdshader, atlases and Godot/vegetation/impostors.json by terraforge impostors). The far stands (layers 4
    /// and 5) keep their picture of a stand on one card turned toward the camera instead of two crossed ones.
    /// The benchmark measures the vegetation in parts (SetVegPartShown). Measured by the player against the crossed planes
    /// (v130: −5.3 ms a frame) and adopted in v131 (« Forêt de loin ok »).
    /// </summary>
    public partial class WorldManager
    {
        private static Dictionary<string, JsonElement> _impostorInfo;

        private static void LoadImpostors()
        {
            if (_impostorInfo != null) return;
            _impostorInfo = new Dictionary<string, JsonElement>();
            try
            {
                string text = Godot.FileAccess.GetFileAsString("res://addons/terraforge/game/vegetation/impostors.json");
                if (string.IsNullOrEmpty(text)) { GD.PrintErr("[impostors] res://addons/terraforge/game/vegetation/impostors.json missing"); return; }
                using var doc = JsonDocument.Parse(text);
                foreach (var p in doc.RootElement.EnumerateObject()) _impostorInfo[p.Name] = p.Value.Clone();
            }
            catch (Exception e)
            {
                GD.PrintErr($"[impostors] {e.Message}");
            }
        }

        /// <summary>The impostor standing in for a far tree's billboard (layer 2, its last LOD) or a far stand's crossed
        /// cards (layers 4, 5); null for any other mesh, or a tree without its atlas.</summary>
        private static Mesh ImpostorMesh(VegSpecies sp, string variant, string meshName, bool lastLod, Shader shader, Func<string, Texture2D> tex)
        {
            if (shader == null) return null;
            if (sp.Layer == 2 && sp.HasLods && lastLod && _impostorInfo.TryGetValue(variant, out var info))
            {
                var side = info.GetProperty("side");
                var top = info.GetProperty("top");
                var rect = top.GetProperty("rect");
                var uv = top.GetProperty("uv");
                var mesh = ImpostorQuads(F(side, 0), F(side, 1), F(side, 2), F(side, 3),
                    (F(rect, 0), F(rect, 1), F(rect, 2), F(rect, 3), top.GetProperty("y").GetSingle()), (F(uv, 0), F(uv, 1), F(uv, 2), F(uv, 3)));
                var m = ImpostorMaterial(shader, tex(info.GetProperty("texture").GetString()), sp.Name == "palm");
                m.SetShaderParameter("views", info.GetProperty("views").GetSingle());
                m.SetShaderParameter("view0", info.GetProperty("view0").GetSingle());
                var grid = info.GetProperty("grid");
                m.SetShaderParameter("grid", new Vector2(F(grid, 0), F(grid, 1)));
                m.SetShaderParameter("side_rect", new Vector4(F(side, 0), F(side, 1), F(side, 2), F(side, 3)));
                m.SetShaderParameter("has_top_view", true);
                mesh.SurfaceSetMaterial(0, m);
                return mesh;
            }
            if (sp.Layer >= 4 && (meshName == "@far_pine" || meshName == "@far_acer"))
            {
                // (the stand's picture as BuildFarCards lays it: trees standing on its bottom edge, twice as wide as tall)
                float h = meshName == "@far_pine" ? 16.7f : 12.4f, w = h * 2f;
                var mesh = ImpostorQuads(-w * 0.5f, w * 0.5f, 0f, h, null, default);
                var m = ImpostorMaterial(shader, tex(sp.LeafTexture), false);
                m.SetShaderParameter("views", 1f);
                m.SetShaderParameter("view0", 0f);
                m.SetShaderParameter("grid", Vector2.One);
                m.SetShaderParameter("side_rect", new Vector4(-w * 0.5f, w * 0.5f, 0f, h));
                m.SetShaderParameter("has_top_view", false);
                m.SetShaderParameter("back_shade", 0f);   // (one picture: its mirror would read as a pattern)
                mesh.SurfaceSetMaterial(0, m);
                return mesh;
            }
            return null;
        }

        private static float F(JsonElement a, int i) => a[i].GetSingle();

        private static readonly float ImpostorShade = float.TryParse(System.Environment.GetEnvironmentVariable("TD_IMPOSTOR_SHADE"),
            System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out float sh) ? sh : 0.9f;
        private static readonly float ImpostorShadePalm = float.TryParse(System.Environment.GetEnvironmentVariable("TD_IMPOSTOR_SHADE_PALM"),
            System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out float sp) ? sp : 0.78f;
        private static readonly float ImpostorBack = float.TryParse(System.Environment.GetEnvironmentVariable("TD_IMPOSTOR_BACK"),
            System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out float bk) ? bk : 0.7f;

        /// <summary>Lit as the crossed planes' billboards were (WorldManager.Vegetation: tint, crown, translucency).</summary>
        private static ShaderMaterial ImpostorMaterial(Shader shader, Texture2D albedo, bool palm)
        {
            var m = new ShaderMaterial { Shader = shader };
            m.SetShaderParameter("albedo_tex", albedo);
            // Palm impostors are baked from the real albedo (unlit): no extra darkening. The side views darker than the
            // crossed planes' tints: those planes, two-sided, had their normal turned down on their back faces (Godot flips
            // it), about half of them dark; the impostor faces the camera (the top view, never flipped, keeps its tint). Shades measured against v129 on three views (terraforge probe, the
            // tree pixels' mean colour within 7 %; TD_IMPOSTOR_SHADE / TD_IMPOSTOR_SHADE_PALM / TD_IMPOSTOR_BACK to try).
            m.SetShaderParameter("tint", palm ? new Color(0.92f, 0.95f, 0.85f) : new Color(0.8f, 0.82f, 0.72f));
            m.SetShaderParameter("side_shade", palm ? ImpostorShadePalm : ImpostorShade);
            m.SetShaderParameter("back_shade", ImpostorBack);
            m.SetShaderParameter("canopy_occlusion", 0.25f);
            m.SetShaderParameter("translucency", 0.07f);
            m.SetShaderParameter("plant_height", 12f);
            return m;
        }

        /// <summary>The side quad (its corners in UV; the shader turns it toward the camera, so its vertices span what it
        /// can sweep: the culling box) and, given, the horizontal top quad (x0, x1, z0, z1, height) with its part of the
        /// top view's cell (u0, v0, u1, v1).</summary>
        private static ArrayMesh ImpostorQuads(float s0, float s1, float t0, float t1,
            (float x0, float x1, float z0, float z1, float y)? top, (float u0, float v0, float u1, float v1) topUv)
        {
            float r = Math.Max(Math.Abs(s0), Math.Abs(s1));
            var v = new List<Vector3> { new(-r, t0, -r), new(r, t0, r), new(r, t1, r), new(-r, t1, -r) };
            var uv = new List<Vector2> { new(0f, 1f), new(1f, 1f), new(1f, 0f), new(0f, 0f) };
            var n = new List<Vector3> { Vector3.Back, Vector3.Back, Vector3.Back, Vector3.Back };
            var idx = new List<int> { 0, 2, 1, 0, 3, 2 };   // (clockwise seen from the camera: Godot's front face)
            if (top is { } q)
            {
                v.AddRange(new[] { new Vector3(q.x0, q.y, q.z0), new Vector3(q.x1, q.y, q.z0), new Vector3(q.x1, q.y, q.z1), new Vector3(q.x0, q.y, q.z1) });
                uv.AddRange(new[] { new Vector2(topUv.u0, topUv.v0), new Vector2(topUv.u1, topUv.v0), new Vector2(topUv.u1, topUv.v1), new Vector2(topUv.u0, topUv.v1) });
                for (int i = 0; i < 4; i++) n.Add(Vector3.Up);
                idx.AddRange(new[] { 4, 5, 6, 4, 6, 7 });   // (front face up)
            }
            var arrays = new Godot.Collections.Array();
            arrays.Resize((int)Mesh.ArrayType.Max);
            arrays[(int)Mesh.ArrayType.Vertex] = v.ToArray();
            arrays[(int)Mesh.ArrayType.Normal] = n.ToArray();
            arrays[(int)Mesh.ArrayType.TexUV] = uv.ToArray();
            arrays[(int)Mesh.ArrayType.Index] = idx.ToArray();
            var mesh = new ArrayMesh();
            mesh.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, arrays);
            mesh.SurfaceSetName(0, "impostor");
            return mesh;
        }

        // ---- The vegetation in parts (the benchmark: what each costs on the phone) ----
        private readonly bool[] _vegPartsHidden = new bool[4];

        /// <summary>0: grass and bushes (layers 0, 1, 3); 1: the near trees (layer 2's 3D levels); 2: the far trees and
        /// stands (layer 2's impostors, layers 4, 5); 3: anything else (props).</summary>
        private static int VegPart(int layer, int lod, int lods) => layer switch
        {
            0 or 1 or 3 => 0,
            2 => lod < lods - 1 ? 1 : 2,
            4 or 5 => 2,
            _ => 3,
        };

        public void SetVegPartShown(int part, bool on)
        {
            _vegPartsHidden[part] = !on;
            foreach (var p in _vegPatches.Values)
                foreach (var set in p.Sets)
                    if (set.Nodes != null)
                        for (int l = 0; l < set.Nodes.Length; l++)
                            if (set.Nodes[l] != null && VegPart(p.Layer.Index, l, set.Nodes.Length) == part) set.Nodes[l].Visible = on;
        }
    }
}
