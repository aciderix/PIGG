using Godot;

namespace TreasureDigger.World
{
    /// <summary>
    /// The day (v119). The player, on the v118 ambiances: « brumeuse c'est petit matin, actuelle matin, tropicale midi,
    /// actuelle/tropicale après-midi, dorée soir + nuit ». The hour runs (a day about 20 minutes, the night faster); the
    /// sun rises in the east, stands in the south at noon (55° up) and sets in the west; the light goes from one stage
    /// to the next (WorldManager.Looks, blended, the grading too); at night the moon (from the south-west), the stars and
    /// the windows lit. The « Heure » button jumps to the next stage, ⏸ stops the time; both kept in user://terraforge_settings.cfg.
    /// Probes: TD_HOUR=h (that hour, stopped), PROBE_HOURS (HydroProbe).
    /// </summary>
    public partial class WorldManager
    {
        // the stages: an hour, an ambiance (« apresmidi » halfway between the morning and noon), a name for the button
        private static readonly (float Hour, string Look, string Phase)[] DayKeys =
        {
            (4.5f, "nuit", "nuit"),
            (6.5f, "brumeuse", "petit matin"),
            (9.5f, "actuelle", "matin"),
            (12.5f, "tropicale", "midi"),
            (15.5f, "apresmidi", "après-midi"),
            (17.75f, "doree", "soir"),
            (20f, "nuit", "nuit"),
        };

        // where the button jumps: the stages' hours, and the middle of the night
        private static readonly float[] DayJumps = { 6.5f, 9.5f, 12.5f, 15.5f, 17.75f, 22f };

        private const float Sunrise = 6f, Sunset = 18.5f, NoonElevation = 55f;
        private const double DaySecondsPerHour = 60.0, NightSecondsPerHour = 30.0;   // (the night, 20 h to 4 h 30, twice as fast)
        private const string DaySettings = "user://terraforge_settings.cfg";   // ([day] hour, paused)

        private bool _dayCycle;
        private double _hour = 9.5;
        private bool _dayPaused, _daySaveQuiet;
        private double _daySaveIn = 60.0;
        private readonly Look _dayBuf = new();   // (the day's look, blended into it each frame)

        /// <summary>The hour shown (0 to 24), whether the day runs, and the stage's name.</summary>
        public double DayHour => _hour;
        public bool DayRunning => _dayCycle && !_dayPaused;
        public bool DayCycleOn => EnsureLook() != null && _dayCycle;
        public string DayPhase => PhaseAt(_hour);

        /// <summary>« 9 h 30 ».</summary>
        public string DayClock
        {
            get
            {
                int m = (int)System.Math.Round(_hour * 60.0) % (24 * 60);
                return $"{m / 60} h {m % 60:00}";
            }
        }

        private void InitDay()
        {
            var ic = System.Globalization.CultureInfo.InvariantCulture;
            string th = System.Environment.GetEnvironmentVariable("TD_HOUR");
            if (!string.IsNullOrEmpty(th) && double.TryParse(th, System.Globalization.NumberStyles.Float, ic, out double h))
            {
                _hour = ((h % 24.0) + 24.0) % 24.0;
                _dayPaused = true;
                _daySaveQuiet = true;   // (the probes never write the player's settings)
                return;
            }
            if (!string.IsNullOrEmpty(System.Environment.GetEnvironmentVariable("PROBE_MODE"))) _daySaveQuiet = true;
            var cfg = new ConfigFile();
            if (!_daySaveQuiet && cfg.Load(DaySettings) == Error.Ok)
            {
                _hour = ((System.Convert.ToDouble((float)cfg.GetValue("day", "hour", 9.5f)) % 24.0) + 24.0) % 24.0;
                _dayPaused = (bool)cfg.GetValue("day", "paused", false);
            }
        }

        private void SaveDay()
        {
            if (_daySaveQuiet) return;
            var cfg = new ConfigFile();
            cfg.Load(DaySettings);
            cfg.SetValue("day", "hour", (float)_hour);
            cfg.SetValue("day", "paused", _dayPaused);
            cfg.Save(DaySettings);
        }

        /// <summary>Each frame: the hour runs, the light follows at once (v120: by steps of 2 s the sun and the shadows jumped,
        /// the player: « on voit le soleil et les ombres se téléporter »); the sky only by steps of a degree (ApplyLook,
        /// SkySame); saved every minute. The time stopped: nothing to redo.</summary>
        private void UpdateDay(double delta)
        {
            if (EnsureLook() == null) return;
            if (_dayCycle && !_dayPaused)
            {
                _hour = (_hour + delta / (IsNightHour(_hour) ? NightSecondsPerHour : DaySecondsPerHour)) % 24.0;
                _look = DayLook(_hour);
                ConfigureEnvironment();
                _daySaveIn -= delta;
                if (_daySaveIn <= 0.0) { _daySaveIn = 60.0; SaveDay(); }
            }
            UpdateSunDisc();
        }

        private static bool IsNightHour(double h) => h >= 20.0 || h < 4.5;

        /// <summary>The next stage (the « Heure » button, K): the day comes back if one ambiance was shown alone.</summary>
        public void NextDayStage()
        {
            EnsureLook();
            double target = DayJumps[0];
            foreach (var j in DayJumps) if (j > _hour + 0.2) { target = j; break; }
            SetHour(target, _dayPaused, true);
        }

        /// <summary>Stops or restarts the time (⏸, O).</summary>
        public void ToggleDayPause()
        {
            EnsureLook();
            _dayPaused = !_dayPaused;
            SaveDay();
        }

        /// <summary>That hour now (the button, the probes' PROBE_HOURS).</summary>
        public void SetHour(double hour, bool paused, bool save)
        {
            EnsureLook();
            _dayCycle = true;
            _hour = ((hour % 24.0) + 24.0) % 24.0;
            _dayPaused = paused;
            _look = DayLook(_hour);
            ConfigureEnvironment();
            if (save) SaveDay();
        }

        /// <summary>The stage nearest in time, by name; the dawn and the dusk between the night and the day.</summary>
        private static string PhaseAt(double h)
        {
            var (i, s) = DaySegment(h);
            string a = DayKeys[i].Phase, b = DayKeys[i + 1].Phase;
            if (a == "nuit" && b != "nuit") return s < 0.35f ? a : s < 0.75f ? "aube" : b;
            if (b == "nuit" && a != "nuit") return s < 0.3f ? a : s < 0.75f ? "crépuscule" : b;
            return s < 0.5f ? a : b;
        }

        /// <summary>The two stages around an hour (DayKeys[i] and [i + 1]) and how far between them (0 to 1, eased).</summary>
        private static (int i, float s) DaySegment(double h)
        {
            int n = DayKeys.Length;
            // (past the last stage, the night until the first one the next day)
            if (h >= DayKeys[n - 1].Hour || h < DayKeys[0].Hour) return (n - 2, 1f);
            for (int i = 0; i < n - 1; i++)
            {
                if (h < DayKeys[i + 1].Hour)
                {
                    float t = (float)((h - DayKeys[i].Hour) / (DayKeys[i + 1].Hour - DayKeys[i].Hour));
                    return (i, t * t * (3f - 2f * t));
                }
            }
            return (n - 2, 1f);
        }

        /// <summary>The direction toward the sun at an hour (Godot axes: east +x, south +z, up +y): its arc from the east at
        /// sunrise to the west at sunset, up to NoonElevation in the south; under the horizon at night.</summary>
        private static Vector3 SunToward(double h)
        {
            double th;
            if (h >= Sunrise && h <= Sunset) th = System.Math.PI * (h - Sunrise) / (Sunset - Sunrise);
            else th = System.Math.PI * (1.0 + ((h - Sunset + 24.0) % 24.0) / (24.0 - (Sunset - Sunrise)));
            float e = Mathf.DegToRad(NoonElevation);
            var arc = new Vector3(0f, Mathf.Sin(e), Mathf.Cos(e));   // (up and south: noon)
            return (new Vector3(1f, 0f, 0f) * (float)System.Math.Cos(th) + arc * (float)System.Math.Sin(th)).Normalized();
        }

        /// <summary>The ambiance at an hour: the two stages blended, the light the sun's (dimmed near the horizon) or, once
        /// the sun is down, the moon's; the grading between the same two stages.</summary>
        private Look DayLook(double h)
        {
            var (i, s) = DaySegment(h);
            var a = FindLook(DayKeys[i].Look);
            var b = FindLook(DayKeys[i + 1].Look);
            var l = Look.LerpInto(a, b, s, _dayBuf);
            l.Label = PhaseAt(h);
            _gradeA = a;
            _gradeB = b;
            _gradeT = s;
            var sun = SunToward(h);
            float elev = Mathf.RadToDeg(Mathf.Asin(Mathf.Clamp(sun.Y, -1f, 1f)));
            // the moon's course: the sun's twelve hours on (up in the east at 18 h, down in the west at 6 h 30)
            var moon = SunToward((h + 12.0) % 24.0);
            float melev = Mathf.RadToDeg(Mathf.Asin(Mathf.Clamp(moon.Y, -1f, 1f)));
            var night = FindLook("nuit");
            float dark = Mathf.SmoothStep(0f, 8f, -elev);   // 0 while the sun is up, 1 once it is 8° under the horizon
            // the sky's glow where the sun is; its disc setting to the end (hidden by the sea and the hills; gone once two
            // degrees under), redder and softer near the horizon
            l.SkySun = sun;
            float low = Mathf.SmoothStep(12f, 0f, elev);
            l.SunDiscDir = sun;
            // (near the horizon less bright, or the tonemapping whitens it: an orange disc going down)
            float lowDisc = Mathf.SmoothStep(18f, 1f, elev);
            l.SunDiscStrength = Mathf.Lerp(6f, 0.9f, lowDisc) * Mathf.SmoothStep(-4f, -2.5f, elev);
            l.SunDiscColor = l.SunColor.Lerp(new Color(1f, 0.36f, 0.1f), lowDisc * 0.92f);
            // the warm band along the horizon on its side, as it sets or rises: strongest about the horizon, gone by 14°
            // up and by 10° under; redder as it goes down
            l.Sunset = Mathf.SmoothStep(14f, 2f, elev) * Mathf.SmoothStep(-10f, -2f, elev);
            l.SunsetColor = new Color(1f, 0.6f, 0.3f).Lerp(new Color(0.95f, 0.36f, 0.2f), Mathf.SmoothStep(4f, -4f, elev));
            // the sky around a low sun warmer and wider (the setting and the rising sun's glow), and the twilight's light
            // a little stronger while the sun is about the horizon (the land stays readable once the sun is down)
            float twilight = Mathf.SmoothStep(8f, 0f, elev) * (1f - dark);
            l.SunGlow *= 1f + 1.2f * low;
            l.SunGlowColor = l.SunGlowColor.Lerp(new Color(1f, 0.55f, 0.25f), low * 0.6f);
            l.AmbientEnergy *= 1f + 0.5f * twilight;
            // the moon's disc, pale while the sky is light
            l.MoonDiscDir = moon;
            l.MoonDiscStrength = night.Disc * Mathf.SmoothStep(-4f, -2.5f, melev) * (0.25f + 0.75f * dark);
            if (elev > 0f)
            {
                // (the sun's light to the end: it was fading over its last six degrees, the land dark before sunset)
                l.LightDir = -sun;
                l.SunEnergy *= Mathf.SmoothStep(0f, 2.5f, elev);
            }
            else
            {
                // (the light the moon's as the sky darkens: none at the moment the sun hands over to it)
                l.LightDir = -moon;
                l.SunColor = night.SunColor;
                l.SunEnergy = night.SunEnergy * Mathf.SmoothStep(0f, 6f, melev) * dark;
            }
            return l;
        }
    }
}
