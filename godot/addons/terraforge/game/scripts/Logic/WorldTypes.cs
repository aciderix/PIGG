using System.Collections.Generic;

namespace TreasureDigger.Logic
{
    public struct WorldSeed
    {
        public float x;
        public float y;

        public WorldSeed(float x, float y)
        {
            this.x = x;
            this.y = y;
        }
    }

    public enum CellType
    {
        Ocean,
        Island,
        Sandbank,
    }

    public struct IslandLocalParams
    {
        public float radius;
        public float stepHeight;
        public float beachScale;
        public float heightGain;
        public float bandContrast;
        public float shoreBlend;
        public float noiseAmp;
        public float mountainAmp;
        public float mountainCount;
        public float mountainSigma;
        public float mountainDeform;
        public float vegetationHeight;
        public float transitionWidth;
        public float slopeSensitivity;
        public float maxHexHeight;
        public bool edges;
        public float hexR;
        public float hexGap;
        public float maxSlope;
        public float grassThresh;
        public float beachGrassBlend;
        public bool sandbankMode;
        public float heightScale;
    }

    /// <summary>Internal peak data used by the mountain generator.</summary>
    public class PeakData
    {
        public float x, z, a;
        public float sigma, sigmaMajor, sigmaMinor;
        public float ridgeDirCos, ridgeDirSin;
        public int id;
        public float deformAngle;
        public float groovePhase;
    }

    /// <summary>Surface parameters of an island, already scaled to world meters.</summary>
    public struct IslandSurface
    {
        public float stepHeight;
        public float beachScale;
        public float vegetationHeight;
        public float maxHexHeight;
        public float grassThresh;
        public float maxSlope;
        public bool sandbank;
    }

}
