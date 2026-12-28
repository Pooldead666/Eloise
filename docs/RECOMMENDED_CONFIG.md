# Eloise's settings

These are the settings Eloise is played with, and what a new player starts with. The picture is that of the **PS5 Pro** button, with DLSS 5 on top. They were chosen on one PC: Ryzen 7 5800X3D, GeForce RTX 5070 Ti (16 GB), 32 GB of memory, 3440×1440 HDR.

If the game is too slow for you, the first things to change are DLSS 5 (F3 turns it off while you play), then the DLSS mode, then the **Series X** button in the launcher. If your card has room left, the **Eloise** button puts everything above the console.

## Who gets them

- **A new player** on a card of the 12 GB class or above: the launcher writes them at its first start, only if there is no `settings.ini` yet. An existing file is never touched.
- **A smaller card** starts with the game's own values.
- **Anybody**, at any time: the **PS5 Pro** button beside the console choice for the picture (your frame limit, Frame Generation and Reflex stay as they are), or the **Eloise** button for the heavy picture. Your settings are kept in `settings-old.ini`, and the arrow beside the button brings them back.

The launcher fits them to the card:

| Card | What changes |
| --- | --- |
| NVIDIA, 14 GB or more | nothing |
| NVIDIA, 12 GB class | texture streaming is medium |
| NVIDIA, below 10 GB | the same, no DLSS 5 and no Ray Reconstruction (buttons only) |
| AMD | FSR for the picture and the frames in between; no DLSS 5, no Ray Reconstruction |
| Intel | the same with XeSS |

## The picture (`settings.ini`)

| Setting | At the start, and the **PS5 Pro** button | The **Eloise** button |
| --- | --- | --- |
| DLSS | Quality, with Ray Reconstruction and Max Ray Tracing | Balanced, with the same two |
| DLSS 5 (Neural Rendering) | on; its strength is set in percent in the F10 menu | the same |
| Frame Generation | 2× (the button keeps yours) | 2× |
| Frame limit | 40 drawn, so 80 shown (the button keeps yours) | the same |
| Sharpening | CAS, 0.4 (the button keeps yours) | the same |
| Light, reflections, water, people, cars | high; fog medium | ultra where the game has it |
| Ray-traced structures | ultra | ultra |
| Sun shadows by ray tracing | low: above it hair glows in sunlight | the same |
| Lamp shadows by ray tracing | the game's own | high |

HDR, its brightness, the size of the window and the crowds are yours: no button changes them.

## The launcher's own options

| Option | Start value | Why |
| --- | --- | --- |
| Native PC renderer | on | It is what Eloise is about. If it cannot start, the classic one starts instead |
| Resolution, ultrawide | those of your screen | |
| Processor profile | Auto | X3D and other processors want different numbers of workers |
| Steady Indirect Light | on | Soft spots do not flash while the camera turns |
| Far RT Reflections | on | Cars and people stay in reflections farther away |
| Above-console quality | on | Lets light, shadows, trees and fog go above the console's own, where `settings.ini` asks for it |
| Performance overlay | on | F9 hides it |
| DualSense vibration | +12 dB, strong triggers | Needs Bluetooth without the cable |
| DirectStorage cache | 40 GB at most | The engine alone would take up to 256 GB of your disk |

## For troubleshooting

Set these before starting `eloise.exe`:

| Variable | Value | What it does |
| --- | --- | --- |
| `LARP_ENGINE` | `classic` | Starts the classic version once |
| `LARP_SHADER_REPLACE` | `0` | Leaves out the rewritten shader programs |
| `LARP_KEEP_GRAPHICS_PIPELINES` | `0` | Keeps fewer prepared programs in memory (16 GB PCs) |
| `LARP_HITCH_MS` | `80` | Writes down what a frame longer than 80 ms did |

The switches of Eloise's own fixes are in the [README](../README.md).
