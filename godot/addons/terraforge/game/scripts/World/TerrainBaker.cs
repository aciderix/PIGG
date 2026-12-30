using System;
using System.Collections.Generic;
using Godot;

namespace TreasureDigger.World
{
    /// <summary>
    /// Colour maps for terrain nodes (mobile): each displayed node is rendered once, from above, with the
    /// full terrain material (every layer, anti-tiling, all the noises) into a 128x128 image, stored in a
    /// layer of a shared Texture2DArray. The node is then drawn with terrain_baked.gdshader, which reads
    /// that image instead of evaluating the whole material per pixel (~30-40 texture reads -> ~3-5).
    ///
    /// Two passes per node (colour, then the ground class used for the near detail photos), read back
    /// asynchronously (no GPU stall), mipmapped on the CPU, uploaded into the node's layer. Nodes waiting
    /// for their bake keep the live (lite) material. Needs the RenderingDevice (Mobile / Forward+).
    /// </summary>
    public partial class TerrainBaker : Node
    {
        public const int Res = 128;
        public const int Capacity = 448;
        private const int Units = 12;   // parallel bakes (two 128x128 viewports each)

        public ShaderMaterial BakedMaterial { get; private set; }
        /// <summary>The same for the tiles holding a dug hole (v129): with the cut (discard), which costs the whole ground
        /// its early rejection of hidden pixels on the phone's GPU, so only there (<see cref="HasHole"/>).</summary>
        public ShaderMaterial BakedHolesMaterial { get; private set; }
        public Func<TerrainQuadtree.QNode, bool> HasHole;
        public bool Enabled { get; private set; }
        public int Baked { get; private set; }

        private ShaderMaterial _template;
        private Material _liteMaterial, _liteHolesMaterial;
        private Texture2DArray _array;
        private Rid _arrayRid;
        private readonly Stack<int> _free = new();
        private readonly TerrainQuadtree.QNode[] _owner = new TerrainQuadtree.QNode[Capacity];
        private readonly List<TerrainQuadtree.QNode> _queue = new();
        private RenderingDevice _rd;
        private Unit[] _units;
        private static readonly byte[] SrgbToLinear = BuildLut();
        public Func<(double x, double z)> CameraWorld;
        public float SplitFactor = 1.5f;

        private sealed class Unit
        {
            public SubViewport VpC, VpA;
            public Camera3D CamC, CamA;
            public MeshInstance3D MiC, MiA;
            public ShaderMaterial MatC, MatA;
            public TerrainQuadtree.QNode Node;
            public int Stage, Frames, Token;
            public byte[] DataC, DataA;
        }

        public static bool Supported => RenderingServer.GetRenderingDevice() != null
            && System.Environment.GetEnvironmentVariable("TD_NO_BAKE") != "1";

        public void Init(ShaderMaterial template, Material liteMaterial, Material liteHolesMaterial = null)
        {
            _template = template;
            _liteMaterial = liteMaterial;
            _liteHolesMaterial = liteHolesMaterial ?? liteMaterial;
            _rd = RenderingServer.GetRenderingDevice();
            var images = new Godot.Collections.Array<Image>();
            for (int i = 0; i < Capacity; i++)
            {
                var img = Image.CreateEmpty(Res, Res, true, Image.Format.Rgba8);
                img.Fill(new Color(0.3f, 0.35f, 0.15f, 0.5f));
                images.Add(img);
            }
            _array = new Texture2DArray();
            _array.CreateFromImages(images);
            _arrayRid = _array.GetRid();
            for (int i = Capacity - 1; i >= 0; i--) _free.Push(i);

            BakedMaterial = (ShaderMaterial)template.Duplicate();
            BakedMaterial.Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/terrain_baked.gdshader");
            BakedMaterial.SetShaderParameter("bake_tex", _array);
            BakedMaterial.SetShaderParameter("bake_res", (float)Res);
            BakedHolesMaterial = (ShaderMaterial)BakedMaterial.Duplicate();
            BakedHolesMaterial.Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/terrain_baked_holes.gdshader");

            var bakeShader = GD.Load<Shader>("res://addons/terraforge/game/shaders/terrain_bake.gdshader");
            _units = new Unit[Units];
            for (int i = 0; i < Units; i++)
            {
                var u = new Unit();
                (u.VpC, u.CamC, u.MiC, u.MatC) = MakeView(bakeShader, false);
                (u.VpA, u.CamA, u.MiA, u.MatA) = MakeView(bakeShader, true);
                _units[i] = u;
            }
        }

        private (SubViewport, Camera3D, MeshInstance3D, ShaderMaterial) MakeView(Shader shader, bool aux)
        {
            var vp = new SubViewport
            {
                Size = new Vector2I(Res, Res),
                OwnWorld3D = true,
                TransparentBg = false,
                RenderTargetUpdateMode = SubViewport.UpdateMode.Disabled,
                Msaa3D = Viewport.Msaa.Disabled,
                Scaling3DScale = 1f,
                PositionalShadowAtlasSize = 0,
            };
            AddChild(vp);
            var cam = new Camera3D
            {
                Projection = Camera3D.ProjectionType.Orthogonal,
                Near = 1f, Far = 20000f, Current = true,
                Rotation = new Vector3(-Mathf.Pi / 2f, 0f, 0f),   // looking down, screen up = -Z
            };
            vp.AddChild(cam);
            var mat = (ShaderMaterial)_template.Duplicate();
            mat.Shader = shader;
            mat.SetShaderParameter("curvature_radius", 0f);
            mat.SetShaderParameter("bake_aux", aux);
            mat.SetShaderParameter("bake_expand", 1f + 2f / Res);
            if (System.Environment.GetEnvironmentVariable("TD_BAKE_CONST") == "1") mat.SetShaderParameter("bake_debug_const", 0.5f);
            var mi = new MeshInstance3D { MaterialOverride = mat, CastShadow = GeometryInstance3D.ShadowCastingSetting.Off };
            vp.AddChild(mi);
            return (vp, cam, mi, mat);
        }

        /// <summary>Copies a material parameter to the baked / bake materials (palette, textures...).</summary>
        public void SetParam(string name, Variant value)
        {
            if (BakedMaterial == null) return;
            BakedMaterial.SetShaderParameter(name, value);
            BakedHolesMaterial?.SetShaderParameter(name, value);
            foreach (var u in _units) { u.MatC.SetShaderParameter(name, value); u.MatA.SetShaderParameter(name, value); }
        }

        public void SetEnabled(bool on)
        {
            if (on == Enabled) return;
            Enabled = on && BakedMaterial != null;
            if (!Enabled) ReleaseAll();
        }

        /// <summary>Nodes queued or being baked (the loading screen waits for them).</summary>
        public int Pending
        {
            get
            {
                if (!Enabled) return 0;
                int n = _queue.Count;
                foreach (var u in _units) if (u.Node != null) n++;
                return n;
            }
        }

        private bool Busy(TerrainQuadtree.QNode n)
        {
            foreach (var u in _units) if (u.Node == n) return true;
            return false;
        }

        public void Request(TerrainQuadtree.QNode n)
        {
            if (!Enabled || n.BakeSlot >= 0 || n.BakeQueued || n.Instance == null || n.Mesh == null || Busy(n)) return;
            n.BakeQueued = true;
            _queue.Add(n);
        }

        /// <summary>The node's mesh changed (regenerated in place): bake it again.</summary>
        public void Invalidate(TerrainQuadtree.QNode n)
        {
            Release(n);
            if (n.Instance != null && n.Instance.Visible) Request(n);
        }

        public void Release(TerrainQuadtree.QNode n)
        {
            n.BakeQueued = false;   // dropped from the queue lazily
            foreach (var u in _units) if (u.Node == n) { u.Node = null; u.Token++; u.Stage = 0; }
            if (n.BakeSlot >= 0)
            {
                _owner[n.BakeSlot] = null;
                _free.Push(n.BakeSlot);
                n.BakeSlot = -1;
                Baked--;
            }
            if (n.Instance != null && IsInstanceValid(n.Instance)) n.Instance.MaterialOverride = LiveFor(n);
        }

        public void ReleaseAll()
        {
            for (int i = 0; i < Capacity; i++) if (_owner[i] != null) Release(_owner[i]);
            foreach (var q in _queue) q.BakeQueued = false;
            _queue.Clear();
            if (_units != null) foreach (var u in _units) { u.Node = null; u.Token++; u.Stage = 0; }
        }

        public override void _Process(double delta)
        {
            if (!Enabled || _units == null) return;
            foreach (var u in _units)
            {
                switch (u.Stage)
                {
                    case 0: Start(u); break;
                    case 1:
                        // The viewports render at the end of the frame they were armed in; read them back
                        // two frames later (asynchronously: the data arrives in a later frame).
                        if (u.Node == null) { u.Stage = 0; break; }
                        if (++u.Frames < 2) break;
                        u.Stage = 2;
                        ReadBack(u, u.VpC, true);
                        ReadBack(u, u.VpA, false);
                        break;
                    case 2:
                        if (u.Node == null) { u.Stage = 0; break; }
                        if (u.DataC != null && u.DataA != null) Finish(u);
                        break;
                }
            }
        }

        private void Start(Unit u)
        {
            var n = PopNearest();
            if (n == null) return;
            if (Busy(n) || n.BakeSlot >= 0) return;
            int slot = AllocSlot();
            if (slot < 0) { n.BakeQueued = true; _queue.Add(n); return; }
            _free.Push(slot);   // taken for real in Finish
            u.Node = n;
            u.Token++;
            u.DataC = u.DataA = null;
            var xf = n.Instance.GlobalTransform;
            float s = (float)n.Size;
            // Viewing distance the bake stands for: a node is displayed between SplitFactor x size and
            // twice that (leaves: from the camera up to there).
            float dist = n.Size <= 64.0 ? 60f : s * SplitFactor * 1.4f;
            foreach (var (mi, cam, mat, vp) in new[] { (u.MiC, u.CamC, u.MatC, u.VpC), (u.MiA, u.CamA, u.MatA, u.VpA) })
            {
                mi.Mesh = n.Mesh;
                mi.GlobalTransform = xf;
                cam.Size = s * Res / (Res - 1f);
                cam.GlobalPosition = xf.Origin + new Vector3(0f, 9000f - xf.Origin.Y, 0f);
                mat.SetShaderParameter("bake_dist", dist);
                vp.RenderTargetUpdateMode = SubViewport.UpdateMode.Once;
            }
            u.Frames = 0;
            u.Stage = 1;
        }

        private void ReadBack(Unit u, SubViewport vp, bool color)
        {
            int token = u.Token;
            void Got(byte[] data)
            {
                if (u.Token != token) return;
                if (data == null || data.Length < Res * Res * 4)
                {
                    var img = vp.GetTexture().GetImage();
                    img.Convert(Image.Format.Rgba8);
                    data = img.GetData();
                }
                if (color) u.DataC = data; else u.DataA = data;
            }
            var rid = RenderingServer.TextureGetRdTexture(vp.GetTexture().GetRid());
            if (_rd != null && rid.IsValid && _rd.TextureGetDataAsync(rid, 0, Callable.From<byte[]>(Got)) == Error.Ok) return;
            Got(null);
        }

        private void Finish(Unit u)
        {
            var n = u.Node;
            u.Node = null;
            u.Stage = 0;
            if (n.Instance == null || !IsInstanceValid(n.Instance) || n.Mesh == null || n.BakeSlot >= 0) return;
            int slot = AllocSlot();
            if (slot < 0) { Request(n); return; }
            // RGB: colour (sRGB-encoded by the bake shader, decoded by source_color); A: ground class (pass 2).
            var px = new byte[Res * Res * 4];
            var c = u.DataC; var a = u.DataA;
            int stride = c.Length / (Res * Res);
            for (int i = 0, j = 0; i < Res * Res; i++, j += stride)
            {
                px[i * 4] = c[j]; px[i * 4 + 1] = c[j + 1]; px[i * 4 + 2] = c[j + 2];
                px[i * 4 + 3] = SrgbToLinear[a[j]];
            }
            var img = Image.CreateFromData(Res, Res, false, Image.Format.Rgba8, px);
            img.GenerateMipmaps();
            RenderingServer.Texture2DUpdate(_arrayRid, img, slot);
            _owner[slot] = n;
            n.BakeSlot = slot;
            Baked++;
            n.Instance.MaterialOverride = BakedFor(n);
            n.Instance.SetInstanceShaderParameter("bake_info", new Vector4((float)n.Size, slot, 0f, 0f));
        }

        private bool Holed(TerrainQuadtree.QNode n) => HasHole != null && HasHole(n);
        private Material LiveFor(TerrainQuadtree.QNode n) => Holed(n) ? _liteHolesMaterial : _liteMaterial;
        private Material BakedFor(TerrainQuadtree.QNode n) => Holed(n) ? BakedHolesMaterial : BakedMaterial;

        /// <summary>The material a node is drawn with now: its baked colour map, or the live shader while it waits; the
        /// variant with the cut if it holds a dug hole (v129).</summary>
        public Material MaterialFor(TerrainQuadtree.QNode n) => n.BakeSlot >= 0 ? BakedFor(n) : LiveFor(n);

        /// <summary>A free layer (evicting a hidden node's bake if needed); -1 when all are in view.</summary>
        private int AllocSlot()
        {
            if (_free.Count > 0) return _free.Pop();
            for (int i = 0; i < Capacity; i++)
            {
                var o = _owner[i];
                if (o != null && (o.Instance == null || !IsInstanceValid(o.Instance) || !o.Instance.Visible))
                {
                    Release(o);
                    if (_owner[i] != null) { _owner[i] = null; _free.Push(i); }   // (defensive)
                    if (_free.Count > 0) return _free.Pop();
                }
            }
            return -1;
        }

        private TerrainQuadtree.QNode PopNearest()
        {
            var (cx, cz) = CameraWorld != null ? CameraWorld() : (0.0, 0.0);
            int best = -1; double bestD = double.MaxValue;
            for (int i = _queue.Count - 1; i >= 0; i--)
            {
                var q = _queue[i];
                if (!q.BakeQueued || q.Instance == null || !IsInstanceValid(q.Instance) || q.Mesh == null || q.BakeSlot >= 0)
                {
                    q.BakeQueued = false;
                    _queue.RemoveAt(i);
                    if (best > i) best--;
                    continue;
                }
                double d = Math.Max(Math.Abs(q.Cx - cx), Math.Abs(q.Cz - cz)) - q.Size / 2;
                if (!q.Instance.Visible) d += 1e7;
                if (d < bestD) { bestD = d; best = i; }
            }
            if (best < 0) return null;
            var n = _queue[best];
            _queue.RemoveAt(best);
            n.BakeQueued = false;
            return n;
        }

        private static byte[] BuildLut()
        {
            var t = new byte[256];
            for (int i = 0; i < 256; i++)
            {
                double v = i / 255.0;
                double l = v <= 0.04045 ? v / 12.92 : Math.Pow((v + 0.055) / 1.055, 2.4);
                t[i] = (byte)Math.Round(l * 255.0);
            }
            return t;
        }
    }
}
