using System;
using System.Collections.Generic;
using Godot;

namespace TreasureDigger.World
{
    public partial class WorldManager
    {
        public static bool ShadowProxiesOn = System.Environment.GetEnvironmentVariable("TD_SHADOW_PROXIES") != "0";
        private ShaderMaterial _proxyMaterial;
        private static float SunReach => GraphicsQuality.Instance?.Sun is { } sun ? sun.ShadowEnabled ? sun.DirectionalShadowMaxDistance : 0f : 28f;
    }
}
