<div align="center">

# TerraForge

**Des archipels procéduraux à explorer dans Godot et dans le navigateur.**

[![Godot](https://img.shields.io/badge/Godot-4.7.2%20.NET-478cbf)](https://godotengine.org/) ![Rust](https://img.shields.io/badge/Moteur-Rust-b35829) ![WebAssembly](https://img.shields.io/badge/WebAssembly-WebGL%202-6254c9)

[Atelier Web](https://aciderix.github.io/TerraForge/) · [Téléchargements](https://github.com/aciderix/TerraForge/releases) · [Installation](#installation)

![Vue depuis le large dans Godot, profil Piste 2](docs/archipel.png)

</div>

Choisissez une graine, modelez le relief et suivez le cours des rivières jusqu’au lagon. Les profils JSON permettent de retrouver dans Godot un paysage préparé dans l’atelier Web.

| Composant | Fonctionnement |
| --- | --- |
| Paysage | 124 paramètres exposés, six modes de relief et trois échelles |
| Godot | Plugin pour Godot 4.7.2 .NET, scène 3D et API GDScript |
| Génération | Calcul en Rust, maillages à plusieurs niveaux de détail, hydrologie et végétation |
| Web | WebAssembly dans un Worker et rendu Godot WebGL 2, entièrement côté navigateur |

TerraForge reprend le générateur v162 de Treasure Digger 2. Les villes, la chasse au trésor et la grille de jeu hexagonale sont exclues de la scène. Les ressources de végétation et les textures du terrain sont celles du projet d’origine.

## Installation

Pour essayer la scène complète, utilisez **TerraForge-Godot.zip** dans les [versions publiées](https://github.com/aciderix/TerraForge/releases). Le module Rust précompilé cible Linux x86_64. Installez Godot 4.7.2 .NET et le SDK .NET 9 avec la cible net8.0. Dans le dossier décompressé, exécutez les commandes suivantes en remplaçant `godot-mono` par le chemin vers Godot .NET.

```sh
dotnet build
godot-mono --headless --import
godot-mono --editor
```

Lancez la scène avec **F5**. Les flèches déplacent la caméra. Maintenez le bouton droit de la souris pour regarder autour de vous. Espace et C modifient l’altitude. Maj accélère.

Pour ajouter TerraForge à un projet existant, décompressez **TerraForge-addon.zip** à sa racine. Activez `AllowUnsafeBlocks` et mettez `LangVersion` sur `latest` dans le fichier de projet C#. Après compilation, activez TerraForge dans les paramètres des extensions, redémarrez l’éditeur et choisissez **Projet → Outils → TerraForge • Ajouter un paysage**.

Ouvrez **TerraWorld3D → WorldManager → Params** et conservez le préréglage **Custom** pour appliquer vos modifications. Une seule instance du générateur peut être active dans le processus.

![Vue au sol du profil de référence](docs/sous-bois.png)

## Profil de référence

Choisissez les graines **12345 et 67890**, le relief **Piste 2** et l’échelle **Tahiti**. Les captures Godot de cette page ont été prises à 9 h 30.

Les sources et les données de ce dépôt conservent leurs droits respectifs. Voir [les crédits et mentions de tiers](THIRD-PARTY.txt).
