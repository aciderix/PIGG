using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;
using Godot;
using NV = System.Numerics.Vector2;

namespace TerraForge.Logic
{
    /// <summary>
    /// Dev (`terraforge rust test`): the bricks the engine is made of (.NET's and Godot's maths, draws, sorts, collections, texts), each used on
    /// thousands of values. The same code runs in both engines: what they give is compared bit for bit, name by name.
    /// </summary>
    public static class EngineCheck
    {
        public sealed class Group
        {
            public string Name;
            public double[] D;
            public float[] F;
            public string[] S;
        }

        private static readonly float[] Odd = { 0f, -0f, 1f, -1f, 0.5f, -0.5f, 1.5f, 2.5f, -2.5f, 1e-7f, 1e7f, -1e7f, 3e9f, -3e9f, 1e20f, -1e20f, float.MaxValue, float.MinValue, float.PositiveInfinity, float.NegativeInfinity, float.NaN, 1e-40f, 0.1f, 0.3333333f };

        private static float[] Floats(int seed, int n, float span)
        {
            var r = new Random(seed);
            var a = new float[n];
            for (int i = 0; i < n; i++) a[i] = i < Odd.Length ? Odd[i] : (float)((r.NextDouble() * 2.0 - 1.0) * span);
            return a;
        }

        private static float[] Map(float[] a, Func<float, float> f) { var o = new float[a.Length]; for (int i = 0; i < a.Length; i++) o[i] = f(a[i]); return o; }
        private static float[] Map2(float[] a, float[] b, Func<float, float, float> f) { var o = new float[a.Length]; for (int i = 0; i < a.Length; i++) o[i] = f(a[i], b[a.Length - 1 - i]); return o; }
        private static double[] MapD(float[] a, Func<double, double> f) { var o = new double[a.Length]; for (int i = 0; i < a.Length; i++) o[i] = f(a[i] * 1.000000001); return o; }
        private static double[] MapD2(float[] a, float[] b, Func<double, double, double> f) { var o = new double[a.Length]; for (int i = 0; i < a.Length; i++) o[i] = f(a[i] * 1.000000001, b[a.Length - 1 - i] * 0.999999999); return o; }

        public static List<Group> Maths(int seed)
        {
            var l = new List<Group>();
            void F(string n, float[] v) => l.Add(new Group { Name = n, F = v });
            void D(string n, double[] v) => l.Add(new Group { Name = n, D = v });
            const int N = 4000;
            var a = Floats(seed, N, 50f); var b = Floats(seed + 1, N, 50f); var u = Floats(seed + 2, N, 1f); var big = Floats(seed + 3, N, 1e6f);
            F("sin", Map(a, MathF.Sin)); F("cos", Map(a, MathF.Cos)); F("tan", Map(a, MathF.Tan)); F("exp", Map(u, MathF.Exp)); F("log", Map(a, x => MathF.Log(MathF.Abs(x))));
            F("atan", Map(a, MathF.Atan)); F("asin", Map(u, MathF.Asin)); F("acos", Map(u, MathF.Acos)); F("sqrt", Map(a, x => MathF.Sqrt(MathF.Abs(x)))); F("round", Map(a, MathF.Round));
            F("floor", Map(a, MathF.Floor)); F("ceil", Map(a, MathF.Ceiling)); F("trunc", Map(a, MathF.Truncate));
            F("atan2", Map2(a, b, MathF.Atan2)); F("pow", Map2(a, b, (x, y) => MathF.Pow(MathF.Abs(x), y * 0.1f))); F("pow 0.5", Map(a, x => MathF.Pow(MathF.Abs(x), 0.5f))); F("pow 2", Map(a, x => MathF.Pow(x, 2f)));
            F("max", Map2(a, b, Math.Max)); F("min", Map2(a, b, Math.Min)); F("max odd", Map2(a, a, Math.Max)); F("min odd", Map2(a, a, Math.Min));
            F("clamp", Map(a, x => Math.Clamp(x, -3f, 7f))); F("abs", Map(a, Math.Abs)); F("rem", Map2(a, b, (x, y) => x % y));
            D("Sin", MapD(a, Math.Sin)); D("Cos", MapD(a, Math.Cos)); D("Tan", MapD(a, Math.Tan)); D("Exp", MapD(u, Math.Exp)); D("Log", MapD(a, x => Math.Log(Math.Abs(x)))); D("Tanh", MapD(u, Math.Tanh));
            D("Atan", MapD(a, Math.Atan)); D("Atan2", MapD2(a, b, Math.Atan2)); D("Pow", MapD2(a, b, (x, y) => Math.Pow(Math.Abs(x), y * 0.1))); D("Pow 0.5", MapD(a, x => Math.Pow(Math.Abs(x), 0.5))); D("Pow 1.6", MapD(u, x => Math.Pow(Math.Abs(x), 1.6)));
            D("Round", MapD(a, Math.Round)); D("Round 2", MapD(a, x => Math.Round(x, 2))); D("Floor", MapD(a, Math.Floor)); D("Ceiling", MapD(a, Math.Ceiling)); D("Max", MapD2(a, b, Math.Max)); D("Min", MapD2(a, b, Math.Min));
            D("IEEERemainder", MapD2(a, b, Math.IEEERemainder)); D("rem d", MapD2(a, b, (x, y) => x % y)); D("SinCos", MapD(a, x => { var (s, c) = Math.SinCos(x); return s * 3.0 + c; }));
            F("lerp f", Map2(a, b, (x, y) => x + (y - x) * 0.37f));
            // conversions, out of their range too
            D("int", MapD(big, x => (int)(x * 5000.0))); D("uint", MapD(big, x => (uint)(x * 5000.0))); D("long", MapD(big, x => (long)(x * 1e15))); D("ulong", MapD(big, x => (ulong)(x * 1e15)));
            D("byte", MapD(big, x => (byte)x)); D("ushort", MapD(big, x => (ushort)x)); D("int f", MapD(big, x => (int)(float)(x * 5000.0))); D("uint f", MapD(big, x => (uint)(float)(x * 5000.0)));
            D("wrap", MapD(big, x => { int k = (int)x; uint h = (uint)k * 2654435761u; h ^= h >> 13; h *= 0x5BD1E995u; return h + (double)(k * 77777) + (k >> 3) + (k << 27); }));
            D("hash long", MapD(big, x => { int k = (int)x; return (uint)(k * 2654435761u ^ (uint)(x * 31)); }));
            return l;
        }

        public static List<Group> Vectors(int seed)
        {
            var l = new List<Group>();
            void F(string n, float[] v) => l.Add(new Group { Name = n, F = v });
            const int N = 3000;
            var a = Floats(seed, N * 2, 300f); var b = Floats(seed + 1, N * 2, 300f); var t = Floats(seed + 2, N, 1f);
            var p = new NV[N]; var q = new NV[N];
            for (int i = 0; i < N; i++) { p[i] = new NV(a[i * 2], a[i * 2 + 1]); q[i] = new NV(b[N * 2 - 1 - i * 2], b[N * 2 - 2 - i * 2]); }
            float[] One(Func<int, float> f) { var o = new float[N]; for (int i = 0; i < N; i++) o[i] = f(i); return o; }
            float[] Two(Func<int, NV> f) { var o = new float[N * 2]; for (int i = 0; i < N; i++) { var v = f(i); o[i * 2] = v.X; o[i * 2 + 1] = v.Y; } return o; }
            F("NV +", Two(i => p[i] + q[i])); F("NV -", Two(i => p[i] - q[i])); F("NV neg", Two(i => -p[i])); F("NV *", Two(i => p[i] * q[i])); F("NV * k", Two(i => p[i] * t[i])); F("NV k *", Two(i => t[i] * p[i])); F("NV / k", Two(i => p[i] / t[i]));
            F("NV dot", One(i => NV.Dot(p[i], q[i]))); F("NV length", One(i => p[i].Length())); F("NV length2", One(i => p[i].LengthSquared())); F("NV distance", One(i => NV.Distance(p[i], q[i]))); F("NV distance2", One(i => NV.DistanceSquared(p[i], q[i])));
            F("NV lerp", Two(i => NV.Lerp(p[i], q[i], t[i]))); F("NV normalize", Two(i => NV.Normalize(p[i]))); F("NV min", Two(i => NV.Min(p[i], q[i]))); F("NV max", Two(i => NV.Max(p[i], q[i])));
            F("NV chain", Two(i => { var d = NV.Normalize(q[i] - p[i]); var n = new NV(-d.Y, d.X); return p[i] + d * 1.7f - n * NV.Dot(q[i], n) * 0.3f; }));
            // Godot's
            var v3 = new Vector3[N]; var w3 = new Vector3[N];
            for (int i = 0; i < N; i++) { v3[i] = new Vector3(p[i].X, q[i].Y, t[i]); w3[i] = new Vector3(q[i].X, t[i] * 30f, p[i].Y); }
            float[] Three(Func<int, Vector3> f) { var o = new float[N * 3]; for (int i = 0; i < N; i++) { var v = f(i); o[i * 3] = v.X; o[i * 3 + 1] = v.Y; o[i * 3 + 2] = v.Z; } return o; }
            F("V3 cross", Three(i => v3[i].Cross(w3[i]))); F("V3 normalized", Three(i => v3[i].Normalized())); F("V3 length", One(i => v3[i].Length())); F("V3 dot", One(i => v3[i].Dot(w3[i]))); F("V3 distance", One(i => v3[i].DistanceTo(w3[i])));
            F("V3 lerp", Three(i => v3[i].Lerp(w3[i], t[i]))); F("V3 min", Three(i => v3[i].Min(w3[i]))); F("V3 max", Three(i => v3[i].Max(w3[i]))); F("V3 ops", Three(i => -(v3[i] * 0.7f + w3[i] / 3.3f - v3[i] * w3[i])));
            F("Basis turn", Three(i => new Basis(w3[i].Normalized() == Vector3.Zero || !float.IsFinite(w3[i].Length()) ? Vector3.Up : w3[i].Normalized(), t[i] * 3f) * v3[i]));
            Basis B(int i) => new Basis(Vector3.Up, t[i] * 3f).Scaled(new Vector3(1.2f, 0.9f, 1f + MathF.Abs(t[i % 100 + 50])));
            F("Basis product", Three(i => (B(i + 30 < N ? i + 30 : i) * B(40)) * v3[i])); F("Basis inverse", Three(i => B(i > 30 ? i : 40).Inverse() * v3[i])); F("Basis transposed", Three(i => B(i > 30 ? i : 40).Transposed() * v3[i]));
            F("Basis orthonormalized", Three(i => (B(i > 30 ? i : 40) * B(41)).Orthonormalized() * v3[i]));
            F("Transform", Three(i => (new Transform3D(B(i > 30 ? i : 40), w3[i]) * new Transform3D(B(42), v3[i])) * new Vector3(1f, 2f, 3f)));
            return l;
        }

        public static List<Group> Draws(int seed)
        {
            var l = new List<Group>();
            var r = new Random(seed);
            var d = new double[2000];
            for (int i = 0; i < d.Length; i++) d[i] = (i % 5) switch { 0 => r.NextDouble(), 1 => r.Next(), 2 => r.Next(1 + i), 3 => r.Next(-i, i * 3 + 1), _ => r.Next(int.MinValue, int.MaxValue) };
            l.Add(new Group { Name = "Random", D = d });
            // sorts: equal keys end up where .NET's leaves them
            foreach (int n in new[] { 2, 3, 9, 16, 17, 40, 200, 3000 })
            {
                var items = new List<(int key, int id)>();
                for (int i = 0; i < n; i++) items.Add((r.Next(Math.Max(2, n / 6)), i));
                var a = items.ToArray();
                items.Sort((x, y) => x.key.CompareTo(y.key));
                Array.Sort(a, (x, y) => y.key.CompareTo(x.key));
                var o = new double[n * 2];
                for (int i = 0; i < n; i++) { o[i] = items[i].id; o[n + i] = a[i].id; }
                l.Add(new Group { Name = "Sort " + n, D = o });
                var f = new List<float>(); for (int i = 0; i < n; i++) f.Add((float)r.NextDouble());
                f.Sort();
                l.Add(new Group { Name = "Sort floats " + n, F = f.ToArray() });
            }
            // a heap's order among equals, a dictionary's order after removals
            var q = new PriorityQueue<int, float>();
            var got = new List<double>();
            for (int i = 0; i < 3000; i++) { q.Enqueue(i, r.Next(40)); if (i % 3 == 0) got.Add(q.Dequeue()); }
            while (q.TryDequeue(out int e, out float pr)) { got.Add(e); got.Add(pr); }
            l.Add(new Group { Name = "PriorityQueue", D = got.ToArray() });
            var dic = new Dictionary<(int, int), int>(); var set = new HashSet<long>();
            for (int i = 0; i < 4000; i++)
            {
                var k = (r.Next(60), r.Next(20));
                if (r.Next(3) == 0) { dic.Remove(k); set.Remove(k.Item1); } else { dic[k] = i; set.Add(k.Item1 * 1000L + k.Item2 % 3); }
            }
            var od = new List<double>();
            foreach (var kv in dic) { od.Add(kv.Key.Item1); od.Add(kv.Key.Item2); od.Add(kv.Value); }
            foreach (long x in set) od.Add(x);
            l.Add(new Group { Name = "Dictionary", D = od.ToArray() });
            return l;
        }

        /// <summary>An island's rivers as this engine has them.</summary>
        public static IslandHydrology Rivers(int gx, int gz) => HydrologySystem.Get(gx, gz);

        /// <summary>The river ground at one point, told step by step (IslandHydrology.DbgOut).</summary>
        public static string River(double x, double z)
        {
            var f = TerrainSampler.GetField(x - 10, z - 10, x + 10, z + 10);
            float b = TerrainSampler.SampleBase(f, x, z, true, out int dom);
            var hy = dom >= 0 ? HydrologySystem.TryGet(f.Islands[dom]) : null;
            var sb = new StringBuilder();
            if (hy == null) return "no rivers";
            IslandHydrology.DbgX = x; IslandHydrology.DbgZ = z; IslandHydrology.DbgOut = sb;
            float h = TerrainSampler.Sample(f, x, z, true, out _);
            IslandHydrology.DbgOut = null;
            sb.AppendLine($"  base {b.ToString("R", CultureInfo.InvariantCulture)} -> {h.ToString("R", CultureInfo.InvariantCulture)}");
            float g = b; hy.SampleGrid(x, z, out float d, out float ice, out float wet, out _, out _, out _);
            sb.AppendLine($"  grid {d.ToString("R", CultureInfo.InvariantCulture)} ice {ice:0.00} wet {wet:0.00}");
            return sb.ToString();
        }

        public static List<Group> Texts(int seed)
        {
            var l = new List<Group>();
            var ci = CultureInfo.InvariantCulture;
            var a = Floats(seed, 600, 1000f); var s = Floats(seed + 5, 600, 0.01f);
            string[] Say(Func<float, string> f) { var o = new List<string>(); foreach (float x in a) o.Add(f(x)); foreach (float x in s) o.Add(f(x)); return o.ToArray(); }
            void S(string n, string[] v) => l.Add(new Group { Name = n, S = v });
            S("float R", Say(x => x.ToString("R", ci))); S("float 0", Say(x => x.ToString("0", ci))); S("float 0.0", Say(x => x.ToString("0.0", ci))); S("float 0.00", Say(x => x.ToString("0.00", ci)));
            S("double R", Say(x => (x * 1.1).ToString("R", ci))); S("double 0", Say(x => (x * 1.1).ToString("0", ci))); S("double 0.0", Say(x => (x * 1.1).ToString("0.0", ci))); S("double 0.00", Say(x => (x * 1.1).ToString("0.00", ci)));
            S("int", Say(x => ((int)x).ToString() + ((uint)Math.Abs((long)Math.Clamp(x, -1e6f, 1e6f))).ToString("x8")));
            var sb = new StringBuilder();
            foreach (float x in new[] { 1f, 2.5f, -3.25f }) sb.Append($"[{x:0.0}|{(int)x}|{x > 0}] ").Append(' ').Append("é");
            S("StringBuilder", new[] { sb.ToString(), sb.Length.ToString() });
            string t = "  la Crique, aux  Coques ,x ";
            S("string", new[] { t.Trim(), t.Substring(3), t.Substring(2, 6), t.IndexOf("aux").ToString(), string.Join("|", t.Split(',', StringSplitOptions.TrimEntries)), t.Contains("Coq").ToString(), "château".Length.ToString(), "château"[2].ToString() });
            return l;
        }
    }
}
