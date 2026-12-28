# Eloise

**GTA VI (Xbox Series build) on a Windows PC: [Tequila v0.8.1](https://github.com/recompdev/tequila/tree/v0.8.1) with more of the game's own faults fixed.**

*[En français plus bas](#en-français).*

Eloise is a personal build of **Tequila** by recompdev and its contributors. Nearly everything here is their work: this repository keeps their whole history and adds a layer of fixes gathered from the other open projects around the game. If you are looking for the main project, its launcher, its releases and its community, go to **[recompdev/tequila](https://github.com/recompdev/tequila)**.

- **Source code only.** No game file, no NVIDIA, AMD, Intel or Microsoft library and no ready-made program is distributed here. You need your own copy of the game.
- **The native version** is what Eloise is about. The Classic version is Tequila's, as it is.
- **Free software**, GPL-3.0-or-later ([LICENSE](LICENSE)). Who made what is in [ATTRIBUTION.md](ATTRIBUTION.md).

## What Eloise adds to Tequila v0.8.1

**Picture**

| What | Switch |
| --- | --- |
| The sun's shadows seen in reflections: smooth edges, no squares | `LARP_HIT_SUN_BIAS`, `LARP_HIT_SUN_SMOOTH` |
| Walls seen in reflections are no longer black where no light probe sees them (in most of the programs that draw them) | `LARP_HIT_PROBES` |
| Glass seen from under water shows what is behind it instead of black | `LARP_UNDERWATER_GLASS` |
| Photos taken with the phone have no white veil above 30 FPS | `LARP_PHOTO_FLASH` |
| Things nearby keep their full detail from one frame to the next | `LARP_CULL_AREA` |
| What is drawn for the first time (a tree that begins to fade, for example) is there at once, not a frame or a few later | `LARP_PIPELINE_NOW` |
| With Max Ray Tracing, rough, small and thin things keep the engine's own reflections, without grain | `LARP_RR_RAW_ROUGH`, `LARP_RR_RAW_ALIKE` |

**Smoothness**

| What | Switch |
| --- | --- |
| The stall every five seconds or so is gone: the engine asks the game itself which threads it has, instead of walking through every thread on the PC (Tequila's proposal [#209](https://github.com/recompdev/tequila/pull/209)) | |
| Aiming brings in no extra ring of objects | `LARP_AIM_MARGIN` |
| The 1% lows shown by the overlay count the frames in play again | |

**Fewer crashes and freezes**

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
| Twice the room for the textures' sets; memory given back beside pinned pages | |

Every fix is **on** by default. Set its switch to `0` before starting to turn it off (`LARP_RR_RAW_ROUGH` wants `off`); a change of the first two rows makes the shader pack anew, which takes about ten minutes. What changes the engine first compares the bytes it relies on with the game's program (1.0.2.1) and stays out if they differ.

## What was checked, and what was not

- Every change of the engine was laid on a copy of the game's real program, together with all the others: they fit.
- The 664 shader programs changed for the reflections were translated and passed Microsoft's validator.
- The 7,200 or so tests of the crates concerned pass, but for one that fails on some runs. It fails the same way in Tequila v0.8.0 on this PC: the NVIDIA driver writes a new random number into each pipeline it saves, and the test expects the same bytes twice. (Another one, of the memory mapping, needs a quiet PC.)
- The walk through every thread, outside the game: 36 ms before and 0.7 ms now, with the same threads found (5,400 on this PC, 154 in the program). What that does for the frames in play was measured by its author ([#209](https://github.com/recompdev/tequila/pull/209)), not here.
- **Little play so far.** An earlier build on Tequila v0.7.2, with about two thirds of these fixes, was played for a few minutes, without a crash. What was added since has not been seen in the game yet.
- **One PC only:** Ryzen 7 5800X3D, GeForce RTX 5070 Ti, Windows 11, 3440×1440 HDR. AMD and Intel graphics cards were not tried.

## Building it

The same as Tequila: Rust (the version in `rust-toolchain.toml`), the Windows SDK for DXC, Node and pnpm for the launcher, and Microsoft's `D3D12Core.dll` of the Agility SDK 1.620.2.

```powershell
.\scripts\build-release.ps1 -Lto thin -SkipInstaller -D3D12Core C:\path\to\D3D12Core.dll
```

The script is Tequila's and was not run for Eloise. What was built here is the native version without the launcher: the script's `cargo build` steps for `native` and for `larp` with `--features native-pack`.

`scripts\get-runtimes.ps1` fetches the runtimes from their makers. The rest of the documentation is Tequila's: [its README](https://github.com/recompdev/tequila/blob/v0.8.1/README.md) and [`docs/`](docs).

## Thanks

To **recompdev**, **Xmarc** and everyone in Tequila; to **mayathaim-hue** (#209), **Sebastiannnnnnnnnnnnnnnn** (#177), **ardu01** (#163) and **Elinchi** (#132) for proposals that wait at Tequila; and to the people of **PengVIn**, **Darner**, **Vodka Continued**, **mythical-larp** and **VIne-xmem**, who found most of these faults first.

Not affiliated with Rockstar Games, Take-Two Interactive, Microsoft or NVIDIA.

---

## En français

**Eloise**, c'est [Tequila v0.8.1](https://github.com/recompdev/tequila) pour jouer à GTA VI (version Xbox Series) sur PC, avec une couche de corrections en plus, reprises des autres projets libres autour du jeu.

- Presque tout le travail est celui de Tequila et de ses contributeurs. Pour le projet principal, son lanceur et sa communauté : [recompdev/tequila](https://github.com/recompdev/tequila).
- **Code source uniquement** : aucun fichier du jeu, aucune bibliothèque NVIDIA ou Microsoft, aucun programme prêt à lancer. Il faut ta propre copie du jeu.
- **Image** : ombres nettes et murs éclairés dans les reflets, vitres correctes vues sous l'eau, photos du téléphone sans voile blanc, détails proches stables, objets dessinés dès leur première image.
- **Fluidité** : la cause d'un à-coup toutes les cinq secondes environ (un défaut de Tequila que des joueurs voient surtout depuis la 0.8.0) est corrigée, et viser ne fait plus rien charger de plus.
- **Stabilité** : plus de vingt causes connues de plantage ou de blocage évitées.
- Chaque correction a son interrupteur (tableaux plus haut) : `0` pour l'éteindre.
- **Encore peu joué**, et sur **un seul PC** (5800X3D, RTX 5070 Ti) : deux parties de quelques minutes sur la version précédente, sans plantage. Les dernières corrections n'ont pas encore été vues en jeu.
