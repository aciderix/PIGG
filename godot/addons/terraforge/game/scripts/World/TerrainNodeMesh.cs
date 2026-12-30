using System;
using Godot;
using TreasureDigger.Logic;

namespace TreasureDigger.World
{
    /// <summary>Raw mesh arrays (thread-safe to build: Godot.Vector3 is a plain struct).</summary>
    public sealed class MeshArrays
    {
        public Vector3[] Vertices;
        public Vector3[] Normals;
        public float[] Tangents;  // 4 floats per vertex (the town kit's normal maps)
        public Color[] Colors;
        public Vector2[] Uv;
        public Vector2[] Uv2;
        public float[] Custom0;   // 4 floats per vertex (terrain: geomorph height delta, coarse normal x, z, sea cliff top)
        public byte[] Custom1;    // 4 bytes per vertex (terrain: settlement ground: paved, way, field, bare)
        public float[] Custom2;   // 4 floats per vertex (the town kit's panes: the room's back window and furniture, v120)
        public int[] Indices;
        /// <summary>Kept in 16 bits in video memory (Godot's compressed attributes: the place within the surface's bounds, 1 mm
        /// over a square of 64 m, the normal and the tangent in one, the UVs within their range): two thirds of the size, less
        /// to read for every vertex drawn. Not for a surface whose UVs run in metres from a place's middle (the town kit's
        /// walls and roofs: 5 cm of slip at the far end of a port).</summary>
        public bool Compressed;
        public MeshArrays Second;  // a second surface (the town kit's window panes), its own material
        public MeshArrays Third;   // a third (the mega pack's leaves, KitMesher), its own material
        /// <summary>The mesh, when the Rust engine has made it itself, on its own thread (Native): the arrays above are then empty, only
        /// what they held is told below.</summary>
        public ArrayMesh Made;
        public int MadeVertices, MadeIndices, MadeSecond, MadeThird;
        public long MadeBytes;

        /// <summary>The first surface's vertices and indices.</summary>
        public int VertexCount => Made != null ? MadeVertices : Vertices?.Length ?? 0;
        public int IndexCount => Made != null ? MadeIndices : Indices?.Length ?? 0;
        /// <summary>The third surface's indices.</summary>
        public int ThirdCount => Made != null ? MadeThird : Third?.Indices?.Length ?? 0;

        /// <summary>What it takes in video memory, its other surfaces with it (as Godot packs a surface: the place 12 bytes, the
        /// normal and the tangent 4 each, the colour 4, the UVs 8 each, 4 floats 16; 16 bits an index up to 65536 vertices).</summary>
        public long Bytes => Made != null ? MadeBytes : Weigh();
        internal long Weigh()
        {
            long n = Vertices?.Length ?? 0;
            long v = (Compressed ? 12 + (Uv != null ? 4 : 0) + (Uv2 != null ? 4 : 0) : (Normals != null ? 16 : 12) + (Tangents != null ? 4 : 0) + (Uv != null ? 8 : 0) + (Uv2 != null ? 8 : 0)) + (Colors != null ? 4 : 0) + (Custom0 != null ? 16 : 0) + (Custom1 != null ? 4 : 0) + (Custom2 != null ? 16 : 0);
            return n * v + (Indices?.Length ?? 0) * (n > 65536 ? 4L : 2L) + (Second?.Weigh() ?? 0) + (Third?.Weigh() ?? 0);
        }

        /// <summary>The mesh; with materials, set on its surfaces (the first on this one, the second on
        /// <see cref="Second"/>'s).</summary>
        public ArrayMesh ToArrayMesh(Material first = null, Material second = null, Material third = null)
        {
            if (Made != null)
            {
                int k = 0;
                if (MadeVertices > 0 || MadeThird == 0) Dress(first);
                if (MadeSecond > 0) Dress(second);
                if (MadeThird > 0) Dress(third);
                return Made;
                void Dress(Material m) { if (m != null) Made.SurfaceSetMaterial(k, m); k++; }
            }
            var mesh = new ArrayMesh();
            // (a square of plants alone has nothing but its third surface: the leaves)
            if (Vertices.Length > 0 || Third == null)
            {
                mesh.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, Arrays(out var flags), null, null, flags);
                if (first != null) mesh.SurfaceSetMaterial(0, first);
            }
            if (Second != null && Second.Indices != null && Second.Indices.Length > 0)
            {
                mesh.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, Second.Arrays(out var f2), null, null, f2);
                if (second != null) mesh.SurfaceSetMaterial(mesh.GetSurfaceCount() - 1, second);
            }
            if (Third != null && Third.Indices != null && Third.Indices.Length > 0)
            {
                mesh.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, Third.Arrays(out var f3), null, null, f3);
                if (third != null) mesh.SurfaceSetMaterial(mesh.GetSurfaceCount() - 1, third);
            }
            return mesh;
        }

        internal static float[] Across(Vector3[] n)
        {
            var t = new float[n.Length * 4];
            for (int i = 0; i < n.Length; i++)
            {
                var a = (MathF.Abs(n[i].Y) < 0.95f ? Vector3.Up : Vector3.Right).Cross(n[i]).Normalized();
                t[i * 4] = a.X; t[i * 4 + 1] = a.Y; t[i * 4 + 2] = a.Z; t[i * 4 + 3] = 1f;
            }
            return t;
        }

        private Godot.Collections.Array Arrays(out Mesh.ArrayFormat flags)
        {
            var arrays = new Godot.Collections.Array();
            arrays.Resize((int)Mesh.ArrayType.Max);
            arrays[(int)Mesh.ArrayType.Vertex] = Vertices;
            if (Normals != null) arrays[(int)Mesh.ArrayType.Normal] = Normals;   // (shadow casters have but their triangles)
            if (Tangents != null) arrays[(int)Mesh.ArrayType.Tangent] = Tangents;
            if (Colors != null) arrays[(int)Mesh.ArrayType.Color] = Colors;
            if (Uv != null) arrays[(int)Mesh.ArrayType.TexUV] = Uv;
            if (Uv2 != null) arrays[(int)Mesh.ArrayType.TexUV2] = Uv2;
            if (Indices != null) arrays[(int)Mesh.ArrayType.Index] = Indices;
            flags = 0;
            if (Compressed)
            {
                // (it asks for tangents: across the normals, where the surface has none of its own)
                arrays[(int)Mesh.ArrayType.Tangent] = Tangents ?? Across(Normals);
                flags = Mesh.ArrayFormat.FlagCompressAttributes;
            }
            if (Custom0 != null)
            {
                arrays[(int)Mesh.ArrayType.Custom0] = Custom0;
                flags |= (Mesh.ArrayFormat)((long)Mesh.ArrayCustomFormat.RgbaFloat << (int)Mesh.ArrayFormat.FormatCustom0Shift);
            }
            if (Custom1 != null)
            {
                arrays[(int)Mesh.ArrayType.Custom1] = Custom1;
                flags |= (Mesh.ArrayFormat)((long)Mesh.ArrayCustomFormat.Rgba8Unorm << (int)Mesh.ArrayFormat.FormatCustom1Shift);
            }
            if (Custom2 != null)
            {
                arrays[(int)Mesh.ArrayType.Custom2] = Custom2;
                flags |= (Mesh.ArrayFormat)((long)Mesh.ArrayCustomFormat.RgbaFloat << (int)Mesh.ArrayFormat.FormatCustom2Shift);
            }
            return arrays;
        }
    }

    public static partial class TerrainNodeMesh
    {
        /// <summary>
        /// A node's relief as an occluder: every other vertex of its grid (the parent's, the shape it morphs to), each at
        /// the lowest of the vertices round it (two cells each way) less half a metre: under the surface drawn whatever its
        /// level of detail (fine, morphing, or the parent's: the parent's vertices are among the fine ones), so that it
        /// never hides what shows over a crest. Triangles a node: 512; a node over 256 m every fourth vertex (128: v132, the
        /// far ones, coarser, cost the phone's processor less).
        /// </summary>
        public static (Vector3[] vertices, int[] indices) Occluder(MeshArrays a, int n, int step)
        {
            int w = n + 1, m = n / step + 1;
            if (a?.Vertices == null || a.Vertices.Length < w * w) return (null, null);
            var v = new Vector3[m * m];
            for (int j = 0; j < m; j++)
                for (int i = 0; i < m; i++)
                {
                    int cx = i * step, cy = j * step;
                    float lo = float.MaxValue;
                    for (int y = Math.Max(0, cy - step); y <= Math.Min(n, cy + step); y++)
                        for (int x = Math.Max(0, cx - step); x <= Math.Min(n, cx + step); x++)
                            lo = Math.Min(lo, a.Vertices[y * w + x].Y);
                    var p = a.Vertices[cy * w + cx];
                    v[j * m + i] = new Vector3(p.X, lo - 0.5f, p.Z);
                }
            var idx = new int[(m - 1) * (m - 1) * 6];
            int k = 0;
            for (int j = 0; j < m - 1; j++)
                for (int i = 0; i < m - 1; i++)
                {
                    int q = j * m + i;
                    idx[k++] = q; idx[k++] = q + m; idx[k++] = q + 1;
                    idx[k++] = q + 1; idx[k++] = q + m; idx[k++] = q + m + 1;
                }
            return (v, idx);
        }

        /// <summary>A tiny patch with every attribute a terrain node mesh has (shader warm-up).</summary>
        public static MeshArrays WarmupPatch()
        {
            var v = new[] { new Vector3(-0.3f, 0, -0.3f), new Vector3(0.3f, 0, -0.3f), new Vector3(-0.3f, 0, 0.3f), new Vector3(0.3f, 0, 0.3f) };
            return new MeshArrays
            {
                Vertices = v,
                Normals = new[] { Vector3.Up, Vector3.Up, Vector3.Up, Vector3.Up },
                Colors = new[] { Colors.White, Colors.White, Colors.White, Colors.White },
                Uv = new Vector2[4], Uv2 = new Vector2[4],
                Custom0 = new float[16], Custom1 = new byte[16],
                Indices = new[] { 0, 2, 1, 1, 2, 3 },
            };
        }
    }

    /// <summary>
    /// Builds the mesh of one quadtree terrain node (worker thread). Vertices are relative to the node
    /// center, Unity -> Godot conversion (x, y, z) -> (x, y, -z) keeps the index order front-facing.
    /// Vertex attributes: COLOR.r = horizon occlusion, COLOR.g = glacier, COLOR.b = river bed / banks, COLOR.a = gravel / sand bars, UV = (step height, beach scale),
    /// UV2 = (vegetation height, sandbank) of the dominant island, CUSTOM0 = the parent node's surface at the
    /// vertex (height delta, normal x, z) for geomorphing. Skirts hide LOD cracks.
    /// </summary>
    public static partial class TerrainNodeMesh
    {
        public static MeshArrays Build(TerrainNodeData d)
        {
            int n = d.N;
            int w = n + 1;
            float spacing = (float)d.Spacing;
            float inv2d = 1f / (2f * spacing);
            float half = (float)(d.Size / 2);
            int gridVerts = w * w;
            int total = gridVerts + 4 * w * 2;
            float skirt = Math.Max(4f, spacing * 1.5f);

            var verts = new Vector3[total];
            var normals = new Vector3[total];
            var colors = new Color[total];
            var uv = new Vector2[total];
            var uv2 = new Vector2[total];
            // Settlement ground (CUSTOM1), always present (zeros away from the settlements): every node the same
            // vertex format, a single pipeline for the terrain shader.
            var place = new byte[total * 4];

            // Horizon occlusion: steps limited to ~64 m so the darkening stays local at every LOD.
            int[] steps = { 1, 2, 4, 8 };
            int[] dirX = { 1, 1, 0, -1, -1, -1, 0, 1 };
            int[] dirY = { 0, 1, 1, 1, 0, -1, -1, -1 };

            float snow = HydrologySystem.SnowLine(d.CenterX, d.CenterZ);
            for (int y = 0; y <= n; y++)
            {
                float pz = -half + y * spacing;
                for (int x = 0; x <= n; x++)
                {
                    float px = -half + x * spacing;
                    float h = d.HeightAt(x, y);
                    int v = y * w + x;
                    verts[v] = new Vector3(px, h, -pz);
                    // Central differences, but at a crease (the floor of a V-shaped gully, the crest of a rib) the steeper
                    // side's slope: the two sides cancelled out and a vertex at the bottom of a gully down a cliff read as
                    // flat ground, painted as beach sand by the sea and grass above, a cone at each gully's foot (v70).
                    float H0 = h;
                    float fx = d.HeightAt(x + 1, y) - H0, bx = H0 - d.HeightAt(x - 1, y);
                    float fz = d.HeightAt(x, y + 1) - H0, bz = H0 - d.HeightAt(x, y - 1);
                    float dhdx = (fx * bx < 0f ? (Math.Abs(fx) > Math.Abs(bx) ? fx : bx) : (fx + bx) * 0.5f) / spacing;
                    float dhdz = (fz * bz < 0f ? (Math.Abs(fz) > Math.Abs(bz) ? fz : bz) : (fz + bz) * 0.5f) / spacing;
                    normals[v] = new Vector3(-dhdx, 1f, dhdz).Normalized();

                    float visibility = 0f;
                    int used = 0;
                    for (int k = 0; k < 8; k++)
                    {
                        float maxSin = 0f;
                        float diag = (dirX[k] != 0 && dirY[k] != 0) ? 1.41421f : 1f;
                        foreach (int s in steps)
                        {
                            float dist = s * spacing * diag;
                            if (dist > 64f) break;
                            float dh = d.HeightAt(x + dirX[k] * s, y + dirY[k] * s) - h;
                            if (dh <= 0f) continue;
                            float sin = dh / MathF.Sqrt(dh * dh + dist * dist);
                            if (sin > maxSin) maxSin = sin;
                        }
                        visibility += 1f - maxSin;
                        used++;
                    }
                    float occ = used > 0 ? Math.Clamp(MathF.Pow(visibility / used, 2f) * 1.1f, 0.4f, 1f) : 1f;
                    colors[v] = new Color(occ, d.IceAt(x, y), d.WetAt(x, y), d.BarAt(x, y));
                    if (place != null) for (int k = 0; k < 4; k++) place[v * 4 + k] = d.PlaceAt(x, y, k);
                    var surf = d.SurfaceAt(x, y);
                    uv[v] = new Vector2(surf.stepHeight, surf.beachScale);
                    // UV2.y: -1 = sandbank, else climate snowline / 10000 (tree line for the far forests).
                    uv2[v] = new Vector2(surf.vegetationHeight, surf.sandbank ? -1f : snow * 1e-4f);
                }
            }

            // Geomorphing target: the parent node's surface at each vertex. Its grid is our even vertices and it
            // splits its quads along the same diagonal (b-c below), so this is exactly what it would draw.
            var custom = new float[total * 4];
            float inv4d = 1f / (4f * spacing);
            Vector3 CoarseN(int x, int y)   // x, y even: the parent's central differences (2 of its cells = 4 of ours)
            {
                float cdx = (d.HeightAt(x + 2, y) - d.HeightAt(x - 2, y)) * inv4d;
                float cdz = (d.HeightAt(x, y + 2) - d.HeightAt(x, y - 2)) * inv4d;
                return new Vector3(-cdx, 1f, cdz).Normalized();
            }
            for (int y = 0; y <= n; y++)
                for (int x = 0; x <= n; x++)
                {
                    bool ox = (x & 1) != 0, oy = (y & 1) != 0;
                    float hc; Vector3 nc;
                    if (!ox && !oy) { hc = d.HeightAt(x, y); nc = CoarseN(x, y); }
                    else if (ox && !oy) { hc = 0.5f * (d.HeightAt(x - 1, y) + d.HeightAt(x + 1, y)); nc = (CoarseN(x - 1, y) + CoarseN(x + 1, y)).Normalized(); }
                    else if (!ox) { hc = 0.5f * (d.HeightAt(x, y - 1) + d.HeightAt(x, y + 1)); nc = (CoarseN(x, y - 1) + CoarseN(x, y + 1)).Normalized(); }
                    else { hc = 0.5f * (d.HeightAt(x + 1, y - 1) + d.HeightAt(x - 1, y + 1)); nc = (CoarseN(x + 1, y - 1) + CoarseN(x - 1, y + 1)).Normalized(); }
                    int v = y * w + x;
                    custom[v * 4] = hc - d.HeightAt(x, y);
                    custom[v * 4 + 1] = nc.X;
                    custom[v * 4 + 2] = nc.Z;
                    custom[v * 4 + 3] = d.TopAt(x, y);   // rock walls (sea cliffs, gorges): the shader cuts them by height
                }

            var indices = new int[n * n * 6 + 4 * n * 6];
            int ki = 0;
            for (int j = 0; j < n; j++)
                for (int i = 0; i < n; i++)
                {
                    int a = j * w + i, b = a + 1, c = a + w, dd = c + 1;
                    indices[ki++] = a; indices[ki++] = c; indices[ki++] = b;
                    indices[ki++] = b; indices[ki++] = c; indices[ki++] = dd;
                }

            // Skirts (double sided via both windings would double the cost; one side facing outward
            // is enough since they only fill cracks seen from above/outside).
            int sv = gridVerts;
            for (int edge = 0; edge < 4; edge++)
            {
                int start = sv;
                // The skirt faces straight out, a vertical face: copying the top's normal, a skirt hanging below a gentle
                // edge (a clifftop, a gully's floor) was painted as grass, then beach sand toward the sea, and where it
                // showed in front of a gully: little cones of grass and sand at the foot of the coves' walls (v70).
                var outward = edge switch { 0 => new Vector3(0, 0, 1), 1 => new Vector3(0, 0, -1), 2 => new Vector3(-1, 0, 0), _ => new Vector3(1, 0, 0) };
                for (int t = 0; t <= n; t++)
                {
                    int src = edge switch { 0 => t, 1 => n * w + t, 2 => t * w, _ => t * w + n };
                    verts[sv] = verts[src];
                    // Deeper where the ground drops steeply round the vertex: on a wall 100 m high the neighbouring LOD
                    // can sit tens of metres off, and a skirt of 4 to 24 m left a hole seen from afar (v69).
                    float sk = skirt, y0 = verts[src].Y;
                    int si0 = src % w, sj0 = src / w;
                    for (int dj = -1; dj <= 1; dj++)
                        for (int di = -1; di <= 1; di++)
                        {
                            int ii = si0 + di, jj = sj0 + dj;
                            if (ii < 0 || jj < 0 || ii > n || jj > n) continue;
                            sk = Math.Max(sk, Math.Abs(verts[jj * w + ii].Y - y0) * 1.2f + 2f);
                        }
                    verts[sv + w] = verts[src] + new Vector3(0, -sk, 0);
                    normals[sv] = normals[sv + w] = outward;
                    colors[sv] = colors[sv + w] = colors[src];
                    uv[sv] = uv[sv + w] = uv[src];
                    uv2[sv] = uv2[sv + w] = uv2[src];
                    for (int c = 0; c < 4; c++) custom[sv * 4 + c] = custom[(sv + w) * 4 + c] = custom[src * 4 + c];
                    for (int c = 0; c < 4; c++) place[sv * 4 + c] = place[(sv + w) * 4 + c] = place[src * 4 + c];
                    // (the parent surface's normal, toward which far vertices morph: the same vertical face)
                    custom[sv * 4 + 1] = custom[(sv + w) * 4 + 1] = outward.X;
                    custom[sv * 4 + 2] = custom[(sv + w) * 4 + 2] = outward.Z;
                    sv++;
                }
                for (int t = 0; t < n; t++)
                {
                    int top0 = start + t, top1 = start + t + 1;
                    int bot0 = start + w + t, bot1 = start + w + t + 1;
                    // edges 0 (z min, Godot +z side) and 3 (x max) vs 1 and 2 face opposite ways
                    bool flip = edge == 1 || edge == 2;
                    if (!flip)
                    {
                        indices[ki++] = top0; indices[ki++] = top1; indices[ki++] = bot0;
                        indices[ki++] = top1; indices[ki++] = bot1; indices[ki++] = bot0;
                    }
                    else
                    {
                        indices[ki++] = top0; indices[ki++] = bot0; indices[ki++] = top1;
                        indices[ki++] = top1; indices[ki++] = bot0; indices[ki++] = bot1;
                    }
                }
                sv += w;
            }
            return new MeshArrays { Vertices = verts, Normals = normals, Colors = colors, Uv = uv, Uv2 = uv2, Custom0 = custom, Custom1 = place, Indices = indices };
        }
    }
}
