using System;
using System.Collections.Generic;
using Godot;
using TerraForge.Logic;

namespace TerraForge.World
{
    /// <summary>
    /// Adaptive terrain: a quadtree of square nodes, each a (N+1)^2 height grid. Nodes close to the camera
    /// are subdivided down to <see cref="LeafSize"/> (2 m vertex spacing), distant ones stay coarse
    /// (hundreds of meters), which is what makes 40 km islands drawable on a phone.
    /// Coarse nodes are generated first and stay visible until all their children are ready, so there are
    /// never holes; merging back is instant (parents keep their mesh). Sea-only nodes produce no mesh.
    /// Node positions are relative to the floating origin.
    /// </summary>
    public sealed class TerrainQuadtree
    {
        private static readonly bool SteepBoost = TerraForge.Logic.GenExperiments.Flags.Contains("steepboost");
        public sealed class QNode
        {
            public int Level;
            public long Ix, Iz;
            public double Cx, Cz, Size;
            public QNode[] Children;
            public TerrainNodeData Data;
            public MeshArrays Arrays;
            public Vector3[] OccVertices; public int[] OccIndices;   // its relief as an occluder (TerrainNodeMesh.Occluder), until its mesh is made
            public ArrayMesh Mesh;
            public MeshInstance3D Instance;
            public bool Requested;
            public bool SwapPending;
            public bool Generated;
            public bool Refreshing;          // regenerating in place (old mesh stays until the new one is ready)
            public int Generation;
            public int BakeSlot = -1;        // layer of the baked colour map (TerrainBaker), -1 = live shading
            public float MorphEnd = float.PositiveInfinity;   // distance at which the parent takes over (geomorph)
            public float MorphSet = -1f;
            public bool BakeQueued;
            public ArrayOccluder3D Occ;          // its relief as an occluder, under its surface (OccluderOf)
            public OccluderInstance3D OccInst;   // (a child of its instance: shown and hidden with it)
            public bool Ready => Generated && (Data.IsEmpty || Mesh != null);
        }

        /// <summary>Phase 2 (v131): the relief hides what is behind it for the engine's occlusion culling (WorldManager.
        /// Occluders): each shown node's surface as an occluder. TD_OCCLUSION_RELIEF=0: none.</summary>
        public static bool ReliefOccluders = System.Environment.GetEnvironmentVariable("TD_OCCLUSION_RELIEF") != "0";
        private bool _reliefShown = true;

        /// <summary>A node's occluder in place, but none over a dig hole (what lies in the hole would be hidden).</summary>
        private void PlaceOccluder(QNode n)
        {
            bool want = ReliefOccluders && n.Occ != null && n.Instance != null && !(HasHole != null && HasHole(n));
            if (!want)
            {
                if (n.OccInst != null && GodotObject.IsInstanceValid(n.OccInst)) n.OccInst.QueueFree();
                n.OccInst = null;
                return;
            }
            if (n.OccInst == null || !GodotObject.IsInstanceValid(n.OccInst))
            {
                n.OccInst = new OccluderInstance3D { Occluder = n.Occ, Visible = _reliefShown };
                n.Instance.AddChild(n.OccInst);
            }
            else if (n.OccInst.Occluder != n.Occ) n.OccInst.Occluder = n.Occ;
        }

        /// <summary>The benchmark's « Sans masquage par le relief »: every node's occluder hidden a moment.</summary>
        public void SetReliefOccluders(bool on)
        {
            _reliefShown = on;
            foreach (var root in _roots.Values) SetReliefShown(root, on);
        }

        private static void SetReliefShown(QNode n, bool on)
        {
            if (n.OccInst != null && GodotObject.IsInstanceValid(n.OccInst)) n.OccInst.Visible = on;
            if (n.Children != null) foreach (var c in n.Children) SetReliefShown(c, on);
        }

        /// <summary>The shown nodes with their relief occluder (perf log, probes).</summary>
        public int ReliefOccluderNodes { get { int c = 0; foreach (var r in _roots.Values) c += CountOccluders(r); return c; } }

        private static int CountOccluders(QNode n)
        {
            int c = n.OccInst != null && GodotObject.IsInstanceValid(n.OccInst) && n.Instance != null && n.Instance.Visible ? 1 : 0;
            if (n.Children != null) foreach (var ch in n.Children) c += CountOccluders(ch);
            return c;
        }

        public double LeafSize;
        public double RootSize;
        public int MaxLevel;
        public int GridN = 32;
        public float SplitFactor = 1.6f;
        public double VisibleDistance = 30000;

        public int NodesShown { get; private set; }
        public TerrainBaker Baker;
        /// <summary>The live material's variant with the cut (discard) where the ground is dug, and which nodes need it
        /// (v129: elsewhere the cut is left out of the shader, so that the phone's GPU rejects hidden ground early and the
        /// shadow map does not run the ground's whole shader).</summary>
        public Material HolesMaterial;
        public Func<QNode, bool> HasHole;
        public int MissingNear { get; private set; }

        private readonly Node3D _container;
        private readonly Material _material;
        private readonly Dictionary<(long, long), QNode> _roots = new();
        private readonly Action<QNode> _request;
        private int _meshBudget;
        private double _camX, _camY, _camZ;
        private double _nearRadius;
        private double _originX, _originZ;
        private int _generation;

        public TerrainQuadtree(Node3D container, Material material, double leafSize, double rootSize, Action<QNode> request)
        {
            _container = container;
            _material = material;
            LeafSize = leafSize;
            RootSize = rootSize;
            MaxLevel = (int)Math.Round(Math.Log2(rootSize / leafSize));
            _request = request;
        }

        /// <summary>Queues every displayed node for a colour-map bake (after the baker was re-enabled).</summary>
        public void RequestBakes()
        {
            if (Baker == null) return;
            foreach (var r in _roots.Values) RequestBakes(r);
        }

        private void RequestBakes(QNode n)
        {
            if (n.Instance != null && n.Instance.Visible) Baker.Request(n);
            if (n.Children != null) foreach (var c in n.Children) RequestBakes(c);
        }

        public void Clear()
        {
            _generation++;
            foreach (var r in _roots.Values) FreeSubtree(r);
            _roots.Clear();
        }

        /// <summary>Called on the main thread when a node's generation finished.</summary>
        public void OnGenerated(QNode node, TerrainNodeData data, MeshArrays arrays, Vector3[] occVertices, int[] occIndices, int generation)
        {
            if (generation != _generation || node.Generation != _generation) return;
            if (node.Refreshing)
            {
                node.Refreshing = false;
                node.Requested = false;
                if (data.IsEmpty) return;   // keep the previous mesh
                node.Data = data;
                node.Arrays = arrays; node.OccVertices = occVertices; node.OccIndices = occIndices;
                node.SwapPending = true;
                return;
            }
            node.Data = data;
            node.Arrays = arrays; node.OccVertices = occVertices; node.OccIndices = occIndices;
            node.Generated = true;
            node.Requested = false;
        }

        /// <summary>
        /// Regenerates, in place, the nodes of an area that were built before some island data (rivers,
        /// erosion) was available. Their current mesh stays visible until the new one replaces it.
        /// </summary>
        public int RefreshArea(double minX, double minZ, double maxX, double maxZ, bool all = false)
        {
            int count = 0;
            foreach (var r in _roots.Values) count += Refresh(r, minX, minZ, maxX, maxZ, all);
            return count;
        }

        /// <summary>True while a displayed node of the area was built without its island data.</summary>
        public bool HasStaleIn(double minX, double minZ, double maxX, double maxZ, long islandKey)
        {
            foreach (var r in _roots.Values) if (Stale(r, minX, minZ, maxX, maxZ, islandKey)) return true;
            return false;
        }

        private static bool Stale(QNode n, double minX, double minZ, double maxX, double maxZ, long key)
        {
            double h = n.Size / 2;
            if (n.Cx + h < minX || n.Cx - h > maxX || n.Cz + h < minZ || n.Cz - h > maxZ) return false;
            if (n.Instance != null && n.Instance.Visible && n.Data?.MissingKeys != null && Array.IndexOf(n.Data.MissingKeys, key) >= 0) return true;
            if (n.Children != null) foreach (var c in n.Children) if (Stale(c, minX, minZ, maxX, maxZ, key)) return true;
            return false;
        }

        /// <summary>
        /// Rebuilds the displayed nodes of an area built without this island's data, whatever else they still wait for
        /// (v127): RefreshArea leaves a node alone while any island under it is pending, and a coarse node reaching over a
        /// neighbouring island whose waters were not worked out yet kept this island's water hidden
        /// (WorldManager.UpdateHydroVisibility). Built again, it waits only for the other island.
        /// </summary>
        public int RefreshStale(double minX, double minZ, double maxX, double maxZ, long islandKey)
        {
            int count = 0;
            void Walk(QNode n)
            {
                double h = n.Size / 2;
                if (n.Cx + h < minX || n.Cx - h > maxX || n.Cz + h < minZ || n.Cz - h > maxZ) return;
                if (n.Generated && !n.Requested && n.Instance != null && n.Instance.Visible && n.Data?.MissingKeys != null
                    && Array.IndexOf(n.Data.MissingKeys, islandKey) >= 0)
                {
                    n.Refreshing = true;
                    n.Requested = true;
                    _request(n);
                    count++;
                }
                if (n.Children != null) foreach (var c in n.Children) Walk(c);
            }
            foreach (var r in _roots.Values) Walk(r);
            return count;
        }

        /// <summary>(<paramref name="all"/>: every built node of the area, as when a settlement's ground arrives: the
        /// nodes built before it were left as grass, v82.)</summary>
        private int Refresh(QNode n, double minX, double minZ, double maxX, double maxZ, bool all)
        {
            double h = n.Size / 2;
            if (n.Cx + h < minX || n.Cx - h > maxX || n.Cz + h < minZ || n.Cz - h > maxZ) return 0;
            int count = 0;
            if (n.Generated && !n.Requested && n.Data != null && (all || n.Data.MissingHydro)
                && !HydrologySystem.AnyPendingInRect(n.Cx - h, n.Cz - h, n.Cx + h, n.Cz + h))
            {
                n.Refreshing = true;
                n.Requested = true;
                _request(n);
                count++;
            }
            if (n.Children != null) foreach (var c in n.Children) count += Refresh(c, minX, minZ, maxX, maxZ, all);
            return count;
        }

        /// <summary>Every node (built or not) overlapping the area.</summary>
        public void ForEachIn(double minX, double minZ, double maxX, double maxZ, Action<QNode> f)
        {
            void Walk(QNode n)
            {
                double h = n.Size / 2;
                if (n.Cx + h < minX || n.Cx - h > maxX || n.Cz + h < minZ || n.Cz - h > maxZ) return;
                f(n);
                if (n.Children != null) foreach (var c in n.Children) Walk(c);
            }
            foreach (var r in _roots.Values) Walk(r);
        }

        public bool IsCurrent(QNode node) => node.Generation == _generation;

        public void SetOrigin(double originX, double originZ)
        {
            _originX = originX;
            _originZ = originZ;
            foreach (var r in _roots.Values) Reposition(r);
        }

        private void Reposition(QNode n)
        {
            if (n.Instance != null) n.Instance.Position = LocalPosition(n);
            if (n.Children != null) foreach (var c in n.Children) Reposition(c);
        }

        private Material LiveMaterial(QNode n) => HolesMaterial != null && HasHole != null && HasHole(n) ? HolesMaterial : _material;

        /// <summary>A hole was dug or filled round (x, z): the nodes over it switch to the variant with the cut (or back).</summary>
        public void RefreshHoles(double x, double z, double r)
        {
            foreach (var root in _roots.Values) RefreshHoles(root, x, z, r);
        }

        private void RefreshHoles(QNode n, double x, double z, double r)
        {
            double h = n.Size * 0.5;
            if (x + r < n.Cx - h || x - r > n.Cx + h || z + r < n.Cz - h || z - r > n.Cz + h) return;
            if (n.Instance != null && GodotObject.IsInstanceValid(n.Instance))
            {
                var want = Baker != null && Baker.Enabled ? Baker.MaterialFor(n) : LiveMaterial(n);
                if (n.Instance.MaterialOverride != want) n.Instance.MaterialOverride = want;
                PlaceOccluder(n);
            }
            if (n.Children != null) foreach (var c in n.Children) RefreshHoles(c, x, z, r);
        }

        private Vector3 LocalPosition(QNode n) => new((float)(n.Cx - _originX), 0f, (float)(-(n.Cz - _originZ)));

        /// <summary>Per-frame update. Camera in world Unity coordinates.</summary>
        public void Update(double camX, double camY, double camZ, int meshBudget, double nearRadius)
        {
            _camX = camX; _camY = camY; _camZ = camZ;
            _meshBudget = meshBudget;
            _nearRadius = nearRadius;
            NodesShown = 0;
            MissingNear = 0;

            long r = (long)Math.Ceiling(VisibleDistance / RootSize) + 1;
            long cix = (long)Math.Floor(camX / RootSize), ciz = (long)Math.Floor(camZ / RootSize);
            var needed = new HashSet<(long, long)>();
            for (long ix = cix - r; ix <= cix + r; ix++)
            {
                for (long iz = ciz - r; iz <= ciz + r; iz++)
                {
                    double cx = (ix + 0.5) * RootSize, cz = (iz + 0.5) * RootSize;
                    if (RectDistance(cx, cz, RootSize) > VisibleDistance) continue;
                    needed.Add((ix, iz));
                    if (!_roots.TryGetValue((ix, iz), out var root))
                    {
                        root = new QNode { Level = 0, Ix = ix, Iz = iz, Cx = cx, Cz = cz, Size = RootSize, Generation = _generation };
                        _roots[(ix, iz)] = root;
                    }
                    Process(root);
                }
            }
            var remove = new List<(long, long)>();
            foreach (var kv in _roots) if (!needed.Contains(kv.Key)) remove.Add(kv.Key);
            foreach (var k in remove) { FreeSubtree(_roots[k]); _roots.Remove(k); }
        }

        private double RectDistance(double cx, double cz, double size)
        {
            double dx = Math.Max(Math.Abs(_camX - cx) - size / 2, 0);
            double dz = Math.Max(Math.Abs(_camZ - cz) - size / 2, 0);
            return Math.Sqrt(dx * dx + dz * dz);
        }

        private double Distance3D(QNode n)
        {
            double flat = RectDistance(n.Cx, n.Cz, n.Size);
            double lo = n.Generated ? n.Data.MinHeight : TerrainSampler.FloorDepth;
            double hi = n.Generated ? n.Data.MaxHeight : 0;
            double dy = _camY > hi ? _camY - hi : (_camY < lo ? lo - _camY : 0);
            return Math.Sqrt(flat * flat + dy * dy);
        }

        /// <summary>Returns true when the node's area is fully drawn (by itself or its descendants).</summary>
        private bool Process(QNode n)
        {
            bool near = RectDistance(n.Cx, n.Cz, n.Size) < _nearRadius;
            if (!n.Generated)
            {
                Hide(n);
                if (!n.Requested) { n.Requested = true; _request(n); }
                if (near) MissingNear++;
                return false;
            }
            TryBuildMesh(n);

            // Far, flat nodes (sea floor, plains seen from kilometres away) are split less: their coarse
            // mesh already matches the surface. Near levels (<= 128 m nodes) keep the full rule.
            float factor = SplitFactor;
            if (n.Size >= 512.0)
            {
                double relief = (n.Data.MaxHeight - n.Data.MinHeight) / n.Size;
                factor *= (float)(0.65 + 0.35 * Math.Clamp((relief - 0.02) / 0.15, 0.0, 1.0));
            }
            // (v62 split steep nodes twice as far out for the sea cliffs: it caught every steep mountain node too,
            // and the player felt slowdowns and small freezes. The cliffs' rock is now cut per pixel by the shader,
            // which removed the teeth that finer mesh was fighting. TD_GEN=steepboost brings it back, to measure.)
            if (SteepBoost && n.Size <= 256.0 && n.Data.Steep > 2.2f) factor *= 2f;
            bool wantSplit = !n.Data.IsEmpty && n.Level < MaxLevel && Distance3D(n) < factor * n.Size;
            if (wantSplit)
            {
                if (n.Children == null) CreateChildren(n);
                bool all = true;
                // Geomorphing: the children slide toward this node's surface as the camera nears the distance
                // where this node takes over again.
                foreach (var c in n.Children) { c.MorphEnd = factor * (float)n.Size; all &= Process(c); }
                if (all) { Hide(n); return true; }
                foreach (var c in n.Children) HideSubtree(c);
            }
            else if (n.Children != null)
            {
                foreach (var c in n.Children) FreeSubtree(c);
                n.Children = null;
            }

            if (n.Ready) { Show(n); return true; }
            if (near) MissingNear++;
            return false;
        }

        private void CreateChildren(QNode n)
        {
            n.Children = new QNode[4];
            double s = n.Size / 2;
            for (int i = 0; i < 4; i++)
            {
                int dx = i & 1, dz = i >> 1;
                n.Children[i] = new QNode
                {
                    Level = n.Level + 1,
                    Ix = n.Ix * 2 + dx,
                    Iz = n.Iz * 2 + dz,
                    Cx = n.Cx - s / 2 + dx * s,
                    Cz = n.Cz - s / 2 + dz * s,
                    Size = s,
                    Generation = _generation,
                };
            }
        }

        /// <summary>Only visible terrain intersecting a horizontal circle, nearest edge distance in metres.</summary>
        public void VisitNearby(double x, double z, double radius, Action<QNode, double> visit)
        {
            foreach (var root in _roots.Values) Walk(root);
            void Walk(QNode n)
            {
                double dx = Math.Max(0, Math.Abs(n.Cx - x) - n.Size / 2);
                double dz = Math.Max(0, Math.Abs(n.Cz - z) - n.Size / 2);
                double d2 = dx * dx + dz * dz;
                if (d2 > radius * radius) return;
                if (n.Instance != null && n.Instance.Visible)
                {
                    visit(n, Math.Sqrt(d2));
                    return;
                }
                if (n.Children != null) foreach (var c in n.Children) if (c != null) Walk(c);
            }
        }

        /// <summary>Debug: every node shown.</summary>
        public void ForEachShown(Action<QNode> f)
        {
            foreach (var r in _roots.Values) Walk(r, f);
            static void Walk(QNode n, Action<QNode> f)
            {
                if (n.Instance != null && n.Instance.Visible) f(n);
                if (n.Children != null) foreach (var c in n.Children) if (c != null) Walk(c, f);
            }
        }

        /// <summary>Debug: nodes shown while one of their ancestors is shown too (overlapping levels), and ancestors.</summary>
        public List<(QNode node, QNode ancestor)> OverlapsShown()
        {
            var res = new List<(QNode, QNode)>();
            foreach (var r in _roots.Values) Walk(r, null);
            return res;
            void Walk(QNode n, QNode shownAncestor)
            {
                bool shown = n.Instance != null && n.Instance.Visible;
                if (shown && shownAncestor != null) res.Add((n, shownAncestor));
                if (n.Children != null) foreach (var c in n.Children) if (c != null) Walk(c, shown ? n : shownAncestor);
            }
        }

        private void TryBuildMesh(QNode n)
        {
            if (n.Data.IsEmpty || n.Arrays == null || _meshBudget <= 0) return;
            if (n.Mesh != null && !n.SwapPending) return;
            _meshBudget--;
            n.Mesh = n.Arrays.ToArrayMesh();
            n.Occ = null;
            if (ReliefOccluders && n.OccVertices != null) { n.Occ = new ArrayOccluder3D(); n.Occ.SetArrays(n.OccVertices, n.OccIndices); }
            n.OccVertices = null; n.OccIndices = null;
            n.Arrays = null;
            n.SwapPending = false;
            if (n.Instance != null) { n.Instance.Mesh = n.Mesh; Baker?.Invalidate(n); PlaceOccluder(n); }
        }

        private void Show(QNode n)
        {
            if (n.Data.IsEmpty) return;
            if (n.Instance == null)
            {
                n.Instance = new MeshInstance3D
                {
                    Mesh = n.Mesh,
                    MaterialOverride = LiveMaterial(n),
                    // Relief shadows only from the finest nodes: the shadow map covers ~40 m, larger nodes were drawn
                    // whole into it for nothing.
                    CastShadow = n.Size <= 64.0 ? GeometryInstance3D.ShadowCastingSetting.On : GeometryInstance3D.ShadowCastingSetting.Off,
                    Position = LocalPosition(n),
                };
                _container.AddChild(n.Instance);
                PlaceOccluder(n);
            }
            n.Instance.Visible = true;
            if (n.MorphSet != n.MorphEnd)
            {
                // Fine up to 55 % of the take-over distance, the parent's shape just before it (vertices are always
                // at least as far as the parent's box, which decides the switch).
                n.Instance.SetInstanceShaderParameter("morph_range", float.IsPositiveInfinity(n.MorphEnd)
                    ? new Vector2(1e9f, 2e9f) : new Vector2(n.MorphEnd * 0.55f, n.MorphEnd * 0.97f));
                n.MorphSet = n.MorphEnd;
            }
            Baker?.Request(n);
            NodesShown++;
        }

        private static void Hide(QNode n)
        {
            if (n.Instance != null) n.Instance.Visible = false;
        }

        private static void HideSubtree(QNode n)
        {
            Hide(n);
            if (n.Children != null) foreach (var c in n.Children) HideSubtree(c);
        }

        private void FreeSubtree(QNode n)
        {
            if (n.Children != null) foreach (var c in n.Children) FreeSubtree(c);
            n.Children = null;
            Baker?.Release(n);
            if (n.Instance != null) { n.Instance.QueueFree(); n.Instance = null; }
            n.Mesh = null;
            n.Arrays = null;
            n.Data = null;
            n.Generated = false;
            n.Generation = -1; // stale: results arriving later are ignored
        }
    }
}
