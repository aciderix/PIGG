using System;
using System.Collections.Generic;
using System.Text.Json;
using Godot;
using TreasureDigger.Logic.Settlements;

namespace TreasureDigger.World
{
    /// <summary>
    /// The boards of the kit's two wood textures (planks, layer 3; dark wood, layer 4), as tools/textures/textures.py
    /// found them (assets/town_kit/wood_boards.json): each board's stretches between joints, and a board's width. A
    /// face of wood the game lays itself (bridges, decks, the eaves' boards) no wider than a board is laid in one of
    /// them, its grain along its length, as tools/kit/town_kit.py lays the kit's pieces: the joints drawn on the
    /// texture showed across a rail or along a post otherwise (the player, November 2026).
    /// </summary>
    public static class KitWood
    {
        // ---- The planks' upkeep (v109, the player on v108: « faudra qualifier les différents endroits, savoir ce qui
        // est entretenu ou pas (la ville, quartier pauvre ou riche par exemple, ou contrebandiers) » ; « planches plus ou
        // moins neuves suivant le standing » ; « uniformiser »): one kind of plank a place, a quarter in the port, the
        // same for all its buildings and its walkways, piers and decks (no longer a little of each building's own: the
        // huts of a village on stilts came out of two woods, its walkways of a third), a landmark's a step better, a
        // shed's or a shelter's a step worse, a ruin's two. The kinds, best to worst (town_kit.gdshader: layer 14 + kind;
        // tools/assets td2_assets.py planks): 1 new, pale; 0 the player's planks; 2 sawn, brown; 3 weathered, grey; 4 worn
        // and stained; 5 dirty, rotting.
        private static readonly byte[] ByRank = { 1, 0, 2, 3, 4, 5 };

        /// <summary>A place's upkeep as a rank of plank, 0 (new) .. 5 (rotting): the port by quarter (the high town new,
        /// the town the player's planks, the lower town brown, the docks and the outskirts grey, the slums rotting), the
        /// Ligue's dig camp new, the villages grey, coves and fishing camps worn, the smugglers' lair worn, the ruined
        /// fort and the abandoned plantation rotting.</summary>
        public static int PlaceRank(SettlementKind kind, District district = District.Docks) => kind switch
        {
            SettlementKind.Port => district switch
            {
                District.HighTown => 0, District.Town => 1, District.LowerTown => 2,
                District.Docks => 3, District.Outskirts => 3, District.Slums => 5, _ => 3,
            },
            SettlementKind.Camp => 0,           // the Ligue's dig camp: built of new planks
            SettlementKind.Village => 3,        // the colony's fishing village
            SettlementKind.Stilts => 3,         // the Cheminants' village on stilts: old, silvered wood
            SettlementKind.Cove => 4,
            SettlementKind.FishCamp => 4,
            SettlementKind.Lair => 4,           // the smugglers': used hard, never mended
            SettlementKind.Fort => 5,           // the Company's ruined fort
            SettlementKind.Plantation => 5,     // abandoned
            _ => 3,
        };

        /// <summary>A building's rank: its place's (its quarter's in the port), a step better for a landmark, a step worse
        /// for a shed or a shelter, two for a ruin.</summary>
        public static int Rank(SettlementKind kind, Building b)
        {
            int r = PlaceRank(kind, b.District);
            r += b.Kind switch { BuildingKind.Landmark => -1, BuildingKind.Shed => 1, BuildingKind.Shelter => 1, _ => 0 };
            if (b.Ruin) r += 2;
            return Math.Clamp(r, 0, ByRank.Length - 1);
        }

        /// <summary>The kind of plank (the store: layer 14 + kind, 0 the player's planks, layer 3) of a rank.</summary>
        public static byte PlankKind(int rank) => ByRank[Math.Clamp(rank, 0, ByRank.Length - 1)];

        /// <summary>A building's kind of plank.</summary>
        public static byte PlankKind(SettlementKind kind, Building b) => PlankKind(Rank(kind, b));

        /// <summary>The kind of plank off any building (the port's piers and walkways as its docks').</summary>
        public static byte PlaceKind(SettlementKind kind) => PlankKind(PlaceRank(kind));

        private sealed class Layer
        {
            public float Board;
            public (float U0, float U1, float V0, float V1)[] Stretches;
        }

        private static Dictionary<int, Layer> _layers;
        private static readonly object Gate = new();

        private static Dictionary<int, Layer> Layers()
        {
            lock (Gate)
            {
                if (_layers != null) return _layers;
                _layers = new Dictionary<int, Layer>();
                try
                {
                    string text = Godot.FileAccess.GetFileAsString("res://addons/terraforge/game/assets/town_kit/wood_boards.json");
                    if (string.IsNullOrEmpty(text)) return _layers;
                    using var doc = JsonDocument.Parse(text);
                    foreach (var p in doc.RootElement.EnumerateObject())
                    {
                        var l = new Layer { Board = p.Value.GetProperty("board").GetSingle() };
                        var list = new List<(float, float, float, float)>();
                        foreach (var r in p.Value.GetProperty("stretches").EnumerateArray())
                            list.Add((r[0].GetSingle(), r[1].GetSingle(), r[2].GetSingle(), r[3].GetSingle()));
                        l.Stretches = list.ToArray();
                        _layers[p.Value.GetProperty("layer").GetInt32()] = l;
                    }
                }
                catch (Exception e)
                {
                    GD.PrintErr($"[kit] wood_boards.json: {e.Message}");
                }
                return _layers;
            }
        }

        /// <summary>One of the longest stretches of board of a wood layer (k turns round the four longest): its left and
        /// right edges in u, its ends in v (the image's frame, 1 = 2 m). False when the layer's boards are unknown.</summary>
        public static bool Board(int layer, int k, out float u0, out float u1, out float v0, out float v1)
        {
            u0 = u1 = v0 = v1 = 0f;
            if (!Layers().TryGetValue(layer, out var l) || l.Stretches.Length == 0) return false;
            int n = Math.Min(4, l.Stretches.Length);
            (u0, u1, v0, v1) = l.Stretches[((k % n) + n) % n];
            return true;
        }

        /// <summary>A triangle's UVs (in the image's frame: v down it) when it is of wood and no wider than a board:
        /// laid in one stretch of board (chosen by where the face is, among the four longest), across it in the
        /// board's width (narrowed to fit), along it as long as the stretch allows (drawn out beyond). The two
        /// triangles of a face have the same bounds, so the same stretch and the same laying.</summary>
        public static void Narrow(int layer, ref Vector2 a, ref Vector2 b, ref Vector2 c)
        {
            if (layer is not (3 or 4)) return;
            if (!Layers().TryGetValue(layer, out var l) || l.Stretches.Length == 0) return;
            float umin = Math.Min(a.X, Math.Min(b.X, c.X)), umax = Math.Max(a.X, Math.Max(b.X, c.X));
            float vmin = Math.Min(a.Y, Math.Min(b.Y, c.Y)), vmax = Math.Max(a.Y, Math.Max(b.Y, c.Y));
            float du = umax - umin, dv = vmax - vmin;
            if (Math.Min(du, dv) > l.Board * 1.1f)
            {
                // a long face of wood, beam-like (no wider than 60 cm, three times as long): its boards along it (as
                // tools/kit/town_kit.py narrow_wood); in one board up to two boards' width, else the planks turned
                float lo = Math.Min(du, dv), hi = Math.Max(du, dv);
                if (lo > 0.3f || hi < lo * 3f) return;
                if (lo > l.Board * 2.2f)
                {
                    if (du > dv) { a = new Vector2(a.Y, a.X); b = new Vector2(b.Y, b.X); c = new Vector2(c.Y, c.X); }
                    return;
                }
            }
            bool acrossU = du <= dv;
            float aExt = acrossU ? du : dv, bExt = acrossU ? dv : du;
            int n = Math.Min(4, l.Stretches.Length);
            int h = (int)((uint)(MathF.Round(umin * 100f) * 73.1f + MathF.Round(vmin * 100f) * 37.7f + layer * 19.3f) % (uint)n);
            var s = l.Stretches[h];
            float sa = aExt > 1e-6f ? Math.Min(1f, (s.U1 - s.U0) / aExt) : 1f;
            float sb = bExt > 1e-6f ? Math.Min(1f, (s.V1 - s.V0) / bExt) : 1f;
            float ua = (s.U0 + s.U1) / 2f - aExt * sa / 2f;
            Vector2 Lay(Vector2 p)
            {
                float ac = acrossU ? p.X - umin : p.Y - vmin, al = acrossU ? p.Y - vmin : p.X - umin;
                return new Vector2(ua + ac * sa, s.V0 + al * sb);
            }
            a = Lay(a);
            b = Lay(b);
            c = Lay(c);
        }
    }
}
