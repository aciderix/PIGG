<div align="center">

# TerraForge

**Des archipels procéduraux à explorer dans Godot et dans le navigateur.**

[![Godot](https://img.shields.io/badge/Godot-4.7.2%20.NET-478cbf)](https://godotengine.org/) ![Rust](https://img.shields.io/badge/Moteur-Rust-b35829) ![WebAssembly](https://img.shields.io/badge/WebAssembly-WebGL%202-6254c9)

[Atelier Web](https://aciderix.github.io/TerraForge/) · [Comparer Godot et Web](https://aciderix.github.io/TerraForge/#comparaison) · [Téléchargements](https://github.com/aciderix/TerraForge/releases) · [Installation](#installation)

![Vue depuis le large dans Godot, profil Piste 2](docs/archipel.png)

</div>

Choisissez une graine, modelez le relief et suivez le cours des rivières jusqu’au lagon. Les profils JSON permettent de retrouver dans Godot un paysage préparé dans l’atelier Web.

| Composant | Fonctionnement |
| --- | --- |
| Paysage | 124 paramètres exposés, six modes de relief et trois échelles |
| Godot | Plugin pour Godot 4.7.2 .NET, scène 3D et API GDScript |
| Génération | Calcul en Rust, maillages à plusieurs niveaux de détail, hydrologie et végétation |
| Web | WebAssembly dans un Worker et rendu Godot WebGL 2, entièrement côté navigateur |

TerraForge utilise la version 162 du générateur de paysages. La scène contient le terrain, le réseau hydrographique, la végétation et le cycle solaire.

## Installation

Pour essayer la scène complète, utilisez **TerraForge-Godot.zip** dans les [versions publiées](https://github.com/aciderix/TerraForge/releases). Depuis la 0.4.0, les archives du projet et de l’extension incluent le moteur Rust pour **Windows x64** et **Linux x86_64**. Sur Linux, utilisez la version 0.4.1 ou ultérieure. La 0.4.0 nécessite glibc 2.43. La 0.4.1 est compilée sur Ubuntu 24.04 et limite les symboles requis à glibc 2.39 au maximum. Installez Godot 4.7.2 **.NET** et les SDK .NET 8 et 9. Dans le dossier décompressé, exécutez les commandes suivantes en remplaçant `godot-mono` par le chemin vers Godot .NET.

```sh
dotnet build
godot-mono --headless --import
godot-mono --editor
```

Sous Windows, le bouton **Importer** du gestionnaire de projets permet aussi d’ouvrir le fichier `project.godot` après `dotnet build`. Utilisez l’exécutable Godot .NET 64 bits. Conservez `addons/terraforge/game/native/windows/terraforge.dll` à son emplacement. La console de la scène doit afficher `Rust True x86_64`. Le test Windows automatisé lance Godot sans affichage, charge la DLL et vérifie le terrain, les profils et une seconde génération.

Lancez la scène avec **F5**. Les flèches déplacent la caméra. Maintenez le bouton droit de la souris pour regarder autour de vous. Espace et C modifient l’altitude. Maj accélère.

Pour ajouter TerraForge à un projet existant, décompressez **TerraForge-addon.zip** à sa racine. Activez `AllowUnsafeBlocks` et mettez `LangVersion` sur `latest` dans le fichier de projet C#. Après compilation, activez TerraForge dans les paramètres des extensions, redémarrez l’éditeur et choisissez **Projet → Outils → TerraForge • Ajouter un paysage**.

![Vue au sol du profil de référence](docs/sous-bois.png)

## Paramètres et API

Sélectionnez **TerraWorld3D** dans l’arbre de la scène pour afficher les commandes de l’extension en haut de l’inspecteur. **Graine aléatoire** propose un autre archipel. **Aube**, **Midi**, **Soir** et **Nuit** fixent l’éclairage au lancement. Décochez **Freeze Time** pour réactiver le cycle.

Avec **Importer un profil JSON**, reprenez les paramètres d’un paysage Web, échelle comprise, avant de lancer la scène. L’import, le tirage de graine et les réglages de lumière sont annulables avec Ctrl+Z. **Exporter le profil JSON** enregistre les paramètres du terrain. L’éclairage et la position de la caméra restent indépendants du profil.

Dépliez **TerraWorld3D → WorldManager → Params** dans l’inspecteur. Les 124 champs exposés de WorldParams couvrent la répartition des îles, les plages, les pentes, les montagnes, la végétation, les bruits et le rendu. Leur effet dépend de la voie de génération choisie. Certains champs historiques, dont `chunkRenderDistance`, ne pilotent pas le quadtree actuel. Laissez **Preset** sur **Custom** pour appliquer votre ressource. Sur WorldManager, modifiez aussi **Seed**, **Relief**, **WorldScale**, **StartQuality**, **ForestMode**, **GroundStrength** ou **UseRust**. Sur la racine, **OverrideTime**, **Hour** et **FreezeTime** fixent l’éclairage.

Exemple à attacher à la scène parente en GDScript.

```gdscript
extends Node3D

@onready var paysage = $TerraWorld3D

func _ready():
    if not paysage.IsLoaded():
        await paysage.LandscapeReady
    var profil = paysage.ExportProfile()
    var params = paysage.get_node("WorldManager").Params.duplicate()
    params.beachGrassBlend = 0.81
    paysage.Generate(Vector2(12345, 67890), params)
    await paysage.LandscapeReady
    print(paysage.HeightAt(19181, -24953))
    var grille = paysage.SampleGrid(19181, -24953, 32, 32, 1.0)
    print(grille.size())
    paysage.SetView(19181, 4.76617, -24953, 61.0, -6.0)
    print(profil)
```

Les coordonnées absolues suivent la convention X et Z du générateur. L’API tient compte du décalage d’origine et du signe de Z dans Godot. Les signaux disponibles sont `GenerationStarted`, `ProgressChanged` et `LandscapeReady`. `IsNative()` et `EngineStops()` permettent de vérifier l’utilisation de Rust. `ImportProfile(texte_json)` renvoie une chaîne vide en cas de succès et lance la régénération. Le profil contient graine, échelle, relief et WorldParams. Pour un import à l’exécution, sélectionnez l’échelle du profil avant le lancement de la scène. Les options de présentation et la caméra sont propres à la scène.

## Atelier Web

[Ouvrir l’atelier 3D](https://aciderix.github.io/TerraForge/atelier/) dans un navigateur récent avec WebAssembly et WebGL 2. La première visite charge environ 218 Mio de moteur, de textures et de modèles. Le relief et les rivières sont ensuite calculés sur l’appareil. Le chargement initial dépend du processeur et de la carte graphique.

La liste en haut de la scène change les réglages graphiques sans relancer la génération. Au démarrage, l’éditeur choisit Éco pour un écran tactile à pointeur principal peu précis, et Élevée sur ordinateur. Un lien avec le paramètre `mode` force le choix. Le compteur affiche le nombre d’images par seconde.

| Réglage | Rendu |
| --- | --- |
| [Élevée](https://aciderix.github.io/TerraForge/atelier/?mode=godot) | Référence avec échelle 3D de 90 %, MSAA 4×, lueur et ombres à 90 m |
| [Fluide](https://aciderix.github.io/TerraForge/atelier/?mode=fluide) | Échelle de 75 %, ombres à 28 m, MSAA et lueur désactivés |
| [Éco · Mobile](https://aciderix.github.io/TerraForge/atelier/?mode=eco) | Échelle de 60 %, ombres, MSAA et lueur désactivés. Le calcul des rivières éloignées attend que l’île s’approche à 6 km. |

Sur écran tactile, faites glisser la vue pour regarder autour de vous. Maintenez les flèches pour naviguer, **+** et **−** pour changer d’altitude. Le mode Éco conserve les textures et le téléchargement initial. La mémoire disponible peut limiter l’utilisation sur les téléphones. Les essais tactiles sont effectués en émulation dans Chromium.

Sur mobile, ouvrez un outil avec la barre du bas. Touchez de nouveau son icône pour revenir à la vue 3D. Sur PC, cliquez dans le paysage avant d’utiliser les flèches ou ZQSD (WASD). Faites glisser la souris pour regarder autour de vous. Espace et C modifient l’altitude, Maj accélère. Échap arrête la caméra. La cible ramène au départ.

- **Monde** regroupe la graine, le relief et l’échelle. **Annuler** et **Rétablir** relancent une variante parmi les 20 dernières générations de la session.
- **Terrain** permet de rechercher un réglage par nom français ou par nom de champ. Cliquez sur **Générer le paysage** pour appliquer vos modifications.
- **Lumière** propose quatre heures et un curseur. **Reprendre** relance le cycle jour-nuit.
- **Profils** importe ou exporte un fichier JSON. **Marquer** conserve un point de vue jusqu’à la prochaine génération. Copiez la ligne `paysage.SetView(...)` pour retrouver ce cadrage dans Godot après le signal `LandscapeReady`.

Pour servir la version autonome, décompressez **TerraForge-Web.zip** et exécutez `python3 -m http.server 8000 --bind 127.0.0.1` dans le dossier. Ouvrez [localhost sur le port 8000](http://127.0.0.1:8000/). Le serveur fournit uniquement les fichiers statiques.

### Coût des déplacements

Sur le profil de référence, après le chargement, 16 déplacements successifs de 25 m sur l’axe X produisent 1 858 mises à jour de végétation contre 5 167 en 0.3.0. Les messages binaires du Worker vers la scène représentent 23,9 Mo contre 58,3 Mo. Les mesures portent sur les données transférées en mémoire, indépendamment de la fréquence d’affichage ou du débit réseau.

Le calcul des bassins éloignés est confié à un deuxième Worker. Le calcul d’une île est suivi de l’ajustement des cours d’eau au terrain et d’une mise à jour des tuiles concernées. L’ordre de disponibilité des îles lointaines varie avec les déplacements et le cache. Une vue en cours de chargement peut donc différer de la référence stabilisée.

## Profil de référence

Choisissez les graines **12345 et 67890**, le relief **Piste 2** et l’échelle **Tahiti**. Les deux captures en haut de page proviennent de Godot à 9 h 30. Les captures suivantes proviennent de Chromium.

Les captures de l’interface ont été réalisées dans Chromium avec un rendu logiciel. Le compteur d’images par seconde reflète cette machine de test.

| Matin dans l’atelier | Crépuscule | Nuit |
| --- | --- | --- |
| [![9 h 30](docs/web-matin.png)](docs/web-matin.png) | [![18 h](docs/web-soir.png)](docs/web-soir.png) | [![22 h](docs/web-nuit.png)](docs/web-nuit.png) |

| Contrôle sur ce profil | Résultat |
| --- | --- |
| Tuiles visibles, jeu v162 et plugin au large | 381 sur 381 identiques |
| Tuiles visibles, jeu v162 et plugin sur la plage | 361 sur 361 identiques |
| Hauteurs, Godot et WebAssembly dans Chromium | 5 402 sur 5 402 identiques |
| Flux du Worker Web | 381 puis 361 tuiles, cours d’eau et végétation chargés |

[Comparez les deux rendus avec le curseur](https://aciderix.github.io/TerraForge/#comparaison). À 9 h 30, sur les deux captures de 960 × 540 sans interface, l’écart absolu moyen est de **4,74 niveaux sur 255** par composante RVB. Ce chiffre décrit cette vue uniquement. Les vagues et les nuages sont animés et les deux captures ne sont pas synchronisées à l’image près.

La comparaison des tuiles porte sur les sommets, les normales, les couleurs, les UV, les UV2, le canal CUSTOM0 et les indices. Elle utilise les empreintes des tuiles du jeu enregistrées dans [tests/fixtures](tests/fixtures). Les données hydrologiques doivent être identiques. Les tests de hauteur couvrent une grille au pas de 500 m. Les autres graines et les images complètes ne sont pas couvertes par ces mesures.

Le rendu Web utilise le moteur Compatibility de Godot. Le plugin de référence utilise Mobile. La lumière directe et la lumière ambiante sont combinées en espace linéaire avant la conversion d’affichage dans [le shader WebGL](tools/linear_light.py). Les courbes d’éclairage et les tables de couleurs sont exportées depuis le code C# du plugin. Le filtrage des textures, le mélange de l’eau transparente, les ombres et le post-traitement peuvent encore varier selon le pilote et le moteur de rendu.

## Compilation et GitHub Pages

Sous Linux x86_64, installez Python 3.10+, Make, Node.js 22+, Rust stable avec rustup, les SDK .NET 8 et 9, Godot 4.7.2 .NET et Godot standard 4.7.2 avec son modèle Web officiel sans threads. Placez la version standard sous le nom `godot` dans le PATH. Donnez à `GD` le chemin de Godot .NET.

```sh
export GD=/chemin/vers/godot-mono
rustup target add wasm32-unknown-unknown
make native          # bibliothèque Rust, assemblage C# et import Godot
make test            # contrôles Godot, WebAssembly et Worker
make package pages   # archives dans dist/ et site dans dist/pages/
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist/pages
```

Sous Windows x64, pour compiler à partir des sources, installez aussi PowerShell 7, Rust stable MSVC et les outils de compilation Visual C++. Lancez `pwsh -File tools/windows.ps1`. Le script télécharge Godot .NET 4.7.2, vérifie la somme SHA-256, compile la DLL et le projet, puis exécute la scène de test. Pour réutiliser une installation, ajoutez `-Godot "C:\chemin\Godot_v4.7.2-stable_mono_win64_console.exe"`.

Pour tester l’atelier dans Chromium, installez Playwright pour Node.js et lancez la commande suivante avec le serveur local en cours d’exécution.

```sh
ATELIER_URL=http://127.0.0.1:8000/atelier/ node tests/controls.cjs
ATELIER_URL=http://127.0.0.1:8000/atelier/ node tests/browser.cjs --render
ATELIER_URL=http://127.0.0.1:8000/atelier/ node tests/streaming.cjs
```

Le [workflow Pages](.github/workflows/pages.yml) construit les fichiers à partir de `main` et déploie seulement `dist/pages`. Pour une copie du dépôt, sélectionnez **Settings → Pages → Source → GitHub Actions**, puis lancez **Publier TerraForge** dans Actions. Le projet utilise des chemins relatifs et ne nécessite aucune deuxième branche. Les archives de téléchargement se trouvent dans [Releases](https://github.com/aciderix/TerraForge/releases).

Les sources et les données de ce dépôt conservent leurs droits respectifs. Voir [les crédits et mentions de tiers](THIRD-PARTY.txt).
