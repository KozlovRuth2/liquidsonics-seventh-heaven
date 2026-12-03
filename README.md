<h1 align="center">Liquidsonics Seventh Heaven - Convolution Reverb Plugin for Windows 10/11</h1>

<p align="center"><i>Seventh Heaven is a convolution reverb from Liquidsonics that places your tracks inside real, captured rooms and halls. It is aimed at mix engineers, composers and post-production sound editors who want the sound of physical spaces without leaving their DAW.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3fb950?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Liquidsonics Seventh Heaven on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://kozlovruth2.github.io/liquidsonics-seventh-heaven/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Liquidsonics Seventh Heaven

Seventh Heaven is a reverb plugin that uses convolution, meaning it recreates the acoustic fingerprint of actual spaces rather than approximating them with an algorithm. Liquidsonics built it around Fusion IR processing, a technique that preserves the character of the original impulse responses while letting you reshape decay, modulation and tone, which sets it apart from plugins that treat captured reverbs as fixed and untouchable.

It was made for people working inside a DAW on Windows 10 or 11, whether they are mixing a song, scoring to picture or cleaning up dialogue for a film. The plugin loads as a VST, VST3 or AAX insert, runs alongside your other mixing tools, and includes over 250 captured spaces plus multichannel output for surround and immersive formats, so it can follow a project from a stereo demo all the way through to a full theatrical mix.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | SSE2-capable dual-core | Modern quad-core or better |
| RAM | 4 GB | 8 GB or more |
| GPU or network | Not required | Not required |
| Storage | 500 MB for plugin and impulse libraries | 2 GB free on an SSD |
| Product-specific | VST2, VST3 or AAX host | VST3 host with surround or Atmos output support |

## What It Does

* Loads any of 250+ captured halls, rooms, plates and chambers into your signal path as a reverb insert.
* Processes impulse responses through Fusion IR so decay, modulation and frequency response can be adjusted after loading.
* Shapes reverb tails with independent decay controls for low, mid and high frequency bands.
* Adds modulation to captured spaces so long reverbs keep moving instead of sounding static.
* Outputs in mono, stereo, surround and immersive channel layouts for film and 3D audio work.
* Saves and recalls presets per DAW session so a mix can be reopened with the same space intact.

## Why It's Useful

If you have ever tried to make a dry vocal or a close-miked drum kit sit in the same room as the rest of a mix, you know that a generic algorithmic reverb often smears the sound instead of placing it. Load a captured hall in Seventh Heaven and the instrument drops into a real acoustic space, with early reflections and a tail that match what your ears expect. That matters most when the arrangement is sparse and every reverb tail is exposed.

Post-production work benefits from the multichannel support. A dialogue editor can push a line of ADR into the same room as the production audio, and a re-recording mixer can send stems into an immersive bus without opening a separate chain. The decay and modulation controls mean a captured hall is not locked to one setting, so a small room can be stretched into a longer ambience or tightened for a drier scene.

The saved presets are the quiet convenience. Once a mix has its reverb dialed in, the settings travel with the session, so reopening the project months later restores the same space without a note file or a screenshot. That reduces the chance of a revision drifting away from the approved sound.

## Getting Started

1. Run the installer, choose the VST3 location that matches your DAW's plugin folder, and complete the setup.
2. Open your DAW, rescan plugins if needed, and insert Seventh Heaven on a reverb send or an insert slot.
3. Pick a preset from the library that matches the space you want, then adjust the decay slider to lengthen or shorten the tail.
4. Send a vocal, snare or dialogue track into the plugin and listen with the wet and dry balance set to roughly 30 percent wet.
5. Save the preset inside your project and confirm the DAW reloads it correctly the next time you open the session.

## Common Tasks

**Place a vocal in a large hall.** Insert Seventh Heaven on a reverb aux, load a hall preset from the library, pull the low-frequency decay down slightly, and raise the send level until the voice sits inside the space without washing out.

**Match ADR to production dialogue.** Load a room preset that resembles the original scene, set the decay to a short value, and adjust the high-frequency damping until the ADR line blends with the location audio.

**Build an immersive reverb bus.** Switch the plugin to a surround or Atmos-compatible layout, route your stems into it, and choose a preset captured in a large space so the reverb wraps around the listener instead of sitting only in front.

**Create a plate for drums.** Pick a plate preset, shorten the decay, add a touch of modulation, and place the plugin on a parallel bus so the dry kit stays punchy while the plate adds density.

## FAQ

### Can I use Seventh Heaven without an internet connection?
Yes. Once installed, the plugin and its impulse libraries run entirely on your machine, so you can mix offline.

### Does Seventh Heaven work in a surround or Atmos session?
Yes, the plugin supports multichannel output layouts, including surround and immersive formats, when your DAW host is configured for them.

### Can I edit the decay of a captured space?
Yes. Fusion IR processing lets you change decay, modulation and frequency balance after a preset is loaded, so captured spaces are not fixed.

### Will my presets open in a different DAW?
Presets are saved inside the project file, and the plugin also supports its own preset format, so you can carry a reverb setting between sessions and hosts.

## Notes

Seventh Heaven is a product of Liquidsonics. Windows, VST, VST3, AAX and Atmos are trademarks of their respective owners. This page describes the plugin for Windows 10 and 11 users.