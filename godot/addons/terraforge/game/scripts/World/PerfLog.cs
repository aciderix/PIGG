using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Text;
using Godot;
using TreasureDigger.Logic;

namespace TreasureDigger.World
{
    /// <summary>
    /// The engine's errors and warnings as they come (Godot 4.5's Logger), the last ones kept for the copied report: the
    /// trial plan's phase 0 (docs/PLAN_ESSAIS.md), Forge Logger's idea (a precise report in one gesture) without its online
    /// service. Called from any thread: locked.
    /// </summary>
    internal partial class EngineErrorTail : Logger
    {
        private static readonly object Lock = new();
        private static readonly Queue<string> Last = new();
        public static int Count { get; private set; }

        public override void _LogError(string function, string file, int line, string code, string rationale, bool editorNotify,
                                       int errorType, Godot.Collections.Array<ScriptBacktrace> scriptBacktraces)
        {
            string kind = errorType switch { 1 => "avertissement", 2 => "erreur de script", 3 => "erreur de shader", _ => "erreur" };
            string what = string.IsNullOrEmpty(rationale) ? code : rationale;
            string where = string.IsNullOrEmpty(file) ? function : $"{System.IO.Path.GetFileName(file)}:{line}";
            lock (Lock)
            {
                Count++;
                Last.Enqueue($"{DateTime.Now:HH:mm:ss} {kind} : {what} ({where})");
                while (Last.Count > 12) Last.Dequeue();
            }
        }

        public static List<string> Snapshot()
        {
            lock (Lock) return new List<string>(Last);
        }
    }

    /// <summary>
    /// Performance history, recorded all the time in the background (a few microseconds a frame): every frame's length,
    /// what the main thread spent it on, the slow frames and freezes with where the camera was and what was being loaded,
    /// one line per second for the last 15 minutes. <see cref="Report"/> writes it as text the player copies to the
    /// clipboard (the menu's « Copier le rapport », F4, or the end of a measure) and pastes into the conversation. A measure's
    /// images (UI/Benchmark: parts of the picture switched off in turn) are left out: they are its own table's.
    /// </summary>
    public static class PerfLog
    {
        /// <summary>Version shown in the report (bumped with each APK, see td2-apk).</summary>
        public const string Version = "v162";

        public enum Sec { Origin, Jobs, Water, Rivers, Terrain, Vegetation, Dig, Hunt, Places, MapTiles, Map, Hex, Dispatch, Other, Count }
        private static readonly string[] SecNames =
        {
            "décalage d'origine", "tâches reçues", "eau (suivi)", "rivières (maillages)", "terrain (arbre)", "végétation",
            "fouille", "chasse", "lieux (installation, kit)", "carte (tuiles)", "carte (exploration, sauvegarde)", "hexagones", "répartition des tâches", "reste",
        };

        private struct Second
        {
            public float T, Fps, WorstMs, Speed, Alt, GpuMs, GpuWorst, CpuMs;
            public int Slow, Freezes, Built, Cached, Pending;
            public double X, Z;
        }

        private struct Hitch
        {
            public float T, Ms, Speed, Alt, GpuMs;
            public double X, Z;
            public float[] Sec;
            public int Applied, Pending, Gc, Places, Kit, Pipelines, Busy;
            public bool Loading;
        }

        private static readonly double TickMs = 1000.0 / Stopwatch.Frequency;
        private static ulong _last, _start;
        private static bool _measureOn;
        private static Rid _vp;
        private static double _lastX, _lastZ;
        private static bool _hasPos;
        // The frame being recorded (its main-thread sections; its length is known at the next frame's start).
        private static readonly double[] _sec = new double[(int)Sec.Count];
        private static int _applied, _placesIn, _kitIn;
        // Whole session.
        private static long _frames, _over33, _over50, _over100;
        private static double _worstMs, _sumMs;
        private static readonly double[] _secTotal = new double[(int)Sec.Count];
        private static double _gpuSum, _gpuWorst, _cpuRSum; private static long _gpuN, _cpuRN;
        private static float _loadSeconds = -1f;
        private static int _loadNodes;
        private static int _gc2;
        private static long _pipes;   // pipelines compiled so far (all kinds): a freeze says how many it compiled (v147)
        private static string _pipeCacheAtStart;   // Godot's pipeline cache file as the session found it (v148)
        // The current second.
        private static double _secStart;
        private static int _sFrames, _sSlow, _sFreeze;
        private static double _sWorst, _sGpu, _sGpuWorst, _sCpu; private static int _sGpuN;
        private static long _sNodes0, _sCache0;
        private static float _sSpeed;
        private static readonly Second[] _ring = new Second[900];
        private static int _ringN, _ringHead;
        private static readonly List<Hitch> _worst = new(), _recent = new();
        private static EngineErrorTail _errorTail;   // (kept alive here: the engine holds it weakly)

        /// <summary>Godot's pipeline cache file (user://vulkan/pipelines.*.cache): its size and when it was written.</summary>
        private static string PipelineCacheFile()
        {
            try
            {
                string dir = ProjectSettings.GlobalizePath("user://vulkan");
                if (!System.IO.Directory.Exists(dir)) return "aucun";
                var parts = new List<string>();
                foreach (var f in System.IO.Directory.GetFiles(dir, "pipelines.*.cache"))
                {
                    var fi = new System.IO.FileInfo(f);
                    parts.Add($"{fi.Length / 1048576.0:0.00} Mo (écrit le {fi.LastWriteTime:dd/MM à HH:mm})");
                }
                return parts.Count > 0 ? string.Join(" ; ", parts) : "aucun";
            }
            catch (Exception e) { return "illisible (" + e.GetType().Name + ")"; }
        }

        /// <summary>Start of a world frame (WorldManager._Process): closes the previous frame.</summary>
        public static void BeginFrame(WorldManager w)
        {
            ulong now = Time.GetTicksUsec();
            if (_start == 0)
            {
                _start = now; _last = now; _secStart = 0;
                _pipeCacheAtStart = PipelineCacheFile();
                // (the engine's errors kept for the report: Godot 4.5's loggers)
                _errorTail = new EngineErrorTail();
                OS.AddLogger(_errorTail);
            }
            if (!_measureOn && w.IsInsideTree())
            {
                _vp = w.GetViewport().GetViewportRid();
                RenderingServer.ViewportSetMeasureRenderTime(_vp, true);
                _measureOn = true;
            }
            double ms = (now - _last) / 1000.0;
            _last = now;
            float t = (float)((now - _start) / 1e6);
            // Where the camera is, how fast it goes (world coordinates: continuous across origin shifts).
            float alt = 0f, speed = 0f; double x = 0, z = 0;
            if (w.Camera != null)
            {
                (x, z) = w.CameraWorld();
                alt = w.Camera.GlobalPosition.Y;
                if (_hasPos && ms > 0.5)
                {
                    double d = Math.Sqrt((x - _lastX) * (x - _lastX) + (z - _lastZ) * (z - _lastZ));
                    if (d < 20000) speed = (float)(d / (ms / 1000.0));
                }
                _lastX = x; _lastZ = z; _hasPos = true;
            }
            float gpu = _measureOn ? (float)RenderingServer.ViewportGetMeasuredRenderTimeGpu(_vp) : 0f;
            float cpuR = _measureOn ? (float)RenderingServer.ViewportGetMeasuredRenderTimeCpu(_vp) : 0f;
            int gc2 = GC.CollectionCount(2);
            long pipes = PipelinesSoFar();
            if (ms > 0 && ms < 30000 && _frames++ > 0)
            {
                _sumMs += ms;
                if (ms > _worstMs) _worstMs = ms;
                if (ms > 33.4) _over33++;
                if (ms > 50) _over50++;
                if (ms > 100) _over100++;
                for (int i = 0; i < _sec.Length; i++) _secTotal[i] += _sec[i];
                if (gpu > 0f) { _gpuSum += gpu; _gpuN++; if (gpu > _gpuWorst) _gpuWorst = gpu; }
                if (cpuR > 0f) { _cpuRSum += cpuR; _cpuRN++; }
                _sFrames++;
                if (ms > _sWorst) _sWorst = ms;
                if (ms > 50) _sSlow++;
                if (ms > 100) _sFreeze++;
                if (gpu > 0f) { _sGpu += gpu; _sGpuN++; if (gpu > _sGpuWorst) _sGpuWorst = gpu; }
                _sCpu += cpuR;
                _sSpeed = Math.Max(_sSpeed, speed);
                if (ms > 70) AddHitch(new Hitch
                {
                    T = t, Ms = (float)ms, X = x, Z = z, Alt = alt, Speed = speed, GpuMs = gpu,
                    Sec = Array.ConvertAll(_sec, v => (float)v), Applied = _applied, Pending = w.ChunksPending,
                    Gc = gc2 - _gc2, Loading = !w.InitialLoadDone, Places = _placesIn, Kit = _kitIn,
                    Pipelines = (int)(pipes - _pipes), Busy = WorldManager.BusyWorkers,
                });
            }
            _gc2 = gc2;
            _pipes = pipes;
            if (_loadSeconds < 0f && w.InitialLoadDone) { _loadSeconds = t; _loadNodes = (int)WorldManager.StatNodes; }
            // One line per second.
            if (t - _secStart >= 1.0)
            {
                long nodes = WorldManager.StatNodes, cached = WorldManager.StatCacheHits;
                var s = new Second
                {
                    T = t, Fps = (float)(_sFrames / (t - _secStart)), WorstMs = (float)_sWorst, Slow = _sSlow, Freezes = _sFreeze,
                    Speed = _sSpeed, Alt = alt, X = x, Z = z, Pending = w.ChunksPending,
                    Built = (int)(nodes - _sNodes0 - (cached - _sCache0)), Cached = (int)(cached - _sCache0),
                    GpuMs = _sGpuN > 0 ? (float)(_sGpu / _sGpuN) : 0f, GpuWorst = (float)_sGpuWorst, CpuMs = _sFrames > 0 ? (float)(_sCpu / _sFrames) : 0f,
                };
                _ring[_ringHead] = s;
                _ringHead = (_ringHead + 1) % _ring.Length;
                if (_ringN < _ring.Length) _ringN++;
                NewSecond(t);
            }
            Array.Clear(_sec);
            _applied = _placesIn = _kitIn = 0;
        }

        private static void NewSecond(float t)
        {
            _secStart = t; _sFrames = _sSlow = _sFreeze = _sGpuN = 0; _sWorst = _sGpu = _sGpuWorst = _sCpu = 0; _sSpeed = 0f;
            _sNodes0 = WorldManager.StatNodes; _sCache0 = WorldManager.StatCacheHits;
        }

        /// <summary>Adds the time since <paramref name="t0"/> (Stopwatch ticks) to a section; returns now.</summary>
        public static long Lap(Sec s, long t0)
        {
            long now = Stopwatch.GetTimestamp();
            _sec[(int)s] += (now - t0) * TickMs;
            return now;
        }

        /// <summary>A terrain node received from the workers and put on screen this frame.</summary>
        public static void NodeApplied() => _applied++;

        /// <summary>A place put in the world this frame (its ground, volumes and kit registered).</summary>
        public static void PlaceApplied() => _placesIn++;

        /// <summary>A merged square of the town kit put on screen this frame.</summary>
        public static void KitApplied() => _kitIn++;

        private static void AddHitch(Hitch h)
        {
            _recent.Add(h);
            if (_recent.Count > 12) _recent.RemoveAt(0);
            _worst.Add(h);
            _worst.Sort((a, b) => b.Ms.CompareTo(a.Ms));
            if (_worst.Count > 12) _worst.RemoveAt(_worst.Count - 1);
        }

        private static long PipelinesSoFar() =>
            (long)(RenderingServer.GetRenderingInfo(RenderingServer.RenderingInfo.PipelineCompilationsMesh)
                 + RenderingServer.GetRenderingInfo(RenderingServer.RenderingInfo.PipelineCompilationsSurface)
                 + RenderingServer.GetRenderingInfo(RenderingServer.RenderingInfo.PipelineCompilationsDraw)
                 + RenderingServer.GetRenderingInfo(RenderingServer.RenderingInfo.PipelineCompilationsSpecialization)
                 + RenderingServer.GetRenderingInfo(RenderingServer.RenderingInfo.PipelineCompilationsCanvas));

        private static string Clock(float t) => $"{(int)(t / 60):00}:{(int)(t % 60):00}";

        private static string Detail(in Hitch h)
        {
            var parts = new List<string>();
            float main = 0f;
            for (int i = 0; i < h.Sec.Length; i++) main += h.Sec[i];
            for (int i = 0; i < h.Sec.Length; i++) if (h.Sec[i] >= 2f) parts.Add($"{SecNames[i]} {h.Sec[i]:0} ms");
            // What the measured parts of the main thread leave unexplained: the engine itself (drawing, physics), the
            // system, a shader compiled on first sight, a garbage collection...
            if (h.GpuMs > h.Ms * 0.6f) parts.Add("surtout le GPU (dessin de l'image)");
            else if (h.Ms - main > 50f) parts.Add($"{h.Ms - main:0} ms hors de nos mesures (moteur, système, compilation de shaders ?)");
            if (h.Applied > 0) parts.Add($"{h.Applied} morceaux affichés");
            if (h.Places > 0) parts.Add($"{h.Places} lieu{(h.Places > 1 ? "x" : "")} installé{(h.Places > 1 ? "s" : "")}");
            if (h.Kit > 0) parts.Add($"{h.Kit} carré{(h.Kit > 1 ? "s" : "")} du kit affiché{(h.Kit > 1 ? "s" : "")}");
            if (h.Gc > 0) parts.Add("ramasse-miettes .NET");
            if (h.Pipelines > 0) parts.Add($"{h.Pipelines} pipeline{(h.Pipelines > 1 ? "s" : "")} de shader compilé{(h.Pipelines > 1 ? "s" : "")}");
            if (h.Busy > 0) parts.Add($"{h.Busy} fil{(h.Busy > 1 ? "s" : "")} de fond au travail");
            if (h.GpuMs > 0f) parts.Add($"GPU {h.GpuMs:0} ms");
            string what = parts.Count > 0 ? string.Join(", ", parts) : "rien de mesuré sur le fil principal (rendu ou système)";
            return $"{h.Ms:0} ms à {Clock(h.T)}{(h.Loading ? " (chargement)" : "")} · x {h.X:0} z {h.Z:0} alt {h.Alt:0} m · {h.Speed:0} m/s · {what} · {h.Pending} en attente";
        }

        /// <summary>The whole history as text, to paste into the conversation.</summary>
        public static string Report()
        {
            var w = WorldManager.Instance;
            float t = (float)((Time.GetTicksUsec() - _start) / 1e6);
            var sb = new StringBuilder();
            var vs = DisplayServer.WindowGetSize();
            float scale = w != null ? w.GetViewport().Scaling3DScale : 1f;
            string quality = GraphicsQuality.Instance != null ? GraphicsQuality.Label(GraphicsQuality.Instance.Current) : "?";
            // (the engine named: the same version is built with two Godots during the phase 1 trial, v127)
            var gv = Engine.GetVersionInfo();
            sb.AppendLine($"Treasure Digger 2 {Version} · Godot {gv["major"]}.{gv["minor"]}.{gv["patch"]} · perfs · session {Clock(t)} · {System.DateTime.Now:HH:mm}");
            sb.AppendLine($"Appareil : {OS.GetModelName()} · {OS.GetName()} {OS.GetVersion()} · {OS.GetProcessorName()} ×{OS.GetProcessorCount()} · GPU {RenderingServer.GetVideoAdapterName()} ({RenderingServer.GetVideoAdapterVendor()}, {RenderingServer.GetVideoAdapterApiVersion()})");
            sb.AppendLine($"Écran {vs.X}×{vs.Y} · 3D {scale * 100:0} % · qualité {quality} · {(w != null && w.DayCycleOn ? $"heure {w.DayClock} ({w.DayPhase}{(w.DayRunning ? "" : ", arrêtée")})" : $"ambiance {w?.LookLabel}")} · graine {w?.SeedLabel} · essais {(GenExperiments.Flags.Length > 0 ? GenExperiments.Flags : "aucun")} (falaises {(GenExperiments.Cliffs ? "oui" : "non")}, gorges {(GenExperiments.Gorges ? "oui" : "non")}) · relief {(GenExperiments.Squelette ? "réel (essai)" : "jeu")} · Blendworks {(WorldManager.BlendworksTrial ? "oui" : "non")} · forêt {(w == null ? "?" : WorldManager.ForestLabel(w.CanopyMode))} · bâtiments {(TreasureDigger.Logic.Settlements.RealProportions.On ? "réels (essai)" : "jeu")}");
            // (phase 3) the Île Mère's relief: made here (the time of each stage on this device), read from the disk or
            // shipped with the game
            if (GenExperiments.Squelette && TreasureDigger.Logic.SkeletonRelief.LastStats.Length > 0)
                sb.AppendLine($"Relief de l'Île Mère : {TreasureDigger.Logic.SkeletonRelief.LastStats}");
            // where the player stands and looks, as the interface shows it (a reported place found again at once)
            var cam = w?.GetViewport().GetCamera3D();
            if (cam != null)
            {
                var cp = cam.GlobalPosition;
                var cf = -cam.GlobalTransform.Basis.Z;
                float hd = (Godot.Mathf.RadToDeg(Godot.Mathf.Atan2(cf.X, -cf.Z)) + 360f) % 360f;
                float pt = Godot.Mathf.RadToDeg(Godot.Mathf.Asin(Godot.Mathf.Clamp(cf.Y, -1f, 1f)));
                sb.AppendLine($"Position : x {w.OriginX + cp.X:0} z {w.OriginZ - cp.Z:0} · alt {cp.Y:0.0} m · cap {hd:0}° · incl. {pt:0}°");
            }
            sb.AppendLine(Native.Report());
            sb.AppendLine(_loadSeconds >= 0f ? $"Chargement initial : {_loadSeconds:0.0} s ({_loadNodes} morceaux de terrain)" : "Chargement initial : pas fini");
            long n = Math.Max(1, _frames - 1);
            sb.AppendLine($"Images : {n} · moyenne {1000.0 * n / Math.Max(1.0, _sumMs):0.0} i/s · {100.0 * _over33 / n:0.0} % > 33 ms · {_over50} > 50 ms · {_over100} gels > 100 ms · pire {_worstMs:0} ms");
            long built = WorldManager.StatNodes - WorldManager.StatCacheHits;
            sb.AppendLine($"Terrain : {WorldManager.StatNodes} morceaux ({built} calculés, {WorldManager.StatCacheHits} lus dans la réserve) · calcul {WorldManager.StatSampleTicks * TickMs / 1000:0} s CPU, maillages {WorldManager.StatMeshTicks * TickMs / 1000:0} s CPU (fils de fond)");
            // (v137: what was being made when the world was made again, the « Relief » button, dropped instead of kept)
            if (WorldManager.StatStaleNodes > 0 || HydrologySystem.StatStaleDropped > 0)
                sb.AppendLine($"Monde refait en cours de calcul : {WorldManager.StatStaleNodes} morceaux de terrain et {HydrologySystem.StatStaleDropped} calculs de rivières écartés (ni gardés ni montrés)");
            var secs = new List<string>();
            for (int i = 0; i < _secTotal.Length; i++) secs.Add($"{SecNames[i]} {_secTotal[i] / n:0.00} ms");
            sb.AppendLine($"Fil principal par image : {string.Join(" · ", secs)}");
            sb.AppendLine($"Rendu : GPU {(_gpuN > 0 ? $"{_gpuSum / _gpuN:0.0} ms en moyenne, pire {_gpuWorst:0} ms" : "non mesuré")} · préparation CPU {(_cpuRN > 0 ? $"{_cpuRSum / _cpuRN:0.0} ms" : "?")} · moteur {Performance.GetMonitor(Performance.Monitor.TimeProcess) * 1000:0.0} ms · {Performance.GetMonitor(Performance.Monitor.RenderTotalDrawCallsInFrame):0} draws, {Performance.GetMonitor(Performance.Monitor.RenderTotalPrimitivesInFrame) / 1000:0}k triangles");
            // (phase 2, v129: what the graphics driver compiled since the start: pipelines set up with the meshes, at draw
            // time (the ones that can freeze an image) and the specialized ones built in the background)
            long Pc(RenderingServer.RenderingInfo k) => (long)RenderingServer.GetRenderingInfo(k);
            sb.AppendLine($"Pipelines compilés : maillages {Pc(RenderingServer.RenderingInfo.PipelineCompilationsMesh)} · surfaces {Pc(RenderingServer.RenderingInfo.PipelineCompilationsSurface)} · au dessin {Pc(RenderingServer.RenderingInfo.PipelineCompilationsDraw)} · spécialisés {Pc(RenderingServer.RenderingInfo.PipelineCompilationsSpecialization)} · 2D {Pc(RenderingServer.RenderingInfo.PipelineCompilationsCanvas)}");
            // (v148) the file where Godot keeps the pipelines the driver compiled: read at start, written every 0.25 MB
            // of new ones (project.godot; 3 MB by default, or on a clean exit, which an Android app hardly ever has)
            sb.AppendLine($"Cache des pipelines de Godot : au démarrage {_pipeCacheAtStart ?? "?"} · maintenant {PipelineCacheFile()}");
            // (phase 2, v131) the occlusion culling: on or off, the buildings' occluders, the terrain nodes carrying theirs
            if (WorldManager.Instance != null) sb.AppendLine($"Masquage des objets cachés : {WorldManager.Instance.OcclusionStats}");
            // (docs/MEGAPACK.md) the mega pack's décor: on or off, the towns' merged squares, the wild's round the camera
            if (w != null) sb.AppendLine($"Décor : {(Logic.Settlements.RichDecor.On ? "riche" : "simple")} · {w.DecorStats}");
            if (w != null && !WorldManager.NoProps) sb.AppendLine($"Rochers, pierres et bois (v113) : {w.PropStats()}");
            sb.AppendLine($"Mémoire : {OS.GetStaticMemoryUsage() / 1048576} Mo · .NET {GC.GetTotalMemory(false) / 1048576} Mo · vidéo {Performance.GetMonitor(Performance.Monitor.RenderVideoMemUsed) / 1048576:0} Mo · ramasse-miettes : {GC.CollectionCount(0)}/{GC.CollectionCount(1)}/{GC.CollectionCount(2)}");
            sb.AppendLine();
            var errs = EngineErrorTail.Snapshot();
            sb.AppendLine($"Erreurs du moteur depuis le lancement : {EngineErrorTail.Count}" + (errs.Count > 0 ? " ; les dernières :" : ""));
            foreach (var e in errs) sb.AppendLine("  " + e);
            sb.AppendLine();
            sb.AppendLine("Pires gels :");
            foreach (var h in _worst) sb.AppendLine("  " + Detail(h));
            if (_worst.Count == 0) sb.AppendLine("  aucun");
            sb.AppendLine("Derniers gels :");
            foreach (var h in _recent) sb.AppendLine("  " + Detail(h));
            if (_recent.Count == 0) sb.AppendLine("  aucun");
            sb.AppendLine();
            sb.AppendLine("Par 10 s (heure, i/s, pire ms, >50 ms, gels, vitesse max m/s, alt, morceaux calculés + lus, en attente, GPU ms moy/pire, x z) :");
            for (int k = 0; k < _ringN; k += 10)
            {
                float fps = 0f, worst = 0f, vmax = 0f, gpu = 0f, gpuW = 0f; int slow = 0, frz = 0, b = 0, c = 0, m = 0, gn = 0;
                Second last = default;
                for (int j = k; j < Math.Min(k + 10, _ringN); j++)
                {
                    var s = _ring[(_ringHead - _ringN + j + _ring.Length) % _ring.Length];
                    fps += s.Fps; worst = Math.Max(worst, s.WorstMs); slow += s.Slow; frz += s.Freezes; vmax = Math.Max(vmax, s.Speed);
                    b += s.Built; c += s.Cached; if (s.GpuMs > 0f) { gpu += s.GpuMs; gn++; } gpuW = Math.Max(gpuW, s.GpuWorst); m++; last = s;
                }
                sb.AppendLine($"  {Clock(last.T)} {fps / Math.Max(1, m),3:0} {worst,5:0} {slow,3} {frz,3} {vmax,6:0} {last.Alt,5:0} {b,4}+{c,-4} {last.Pending,4} {(gn > 0 ? gpu / gn : 0f),5:0.0}/{gpuW,-4:0} {last.X:0} {last.Z:0}");
            }
            return sb.ToString();
        }

        /// <summary>Copies the report to the clipboard; returns its number of lines.</summary>
        public static int Copy()
        {
            string r = Report();
            DisplayServer.ClipboardSet(r);
            return r.Split('\n').Length;
        }
    }
}
