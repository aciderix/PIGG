using System;
using System.Collections.Generic;
using System.Runtime.CompilerServices;
using TreasureDigger.Logic;

namespace TreasureDigger.World
{
    /// <summary>
    /// Natural props (v113, the player: « ajouter des pierres, rochers, bois etc. en nature qui fait vide ... et rivière
    /// mettre des rochers et pierres de manière naturelle ... quitte à faire des recherches dans de la doc scientifique »):
    /// rocks, stones, logs, stumps, branches and driftwood in a square patch (worker thread), deterministic, nothing
    /// stored. Two passes:
    ///  * the ground, a jittered grid as the plants': boulders on rocky slopes and most of all at the foot of steep
    ///    walls (talus: the largest blocks roll furthest, « downslope coarsening »), mossy boulders and fallen logs on the
    ///    forest floor (logs on a slope lie down it), stumps on the forest's edges, branches under the trees, driftwood
    ///    along the top of the beaches (the wrack line), along the shore;
    ///  * the rivers, walked down their centre line: the reach's form from its slope (Montgomery &amp; Buffington 1997):
    ///    cascades (&gt; 8 %) a jumble of boulders; step-pools (3-8 %) rows of boulders across the bed every 0.8 to 1.8
    ///    widths (Chin 1999: 0.43 to 2.4); plane beds (1.2-3 %) clusters of 3 to 5 stones round a key boulder, the small
    ///    ones on its upstream side (stoss deposits); pool-riffles (0.3-1.2 %) riffles every 5 to 7 widths (Leopold), a
    ///    scatter of cobbles, gravel on the bars of the inner banks; boulders at the foot of the outer banks of steep
    ///    reaches; logs lodged on the outer banks and the bar heads of the forest reaches, along the flow; boulders round
    ///    the plunge pools and at the foot of the falls.
    /// Rocks sink into the ground by a quarter of their height (a third in the beds), stand a little tilted with it.
    /// </summary>
    public static partial class PropPlacement
    {
        // VegSpecies.Habitat of the props
        public const int RRock = 30, RMoss = 31, RLog = 33, RStump = 34, RCobble = 35, RBranch = 36, RDrift = 37;

        private static readonly ConditionalWeakTable<RiverLine, double[]> Boxes = new();

        private sealed class Ctx
        {
            public VegetationPlacement.Result Res;
            public IReadOnlyList<VegSpecies> Sp;
            public int Layer;
            public double X0, Z0, Size;
            public TerrainSampler.Field Field;
            public int[] Rock = Array.Empty<int>(), Moss = Array.Empty<int>(), Log = Array.Empty<int>(), Cobble = Array.Empty<int>(), Drift = Array.Empty<int>();
            public int Rivers, Events, Tried, Placed, NoGround, Blocked;   // (TD_PROPLOG)
            public List<(double x, double z)> Mouths = new();               // the river mouths near the patch
        }

        public static VegetationPlacement.Result Place(IReadOnlyList<VegSpecies> species, int layer, double x0, double z0, double size, double spacing)
        {
            var res = new VegetationPlacement.Result { Instances = new List<float>[species.Count][] };
            for (int s = 0; s < species.Count; s++)
            {
                res.Instances[s] = new List<float>[species[s].Variants.Length];
                for (int v = 0; v < res.Instances[s].Length; v++) res.Instances[s][v] = new List<float>();
            }
            // (the ground pass looks for the walls above its points out to 56 m round the patch)
            var field = TerrainSampler.GetField(x0 - 64, z0 - 64, x0 + size + 64, z0 + size + 64);
            if (field.IsEmpty) return res;
            var c = new Ctx { Res = res, Sp = species, Layer = layer, X0 = x0, Z0 = z0, Size = size, Field = field };
            foreach (var isl in field.Islands)
            {
                if (isl.Hydro == null) continue;
                foreach (var r in isl.Hydro.Rivers)
                {
                    if (r.Still || r.Count < 2) continue;
                    int e = r.Count - 1;
                    if (r.W[e] > 1.5f) continue;   // (into a lake, not the sea)
                    if (r.X[e] > x0 - 600 && r.X[e] < x0 + size + 600 && r.Z[e] > z0 - 600 && r.Z[e] < z0 + size + 600) c.Mouths.Add((r.X[e], r.Z[e]));
                }
            }
            var rock = new List<int>(); var moss = new List<int>(); var log = new List<int>(); var cob = new List<int>(); var dr = new List<int>();
            for (int s = 0; s < species.Count; s++)
            {
                if (!species[s].Prop) continue;
                switch (species[s].Habitat)
                {
                    case RRock: rock.Add(s); break;
                    case RMoss: moss.Add(s); break;
                    case RLog: log.Add(s); break;
                    case RCobble: cob.Add(s); break;
                    case RDrift: dr.Add(s); break;
                }
            }
            c.Rock = rock.ToArray(); c.Moss = moss.ToArray(); c.Log = log.ToArray(); c.Cobble = cob.ToArray(); c.Drift = dr.ToArray();
            // the Blendworks trial (v123): its stones by its laws (PropPlacement.Blendworks.cs); the v113 props stay off
            // unless TD_PROPS=1
            if (WorldManager.BlendworksTrial) Blendworks(c);
            if (WorldManager.NoProps) return res;
            Ground(c, spacing);
            int nohy = 0;
            foreach (var isl in field.Islands)
            {
                var hy = isl.Hydro;
                if (hy == null) { nohy++; continue; }
                for (int ri = 0; ri < hy.Rivers.Count; ri++) River(c, hy.Rivers[ri], ri, isl.Gx * 7919 + isl.Gz);
                for (int fi = 0; fi < hy.Falls.Count; fi++) Fall(c, hy.Falls[fi], (uint)(fi * 2654435761u) ^ (uint)(isl.Gx * 31 + isl.Gz));
            }
            if (System.Environment.GetEnvironmentVariable("TD_PROPLOG") == "1" && (c.Events > 0 || nohy > 0))
                Godot.GD.Print($"[props] rivers of patch {layer} at {x0:0},{z0:0}: {c.Rivers} rivers near, {c.Events} events, {c.Tried} tried, {c.Placed} placed, {c.NoGround} off the ground, {c.Blocked} blocked, {nohy} islands without rivers yet");
            return res;
        }

        // ------------------------------------------------------------------ the ground

        // a ring of 8 points round a point (the hollows and ridges)
        private static readonly double[] RingX = { 1, 0.7071, 0, -0.7071, -1, -0.7071, 0, 0.7071 };
        private static readonly double[] RingZ = { 0, 0.7071, 1, 0.7071, 0, -0.7071, -1, -0.7071 };

        // the walls above a point: marching up its slope, the distances sampled (m)
        private static readonly float[] WallSteps = { 1.5f, 3f, 4.5f, 6f, 8f, 10f, 13f, 16f, 20f, 25f, 31f, 38f, 46f, 56f };

        private static void Ground(Ctx c, double spacing)
        {
            var sp = c.Sp;
            double x0 = c.X0, z0 = c.Z0, size = c.Size;
            const double g = 4.0;
            // the heights on a 4 m grid over the patch and round it (the walls above a point are looked for out to 56 m)
            double mg = c.Layer >= 7 ? 60.0 : 32.0;
            double gx0 = x0 - mg, gz0 = z0 - mg;
            int gn = (int)Math.Round((size + 2.0 * mg) / g) + 1;
            var gh = new float[gn * gn]; var gok = new bool[gn * gn]; var gwet = new float[gn * gn]; var gwl = new float[gn * gn]; var gbar = new float[gn * gn];
            var gisl = new int[gn * gn];
            for (int j = 0; j < gn; j++)
                for (int i = 0; i < gn; i++)
                {
                    int k = j * gn + i;
                    float hh = TerrainSampler.Sample(c.Field, gx0 + i * g, gz0 + j * g, true, out int dd, out var inf);
                    if (PlaceGrounds.Any) hh = PlaceGrounds.Adjust(gx0 + i * g, gz0 + j * g, hh);
                    gh[k] = hh; gok[k] = dd >= 0; gwet[k] = inf.Wet; gwl[k] = inf.WaterLevel; gbar[k] = inf.Bar; gisl[k] = dd;
                }
            float H(double x, double z)
            {
                double fx = Math.Clamp((x - gx0) / g, 0, gn - 1.0001), fz = Math.Clamp((z - gz0) / g, 0, gn - 1.0001);
                int ix = (int)fx, iz = (int)fz;
                float tx = (float)(fx - ix), tz = (float)(fz - iz);
                int k = iz * gn + ix;
                float a = gh[k] + (gh[k + 1] - gh[k]) * tx, b = gh[k + gn] + (gh[k + gn + 1] - gh[k + gn]) * tx;
                return a + (b - a) * tz;
            }
            // The wall above (x, z), up the slope (ux, uz): the first stretch steeper than 45 degrees, its foot dw metres
            // away and its height hw (up to where it eases under 35 degrees); hw 0 when none within 56 m.
            (float dw, float hw) Wall(double x, double z, float h, double ux, double uz)
            {
                float pd = 0f, ph = h;
                for (int q = 0; q < WallSteps.Length; q++)
                {
                    float d = WallSteps[q], hd = H(x + ux * d, z + uz * d);
                    if ((hd - ph) / (d - pd) > 1.0f)
                    {
                        float foot = ph, top = hd, dt = d;
                        for (int q2 = q + 1; q2 < WallSteps.Length; q2++)
                        {
                            float d2 = WallSteps[q2], h2 = H(x + ux * d2, z + uz * d2);
                            if ((h2 - top) / (d2 - dt) < 0.7f) break;
                            top = h2; dt = d2;
                        }
                        return (pd, top - foot);
                    }
                    pd = d; ph = hd;
                }
                return (99f, 0f);
            }
            int n = (int)Math.Round(size / spacing);
            double cell = size / n;
            float area = (float)(cell * cell);
            float snow = HydrologySystem.SnowLine(x0 + size / 2, z0 + size / 2);
            var w = new float[sp.Count];
            var occ = new Dictionary<long, List<(float x, float z, float r)>>();   // what is laid: no prop in another
            for (int j = 0; j < n; j++)
                for (int i = 0; i < n; i++)
                {
                    // (v116, after Visual Nature Studio's RenderFoliage: each try at a random place in the whole patch, not
                    // one per cell of a grid: the grid's evenness was what still read as « geometric »)
                    long pkx = (long)Math.Round(x0 / size), pkz = (long)Math.Round(z0 / size);
                    uint hsh = Hash(pkx * 7919 + j * n + i, pkz, (uint)(c.Layer * 104729 + 41));
                    double px = x0 + R(hsh, 1) * size, pz = z0 + R(hsh, 2) * size;
                    double fx = Math.Clamp((px - gx0) / g, 0, gn - 1.0001), fz = Math.Clamp((pz - gz0) / g, 0, gn - 1.0001);
                    int ix = (int)fx, iz = (int)fz;
                    int k00 = iz * gn + ix;
                    if (!gok[k00] || !gok[k00 + 1] || !gok[k00 + gn] || !gok[k00 + gn + 1]) continue;
                    float h = H(px, pz);
                    if (h < -1.2f) continue;   // (the blocks fallen from a sea cliff, down to 1.2 m under the water)
                    float wet = Math.Max(Math.Max(gwet[k00], gwet[k00 + 1]), Math.Max(gwet[k00 + gn], gwet[k00 + gn + 1]));
                    float wl = Math.Max(Math.Max(gwl[k00], gwl[k00 + 1]), Math.Max(gwl[k00 + gn], gwl[k00 + gn + 1]));
                    float bar = Math.Max(Math.Max(gbar[k00], gbar[k00 + 1]), Math.Max(gbar[k00 + gn], gbar[k00 + gn + 1]));
                    // (no prop in the rivers and lakes, their beds, their bars: the river pass has them)
                    if (wl > h - 0.4f) continue;
                    if (Blocked(px, pz)) continue;
                    float dhx = (H(px + 1.5, pz) - H(px - 1.5, pz)) / 3f, dhz = (H(px, pz + 1.5) - H(px, pz - 1.5)) / 3f;
                    float slope = MathF.Sqrt(dhx * dhx + dhz * dhz);
                    // The rockfalls (docs/recherches/decors_naturels.md): below a wall of hw metres, an apron of blocks out
                    // to ~0.4 hw from its foot, the small ones near the wall, the big ones rolled furthest (fall sorting);
                    // beyond it, a few lone blocks out to ~1.2 hw (the rockfall shadow, 27.5 degrees from the talus top).
                    double lgx = (H(px + 6, pz) - H(px - 6, pz)) / 12.0, lgz = (H(px, pz + 6) - H(px, pz - 6)) / 12.0;
                    double lgl = Math.Sqrt(lgx * lgx + lgz * lgz);
                    if (lgl < 0.05)
                    {
                        lgx = (H(px + 16, pz) - H(px - 16, pz)) / 32.0; lgz = (H(px, pz + 16) - H(px, pz - 16)) / 32.0;
                        lgl = Math.Sqrt(lgx * lgx + lgz * lgz);
                    }
                    float dw = 99f, hw = 0f;
                    if (lgl > 0.05) (dw, hw) = Wall(px, pz, h, lgx / lgl, lgz / lgl);
                    float apron = 0f, lone = 0f, rel = 1f;
                    if (hw >= 5f && slope < 1.0f)
                    {
                        rel = dw / Math.Clamp(0.4f * hw, 4f, 25f);
                        apron = 1f - Smooth(0.85f, 1.1f, rel);
                        lone = Smooth(0.85f, 1.1f, rel) * (1f - Smooth(1.6f, 3.0f, rel));
                    }
                    // the beach: under the top of the island's sand (the terrain shader's beach_top, sea_level + step x
                    // beach scale, ~0.5 to 1 m); the high-tide line in its middle, the storm line at its top
                    var surf = c.Field.Islands[gisl[k00]].Surface;
                    float sandTop = surf.stepHeight * surf.beachScale;
                    // (beaches up to 30 % steep; the storm line up against the vegetation, a little above the sand)
                    bool beach = slope < 0.3f && h > 0.35f * sandTop && h < 1.4f * sandTop;
                    // the swash zone and below: only the blocks fallen from a cliff, down into the water; elsewhere not
                    // in the river beds and banks
                    bool shore = h < 0.3f * sandTop;
                    if (shore ? apron < 0.3f : wet > 0.12f || bar > 0.1f) continue;
                    float forest = VegetationPlacement.ForestMask(px, pz);
                    float alt = h / snow;
                    float rocky = Smooth(0.5f, 0.95f, slope) * (1f - Smooth(1.35f, 1.9f, slope));
                    float clump = Smooth(0.32f, 0.68f, NoiseTextures.LatticeNoise(px / 36.0 + 5.0, pz / 36.0 + 11.0, 2));
                    // Hollows and ridges (Visual Nature Studio's « relative elevation »: the ground against the mean of a
                    // ring 24 m round): dead wood, branches and mossy boulders gather in the hollows, the gullies, the
                    // valley floors (where they slide, roll and stay damp); bare rocks stand out on spurs and ridges.
                    float ring = 0f;
                    for (int a = 0; a < 8; a++) ring += H(px + RingX[a] * 24.0, pz + RingZ[a] * 24.0);
                    float relEl = h - ring / 8f;
                    float hollow = Smooth(0.4f, 2.5f, -relEl), ridge = Smooth(0.4f, 2.5f, relEl);
                    // size zones (VNS's height textures): fields of big blocks, others of small stones, not each its own
                    float sizeZone = 0.75f + 0.5f * NoiseTextures.LatticeNoise(px / 60.0 + 31.0, pz / 60.0 + 17.0, 2);
                    float highland = 0.35f + 0.65f * Smooth(0.06f, 0.4f, alt);
                    // near the places: the dead wood gathered for the fire (out to ~1 km), the stones cleared from the
                    // fields and gardens, the woodcutters' stumps
                    float dPlace = (float)Math.Min(PlaceGrounds.Distance(px, pz), 1e5);
                    if (dPlace <= 0f) continue;   // (none in the places themselves: their walkways, gardens, stilts)
                    float gathered = 0.08f + 0.92f * Smooth(150f, 1000f, dPlace);
                    float cleared = 0.2f + 0.8f * Smooth(50f, 400f, dPlace);
                    float felled = 0.15f + 1.6f * (1f - Smooth(300f, 1500f, dPlace));
                    float total = 0f;
                    for (int s = 0; s < sp.Count; s++)
                    {
                        var p = sp[s];
                        float ws = 0f;
                        if (p.Prop && p.Layer == c.Layer && h <= snow * 1.1f && (!shore || p.Habitat == RRock))
                            switch (p.Habitat)
                            {
                                case RRock:   // open rocky slopes; the rockfalls below the walls (heaped at a sea cliff's foot)
                                    ws = p.Density * (rocky * highland * (0.25f + 0.75f * clump) * cleared * (0.45f + 1.1f * ridge) + (shore ? 2.4f : 1.6f) * apron + 0.3f * lone) * (1f - 0.65f * forest);
                                    if (h < 4f && apron + lone < 0.2f) ws = 0f;
                                    break;
                                case RMoss:   // the forest floor, its rocky parts most
                                    ws = p.Density * Smooth(0.45f, 0.85f, forest) * (0.35f + 0.65f * clump) * (0.4f + 0.6f * Math.Max(rocky, apron)) * (1f - Smooth(0.9f, 1.3f, slope)) * (0.3f + 0.7f * cleared) * (0.55f + 0.9f * hollow);
                                    break;
                                case RLog:    // fallen trees in the forest, gathered near the places
                                    ws = p.Density * Smooth(0.5f, 0.85f, forest) * (1f - Smooth(0.55f, 0.85f, slope)) * (h > 6f ? 1f : 0f) * gathered * (0.4f + 1.4f * hollow);
                                    break;
                                case RStump:  // the forest's edges, felled near the places
                                    ws = p.Density * Smooth(0.3f, 0.5f, forest) * (1f - Smooth(0.6f, 0.85f, forest)) * (1f - Smooth(0.4f, 0.6f, slope)) * felled;
                                    break;
                                case RBranch: // under the trees
                                    ws = p.Density * Smooth(0.4f, 0.8f, forest) * (1f - Smooth(0.6f, 0.9f, slope)) * (0.25f + 0.75f * gathered) * (0.6f + 0.8f * hollow);
                                    break;
                                case RCobble: // the rockfalls' small stones, near their wall most; a few in the grass
                                    ws = p.Density * (1.2f * apron * (1.3f - 0.9f * Math.Min(rel, 1f)) + (0.3f * rocky * clump + 0.04f * clump * highland) * (0.6f + 0.8f * ridge)) * (1f - 0.5f * forest);
                                    break;
                                case RDrift:  // the wrack lines at the top of the beaches, more near the river mouths
                                    // (the forest mask says nothing of the sand: no factor of it)
                                    if (beach)
                                        ws = p.Density * Smooth(0.35f, 0.7f, NoiseTextures.LatticeNoise(px / 23.0 + 71.0, pz / 23.0 + 3.0, 2))
                                             * (1f + 2f * MathF.Exp(-MouthDist(c, px, pz) / 150f));
                                    break;
                            }
                        w[s] = ws;
                        total += ws;
                    }
                    if (total <= 0f) continue;
                    // patchy, not even (Feoul's layered noise): rich places and bare ones, at two scales; the rockfalls
                    // follow their walls whatever the patch
                    float n1 = NoiseTextures.LatticeNoise(px / 90.0 + 13.0, pz / 90.0 + 7.0, 2), n2 = NoiseTextures.LatticeNoise(px / 28.0 + 3.0, pz / 28.0 + 41.0, 2);
                    float patch = Math.Max(0.15f + 1.7f * Smooth(0.3f, 0.75f, n1) * (0.55f + 0.45f * n2), apron);
                    float pick = R(hsh, 4) * total;
                    int chosen = -1;
                    for (int s = 0; s < sp.Count; s++) { pick -= w[s]; if (pick <= 0f) { chosen = s; break; } }
                    if (chosen < 0) continue;
                    var spc = sp[chosen];
                    // (a group of 1 + its mean members for one chance: as many props as before, gathered)
                    float members = GroupMean(spc.Habitat, apron, lone);
                    if (R(hsh, 3) > total * area * patch / (1f + members)) continue;
                    int v = (int)(R(hsh, 5) * spc.Variants.Length) % spc.Variants.Length;
                    // driftwood: small pieces on the high-tide line, whole trunks on the storm line against the vegetation
                    // (its variants: two branches, then two trunks)
                    bool trunk = false;
                    if (spc.Habitat == RDrift && spc.Variants.Length >= 4)
                    {
                        trunk = h > 0.8f * sandTop && R(hsh, 10) < 0.55f;
                        v = (trunk ? 2 : 0) + (int)(R(hsh, 5) * 2f) % 2;
                    }
                    float rot = R(hsh, 6) * MathF.Tau;
                    float want;   // its size: the longest horizontal side (m)
                    switch (spc.Habitat)
                    {
                        case RRock:
                            want = apron > 0.3f ? (0.35f + 1.5f * Math.Min(rel, 1f)) * (0.7f + 0.6f * R(hsh, 7))
                                 : lone > 0.3f ? 1.1f + 1.4f * R(hsh, 7)
                                 : (0.5f + 1.0f * R(hsh, 7)) * sizeZone;
                            if (h < 0.2f) want = Math.Max(want, (0.2f - h + 0.25f * R(hsh, 11)) / 0.7f);   // (in the water: big enough to show)
                            break;
                        case RMoss: want = (0.7f + 1.4f * R(hsh, 7)) * sizeZone; break;
                        case RCobble: want = 0.12f + 0.3f * R(hsh, 7); break;
                        case RDrift: want = trunk ? 3.0f + 2.5f * R(hsh, 7) : 0.6f + 1.0f * R(hsh, 7); break;
                        default: want = spc.VSize[v] * (spc.ScaleMin + (spc.ScaleMax - spc.ScaleMin) * R(hsh, 7)); break;
                    }
                    // trees fall down the slope two times in three (the rest as the wind threw them); driftwood along the shore
                    float down = MathF.Atan2(dhz, dhx);
                    if ((spc.Habitat == RLog || spc.Habitat == RBranch) && slope > 0.15f && R(hsh, 9) < 0.65f) rot = down + (R(hsh, 8) - 0.5f) * 1.05f;
                    if (spc.Habitat == RDrift && slope > 0.005f) rot = down + MathF.PI / 2f + (R(hsh, 8) - 0.5f) * 0.9f;
                    if (Taken(occ, px, pz, want)) continue;
                    Occupy(occ, px, pz, want);
                    Emit(c, chosen, v, px, pz, h, rot, want, -dhx, dhz);
                    // The group round it (ProtonScatter's clusterize, Feoul's tiers): smaller ones round the first (sizes
                    // in a power law: many small, few big), in a disc stretched along the ground's grain (down a talus,
                    // along a shore, side by side for a fall of trees), never one in another.
                    int nm = (int)MathF.Floor(members * 2f * R(hsh, 12) + 0.5f);
                    if (nm <= 0) continue;
                    float gdir, gst;
                    switch (spc.Habitat)
                    {
                        case RDrift: gdir = rot; gst = 2.2f; break;                                    // along the shore
                        case RLog: gdir = rot + MathF.PI / 2f; gst = 1.4f; break;                      // side by side
                        case RRock when apron > 0.3f || slope > 0.3f: gdir = down; gst = 1.7f; break;   // down the slope
                        default: gdir = R(hsh, 13) * MathF.Tau; gst = 1.2f; break;
                    }
                    float cd = MathF.Cos(gdir), sd = MathF.Sin(gdir);
                    for (int q = 0; q < nm; q++)
                    {
                        uint hq = hsh * 2654435761u + (uint)(q + 1) * 40503u;
                        float qs = spc.Habitat == RLog ? want * (0.75f + 0.35f * R(hq, 3)) : want * (0.22f + 0.6f * MathF.Pow(R(hq, 3), 1.6f));
                        double ang = R(hq, 1) * Math.Tau, dist = (want * 0.5 + qs * 0.5) * (1.0 + 1.5 * R(hq, 2));
                        double ax = Math.Cos(ang) * dist * gst, az = Math.Sin(ang) * dist / Math.Sqrt(gst);
                        double qx = px + ax * cd - az * sd, qz = pz + ax * sd + az * cd;
                        if (qx < x0 || qx >= x0 + size || qz < z0 || qz >= z0 + size) continue;   // (its patch only)
                        float qh = H(qx, qz);
                        if (qh < -1.2f || Blocked(qx, qz)) continue;
                        if (spc.Habitat == RDrift ? qh < 0.3f * sandTop || qh > 1.5f * sandTop
                            : spc.Habitat == RRock ? qh < 0.3f * sandTop && apron < 0.3f : qh < 0.3f * sandTop) continue;   // (driftwood on its sand, the rest off the swash)
                        if (spc.Habitat == RRock && qh < 0.2f) qs = Math.Max(qs, (0.2f - qh + 0.2f) / 0.7f);
                        if (Taken(occ, qx, qz, qs)) continue;
                        int qv = (int)(R(hq, 5) * spc.Variants.Length) % spc.Variants.Length;
                        if (spc.Habitat == RDrift && spc.Variants.Length >= 4) qv = (trunk && R(hq, 6) < 0.5f ? 2 : 0) + (int)(R(hq, 5) * 2f) % 2;
                        if (spc.Habitat == RDrift && qv < 2) qs = 0.5f + 0.9f * R(hq, 3);
                        float qrot = spc.Habitat is RLog or RDrift or RBranch ? rot + (R(hq, 4) - 0.5f) * 0.7f : R(hq, 4) * MathF.Tau;
                        Occupy(occ, qx, qz, qs);
                        Emit(c, chosen, qv, qx, qz, qh, qrot, qs, -dhx, dhz);
                    }
                }
        }

        /// <summary>The mean number of smaller ones round a prop of a kind (its group: heaps of fallen blocks, a few stones
        /// round a boulder, a fall of trees, a tangle of driftwood).</summary>
        private static float GroupMean(int habitat, float apron, float lone) => habitat switch
        {
            RRock => apron > 0.3f ? 3.0f : lone > 0.3f ? 0.4f : 1.6f,
            RMoss => 1.5f,
            RLog => 0.6f,
            RStump => 0.15f,
            RBranch => 1.0f,
            RCobble => 2.5f,
            RDrift => 1.8f,
            _ => 0f,
        };

        // the props laid in a patch, on a 2.5 m grid: a prop's footprint is 0.42 of its size; two may touch, not overlap
        private const float OccCell = 2.5f;

        private static long OccKey(int i, int j) => ((long)i << 32) ^ (uint)j;

        private static bool Taken(Dictionary<long, List<(float x, float z, float r)>> occ, double x, double z, float size)
        {
            float r = 0.42f * size;
            int ci = (int)Math.Floor(x / OccCell), cj = (int)Math.Floor(z / OccCell), span = 1 + (int)(r / OccCell) + 1;
            for (int dj = -span; dj <= span; dj++)
                for (int di = -span; di <= span; di++)
                    if (occ.TryGetValue(OccKey(ci + di, cj + dj), out var l))
                        foreach (var (ox, oz, orr) in l)
                        {
                            float dx = (float)x - ox, dz = (float)z - oz, m = (r + orr) * 0.85f;
                            if (dx * dx + dz * dz < m * m) return true;
                        }
            return false;
        }

        private static void Occupy(Dictionary<long, List<(float x, float z, float r)>> occ, double x, double z, float size)
        {
            long key = OccKey((int)Math.Floor(x / OccCell), (int)Math.Floor(z / OccCell));
            if (!occ.TryGetValue(key, out var l)) occ[key] = l = new List<(float, float, float)>(2);
            l.Add(((float)x, (float)z, 0.42f * size));
        }

        /// <summary>Metres to the nearest river mouth (the driftwood's source), 1e6 when none near.</summary>
        private static float MouthDist(Ctx c, double x, double z)
        {
            double best = 1e12;
            foreach (var (mx, mz) in c.Mouths) best = Math.Min(best, (mx - x) * (mx - x) + (mz - z) * (mz - z));
            return (float)Math.Min(Math.Sqrt(best), 1e6);
        }

        // ------------------------------------------------------------------ the rivers

        private static double[] Box(RiverLine r) => Boxes.GetValue(r, rl =>
        {
            double a = double.MaxValue, b = double.MaxValue, cc = double.MinValue, d = double.MinValue;
            float wmax = 0f;
            for (int i = 0; i < rl.Count; i++)
            {
                a = Math.Min(a, rl.X[i]); b = Math.Min(b, rl.Z[i]); cc = Math.Max(cc, rl.X[i]); d = Math.Max(d, rl.Z[i]);
                wmax = Math.Max(wmax, rl.Width[i]);
            }
            return new[] { a - wmax, b - wmax, cc + wmax, d + wmax };
        });

        private static void River(Ctx c, RiverLine r, int ri, int isl)
        {
            if (r.Still || r.Count < 2) return;
            var bx = Box(r);
            double m = 4.0;
            if (bx[2] < c.X0 - m || bx[0] > c.X0 + c.Size + m || bx[3] < c.Z0 - m || bx[1] > c.Z0 + c.Size + m) return;
            c.Rivers++;
            float len = r.Along[r.Count - 1];
            int k = 0;
            float a = 0f;
            int ev = 0;
            while (a < len && ev < 200000)
            {
                ev++;
                while (k < r.Count - 2 && r.Along[k + 1] <= a) k++;
                float seg = Math.Max(r.Along[k + 1] - r.Along[k], 1e-3f);
                float t = Math.Clamp((a - r.Along[k]) / seg, 0f, 1f);
                double px = r.X[k] + (r.X[k + 1] - r.X[k]) * t, pz = r.Z[k] + (r.Z[k + 1] - r.Z[k]) * t;
                float W = Math.Max(1.2f, r.Width[k] + (r.Width[k + 1] - r.Width[k]) * t);
                float S = Math.Max(0f, r.Slope[k] + (r.Slope[k + 1] - r.Slope[k]) * t);
                float C = r.Curv[k] + (r.Curv[k + 1] - r.Curv[k]) * t;
                float lvl = r.W[k] + (r.W[k + 1] - r.W[k]) * t;
                double tx = r.X[k + 1] - r.X[k], tz = r.Z[k + 1] - r.Z[k];
                double tl = Math.Sqrt(tx * tx + tz * tz);
                if (tl < 1e-6) { a += 2f; continue; }
                tx /= tl; tz /= tl;
                uint hsh = Hash(isl * 131 + ri, (long)MathF.Round(a * 4f), 0x51ed27u);
                // the event's spacing from the reach's form (the walk from the source: the same events whatever the patch)
                float L;
                int form;
                if (S >= 0.08f) { form = 0; L = 0.55f * W + 1.2f; }
                else if (S >= 0.03f) { form = 1; L = W * (0.8f + 1.0f * R(hsh, 1)) * Math.Clamp(0.05f / S, 0.6f, 1.3f); }   // (closer as it steepens)
                else if (S >= 0.012f) { form = 2; L = W * (3f + 3f * R(hsh, 1)); }
                else if (S >= 0.003f) { form = 3; L = W * (5f + 2f * R(hsh, 1)); }
                else { form = 4; L = W * (7f + 5f * R(hsh, 1)); }
                L = Math.Max(L, 2.5f);
                double reach = W * 1.2 + 4.0;
                if (px > c.X0 - reach && px < c.X0 + c.Size + reach && pz > c.Z0 - reach && pz < c.Z0 + c.Size + reach)
                {
                    c.Events++;
                    RiverEvent(c, form, px, pz, tx, tz, W, S, C, lvl, hsh);
                }
                a += L;
            }
        }

        /// <summary>One event of a river walk at (px, pz), the flow along (tx, tz), its width W, slope S, curvature C.</summary>
        private static void RiverEvent(Ctx c, int form, double px, double pz, double tx, double tz, float W, float S, float C, float lvl, uint hsh)
        {
            double lx = -tz, lz = tx;   // left of the flow
            float forest = VegetationPlacement.ForestMask(px, pz);
            var big = forest > 0.55f && c.Moss.Length > 0 ? c.Moss : c.Rock;
            // across the bed at o (left +) and along it at u (downstream +)
            void At(int[] kinds, double o, double u, float want, uint hh, bool log = false, float yaw = float.NaN, float rest = float.NaN)
            {
                if (kinds.Length == 0) return;
                double x = px + lx * o + tx * u, z = pz + lz * o + tz * u;
                // (this patch's layer and square only: the walk runs for each, the samples are what costs)
                if (x < c.X0 || x >= c.X0 + c.Size || z < c.Z0 || z >= c.Z0 + c.Size) return;
                int s = kinds[(int)(R(hh, 11) * kinds.Length) % kinds.Length];
                var sp = c.Sp[s];
                if (sp.Layer != c.Layer) return;
                c.Tried++;
                int v = (int)(R(hh, 12) * sp.Variants.Length) % sp.Variants.Length;
                float rot = float.IsNaN(yaw) ? R(hh, 13) * MathF.Tau : yaw;
                float h = TerrainSampler.Sample(c.Field, x, z, true, out int dd, out _);
                if (dd < 0) { c.NoGround++; return; }
                if (!float.IsNaN(rest)) h = rest;   // (a trunk across a torrent: on its banks, not on its bed)
                if (Blocked(x, z)) { c.Blocked++; return; }
                // (the game's water hides what it covers: a boulder stands 20 to 45 cm out of it, as in a real torrent,
                // else it is not laid (a deep pool); gravel only where the bed is bare: the bars, the edges)
                float depth = lvl - h;
                if (kinds == c.Cobble && depth > 0.12f) return;
                if (!log && kinds != c.Cobble && depth > -0.3f)
                {
                    float need = (Math.Max(depth, 0f) + 0.2f + 0.25f * R(hh, 14)) / 0.67f;
                    if (need > 2.8f) return;
                    want = Math.Max(want, need);
                }
                c.Placed++;
                Emit(c, s, v, x, z, h, rot, want, 0f, 0f, bed: !log);
            }
            float flowYaw = MathF.Atan2((float)tz, (float)tx);
            int outer = C > 0f ? -1 : 1;   // turning left: the outer bank on the right
            float bend = MathF.Abs(C) * W;
            switch (form)
            {
                case 0:
                {
                    // cascade: a jumble of boulders over the whole bed, heaped round one or two key stones (the biggest,
                    // which the floods cannot move), the smaller ones jammed against them
                    float D = Math.Clamp(0.32f * W, 0.8f, 1.8f);
                    int nk = 1 + (R(hsh, 2) < 0.45f ? 1 : 0);
                    for (int kk = 0; kk < nk; kk++)
                    {
                        uint hk = hsh * 2654435761u + (uint)kk * 977u;
                        double ko = (R(hk, 3) - 0.5) * W * 0.8, ku = (R(hk, 4) - 0.5) * W * 0.6;
                        float kd = D * (0.9f + 0.5f * R(hk, 5));
                        At(big, ko, ku, kd, hk);
                        int ns = 2 + (int)(R(hk, 6) * 4f);
                        for (int i = 0; i < ns; i++)
                        {
                            uint hh = hk * 40503u + (uint)i;
                            double ang = R(hh, 1) * Math.Tau, rr = kd * (0.55 + 0.8 * R(hh, 2));
                            At(R(hh, 7) < 0.7f ? big : c.Cobble, ko + Math.Sin(ang) * rr, ku + Math.Cos(ang) * rr * 0.7,
                               R(hh, 7) < 0.7f ? kd * (0.3f + 0.45f * MathF.Pow(R(hh, 3), 1.5f)) : 0.2f + 0.3f * R(hh, 3), hh);
                        }
                    }
                    break;
                }
                case 1:
                {
                    // step: a line of boulders across the bed, never straight (a little askew, bowed one way or the
                    // other), stones of every size jammed side by side from one bank, a gap here and there, the biggest
                    // (the key stone) somewhere along it; cobbles in its pool
                    float D = Math.Clamp(0.32f * W, 0.5f, 1.3f);
                    double skew = (R(hsh, 7) - 0.5) * 0.9, bow = (R(hsh, 8) - 0.5) * 0.35 * W;
                    double o = -W / 2.0 + D * 0.3 * R(hsh, 9);
                    int key = (int)(R(hsh, 10) * 4f);
                    for (int i = 0; o < W / 2.0 && i < 24; i++)
                    {
                        uint hh = hsh * 2654435761u + (uint)i;
                        float d = D * (i == key ? 1.25f + 0.25f * R(hh, 5) : 0.45f + 0.65f * MathF.Pow(R(hh, 5), 1.3f));
                        double q = 2.0 * o / W;
                        if (R(hh, 2) > 0.16f)
                            At(big, o, o * skew + bow * (1.0 - q * q) + (R(hh, 4) - 0.5) * D * 0.45, d, hh);
                        o += d * (0.75 + 0.45 * R(hh, 6));
                    }
                    for (int i = 0; i < 2; i++) { uint hh = hsh * 40503u + (uint)i; At(c.Cobble, (R(hh, 3) - 0.5) * W * 0.8, 0.5 * W + R(hh, 4) * 0.4 * W, 0.15f + 0.25f * R(hh, 5), hh); }
                    break;
                }
                case 2:
                {
                    // plane bed: a cluster round a key boulder, its smaller stones on its upstream side (stoss)
                    float D = Math.Clamp(0.25f * W, 0.4f, 1.0f);
                    double o0 = (R(hsh, 3) - 0.5) * W * 0.6;
                    At(big, o0, 0, D * (0.85f + 0.3f * R(hsh, 4)), hsh);
                    int ns = 2 + (int)(R(hsh, 5) * 3f);
                    for (int i = 0; i < ns; i++)
                    {
                        uint hh = hsh * 2654435761u + (uint)i;
                        double ang = (R(hh, 6) - 0.5) * 2.2;   // within ~63 degrees of upstream
                        double rr = D * (0.7 + 0.5 * R(hh, 7));
                        At(R(hh, 8) < 0.4f ? big : c.Cobble, o0 + Math.Sin(ang) * rr, -Math.Cos(ang) * rr, R(hh, 8) < 0.4f ? D * (0.4f + 0.2f * R(hh, 9)) : 0.18f + 0.25f * R(hh, 9), hh);
                    }
                    // the outer bank's toe
                    if (R(hsh, 10) < 0.5f + bend) At(big, outer * (W / 2.0 + 0.2 * D), (R(hsh, 14) - 0.5) * W, D * (0.8f + 0.5f * R(hsh, 15)), hsh ^ 0x9e3779b9u);
                    break;
                }
                case 3:
                {
                    // riffle: cobbles across, sometimes a boulder; gravel on the inner bar of a bend
                    int nc = 4 + (int)(R(hsh, 2) * 5f);
                    for (int i = 0; i < nc; i++) { uint hh = hsh * 40503u + (uint)i; At(c.Cobble, (R(hh, 3) - 0.5) * W * 0.9, (R(hh, 4) - 0.5) * W * 0.8, 0.14f + 0.22f * R(hh, 5), hh); }
                    if (R(hsh, 6) < 0.3f) At(big, (R(hsh, 7) - 0.5) * W * 0.5, 0, Math.Clamp(0.2f * W, 0.35f, 0.75f), hsh ^ 0x7f4a7c15u);
                    if (bend > 0.06f)
                    {
                        int ng = 5 + (int)(R(hsh, 8) * 6f);
                        for (int i = 0; i < ng; i++)
                        {
                            uint hh = hsh * 69069u + (uint)i;
                            At(c.Cobble, -outer * (W * 0.5 + R(hh, 3) * W * 0.4), (R(hh, 4) - 0.5) * W * 1.5, 0.1f + 0.2f * R(hh, 5), hh);
                        }
                    }
                    break;
                }
            }
            // large wood in the forest reaches (not near the places: gathered): lodged on the outer bank, or on the head of
            // the inner bar, along the flow; in a small torrent, a trunk longer than its bed is wide stays across it, on
            // both banks (a key piece of its steps)
            float gathered = 0.08f + 0.92f * Smooth(150f, 1000f, (float)Math.Min(PlaceGrounds.Distance(px, pz), 1e5));
            if (form >= 1 && form <= 4 && forest > 0.5f && c.Log.Length > 0 && R(hsh, 20) < 0.22f * Smooth(0.5f, 0.9f, forest) * gathered)
            {
                if (W < 4.5f && form <= 2 && R(hsh, 25) < 0.4f)
                {
                    double bx1 = px + lx * (W * 0.5 + 0.6), bz1 = pz + lz * (W * 0.5 + 0.6), bx2 = px - lx * (W * 0.5 + 0.6), bz2 = pz - lz * (W * 0.5 + 0.6);
                    float b1 = TerrainSampler.Sample(c.Field, bx1, bz1, true, out int d1, out _), b2 = TerrainSampler.Sample(c.Field, bx2, bz2, true, out int d2, out _);
                    if (d1 >= 0 && d2 >= 0 && Math.Min(b1, b2) > lvl + 0.15f)
                        At(c.Log, (R(hsh, 26) - 0.5) * 0.4, 0, Math.Min(W * 1.5f + 1.2f, 5.5f), hsh ^ 0x68e31da4u, log: true,
                           yaw: flowYaw + MathF.PI / 2f + (R(hsh, 27) - 0.5f) * 0.6f, rest: Math.Min(b1, b2) + 0.1f);
                }
                else
                {
                    bool onBar = form >= 3 && bend > 0.06f && R(hsh, 21) < 0.5f;
                    double o = onBar ? -outer * (W * 0.5 + 1.0) : outer * (W * 0.5 - 0.3);
                    At(c.Log, o, (R(hsh, 22) - 0.5) * W, 3.0f + 2.5f * R(hsh, 23), hsh ^ 0x2545f491u, log: true, yaw: flowYaw + (R(hsh, 24) - 0.5f) * 0.7f);
                }
            }
        }

        /// <summary>Boulders round a plunge pool (not on its lip's side) and at the foot of its walls.</summary>
        private static void Fall(Ctx c, Waterfall f, uint seed)
        {
            double cx = f.PoolX, cz = f.PoolZ;
            float rr = Math.Max(f.PoolR, 2f);
            if (cx < c.X0 - rr - 6 || cx > c.X0 + c.Size + rr + 6 || cz < c.Z0 - rr - 6 || cz > c.Z0 + c.Size + rr + 6) return;
            var big = c.Moss.Length > 0 && VegetationPlacement.ForestMask(cx, cz) > 0.55f ? c.Moss : c.Rock;
            if (big.Length == 0) return;
            float D = Math.Clamp(0.22f * rr, 0.7f, 2.2f);
            int n = Math.Clamp((int)(MathF.Tau * rr / (1.6f * D)), 4, 28);
            double lipAng = Math.Atan2(f.LipZ - cz, f.LipX - cx);
            for (int i = 0; i < n; i++)
            {
                uint hh = seed * 2654435761u + (uint)i;
                double ang = lipAng + Math.PI * 0.35 + (i + R(hh, 1) * 0.6) / n * Math.PI * 1.3;   // away from the curtain
                double rad = rr * (0.92 + 0.25 * R(hh, 2));
                double x = cx + Math.Cos(ang) * rad, z = cz + Math.Sin(ang) * rad;
                if (Blocked(x, z)) continue;
                float h = TerrainSampler.Sample(c.Field, x, z, true, out int dd, out _);
                if (dd < 0) continue;
                int s = big[(int)(R(hh, 3) * big.Length) % big.Length];
                var sp = c.Sp[s];
                Emit(c, s, (int)(R(hh, 4) * sp.Variants.Length) % sp.Variants.Length, x, z, h, R(hh, 5) * MathF.Tau, D * (0.6f + 0.7f * R(hh, 6)), 0f, 0f, bed: true);
            }
        }

        // ------------------------------------------------------------------ shared

        private static bool Blocked(double x, double z) =>
            SettlementMask.Blocks(x, z) || PlaceGrounds.BlocksVegetation(x, z) || DigState.IsDugAt(x, z) || PlaceGrounds.Crowded(x, z, 2.5f);

        /// <summary>One prop at (x, z) on ground h, turned by rot, its longest side want metres; in the patch only.</summary>
        private static void Emit(Ctx c, int s, int v, double x, double z, float h, float rot, float want, float nx, float nz, bool bed = false, float sinkShare = -1f)
        {
            var sp = c.Sp[s];
            if (sp.Layer != c.Layer) return;
            if (x < c.X0 || x >= c.X0 + c.Size || z < c.Z0 || z >= c.Z0 + c.Size) return;
            float size = Math.Max(sp.VSize[v], 0.02f);
            float scale = Math.Clamp(want / size, sinkShare >= 0f ? 0.05f : 0.2f, 12f);   // (Blendworks' pieces are 1 m: its 12 cm stones)
            // sunk: rocks by a quarter of their height (a third in a river bed), wood by a sixth; or as asked (Blendworks)
            float sink = sinkShare >= 0f ? sinkShare : sp.Habitat is RLog or RBranch or RDrift or RStump ? 0.15f : bed ? 0.33f : 0.25f;
            float y = h - sp.VHeight[v] * scale * sink;
            var list = c.Res.Instances[s][v];
            list.Add((float)(x - c.X0));
            list.Add(y);
            list.Add((float)-(z - c.Z0));
            list.Add(rot);
            list.Add(scale);
            list.Add(nx);
            list.Add(nz);
            c.Res.Count++;
        }

        private static float Smooth(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }

        private static uint Hash(long x, long z, uint seed)
        {
            unchecked
            {
                ulong h = (ulong)x * 0x9E3779B97F4A7C15UL ^ (ulong)z * 0xC2B2AE3D27D4EB4FUL ^ seed * 0x165667B19E3779F9UL;
                h ^= h >> 31; h *= 0xBF58476D1CE4E5B9UL; h ^= h >> 29;
                return (uint)(h >> 16);
            }
        }

        private static float R(uint h, uint k)
        {
            unchecked
            {
                uint v = h ^ (k * 0x9E3779B9u);
                v ^= v >> 16; v *= 0x7feb352du; v ^= v >> 15; v *= 0x846ca68bu; v ^= v >> 16;
                return (v & 0xFFFFFF) / 16777216f;
            }
        }
    }
}
