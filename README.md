<p align="center"><img src=".github/assets/eloise-logo.png" alt="Eloise" width="460"></p>

<p align="center"><b>GTA VI (Xbox Series build) on a Windows PC: native engine, DLSS 5 you can tune while you play, and a long list of the game's own faults fixed.</b></p>

*[En français plus bas](#en-français).*

- **No game file, and nothing of NVIDIA's, AMD's or Intel's, is distributed here.** The ready-made package holds one library of Microsoft's, `D3D12Core.dll`, with its licence. You need your own copy of the game (version 1.0.2.1).
- **Free software**, GPL-3.0-or-later ([LICENSE](LICENSE)).
- **Where it comes from.** Eloise grew out of [Tequila](https://github.com/recompdev/tequila) v0.8.1, by recompdev, Xmarc and their contributors, on 28 December 2026. Most of the engine is still their work and that of the projects before them. Eloise now has its own name, launcher, versions and settings, and goes its own way; questions about it belong here, not there. Who made what is in [ATTRIBUTION.md](ATTRIBUTION.md).

## What Eloise has

**DLSS 5, set in percent while you play.** It has a page of its own in the F10 menu: the strength (the whole effect, fine detail, light and dark, skin) is four sliders in percent, the picture follows at once, and four ready-made looks are one press away. It works on the whole screen, or only around its centre if you would rather save frames. F3 turns it on and off to compare. The launcher fetches NVIDIA's file; it is not in this repository.

**Settings that are ready.** A new player on a card of the 12 GB class or above starts with the settings Eloise is played with: the native version, the **PS5 Pro** picture with DLSS 5 on top, and two pictures shown for each one drawn. Screen size, wide screens, language, processor and graphics card are looked up on each PC. Two buttons in the launcher change the picture at any time and keep your settings aside first: **PS5 Pro** brings this one back, and **Eloise** puts light, shadows, trees, water and fog above what the console draws, for strong cards. They are described in [docs/RECOMMENDED_CONFIG.md](docs/RECOMMENDED_CONFIG.md).

**A launcher of its own**, in Rust, in black, pink and blue: game files, runtimes, settings, mods, trophies, saves, and import from a Tequila folder. Fourteen languages.

### Picture

| What | Switch |
| --- | --- |
| The sun's shadows seen in reflections: smooth edges, no squares | `LARP_HIT_SUN_BIAS`, `LARP_HIT_SUN_SMOOTH` |
| Walls seen in reflections are no longer black where no light probe sees them (in most of the programs that draw them) | `LARP_HIT_PROBES` |
| Glass seen from under water shows what is behind it instead of black | `LARP_UNDERWATER_GLASS` |
| Photos taken with the phone have no white veil above 30 FPS | `LARP_PHOTO_FLASH` |
| Things nearby keep their full detail from one frame to the next | `LARP_CULL_AREA` |
| What is drawn for the first time (a tree that begins to fade, for example) is there at once, not a frame or a few later | `LARP_PIPELINE_NOW` |
| With Max Ray Tracing, rough, small and thin things keep the engine's own reflections, without grain | `LARP_RR_RAW_ROUGH`, `LARP_RR_RAW_ALIKE` |
| Places the scripts name now and then stay named in between: no flicker every 0.4 seconds | `LARP_STEADY_AREAS` |
| Less shimmer on the road at speed with generated pictures | F10: Calm road at speed |
| Far trees change their form over a longer way | `LARP_TREE_FADE`, `LARP_TREE_FAR_FADE` |
| Trees above the console's own quality are drawn as asked for | |

### Smoothness

| What | Switch |
| --- | --- |
| The stall every five seconds or so is gone: the engine asks the game itself which threads it has, instead of walking through every thread on the PC | |
| Aiming brings in no extra ring of objects | `LARP_AIM_MARGIN` |
| The 1% lows shown by the overlay count the frames in play again | |

### Fewer crashes and freezes

| What | Switch |
| --- | --- |
| A script that reads or writes something that is gone goes on | `LARP_SCRIPT_NULL` |
| Pools of jobs, events and locks, and the scene's queue, have places to spare | `LARP_ASYNC_JOB_POOL`, `LARP_EVENT_POOL`, `LARP_SCENE_QUEUE` |
| Tasks, the world's entries and pairs of colliding objects stay while another thread still reads them | `LARP_TASK_DELETE_SYNC`, `LARP_WORLD_CLEAR_SYNC`, `LARP_CCD_PAIRS` |
| Vehicles after a long pause; legs, hair, clothes and parts that break off | `LARP_VEHICLE_LOD_LIST`, `LARP_LEG_IK_BOUND`, `LARP_SECMO_COLLIDERS`, `LARP_BONE_LOOKUP` |
| Interiors, people and things that are only half made or half gone | `LARP_INTERIOR_BOUNDS`, `LARP_ENTITY_COMPONENTS` |
| Menu pages that moved to another screen | `LARP_PAGE_TRANSITIONS` |
| Uploads before their memory, the end of a session | `LARP_EARLY_UPLOAD`, `LARP_SCRIPT_SHUTDOWN` |
| Four ends of the game: as it starts, on the title screen, after slow frames and in scripts | `LARP_TITLE_BREAKS`, `LARP_KIND_LOOKUP_GUARD`, `LARP_SCRIPT_GUARD` |
| Textures whose upload failed are never shown as if they had arrived; picture lists left half done are picked up again | |
| Long sessions: freed memory addresses are joined again instead of running out; a frame's data may cross a 2 GB border | |
| Twice the room for the textures' sets; memory given back beside pinned pages | |

Every fix is **on** by default. Set its switch to `0` before starting to turn it off (`LARP_RR_RAW_ROUGH` wants `off`); a change of the first two rows of the first table makes the shader pack anew, which takes about ten minutes. What changes the engine first compares the bytes it relies on with the game's program and stays out if they differ.

## What was checked, and what was not

Version 1.1.1 was built and played on **one PC**: Ryzen 7 5800X3D, GeForce RTX 5070 Ti, 32 GB of memory, Windows 11, driver 621.47, 3440×1440 HDR.

- **In the game:** drives through the city by day and at night and the F10 menu, a quarter of an hour at a time, and three quarters of an hour at once with the change of 1.1.1, without an error in the log. The calmer road was filmed at the wheel, straight on, around corners and with the camera swinging, and on foot; the pictures DLSS generates in between were judged by eye only.
- **Tests:** 292 of the launcher's pass, 119 of the classic menus', 899 of the shader translator's and 2,110 of the native engine's. Two more of the native engine's do not pass every time, in 1.1.0 either: one measures times and wants a quiet PC, the other compares what the driver keeps of a pipeline byte for byte, and the driver writes a few of those bytes anew each time.
- **Not checked:** other processors, AMD and Intel cards, RTX 20 to 40, hours of play, and the launcher's Marketplace page, which has not been built here yet.
- **Still open:** black squares far away while driving fast, seen by the player before 1.0.0. Two suspects were measured and ruled out (the rewritten shader programs and the lamps' ray-traced shadows). They have not been seen again since, but the cause is not known. If you see them, press F12 and open an issue with the picture and your log.

## Installing it

1. Download `eloise-win64.zip` from the [latest release](https://github.com/Pooldead666/Eloise/releases/latest) and unpack it into a folder of its own.
2. Start `eloise-launcher.exe` and choose the folder of your game.
3. On the Runtimes page, press *Install All Missing*, then play. The first start prepares the graphics card's programs, which can take half an hour.

The programs are not signed, so Windows may ask before the first start. `SHA256SUMS.txt` beside the package tells whether the download is whole. From then on the launcher looks for a new version each time it opens and installs it when you press *Update & Restart*.

## Building it

You need Rust (the version in `rust-toolchain.toml`), the Windows SDK for DXC, Node and pnpm for the launcher, and Microsoft's `D3D12Core.dll` of the Agility SDK 1.620.2.

```powershell
.\scripts\build-release.ps1 -Lto thin -SkipInstaller -D3D12Core C:\path\to\D3D12Core.dll
```

The result is `dist\eloise-win64`: start `eloise-launcher.exe`, choose the folder of your game, get the runtimes on the Runtimes page, and play. The first native start prepares the graphics card's programs, which can take half an hour; see [docs/native-version.md](docs/native-version.md).

On an NVIDIA card Windows asks once for administrator rights at the first start from the launcher: it raises the driver's room for shaders for `eloise.exe` from 512 MB to 2 GB, which prevents a known crash (`0x887A0005`).

**Coming from Tequila?** On the PC Setup page, import your old folder: saves, settings, mods, and the shaders that are already made. Only what differs is made again, and the card's part once for the new program, a few minutes instead of half an hour.

The action *Release Windows x64* builds the same package on GitHub's machines when the project's owner starts it.

## Thanks

To **recompdev**, **Xmarc** and everyone in Tequila, without whom there would be no Eloise; to **mayathaim-hue**, **otormund**, **Sebastiannnnnnnnnnnnnnnn**, **PPDzero-QA**, **ardu01**, **Elinchi** and **alex-left**, whose proposals and reports are in here; and to the people of **PengVIn**, **Darner**, **Vodka Continued**, **mythical-larp** and **VIne-xmem**, who found most of these faults first.

Not affiliated with Rockstar Games, Take-Two Interactive, Microsoft or NVIDIA.

---

## En français

**Eloise** fait tourner GTA VI (version Xbox Series 1.0.2.1) sur un PC Windows : moteur natif, DLSS 5 réglable en pleine partie, et une longue liste de défauts du jeu corrigés.

- **Installer** : télécharge `eloise-win64.zip` dans la [dernière version](https://github.com/Pooldead666/Eloise/releases/latest), décompresse-le dans un dossier à lui, lance `eloise-launcher.exe`, choisis le dossier de ton jeu, « Tout installer » sur la page « Composants d’exécution », puis joue. Les programmes ne sont pas signés : Windows peut demander une confirmation. Ensuite, le lanceur propose lui-même les nouvelles versions.
- **Aucun fichier du jeu, rien de NVIDIA** : il faut ta propre copie du jeu. Le paquet contient une seule bibliothèque de Microsoft, `D3D12Core.dll`, avec sa licence.
- **D'où ça vient** : Eloise est née de [Tequila](https://github.com/recompdev/tequila) 0.8.1 le 28 décembre 2026. Le gros du moteur reste le travail de Tequila et des projets d'avant ([ATTRIBUTION.md](ATTRIBUTION.md)). Eloise a maintenant son nom, son lanceur, ses versions et ses réglages, et suit son propre chemin.
- **DLSS 5 en direct** : il a sa propre page dans le menu F10, en français : quatre curseurs en pourcentage (force totale, détails fins, clair et sombre, peau), quatre styles tout prêts, et le choix entre tout l'écran ou le centre ; l'image suit tout de suite. F3 l'allume et l'éteint pour comparer. Le lanceur va chercher le fichier de NVIDIA.
- **Réglages déjà prêts** : avec une carte de 12 Go ou plus, on démarre avec les réglages avec lesquels Eloise est jouée : l'image **PS5 Pro** avec DLSS 5 par-dessus, et deux images affichées pour une dessinée. L'écran, la langue, le processeur et la carte graphique sont reconnus sur chaque PC. Le bouton **PS5 Pro** du lanceur remet cette image quand on veut, le bouton **Eloise** pousse tout au-dessus de la console ; les deux gardent tes réglages de côté.
- **Son lanceur**, en Rust, en noir, rose et bleu, dans quatorze langues.
- **Image, fluidité, stabilité** : tableaux plus haut. Chaque correction a son interrupteur : `0` pour l'éteindre.
- **En venant de Tequila** : la page Config PC du lanceur reprend sauvegardes, réglages, mods et shaders déjà faits.
- **Encore peu joué, et sur un seul PC** (5800X3D, RTX 5070 Ti). Des carrés noirs au loin, vus à grande vitesse avant la 1.0.0, n'ont pas encore d'explication : si tu en vois, F12 et ouvre un ticket.
