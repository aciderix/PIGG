using System.Collections.Generic;
using Godot;

namespace TreasureDigger.World
{
    /// <summary>
    /// Procedural meshes generated at runtime (port + upgrade of the Unity WorldAssetGenerator).
    /// </summary>
    public static class MeshFactory
    {
        private const float HexRadius = 1f;
        private const float HexHeight = 0.5f;

        /// <summary>Small helper that accumulates flat-shaded triangles with a guaranteed facing.</summary>
        private sealed class Builder
        {
            public readonly List<Vector3> Verts = new();
            public readonly List<Vector3> Normals = new();
            public readonly List<Color> Colors = new();
            public readonly List<int> Indices = new();

            /// <summary>
            /// Adds a triangle facing <paramref name="outward"/>. Godot front faces are clockwise, which
            /// means the geometric cross product (b - a) x (c - a) of a front face points AWAY from the
            /// viewer; the order is swapped when needed.
            /// </summary>
            public void Tri(Vector3 a, Vector3 b, Vector3 c, Vector3 outward, float ca = 1, float cb = 1, float cc = 1)
            {
                var n = (b - a).Cross(c - a);
                if (n.Dot(outward) > 0)
                {
                    (b, c) = (c, b);
                    (cb, cc) = (cc, cb);
                    n = -n;
                }
                var normal = (-n).Normalized();
                int i = Verts.Count;
                Verts.Add(a); Verts.Add(b); Verts.Add(c);
                Normals.Add(normal); Normals.Add(normal); Normals.Add(normal);
                Colors.Add(new Color(ca, ca, ca)); Colors.Add(new Color(cb, cb, cb)); Colors.Add(new Color(cc, cc, cc));
                Indices.Add(i); Indices.Add(i + 1); Indices.Add(i + 2);
            }

            public void Quad(Vector3 a, Vector3 b, Vector3 c, Vector3 d, Vector3 outward, float ca = 1, float cb = 1, float cc = 1, float cd = 1)
            {
                Tri(a, b, c, outward, ca, cb, cc);
                Tri(a, c, d, outward, ca, cc, cd);
            }

            public ArrayMesh Build(bool withColors = true)
            {
                var arrays = new Godot.Collections.Array();
                arrays.Resize((int)Mesh.ArrayType.Max);
                arrays[(int)Mesh.ArrayType.Vertex] = Verts.ToArray();
                arrays[(int)Mesh.ArrayType.Normal] = Normals.ToArray();
                if (withColors) arrays[(int)Mesh.ArrayType.Color] = Colors.ToArray();
                arrays[(int)Mesh.ArrayType.Index] = Indices.ToArray();
                var mesh = new ArrayMesh();
                mesh.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, arrays);
                return mesh;
            }
        }

        private static Vector3 HexCorner(int i, float radius, float y)
        {
            float a = i * Mathf.Pi / 3f;
            return new Vector3(Mathf.Cos(a) * radius, y, Mathf.Sin(a) * radius);
        }

        /// <summary>
        /// Hexagonal tile: same footprint and height as the Unity "Hexagon" asset, with a bevelled top
        /// edge that catches the light, baked contact shadow (vertex color: darker at the base),
        /// and no bottom face (always buried, never visible). 30 triangles.
        /// </summary>
        public static ArrayMesh CreateHexPrism(float bevel = 0.13f, float bevelDrop = 0.07f)
        {
            var b = new Builder();
            float top = HexHeight / 2f;
            float bot = -HexHeight / 2f;
            float inner = HexRadius - bevel;
            float edge = top - bevelDrop;
            var center = new Vector3(0, top, 0);

            for (int i = 0; i < 6; i++)
            {
                int j = (i + 1) % 6;
                // Top face
                b.Tri(center, HexCorner(i, inner, top), HexCorner(j, inner, top), Vector3.Up);
                // Bevel
                var mid = HexCorner(i, 1, 0) + HexCorner(j, 1, 0);
                var outwardBevel = (mid.Normalized() + Vector3.Up).Normalized();
                b.Quad(HexCorner(i, inner, top), HexCorner(i, HexRadius, edge), HexCorner(j, HexRadius, edge), HexCorner(j, inner, top),
                    outwardBevel, 1f, 0.97f, 0.97f, 1f);
                // Side (contact shadow at the base)
                var outwardSide = mid.Normalized();
                b.Quad(HexCorner(i, HexRadius, edge), HexCorner(i, HexRadius, bot), HexCorner(j, HexRadius, bot), HexCorner(j, HexRadius, edge),
                    outwardSide, 0.92f, 0.45f, 0.45f, 0.92f);
            }
            return b.Build();
        }

        /// <summary>Top face only (distant tiles: the bevel and sides are sub-pixel there).</summary>
        public static ArrayMesh CreateHexTop()
        {
            var b = new Builder();
            float top = HexHeight / 2f;
            for (int i = 1; i < 5; i++)
                b.Tri(HexCorner(0, HexRadius, top), HexCorner(i, HexRadius, top), HexCorner(i + 1, HexRadius, top), Vector3.Up);
            return b.Build();
        }

        /// <summary>
        /// Dense square water grid centered on the origin (vertex-displaced Gerstner waves).
        /// <paramref name="cells"/> x <paramref name="cells"/> quads of <paramref name="spacing"/> meters.
        /// </summary>
        public static ArrayMesh CreateWaterGrid(int cells, float spacing)
        {
            int w = cells + 1;
            float half = cells * spacing * 0.5f;
            var verts = new Vector3[w * w];
            var normals = new Vector3[w * w];
            for (int z = 0; z < w; z++)
                for (int x = 0; x < w; x++)
                {
                    verts[z * w + x] = new Vector3(-half + x * spacing, 0, -half + z * spacing);
                    normals[z * w + x] = Vector3.Up;
                }
            var indices = new int[cells * cells * 6];
            int k = 0;
            for (int z = 0; z < cells; z++)
                for (int x = 0; x < cells; x++)
                {
                    int a = z * w + x, bIdx = a + 1, c = a + w, d = c + 1;
                    // Facing up (clockwise seen from above in Godot: +X right, +Z down on screen).
                    indices[k++] = a; indices[k++] = bIdx; indices[k++] = c;
                    indices[k++] = bIdx; indices[k++] = d; indices[k++] = c;
                }
            return BuildRaw(verts, normals, indices, new Aabb(new Vector3(-half, -2, -half), new Vector3(2 * half, 4, 2 * half)));
        }

        /// <summary>
        /// Flat water ring from a square hole (matching the water grid border) out to a large radius.
        /// </summary>
        public static ArrayMesh CreateWaterRing(float innerHalf, float outerRadius, int segments = 128, int rings = 16)
        {
            var verts = new List<Vector3>();
            var indices = new List<int>();
            for (int r = 0; r <= rings; r++)
            {
                float t = (float)r / rings;
                float blend = t * t; // more rings close to the hole
                for (int s = 0; s < segments; s++)
                {
                    float a = Mathf.Tau * s / segments;
                    var dir = new Vector2(Mathf.Cos(a), Mathf.Sin(a));
                    float squareDist = innerHalf / Mathf.Max(Mathf.Abs(dir.X), Mathf.Abs(dir.Y));
                    float dist = Mathf.Lerp(squareDist, outerRadius, blend);
                    verts.Add(new Vector3(dir.X * dist, 0, dir.Y * dist));
                }
            }
            for (int r = 0; r < rings; r++)
                for (int s = 0; s < segments; s++)
                {
                    int s1 = (s + 1) % segments;
                    int i0 = r * segments + s, i1 = r * segments + s1;
                    int o0 = (r + 1) * segments + s, o1 = (r + 1) * segments + s1;
                    // Angle increases from +X toward +Z: clockwise seen from above in Godot.
                    indices.Add(i0); indices.Add(o0); indices.Add(o1);
                    indices.Add(i0); indices.Add(o1); indices.Add(i1);
                }
            var normals = new Vector3[verts.Count];
            System.Array.Fill(normals, Vector3.Up);
            return BuildRaw(verts.ToArray(), normals, indices.ToArray(),
                new Aabb(new Vector3(-outerRadius, -2, -outerRadius), new Vector3(2 * outerRadius, 4, 2 * outerRadius)));
        }

        /// <summary>Large flat disc (port of the Unity "Disc" asset), radius 1, normal up.</summary>
        public static ArrayMesh CreateDisc(int segments = 64, int rings = 8)
        {
            var verts = new List<Vector3> { Vector3.Zero };
            var indices = new List<int>();
            for (int r = 1; r <= rings; r++)
            {
                float radius = (float)(r * r) / (rings * rings);
                for (int i = 0; i < segments; i++)
                {
                    float a = Mathf.Tau * i / segments;
                    verts.Add(new Vector3(Mathf.Cos(a) * radius, 0, Mathf.Sin(a) * radius));
                }
            }
            for (int i = 0; i < segments; i++)
            {
                indices.Add(0); indices.Add(1 + i); indices.Add(1 + (i + 1) % segments);
            }
            for (int r = 1; r < rings; r++)
            {
                int inner = 1 + (r - 1) * segments, outer = 1 + r * segments;
                for (int i = 0; i < segments; i++)
                {
                    int i0 = inner + i, i1 = inner + (i + 1) % segments;
                    int o0 = outer + i, o1 = outer + (i + 1) % segments;
                    indices.Add(i0); indices.Add(o0); indices.Add(o1);
                    indices.Add(i0); indices.Add(o1); indices.Add(i1);
                }
            }
            var normals = new Vector3[verts.Count];
            System.Array.Fill(normals, Vector3.Up);
            return BuildRaw(verts.ToArray(), normals, indices.ToArray(), null);
        }

        private static ArrayMesh BuildRaw(Vector3[] verts, Vector3[] normals, int[] indices, Aabb? customAabb)
        {
            var arrays = new Godot.Collections.Array();
            arrays.Resize((int)Mesh.ArrayType.Max);
            arrays[(int)Mesh.ArrayType.Vertex] = verts;
            arrays[(int)Mesh.ArrayType.Normal] = normals;
            arrays[(int)Mesh.ArrayType.Index] = indices;
            var mesh = new ArrayMesh();
            mesh.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, arrays);
            if (customAabb.HasValue) mesh.CustomAabb = customAabb.Value;
            return mesh;
        }
    }
}
