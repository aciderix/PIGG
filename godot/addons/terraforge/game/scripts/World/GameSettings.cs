using Godot;

namespace TreasureDigger.World
{
    /// <summary>Player settings kept between sessions (user://terraforge_settings.cfg).</summary>
    public static class GameSettings
    {
        private const string Path = "user://terraforge_settings.cfg";
        private static bool _loaded, _dev, _relief, _rugged, _spectacle, _jeuReel;
        private static int _piste;

        /// <summary>Dev mode: the map shows the cache (objective) of the current hunt.</summary>
        public static bool Dev
        {
            get { Load(); return _dev; }
            set { Load(); _dev = value; Save(); }
        }

        /// <summary>The engine of the generation and the loading (the « Moteur » button, Native): the Rust one, or the C#.</summary>
        public static bool RustEngine
        {
            get { Load(); return _rust; }
            set { Load(); _rust = value; Save(); }
        }
        private static bool _rust = true;

        /// <summary>Where one is and the images a second, written under the minimap (the menu's « Position à l'écran »).</summary>
        public static bool Infos
        {
            get { Load(); return _infos; }
            set { Load(); _infos = value; Save(); }
        }
        private static bool _infos = true;

        /// <summary>Trial "squelette": the Île Mère's relief made like the real islands' (the « Relief » button,
        /// GenExperiments.Squelette).</summary>
        public static bool ReliefTrial
        {
            get { Load(); return _relief; }
            set { Load(); _relief = value; Save(); }
        }

        /// <summary>Trial "découpe": with the trial relief, the Île Mère's coast rugged (GenExperiments.Decoupe).</summary>
        public static bool ReliefRugged
        {
            get { Load(); return _rugged; }
            set { Load(); _rugged = value; Save(); }
        }

        /// <summary>Trial "spectaculaire": with the trial relief, the game's islands' charm brought to it
        /// (GenExperiments.Spectacle).</summary>
        public static bool ReliefSpectacle
        {
            get { Load(); return _spectacle; }
            set { Load(); _spectacle = value; Save(); }
        }

        /// <summary>Trial "jeu + réel": the game's own Île Mère worn as the real islands are (GenExperiments.JeuReel).</summary>
        public static bool ReliefJeuReel
        {
            get { Load(); return _jeuReel; }
            set { Load(); _jeuReel = value; Save(); }
        }

        /// <summary>The game relief's noise, the « pistes » (GenExperiments.Piste): 0, the game's relief; 1 to 3. Piste 2 by
        /// default since v145 (the player: « Oui on passe en par défaut »).</summary>
        public static int ReliefPiste
        {
            get { Load(); return _piste; }
            set { Load(); _piste = value; Save(); }
        }

        /// <summary>The relief a new game starts on: piste 2, the game's relief turned down the slope and drained
        /// (docs/essais/phase3.md sections 2.27 and 2.28).</summary>
        public const int DefaultPiste = 2;
        /// <summary>Raised when the default relief changes: a phone set up before is moved to it once, then keeps whatever
        /// is chosen in the picker.</summary>
        private const int DefaultRevision = 1;

        private static void Load()
        {
            if (_loaded) return;
            _loaded = true;
            _piste = DefaultPiste;
            var cfg = new ConfigFile();
            if (cfg.Load(Path) != Error.Ok) return;
            _dev = cfg.GetValue("game", "dev", false).AsBool();
            _rust = cfg.GetValue("game", "moteur_rust", true).AsBool();
            _infos = cfg.GetValue("game", "infos", true).AsBool();
            _relief = cfg.GetValue("game", "relief_reel", false).AsBool();
            _rugged = cfg.GetValue("game", "relief_decoupe", false).AsBool();
            _spectacle = cfg.GetValue("game", "relief_spectacle", false).AsBool();
            _jeuReel = cfg.GetValue("game", "relief_jeureel", false).AsBool();
            _piste = cfg.GetValue("game", "relief_piste", DefaultPiste).AsInt32();
            // (the default relief changed since this phone last chose one: moved to it, once)
            if (cfg.GetValue("game", "relief_defaut", 0).AsInt32() < DefaultRevision)
            {
                _relief = false; _rugged = false; _spectacle = false; _jeuReel = false; _piste = DefaultPiste;
                Save();
            }
        }

        private static void Save()
        {
            var cfg = new ConfigFile();
            cfg.Load(Path);
            cfg.SetValue("game", "dev", _dev);
            cfg.SetValue("game", "moteur_rust", _rust);
            cfg.SetValue("game", "infos", _infos);
            cfg.SetValue("game", "relief_reel", _relief);
            cfg.SetValue("game", "relief_decoupe", _rugged);
            cfg.SetValue("game", "relief_spectacle", _spectacle);
            cfg.SetValue("game", "relief_jeureel", _jeuReel);
            cfg.SetValue("game", "relief_piste", _piste);
            cfg.SetValue("game", "relief_defaut", DefaultRevision);
            cfg.Save(Path);
        }
    }
}
