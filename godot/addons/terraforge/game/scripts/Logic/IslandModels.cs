using System;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// The real high island each world takes as its model (docs/essais/phase3.md, section 2.19; the player: « un type par
    /// monde », each type « réglé sur ses propres vraies îles », the relief « réaliste et convaincant, varié et non
    /// artificiel »). Each of the 39 real high islands of 300 to 3 000 km² is as likely, so the types come in their real
    /// shares (old and carved 44 %, in between 23 %, young and gentle 21 %, young and steep 13 %). A world takes its model's
    /// measures, never its shape: its type (how much of it the young volcano is) and the generator's settings that come
    /// closest to its crests, steepness, wear and big falls (tools/reel/analogues.py writes them, IslandModels.Data.cs); its
    /// outline, summits and valleys stay its own; a young volcano's summit cone is shaped as the model's real top
    /// (its slopes over 240 and 960 m). Its height is the model's own about the law of the height given the area, kept
    /// within its type's quartiles, where the type was calibrated (in their upper half the islands came out steeper than
    /// their models). Each tuned setting varies a little round the model's, so that two worlds of one model differ.
    /// </summary>
    public static partial class IslandModels
    {
        /// <summary>Sets a model's settings on the generator's; <c>vary</c> moves a tuned value a little (the world's own
        /// island).</summary>
        public delegate void Setter(SkeletonRelief.Params p, Func<double, double> vary);

        public sealed class Model
        {
            public readonly string Id, Name, Type, TypeLabel;
            /// <summary>Its own height about the law, and the band its worlds' heights are drawn in (standard units).</summary>
            public readonly double Z, ZMin, ZMax;
            public readonly Setter Set;

            public Model(string id, string name, string type, string typeLabel, double z, double zMin, double zMax, Setter set)
            {
                Id = id; Name = name; Type = type; TypeLabel = typeLabel; Z = z; ZMin = zMin; ZMax = zMax; Set = set;
            }
        }

        /// <summary>How far each tuned setting moves round the model's, either way, as a share of it.</summary>
        public const double Spread = 0.05;

        /// <summary>The model of a world (from its seed): one of the real islands, each as likely; null when there are
        /// none.</summary>
        public static Model Draw(ulong seed)
        {
            var all = All;
            if (all.Length == 0) return null;
            ulong s = seed ^ 0x3D0E_1500_0000_0007UL;
            return all[Math.Min((int)(Uniform(ref s) * all.Length), all.Length - 1)];
        }

        /// <summary>The model by its id (the probes), null if there is none.</summary>
        public static Model Find(string id)
        {
            foreach (var m in All) if (m.Id == id) return m;
            return null;
        }

        /// <summary>The model's type and settings set on the generator's, each tuned one moved a little (the same on each
        /// run for one seed), and the band the island's height is drawn in.</summary>
        public static void Apply(Model m, SkeletonRelief.Params P, ulong seed)
        {
            ulong s = seed ^ 0x3D0E_1500_0000_0008UL;
            m.Set(P, v => v * (1.0 + Spread * (2.0 * Uniform(ref s) - 1.0)));
            P.HauteurZMin = m.ZMin;
            P.HauteurZMax = m.ZMax;
        }

        private static double Uniform(ref ulong s)
        {
            s += 0x9E3779B97F4A7C15UL;
            ulong z = s;
            z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9UL;
            z = (z ^ (z >> 27)) * 0x94D049BB133111EBUL;
            z ^= z >> 31;
            return (z >> 11) * (1.0 / 9007199254740992.0);
        }
    }
}
