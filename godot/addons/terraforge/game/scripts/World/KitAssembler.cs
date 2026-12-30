using System;
using System.Collections.Generic;
using Godot;
using TreasureDigger.Logic.Settlements;
using NV = System.Numerics.Vector2;

namespace TreasureDigger.World
{
    /// <summary>One piece of the town kit placed in a town (place-local Godot coordinates: x east, y up, z south).</summary>
    public struct KitInst
    {
        public int Piece;
        public Transform3D Xf;
        public Color Tint, Paint;   // sRGB
        public float Base;          // the piece's base above the ground (the damp at the foot of the walls)
        public float VOff;          // texture offset down the walls (one storey to the next)
        public NV Centre;           // its building's centre (plan frame): the hand-over between versions
        public int Door;            // a door's leaf: its door's id (KitDoor), left out of the merged mesh while the leaf
                                    // turns on its own (WorldManager.Doors); 0: not a leaf
        public byte WorldUv;        // its texture laid in the place's frame, not the piece's: 1 all its faces (the
                                    // plinth's courses, cut and stacked, their stones the same size and in line), 2 its
                                    // plaster alone (a facade's: on a jog of 30 cm a module's plaster was squeezed into
                                    // white streaks, « semble être un mur intérieur », and the joints between modules
                                    // gone), v102
        public float UOff;          // its boards' numbering in the plank stores (v109: a whole number, its own draw of
                                    // boards; on along a walkway, a pier, a facade, so that two side by side differ)
        public ushort Deal;         // its boards' draw (v109: a walkway's, a pier's, a bridge's, one along it; 0: its
                                    // building's, by its centre)
        public bool Leaf;           // a door's leaf turning on its own (WorldManager.Doors; in the merged meshes Door says
                                    // it): a wooden house's (w_door_leaf) CUSTOM1.w 255, painted (v110)
        public KitHouse House;      // an opening of a house (window, shop front, hut's window): the room behind its pane
        public byte Skin;           // its building's walls (RichDecor.Skin): their plaster drawn as bare rubble (1) or worn (2)
        public byte Afloat;         // on the sea: it rides the swell (sea_swell.gdshaderinc); 2: a gangway, less and less up to
                                    // its end on the quay
        public NV WinAt, WinIn;     // as its inside lays it (v111, WindowRooms): its middle on the footprint's edge, the way
        public byte WinStorey;      // in, its storey

        /// <summary>How much of the swell carries a point of the piece (its own frame): none, all, or by how far out along the
        /// gangway (4 m of it, its water end toward +z).</summary>
        public readonly float Share(Vector3 local) => Afloat == 0 ? 0f : Afloat == 1 ? 1f : Math.Clamp(local.Z / 4f, 0f, 1f);
    }

    /// <summary>
    /// A door one opens (v98: the player looks at it and touches it, WorldManager.Doors): a leaf of the kit hinged at its
    /// origin (x across it, y up it), laid shut at <see cref="Closed"/> (place-local), turning <see cref="Swing"/>
    /// degrees about the upright through its hinge to open. Its id is carried by its leaf in the merged meshes
    /// (CUSTOM0.w), which leave it out while it turns on its own; its solid in the walk map (owner
    /// <see cref="WalkOwner"/>) stops someone on foot while it is shut.
    /// </summary>
    public sealed class KitDoor
    {
        public int Id;
        public int Piece;
        public Transform3D Closed;
        public float Swing;
        public float Width, Height;     // the leaf in its own frame (its transform scales it)
        public float Base, VOff;        // as its KitInst (the damp at the foot, the texture's offset)
        public Color Tint, Paint;
        public NV Centre;               // its building's (plan frame)
        public byte Wood;               // its building's kind of plank (v109: turning on its own, it kept it)
        public int House = -1;          // a street door: its house (index in the plan)
        public bool Gate;               // a yard's gate: its two leaves open together
        public KitDoor Pair;
        public int WalkOwner => WalkBase + (Pair != null && Pair.Id < Id ? Pair.Id : Id);

        public const int WalkBase = 100_000_000;
        private static int _next;

        /// <summary>A new id, never 0 and exact as a float (16 million, then again from 1).</summary>
        /// <summary>The numbers begun again from there (each engine its own share of them, Native.Load; the comparisons).</summary>
        internal static void Restart(int from) => _next = from;
        public static int NextId() => 1 + (int)((uint)(System.Threading.Interlocked.Increment(ref _next) - 1) % 16_000_000u);

        /// <summary>The leaf's transform opened by `open` (0 shut, 1 open): turned about the upright through its hinge.</summary>
        public Transform3D At(float open)
        {
            if (open <= 0f) return Closed;
            var r = new Basis(Vector3.Up, Mathf.DegToRad(Swing * open));
            return new Transform3D(r * Closed.Basis, Closed.Origin);
        }
    }

    /// <summary>An opening the kit laid in a house's wall (not plain wall): on edge Edge of its footprint (as the kit
    /// laid it, counter-clockwise), from S0 along it, Width wide, on storey Storey.</summary>
    public struct KitOpening
    {
        public int Edge, Storey;
        public float S0, Width;
        public TreasureDigger.Logic.Interiors.OpeningKind Kind;
    }

    /// <summary>What the inside of a house needs of its outside (docs/INTERIEURS.md, InteriorBuilder): its building as
    /// laid (the lair's moved onto their galleries), its footprint as the kit laid it (counter-clockwise; Reversed when
    /// turned from the plan's), its street side, its floor's height, its storeys, the openings actually laid (a window
    /// left out before a neighbour's wall is plain wall), its street door's module.</summary>
    public sealed class KitHouse
    {
        public int Index;
        public Building B;
        public NV[] Poly;
        public bool Reversed;
        public int Front;
        public float FloorY, Storey, Psy;
        public int Floors;
        public bool Wood;
        public byte Planks;             // its kind of plank (v109, KitWood: its upkeep), its inside's too
        public Color Tint, Paint;
        public readonly List<KitOpening> Openings = new();
        public Transform3D DoorXf;      // its street door's module (place-local); DoorPiece < 0: none
        public int DoorPiece = -1, LeafPiece = -1;
        public NV DoorAt;               // the middle of its doorway on the footprint's edge (plan frame)
        public NV DoorOut;              // out of it (unit)
        public KitDoor Door;            // its street door's leaf (a warehouse's: the left one of the pair)
        public float DoorHalf = 0.55f;  // its doorway's half width and its height, as laid (m)
        public float DoorHeight = 2.35f;
    }

    /// <summary>Geometry made for a building rather than taken from the kit (its roof): place-local triangles.</summary>
    public sealed class KitGeo
    {
        public readonly List<Vector3> V = new();
        public readonly List<Vector3> N = new();
        public readonly List<Vector2> Uv = new();
        public readonly List<Vector2> Uv2 = new();
        public readonly List<Color> Tint = new();
        public readonly List<NV> Centre = new();
        public readonly List<float> Paint = new();     // packed (KitMesher.Pack): the colour of the plain cloth and the louvres
        public readonly List<bool> NearOnly = new();   // per triangle: left out of LOD1
        public readonly List<bool> MidOnly = new();    // per triangle: left out of LOD0 (LOD1's mouldings in one piece a wall)

        /// <summary>A triangle facing `outward` (Godot draws the side where cross(b - a, c - a) points away).
        /// narrow: a face of wood that may be no wider than a board (a rail, a post, a deck's edge, the eaves'
        /// board): laid in one board if it is (KitWood), its grain along it. paint: a cloth's colour (the tents' canvas,
        /// v98).</summary>
        public void Tri(Vector3 a, Vector3 b, Vector3 c, Vector3 outward, Func<Vector3, Vector2> uv, int layer, float h, Color tint, NV centre, bool nearOnly = false, bool narrow = false, Color? paint = null, bool midOnly = false)
        {
            if ((b - a).Cross(c - a).Dot(outward) > 0f) (b, c) = (c, b);
            var n = outward.Normalized();
            Vector2 ua = uv(a), ub = uv(b), uc = uv(c);
            if (narrow) KitWood.Narrow(layer, ref ua, ref ub, ref uc);
            float pk = paint.HasValue ? KitMesher.Pack(paint.Value) : 0f;
            foreach (var (p, t) in new[] { (a, ua), (b, ub), (c, uc) })
            {
                V.Add(p); N.Add(n); Uv.Add(t); Uv2.Add(new Vector2(layer, h)); Tint.Add(tint); Centre.Add(centre); Paint.Add(pk);
            }
            NearOnly.Add(nearOnly);
            MidOnly.Add(midOnly);
        }

        /// <summary>A quad (a, b, c, d in turn round it) facing `outward`: two triangles.</summary>
        public void Quad(Vector3 a, Vector3 b, Vector3 c, Vector3 d, Vector3 outward, Func<Vector3, Vector2> uv, int layer, float h, Color tint, NV centre, bool nearOnly = false, bool narrow = false, Color? paint = null, bool midOnly = false)
        {
            Tri(a, b, c, outward, uv, layer, h, tint, centre, nearOnly, narrow, paint, midOnly);
            Tri(a, c, d, outward, uv, layer, h, tint, centre, nearOnly, narrow, paint, midOnly);
        }

        /// <summary>A band of wood (a deck's or a landing's edge, the eaves' board), bottom a0..b0, top a1..b1, its boards
        /// along it (KitWood), cut every 2 m or so into pieces each laid in its own board, as timbers end to end (one
        /// board of the texture, 2 m long, drawn out over a whole edge of 8 m showed its grain smeared, v96).</summary>
        public void Band(Vector3 a0, Vector3 b0, Vector3 b1, Vector3 a1, Vector3 outward, Func<Vector3, Vector2> uv, int layer, float h, Color tint, NV centre)
        {
            int n = Math.Max(1, (int)MathF.Ceiling((b0 - a0).Length() / 2.2f));
            for (int i = 0; i < n; i++)
            {
                float t0 = i / (float)n, t1 = (i + 1) / (float)n;
                Vector3 p0 = a0.Lerp(b0, t0), p1 = a0.Lerp(b0, t1), q0 = a1.Lerp(b1, t0), q1 = a1.Lerp(b1, t1);
                Tri(p0, p1, q1, outward, uv, layer, h, tint, centre, narrow: true);
                Tri(p0, q1, q0, outward, uv, layer, h, tint, centre, narrow: true);
            }
        }
    }

    /// <summary>
    /// The far version's printed details (v103, the player: « qu'un minimum de dessins soient imprimés sur leurs faces
    /// pour éviter d'avoir l'impression de loin de regarder des boîtes en papier »): quads laid 5 cm before its flat walls
    /// where the kit lays its openings, quoins, posts and chimneys, drawn from the far atlas (far_atlas.png,
    /// tools/textures/far_atlas.py; settlement.gdshader). Per vertex: its paint (sRGB), its atlas UV, CUSTOM0 (how much
    /// further its building hands over, its centre x and -y, 1 + its wall's colour packed: the atlas's wall texels).
    /// </summary>
    public sealed class KitFar
    {
        public readonly List<Vector3> V = new();
        public readonly List<Vector3> N = new();
        public readonly List<Color> C = new();
        public readonly List<Vector2> Uv = new();
        public readonly List<float> Cu = new();
        public readonly List<int> I = new();

        /// <summary>A quad a-b-c-d (in turn round it) facing n: four vertices, two triangles.</summary>
        public void Quad(Vector3 a, Vector3 b, Vector3 c, Vector3 d, Vector2 ua, Vector2 ub, Vector2 uc, Vector2 ud, Vector3 n, Color paint, NV centre, float extra, float wall)
        {
            // (Godot draws the side where cross(b - a, c - a) points away from the viewer)
            if ((b - a).Cross(c - a).Dot(n) > 0f) { (b, d) = (d, b); (ub, ud) = (ud, ub); }
            n = n.Normalized();
            int o = V.Count;
            foreach (var (p, u) in new[] { (a, ua), (b, ub), (c, uc), (d, ud) })
            {
                V.Add(p); N.Add(n); C.Add(paint); Uv.Add(u);
                Cu.Add(extra); Cu.Add(centre.X); Cu.Add(-centre.Y); Cu.Add(wall);
            }
            I.Add(o); I.Add(o + 1); I.Add(o + 2); I.Add(o); I.Add(o + 2); I.Add(o + 3);
        }

        /// <summary>Its quads from vertex v0 on handed over from another centre (a fort's towers: the fort's).</summary>
        public void Recentre(int v0, NV centre, float extra)
        {
            for (int k = v0; k < V.Count; k++) { Cu[k * 4] = extra; Cu[k * 4 + 1] = centre.X; Cu[k * 4 + 2] = -centre.Y; }
        }
    }

    public sealed class KitChunk
    {
        public int Ix, Iz;
        public readonly List<KitInst> Insts = new();
        public readonly KitGeo Geo = new();
        public Vector3 Centre;   // place-local, the distance to the camera
        public int Buildings;
        // how much further than a house its big buildings hand over (v103; KitAssembler.HandOver): by centre (the place's
        // own table, shared by its squares), and the most of each quarter's (32 m) and of the square's
        public Dictionary<NV, float> Extra;
        public readonly float[] QuarterExtra = new float[4];
        public float SquareExtra;
        // the kind of plank of each building by its centre (v109, KitWood.PlankKind: its upkeep), the place's own for the
        // wood laid off any building (piers, walkways, bridges); CUSTOM1.x of the merged meshes (town_kit.gdshader)
        public Dictionary<NV, byte> Wood;
        public byte WoodBase;
    }

    public static partial class KitAssembler
    {
        public const float ChunkSize = 64f;
    }

    /// <summary>A chunk of placed pieces merged into one mesh at a level of detail (worker thread).</summary>
    public static class KitMesher
    {
        private static int _band = -2, _cornice = -2;

        /// <summary>TD_KITLOG=1 (dev): the pieces merged so far by level (their number, their triangles), Heaviest prints them.</summary>
        private static readonly System.Collections.Concurrent.ConcurrentDictionary<(int piece, int lod), (int, long)> Tally =
            System.Environment.GetEnvironmentVariable("TD_KITLOG") == "1" ? new() : null;
        public static string Heaviest(int n)
        {
            if (Tally == null) return "";
            var sb = new System.Text.StringBuilder();
            foreach (int lod in new[] { 0, 1 })
            {
                var rows = new List<(string, int, long)>();
                long all = 0;
                foreach (var kv in Tally) if (kv.Key.lod == lod) { rows.Add((TownKit.NameOf(kv.Key.piece), kv.Value.Item1, kv.Value.Item2)); all += kv.Value.Item2; }
                rows.Sort((a, b) => b.Item3.CompareTo(a.Item3));
                sb.Append($"LOD{lod} {all / 1000}k:");
                foreach (var (name, c, t) in rows.GetRange(0, Math.Min(n, rows.Count))) sb.Append($" {name}x{c}={t / 1000}k");
                sb.Append(" ; ");
            }
            return sb.ToString();
        }

        /// <summary>
        /// The square's pieces at a level of detail; quarter 0..3: only the buildings whose centre is in that quarter of
        /// the square (LOD0 is built by quarters: fewer buildings drawn past its reach). LOD1 draws the string courses and
        /// cornices as one moulding a wall (KitGeo.MidOnly, Asm.MidStrip; v103: left out, they came and went at 40 m, and
        /// one piece a module was twelve triangles every 2 m of facade), not the near version's pieces.
        /// </summary>
        /// <param name="level">the wild's rings (WorldManager.RichNature): the level each piece takes, -1 left out; then
        /// lod says only whether the panes are split off (0).</param>
        /// <param name="light">a quarter not right by the camera: the mega pack's pieces a level further (TownKit.NearLod)</param>
        public static MeshArrays Build(KitChunk ch, int lod, int quarter = -1, Func<KitInst, int> level = null, bool light = false)
        {
            if (_band == -2) { _band = TownKit.Index("m_band"); _cornice = TownKit.Index("m_cornice"); }
            float x0 = ch.Ix * KitAssembler.ChunkSize, z0 = ch.Iz * KitAssembler.ChunkSize, half = KitAssembler.ChunkSize / 2f;
            bool Keep(NV c)
            {
                if (quarter < 0) return true;
                int qx = c.X - x0 < half ? 0 : 1, qz = -c.Y - z0 < half ? 0 : 1;
                return qx + 2 * qz == quarter;
            }
            // (the mega pack's pieces at the level of their own the middle version takes, or none: TownKit.MidLod)
            int Of(in KitInst it)
            {
                if (level != null) return level(it);
                if (lod == 0) return TownKit.NearLod(it.Piece, it.Base, light);
                return it.Piece == _band || it.Piece == _cornice ? -1 : TownKit.MidLod(it.Piece);
            }
            int nv = 0, ni = 0;
            foreach (var it in ch.Insts)
            {
                int lv = Of(it);
                if (lv < 0 || !Keep(it.Centre)) continue;
                var d = TownKit.Data(it.Piece, lv);
                nv += d.V.Length;
                ni += d.I.Length;
                if (Tally != null) Tally.AddOrUpdate((it.Piece, lod), (1, d.I.Length / 3), (_, o) => (o.Item1 + 1, o.Item2 + d.I.Length / 3));
            }
            var g = ch.Geo;
            int gt = g.NearOnly.Count;
            bool Out(int t) => (lod > 0 && g.NearOnly[t]) || (lod == 0 && g.MidOnly[t]);
            for (int t = 0; t < gt; t++)
                if (!Out(t) && Keep(g.Centre[t * 3])) { nv += 3; ni += 3; }
            var V = new Vector3[nv];
            var N = new Vector3[nv];
            var T = new float[nv * 4];
            var C = new Color[nv];
            var U = new Vector2[nv];
            var U2 = new Vector2[nv];
            var Cu = new float[nv * 4];
            var Cw = new byte[nv * 4];   // (CUSTOM1: x the building's kind of plank, v109)
            float[] Cx = lod == 0 ? new float[nv * 4] : null;   // (CUSTOM2 of the panes: the room's back window, its furniture, v120)
            var I = new int[ni];
            int ov = 0, oi = 0;
            foreach (var it in ch.Insts)
            {
                int lv = Of(it);
                if (lv < 0 || !Keep(it.Centre)) continue;
                var d = TownKit.Data(it.Piece, lv);
                bool pack = TownKit.OfPack(it.Piece);
                float opening = TownKit.Opening(it.Piece);
                var b = it.Xf.Basis;
                var nb = b.Inverse().Transposed();
                var o = it.Xf.Origin;
                float packed = Pack(it.Paint);
                // (alpha: 1 - how much further than a house its building hands over / 64 m, KitAssembler.HandOver; the
                // meshes made otherwise, alpha 1, none)
                var cl = new Color(it.Tint.R, it.Tint.G, it.Tint.B, 1f - ExtraOf(ch, it.Centre) / 64f);
                float cx = it.Centre.X, cz = -it.Centre.Y;
                byte wood = WoodOf(ch, it.Centre);
                // (a wooden house's door's leaf, in the merged mesh or turning on its own: painted, town_kit.gdshader)
                byte leaf = (it.Door != 0 || it.Leaf) && it.Piece == WoodDoorLeaf ? (byte)255 : (byte)0;
                // (a house's opening, near: the room behind its panes, its inside's, WindowRooms, v111)
                uint room = 0u;
                var more = Vector4.Zero;
                for (int k = 0; k < d.V.Length; k++)
                {
                    int v = ov + k;
                    V[v] = b * d.V[k] + o;
                    N[v] = (nb * d.N[k]).Normalized();
                    if (d.T != null)
                    {
                        var t = (b * new Vector3(d.T[k * 4], d.T[k * 4 + 1], d.T[k * 4 + 2])).Normalized();
                        T[v * 4] = t.X; T[v * 4 + 1] = t.Y; T[v * 4 + 2] = t.Z; T[v * 4 + 3] = d.T[k * 4 + 3];
                    }
                    else { T[v * 4] = 1f; T[v * 4 + 3] = 1f; }
                    C[v] = cl;
                    // (the boards' numbering on the wood alone: on every face it moved the panes' UVs, by which
                    // town_kit_glass.gdshader finds a pane and paints its room, and town_kit.gdshader its frame: the
                    // windows went dark but one in 64, the player's v109 captures)
                    float lay = d.Uv2[k].X;
                    // (the mega pack's own textures laid as drawn: its atlases' cells are not to be slid)
                    U[v] = pack && lay > 49f ? d.Uv[k] : d.Uv[k] + new Vector2(lay > 2.5f && lay < 4.5f ? it.UOff : 0f, it.VOff);
                    if (it.WorldUv == 1 || it.WorldUv == 2 && d.Uv2[k].X < 0.5f)
                    {
                        // (in metres / 2 along the face, height down, as the piece's own: a horizontal tangent on the
                        // walls, x and z on the tops)
                        var nw = N[v];
                        // (a plinth's bevelled top as its face, its courses carried on over it, unless nearly level: squashed
                        // down a slope it went past 0.7 and was laid as a floor, its stones turned and drawn out, the
                        // player's v109 capture: « bord supérieur texture fit pas »)
                        if (Mathf.Abs(nw.Y) < (it.WorldUv == 1 ? 0.95f : 0.7f))
                        {
                            var tw = new Vector3(nw.Z, 0f, -nw.X).Normalized();
                            U[v] = new Vector2(V[v].Dot(tw) / 2f, 1f - V[v].Y / 2f);
                        }
                        else U[v] = new Vector2(V[v].X / 2f, V[v].Z / 2f);
                    }
                    U2[v] = new Vector2(lay, lay > MegaPack.FloraLayer ? d.Uv2[k].Y : d.Uv2[k].Y + it.Base);
                    if (it.Skin != 0 && lay < 0.5f && Mathf.Abs(N[v].Y) < 0.7f)
                    {
                        // (its plaster as bare rubble or worn down to it: those textures 4 m wide, going on along the wall)
                        var nw = N[v];
                        var tw = new Vector3(nw.Z, 0f, -nw.X).Normalized();
                        U[v] = SkinUv(V[v], tw, it.Centre);
                        U2[v].X = 49 + it.Skin + lay;
                    }
                    // (w: what floats, -3 less its share of the swell; a door's leaf, its door's id: left out while it turns on its own, town_kit.gdshader; -1: a
                    // hut's window, the room painted behind its pane boarded, -2: a shop front, no curtains,
                    // town_kit_glass.gdshader)
                    Cu[v * 4] = packed; Cu[v * 4 + 1] = cx; Cu[v * 4 + 2] = cz; Cu[v * 4 + 3] = it.Door != 0 ? it.Door : it.Afloat != 0 ? -3f - it.Share(d.V[k]) : opening;
                    if (room != 0u && MathF.Abs(d.Uv2[k].X - 9f) < 0.5f)
                    {
                        Cw[v * 4] = (byte)(room & 0xff);
                        Cw[v * 4 + 1] = (byte)((room >> 8) & 0xff);
                        Cw[v * 4 + 2] = (byte)((room >> 16) & 0xff);
                        Cw[v * 4 + 3] = (byte)(room >> 24);
                        if (Cx != null) { Cx[v * 4] = more.X; Cx[v * 4 + 1] = more.Y; Cx[v * 4 + 2] = more.Z; Cx[v * 4 + 3] = more.W; }
                        continue;
                    }
                    Cw[v * 4] = wood;
                    Cw[v * 4 + 1] = (byte)(it.Deal >> 8);
                    Cw[v * 4 + 2] = (byte)(it.Deal & 0xff);
                    Cw[v * 4 + 3] = leaf;
                }
                for (int k = 0; k < d.I.Length; k++) I[oi + k] = d.I[k] + ov;
                ov += d.V.Length;
                oi += d.I.Length;
            }
            for (int t = 0; t < gt; t++)
            {
                if (Out(t) || !Keep(g.Centre[t * 3])) continue;
                for (int j = 0; j < 3; j++)
                {
                    int k = t * 3 + j;
                    int v = ov;
                    V[v] = g.V[k];
                    N[v] = g.N[k];
                    // a tangent along the slope's horizontal: good enough for the roofs' tiles
                    var tn = Mathf.Abs(g.N[k].Y) > 0.95f ? Vector3.Right : Vector3.Up.Cross(g.N[k]).Normalized();
                    T[v * 4] = tn.X; T[v * 4 + 1] = tn.Y; T[v * 4 + 2] = tn.Z; T[v * 4 + 3] = 1f;
                    var gt0 = g.Tint[k];
                    C[v] = new Color(gt0.R, gt0.G, gt0.B, 1f - ExtraOf(ch, g.Centre[k]) / 64f);
                    U[v] = g.Uv[k];
                    U2[v] = g.Uv2[k];
                    Cu[v * 4] = g.Paint[k]; Cu[v * 4 + 1] = g.Centre[k].X; Cu[v * 4 + 2] = -g.Centre[k].Y;
                    Cw[v * 4] = WoodOf(ch, g.Centre[k]);
                    I[oi++] = v;
                    ov++;
                }
            }
            // (near only: past 40 m no inside is laid to be seen through, the panes stay in the one surface, dark
            // glass, without a draw more)
            var res = new MeshArrays { Vertices = V, Normals = N, Tangents = T, Colors = C, Uv = U, Uv2 = U2, Custom0 = Cu, Custom1 = Cw, Custom2 = Cx, Indices = I };
            SplitFlora(res);
            res.Compressed = level != null;   // (the wild's: the mega pack's pieces alone, their own UVs)
            if (lod != 0) { if (res.Third != null) Compact(res); return res; }
            res = SplitGlass(res);
            res.Custom2 = null;   // (the panes only: the first surface without it)
            if (res.Third != null) Compact(res);
            return res;
        }

        /// <summary>The first surface without the vertices its triangles no longer use (the leaves and the panes gone to their
        /// own surfaces took theirs along).</summary>
        private static void Compact(MeshArrays m)
        {
            int n = m.Vertices.Length, k = 0;
            var to = new int[n];
            Array.Fill(to, -1);
            foreach (int i in m.Indices) if (to[i] < 0) to[i] = 0;
            for (int i = 0; i < n; i++) if (to[i] == 0) to[i] = k++;
            if (k == n) return;
            Vector3[] V = new Vector3[k], N = new Vector3[k];
            var C = new Color[k];
            Vector2[] U = new Vector2[k], U2 = new Vector2[k];
            float[] T = new float[k * 4], C0 = new float[k * 4];
            var C1 = m.Custom1 != null ? new byte[k * 4] : null;
            for (int i = 0; i < n; i++)
            {
                int j = to[i];
                if (j < 0) continue;
                V[j] = m.Vertices[i]; N[j] = m.Normals[i]; C[j] = m.Colors[i]; U[j] = m.Uv[i]; U2[j] = m.Uv2[i];
                Array.Copy(m.Tangents, i * 4, T, j * 4, 4);
                Array.Copy(m.Custom0, i * 4, C0, j * 4, 4);
                if (C1 != null) Array.Copy(m.Custom1, i * 4, C1, j * 4, 4);
            }
            for (int t = 0; t < m.Indices.Length; t++) m.Indices[t] = to[m.Indices[t]];
            m.Vertices = V; m.Normals = N; m.Colors = C; m.Uv = U; m.Uv2 = U2; m.Tangents = T; m.Custom0 = C0; m.Custom1 = C1;
        }

        /// <summary>Where a point of a bare or worn wall lies in its texture, 4 m a repeat: along the wall, down it, each house
        /// from a place of its own. (tw: the way along the wall, level.)</summary>
        public static Vector2 SkinUv(Vector3 p, Vector3 tw, NV centre)
        {
            uint h = Logic.Settlements.RichDecor.Draw(centre, 31);
            return new Vector2(p.Dot(tw) / 4f + (h & 63) / 64f, -p.Y / 4f + ((h >> 8) & 63) / 64f);
        }

        /// <summary>The mega pack's leaves (nets, ironwork: all that is cut out of the leaf atlas) moved to a third surface
        /// (MegaPack.FloraMerged), their vertices copied.</summary>
        private static void SplitFlora(MeshArrays m)
        {
            var I = m.Indices;
            static bool Leaf(float layer) => layer > MegaPack.FloraLayer;
            int n = 0;
            for (int t = 0; t + 2 < I.Length; t += 3) if (Leaf(m.Uv2[I[t]].X)) n += 3;
            if (n == 0) return;
            var keep = new int[I.Length - n];
            var map = new Dictionary<int, int>(n);
            var ix = new int[n];
            int k = 0, j = 0;
            for (int t = 0; t + 2 < I.Length; t += 3)
            {
                if (!Leaf(m.Uv2[I[t]].X)) { keep[k++] = I[t]; keep[k++] = I[t + 1]; keep[k++] = I[t + 2]; continue; }
                for (int e = 0; e < 3; e++)
                {
                    int v = I[t + e];
                    if (!map.TryGetValue(v, out int q)) map[v] = q = map.Count;
                    ix[j++] = q;
                }
            }
            int nv = map.Count;
            var f = new MeshArrays { Vertices = new Vector3[nv], Normals = new Vector3[nv], Colors = new Color[nv], Uv = new Vector2[nv], Uv2 = new Vector2[nv], Custom0 = new float[nv * 4], Indices = ix };
            foreach (var (v, q) in map)
            {
                f.Vertices[q] = m.Vertices[v]; f.Normals[q] = m.Normals[v]; f.Colors[q] = m.Colors[v]; f.Uv[q] = m.Uv[v]; f.Uv2[q] = m.Uv2[v];
                Array.Copy(m.Custom0, v * 4, f.Custom0, q * 4, 4);
            }
            m.Indices = keep;
            f.Compressed = true;   // (the leaf atlas's UVs: within one texture)
            m.Third = f;
        }

        private static int _woodDoorLeaf = int.MinValue;
        private static int WoodDoorLeaf => _woodDoorLeaf != int.MinValue ? _woodDoorLeaf : (_woodDoorLeaf = TownKit.Index("w_door_leaf"));

        /// <summary>Its window panes (layer 9: windows, lanterns, jars) moved to a second surface, see-through
        /// (TownKit.GlassMaterial, v98); their vertices copied, the first surface keeping its own.</summary>
        private static MeshArrays SplitGlass(MeshArrays m)
        {
            var I = m.Indices;
            static bool Glass(float layer) => MathF.Abs(layer - 9f) < 0.5f;
            int glass = 0;
            for (int t = 0; t + 2 < I.Length; t += 3) if (Glass(m.Uv2[I[t]].X)) glass++;
            if (glass == 0) return m;
            int n = glass * 3;
            var keep = new int[I.Length - n];
            var g = new MeshArrays
            {
                Vertices = new Vector3[n], Normals = new Vector3[n], Tangents = new float[n * 4], Colors = new Color[n],
                Uv = new Vector2[n], Uv2 = new Vector2[n], Custom0 = new float[n * 4], Indices = new int[n],
                Custom1 = m.Custom1 != null ? new byte[n * 4] : null,
                Custom2 = m.Custom2 != null ? new float[n * 4] : null,
            };
            int k = 0, j = 0;
            for (int t = 0; t + 2 < I.Length; t += 3)
            {
                if (!Glass(m.Uv2[I[t]].X)) { keep[k++] = I[t]; keep[k++] = I[t + 1]; keep[k++] = I[t + 2]; continue; }
                for (int e = 0; e < 3; e++)
                {
                    int v = I[t + e];
                    g.Vertices[j] = m.Vertices[v]; g.Normals[j] = m.Normals[v]; g.Colors[j] = m.Colors[v]; g.Uv[j] = m.Uv[v]; g.Uv2[j] = m.Uv2[v];
                    Array.Copy(m.Tangents, v * 4, g.Tangents, j * 4, 4);
                    Array.Copy(m.Custom0, v * 4, g.Custom0, j * 4, 4);
                    if (g.Custom1 != null) Array.Copy(m.Custom1, v * 4, g.Custom1, j * 4, 4);
                    if (g.Custom2 != null) Array.Copy(m.Custom2, v * 4, g.Custom2, j * 4, 4);
                    g.Indices[j] = j;
                    j++;
                }
            }
            m.Indices = keep;
            m.Second = g;
            return m;
        }

        private static float ExtraOf(KitChunk ch, NV centre) => ch.Extra != null && ch.Extra.Count > 0 && ch.Extra.TryGetValue(centre, out float e) ? e : 0f;

        /// <summary>A piece's own draw of boards (v109, KitInst.UOff): a whole run of twelve from where it stands (5 cm),
        /// so that two of one kind in a building (its doors, its stairs, its decks, its modules of wall) are not alike.</summary>
        public static float AutoU(Vector3 o)
        {
            uint h = unchecked((uint)(int)MathF.Round(o.X * 20f) * 73856093u ^ (uint)(int)MathF.Round(o.Y * 20f) * 19349663u ^ (uint)(int)MathF.Round(o.Z * 20f) * 83492791u);
            h ^= h >> 13; h = unchecked(h * 0x5bd1e995u); h ^= h >> 15;
            return h % 64u;
        }
        private static byte WoodOf(KitChunk ch, NV centre) => ch.Wood != null && ch.Wood.TryGetValue(centre, out byte w) ? w : ch.WoodBase;

        internal static float Pack(Color c)
        {
            int r = Math.Clamp((int)MathF.Round(c.R * 255f), 0, 255);
            int g = Math.Clamp((int)MathF.Round(c.G * 255f), 0, 255);
            int b = Math.Clamp((int)MathF.Round(c.B * 255f), 0, 255);
            return r * 65536 + g * 256 + b;
        }
    }
}
