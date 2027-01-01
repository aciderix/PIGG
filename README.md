# PIGG · Procedural Island Generator for Godot

**Français** · [English](README.en.md) · [Ouvrir l’éditeur Web](https://aciderix.github.io/PIGG/atelier/?lang=fr) · [Téléchargements](https://github.com/aciderix/PIGG/releases/latest)

Générez un archipel en 3D dans votre navigateur, puis reprenez-le dans Godot avec le même profil JSON. PIGG utilise le générateur Rust, ses textures, son réseau hydrographique, sa végétation et son cycle solaire.

![Vue depuis le large dans Godot avec le profil de référence](docs/archipel.png)

## Par où commencer ?

| Pour… | Choisissez |
| --- | --- |
| Essayer sans installation | [Éditeur Web](https://aciderix.github.io/PIGG/atelier/?lang=fr) ou [mode mobile](https://aciderix.github.io/PIGG/atelier/?mode=eco&lang=fr) |
| Ouvrir la scène d’exemple | **PIGG-Godot.zip** |
| Ajouter l’extension à un projet Godot .NET | **PIGG-addon.zip** |
| Héberger l’éditeur sur votre serveur | **PIGG-Web.zip** |

Les trois archives se trouvent dans [la dernière version publiée](https://github.com/aciderix/PIGG/releases/latest), avec leurs sommes SHA-256. Le téléchargement automatique du code source de GitHub ne contient pas les bibliothèques natives compilées.

Depuis la version 0.5.0, le projet s’appelle **PIGG**. Les chemins `addons/terraforge/`, l’assemblage C# `TerraForge`, la scène `TerraWorld3D` et le format de profil v162 restent compatibles avec la série 0.4. Pour une mise à jour, sauvegardez vos scènes et profils, fermez Godot, remplacez le dossier de l’extension, puis recompilez.

## Atelier Web

Le navigateur doit prendre en charge WebAssembly et WebGL 2. La première visite charge environ **218 Mio**. Le terrain et les rivières sont calculés localement. Le bouton **EN** passe en anglais sans relancer la génération. **FR** rétablit le français. Une adresse avec `?lang=fr` ou `?lang=en` a priorité sur le choix enregistré, puis sur la langue du navigateur.

1. Dans **Monde**, choisissez une graine X/Z, l’un des six reliefs et l’une des trois échelles. **Au hasard** change la graine. **Par défaut** restaure les réglages du formulaire.
2. Dans **Terrain**, cherchez un des 124 paramètres en français, en anglais ou par son identifiant. Essayez « plage » ou `beachScale`.
3. Cliquez sur **Générer le paysage** pour appliquer les modifications. **Annuler** et **Rétablir** relancent les variantes mémorisées, jusqu’à 20 générations pendant la session.
4. Dans **Lumière**, utilisez le curseur ou choisissez Aube, Midi, Soir ou Nuit. **Reprendre** relance le cycle solaire.
5. Dans **Profils**, exportez le formulaire en JSON ou importez un profil puis générez le paysage. **Marquer** mémorise le cadrage et fournit une ligne GDScript. **Y revenir** rappelle ce cadrage jusqu’à la prochaine génération.

Le profil contient la graine, le relief, l’échelle et les 124 valeurs de terrain. La caméra, l’heure et la qualité graphique sont indépendantes.

Sur PC, cliquez dans le paysage, puis utilisez les flèches ou ZQSD (WASD). Glissez pour tourner la caméra, utilisez Espace pour monter, C pour descendre, Maj pour accélérer et Échap pour arrêter le mouvement. La cible ramène au départ. Sur mobile, glissez dans la vue, maintenez les flèches ou les touches + et −. Touchez un onglet pour l’ouvrir, puis touchez-le à nouveau pour le refermer.

| Rendu | Réglages |
| --- | --- |
| [Élevée](https://aciderix.github.io/PIGG/atelier/?mode=godot&lang=fr) | Résolution 3D à 90 %, MSAA 4×, lueur et ombres à 90 m |
| [Fluide](https://aciderix.github.io/PIGG/atelier/?mode=fluide&lang=fr) | Résolution à 75 %, ombres à 28 m, sans MSAA ni lueur |
| [Éco](https://aciderix.github.io/PIGG/atelier/?mode=eco&lang=fr) | Résolution à 60 %, sans ombres, MSAA ni lueur. Les rivières lointaines attendent une approche à 6 km. |

Le mode Éco est sélectionné au démarrage sur les appareils dont le pointeur principal est tactile, sauf si le lien précise un mode. Le changement de qualité est immédiat. Les textures et le téléchargement initial restent identiques. La mémoire disponible peut limiter le fonctionnement sur téléphone. Les contrôles tactiles ont été testés en émulation Chromium.

Pour héberger la version autonome, décompressez **PIGG-Web.zip**, lancez `python3 -m http.server 8000 --bind 127.0.0.1` dans le dossier, puis ouvrez [localhost](http://127.0.0.1:8000/?lang=fr). Un serveur HTTP statique suffit.

## Installation

Les archives Godot ciblent **Windows x64** et **Linux x86_64**. Installez Godot **4.7.2 .NET** et les SDK .NET 8 et 9. L’édition standard de Godot ne compile pas le projet C#. Les versions publiées incluent déjà la DLL Windows et la bibliothèque Linux. La publication Linux contrôle que les symboles requis ne dépassent pas glibc 2.39.

### Projet d’exemple

1. Décompressez **PIGG-Godot.zip** et exécutez `dotnet build` dans le dossier contenant `TerraForge.csproj`.
2. Dans le gestionnaire de projets de Godot .NET, choisissez **Importer**, sélectionnez `project.godot`, puis ouvrez le projet. Laissez Godot importer les ressources.
3. Lancez la scène avec **F5**. La console doit afficher `Rust True x86_64`. Si Rust est inactif, contrôlez **Use Rust**, la plateforme et le dossier `addons/terraforge/game/native/`.

Le maintien du bouton droit de la souris oriente la caméra. Utilisez les flèches ou ZQSD, Maj pour accélérer et Espace ou C pour modifier l’altitude. G active la marche, B le mode bateau et N génère une nouvelle graine.

### Extension dans un projet existant

1. Décompressez **PIGG-addon.zip** à la racine du projet. Vérifiez la présence de `res://addons/terraforge/plugin.cfg`.
2. Dans le fichier `.csproj` de votre projet, ajoutez ces propriétés à un groupe `PropertyGroup`. Compilez avec `dotnet build`.

```xml
<AllowUnsafeBlocks>true</AllowUnsafeBlocks>
<LangVersion>latest</LangVersion>
```

3. Activez **PIGG** dans les extensions des paramètres du projet. Redémarrez l’éditeur pour charger les paramètres des shaders.
4. Ouvrez une scène 3D avec une racine et choisissez **Projet → Outils → PIGG • Ajouter un paysage**. Un seul paysage peut être actif par processus.

![Vue au sol dans Godot](docs/sous-bois.png)

## Aperçu dans Godot sans lancer le jeu

Depuis la version de test **0.6.0**, Godot propose un écran **PIGG**. La version 0.5.0 du Store ne contient pas cet écran. Pour essayer la branche, ouvrez la dernière exécution réussie de [PIGG editor preview](https://github.com/aciderix/PIGG/actions?query=branch%3Afeature%2F0.6-editor-preview) avec un compte GitHub, téléchargez **PIGG-Godot-preview** dans les artefacts et suivez la procédure du projet d’exemple jusqu’à l’étape 2.

1. Ouvrez `addons/terraforge/TerraWorld3D.tscn` ou ajoutez un paysage à une scène 3D. Sélectionnez **TerraWorld3D** et cliquez sur **Aperçu 3D** dans l’inspecteur. Vous pouvez aussi ouvrir l’écran **PIGG** en haut de l’éditeur et cliquer sur **Générer**.
2. Modifiez la graine ou les paramètres du **WorldManager**. Relancez la génération ou cochez **Actualisation auto** pour la déclencher après une pause dans les modifications. Les réglages non enregistrés sont pris en compte.
3. Faites glisser la souris avec le bouton gauche pour tourner autour du terrain, le droit pour regarder autour de vous, ou Maj et le bouton gauche pour vous déplacer. La molette zoome. **Vue initiale** rétablit la caméra de départ.
4. Masquez le terrain, l’océan, les rivières ou la végétation pour examiner le relief. La distance limite la vue immédiatement. La qualité s’applique à la génération suivante. Ces deux réglages restent propres à l’aperçu.
5. Cliquez sur **Afficher dans la scène 3D** pour placer vos objets dans l’éditeur habituel. Revenez dans **PIGG** pour retirer cette superposition. **Arrêter** interrompt une génération et **Effacer** retire l’aperçu.

![Aperçu du profil de référence dans l’éditeur Godot](docs/preview.png)

L’aperçu montre la zone chargée autour de la caméra initiale. Godot exécute le générateur dans un processus séparé et charge une scène temporaire. Prévoyez de la mémoire et de l’espace disque pour cette seconde instance. Le premier calcul des cours d’eau et la compilation des shaders peuvent prendre du temps. Le terrain temporaire reste hors de la scène enregistrée. Utilisez **F5** pour tester le chargement de nouvelles zones, la physique et le cycle solaire.

Après compilation native, lancez `python3 tests/preview.py --godot <exécutable-Godot-.NET>` pour tester dans une copie isolée. Avec un écran disponible, ajoutez `--render` pour enregistrer deux captures dans `build/preview-render/`.

## Marcher sur le terrain dans Godot

Dans la version de test **0.7.0-dev**, ouvrez `res://addons/terraforge/examples/BeachWalk.tscn` et appuyez sur **F6**. Le personnage apparaît sur la plage du profil de référence. Utilisez les flèches pour marcher, le bouton droit de la souris pour regarder autour de vous et Espace pour sauter. La scène de démarrage d’origine garde sa caméra libre.

![Vue de départ de la scène BeachWalk dans Godot](docs/beach-walk.png)

Pour intégrer votre personnage, sélectionnez **WorldManager** puis dépliez **Gameplay / Jeu**.

1. Activez **Terrain Collisions**. Les collisions sont désactivées par défaut. Réglez **Collision Radius** entre 8 et 256 m (96 m par défaut). PIGG crée des corps statiques pour les tuiles visibles qui touchent cette zone. La création commence après le chargement du paysage. Les tuiles proches du centre sont prioritaires.
2. Dans **Follow Target**, indiquez la racine de votre personnage, par exemple un `CharacterBody3D` placé à côté de `TerraWorld3D`. Rendez sa caméra active. Le chargement du terrain suit alors le personnage et PIGG suspend les commandes de sa caméra libre. Si la cible est vide, le terrain suit la caméra de PIGG.
3. Vérifiez que le masque de votre personnage inclut **Terrain Collision Layer**. **Terrain Collision Mask** définit les couches que le terrain prend en compte. Pour le départ, attendez que `WorldManager.HasTerrainCollision(position_globale)` soit vrai, puis vérifiez le sol par un rayon dans `_physics_process`. La scène d’exemple montre comment placer la capsule au-dessus du point de contact.

`TerraWorld3D.ToGodotPosition(x, y, z)` convertit les coordonnées absolues du générateur en position Godot. `ToWorldPosition(position_globale)` renvoie les trois coordonnées absolues en double précision. Lors d’un changement d’origine, PIGG déplace déjà la cible et ses enfants. Appliquez la translation du signal `WorldManager.OriginShifted` une seule fois aux autres objets du jeu qui doivent rester alignés.

Le sol physique reprend les triangles du terrain avant les déformations du shader. L’eau et la végétation restent visuelles. Le rayon se mesure horizontalement et la couverture dépend des tuiles chargées. Après une téléportation ou une régénération, attendez le retour du sol avant de réactiver la gravité. Ces paramètres de jeu sont enregistrés dans la scène Godot et restent indépendants des profils JSON v162.

Pour exécuter les tests après compilation et import, utilisez `python3 tests/gameplay.py --godot <exécutable-Godot-.NET>`.

## Inspecteur et API

Les commandes de PIGG suivent la langue de l’éditeur Godot, en français ou en anglais. Sélectionnez **TerraWorld3D** pour choisir un éclairage fixe, tirer une graine ou importer et exporter des profils. Ctrl+Z annule ces modifications. Décochez **Freeze Time** pour rétablir le cycle solaire.

Dans **WorldManager**, laissez **Preset** sur **Custom** et dépliez **Params**. Les options **Seed**, **Relief**, **WorldScale**, **StartQuality**, **ForestMode**, **GroundStrength** et **UseRust** se règlent directement sur ce nœud. L’effet des 124 champs varie selon le mode de génération. Le champ historique `chunkRenderDistance` ne pilote pas le quadtree actuel.

**Avant le lancement**, l’import dans l’inspecteur peut changer l’échelle. **Pendant l’exécution**, `ImportProfile(json)` exige l’échelle déjà utilisée par la scène. La méthode renvoie une chaîne vide et régénère le terrain en cas de succès. Une erreur laisse le profil actif intact.

Exemple GDScript à attacher au parent du nœud `TerraWorld3D`. La ligne `paysage.SetView(...)` peut être remplacée par celle copiée depuis l’atelier Web.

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
    print(paysage.SampleGrid(19181, -24953, 32, 32, 1.0).size())
    paysage.SetView(19181, 4.76617, -24953, 61.0, -6.0)
    print(profil)
```

Les coordonnées absolues suivent les axes X et Z du générateur. L’API gère le décalage d’origine et l’inversion de Z dans Godot. `HeightAt` peut renvoyer `NaN` si la hauteur est indisponible. `SampleGrid` accepte de 1 à 2 048 points par axe, avec un pas positif. Elle renvoie un tableau vide avant le chargement ou si les arguments sont invalides. Les signaux sont `GenerationStarted`, `ProgressChanged` et `LandscapeReady`. Utilisez `IsNative()` et `EngineStops()` pour contrôler l’utilisation de Rust.

## Mesures et profil de référence

Sur le profil de référence, après le chargement, 16 déplacements successifs de 25 m sur l’axe X produisent 1 858 mises à jour de végétation contre 5 167 en 0.3.0. Les messages binaires du Worker vers la scène représentent 23,9 Mo contre 58,3 Mo. Les mesures portent sur les données transférées en mémoire, indépendamment de la fréquence d’affichage ou du débit réseau.

Le calcul des bassins éloignés est confié à un deuxième Worker. Le calcul d’une île est suivi de l’ajustement des cours d’eau au terrain et d’une mise à jour des tuiles concernées. L’ordre de disponibilité des îles lointaines varie avec les déplacements et le cache. Une vue en cours de chargement peut donc différer de la référence stabilisée.

### Rendus de référence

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

[Comparez les deux rendus avec le curseur](https://aciderix.github.io/PIGG/#comparaison). À 9 h 30, sur les deux captures de 960 × 540 sans interface, l’écart absolu moyen est de **4,74 niveaux sur 255** par composante RVB. Ce chiffre décrit cette vue uniquement. Les vagues et les nuages sont animés et les deux captures ne sont pas synchronisées à l’image près.

Ces chiffres décrivent la machine de référence. Deux machines peuvent produire des empreintes différentes pour une même graine. Sur Linux et Windows, le test de l’aperçu compare chaque tuile à celle calculée en jeu sur la même machine. Le journal indique aussi combien de tuiles correspondent exactement à la référence v162.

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

Pour compiler le plugin sous Windows x64, installez les SDK .NET 8 et 9, PowerShell 7, Rust stable MSVC et les outils de compilation Visual C++. Lancez `pwsh -File tools/windows.ps1`. Le script télécharge Godot .NET 4.7.2, vérifie la somme SHA-256, compile la DLL et le projet, puis exécute la scène de test. Pour réutiliser une installation, ajoutez `-Godot "C:\chemin\Godot_v4.7.2-stable_mono_win64_console.exe"`.

Pour tester l’atelier dans Chromium, installez Playwright pour Node.js et son navigateur Chromium, puis lancez les commandes suivantes avec le serveur local en cours d’exécution.

```sh
PAGES_URL=http://127.0.0.1:8000/ node tests/site.cjs
ATELIER_URL=http://127.0.0.1:8000/atelier/ node tests/controls.cjs
ATELIER_URL=http://127.0.0.1:8000/atelier/ node tests/browser.cjs --render
ATELIER_URL=http://127.0.0.1:8000/atelier/ node tests/streaming.cjs
```

Le [workflow Pages](.github/workflows/pages.yml) construit les fichiers à partir de `main` et déploie seulement `dist/pages`. Pour une copie du dépôt, sélectionnez **Settings → Pages → Source → GitHub Actions**, puis lancez **Publier PIGG** dans Actions. Le projet utilise des chemins relatifs et ne nécessite aucune deuxième branche. Une compilation locale n’embarque que les bibliothèques natives disponibles sur cette machine. Le workflow de publication assemble les deux plateformes. Les archives de téléchargement se trouvent dans [Releases](https://github.com/aciderix/PIGG/releases).

Les sources et les données de ce dépôt conservent leurs droits respectifs. Voir [les crédits et mentions de tiers](THIRD-PARTY.txt).
