using System;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// Bit-for-bit reproduction of UnityEngine.Mathf semantics used by the original generator.
    /// Important differences with Godot.Mathf that matter for a faithful port:
    ///  - Lerp clamps t to [0,1] in Unity (Godot does not).
    ///  - Round / RoundToInt use banker's rounding (Math.Round default).
    ///  - Every function works in single precision ((float)Math.X(double)).
    /// Keeping these identical means the same seed produces the same islands as the Unity project.
    /// </summary>
    internal static class Mathf
    {
        public const float PI = (float)Math.PI;

        public static float Sin(float f) => (float)Math.Sin(f);
        public static float Cos(float f) => (float)Math.Cos(f);
        public static float Sqrt(float f) => (float)Math.Sqrt(f);
        public static float Pow(float f, float p) => (float)Math.Pow(f, p);
        public static float Exp(float power) => (float)Math.Exp(power);
        public static float Atan2(float y, float x) => (float)Math.Atan2(y, x);

        public static float Abs(float f) => Math.Abs(f);
        public static int Abs(int value) => Math.Abs(value);

        public static float Min(float a, float b) => a < b ? a : b;
        public static float Max(float a, float b) => a > b ? a : b;
        public static int Min(int a, int b) => a < b ? a : b;
        public static int Max(int a, int b) => a > b ? a : b;

        public static float Floor(float f) => (float)Math.Floor(f);
        public static float Round(float f) => (float)Math.Round(f);
        public static int FloorToInt(float f) => (int)Math.Floor(f);
        public static int CeilToInt(float f) => (int)Math.Ceiling(f);
        public static int RoundToInt(float f) => (int)Math.Round(f);

        public static float Clamp(float value, float min, float max)
        {
            if (value < min) value = min;
            else if (value > max) value = max;
            return value;
        }

        public static float Clamp01(float value)
        {
            if (value < 0f) return 0f;
            if (value > 1f) return 1f;
            return value;
        }

        public static float Lerp(float a, float b, float t) => a + (b - a) * Clamp01(t);
    }
}
