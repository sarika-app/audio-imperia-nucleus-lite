<h1 align="center">Audio Imperia Nucleus Lite - Orchestral Sample Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-8957e5?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Audio Imperia Nucleus Lite - orchestral sample library, cinematic percussion, hybrid textures, film scoring</i></p>

<p align="center"><img src="./assets/cover.png" alt="Audio Imperia Nucleus Lite on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://sarika-app.github.io/audio-imperia-nucleus-lite/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a dedicated "Nucleus Lite" library filter to the Instruments browser so string, brass, woodwind, and percussion patches can be isolated from the full catalog.
* Fixed an audio dropout that occurred when switching articulations mid-note on the short strings patches while a host transport was running.
* Improved streaming performance for the hybrid textures patches, reducing disk read spikes during first playback after a cold load.
* Removed the legacy 32-bit VST2 wrapper from the installer payload; only VST3 and AAX are now registered in the plugin scanner.
* Updated the bundled Native Access style content manifest to reference the current NCKL file revision.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-03 | Library browser filter, string articulation fix, hybrid texture streaming |
| 2026.1 | 2026-01-14 | Percussion round-robin expansion, installer cleanup, license activation fix |
| 2025.4.1 | 2025-11-27 | NCKL manifest refresh, VST3 scan fix, patch rename pass |
| 2025.4 | 2025-10-09 | Hybrid texture library added, brass legato retune, preset load speed |
| 2025.3 | 2025-08-21 | Woodwind shorts re-edited, host sync fix, content path repair |

## Core features

* Includes compact string, brass, and woodwind sections recorded for ensemble work.
* Ships cinematic percussion with sustained hits, rolls, and short accents.
* Provides hybrid textures for layering under orchestral beds.
* Loads as a VST3 instrument in any Windows host that supports VST3 plugins.
* Registers an AAX version for Pro Tools sessions.
* Stores patches in the NCKL container format and reads them through the Nucleus Lite browser.
* Supports per-articulation key switching and round-robin variation on sampled shorts.
* Reads content from a user-selectable library path set on first launch.
​
## Migration from previous versions
​
Version 2026.2 changes how the plugin registers itself: the 32-bit VST2 wrapper is gone, and a few legacy patch names in the old 2025.3 preset set were renamed. Projects saved with the 32-bit VST2 plugin will report a missing instrument and need the VST3 instance relinked. The content library path moved from the old per-user folder into a single shared library root, so the first launch of 2026.2 asks you to confirm or browse for that location.

Before you run the 2026.2 installer, open the Nucleus Lite settings panel and export your current patch favorites and library path list to a JSON file. Run the installer, launch the plugin once, then use Import Settings in the settings panel to load that JSON; verify the library path resolves and rebuild the database when prompted. Keep the previous installer for one week in case you need to step back for an older session.

## FAQ

### Do I need the full Nucleus library installed to use Nucleus Lite?

No. Nucleus Lite carries its own compact content set and does not reference full Nucleus patches or sample pools, so the two libraries can coexist in the same host.

### Can I run Nucleus Lite from a second drive?

Yes. Point the library path in the plugin settings at any local drive folder, then let the browser re-index the content.

### Why did my old sessions report a missing plugin after updating?

Those sessions were built with the VST2 wrapper, which was removed in 2026.2. Replace the missing instrument slot with the VST3 version and reload the patch.
​
### Does the hybrid textures set use the same key-switch scheme as the orchestral patches?

No. Hybrid textures are single-patch layers with no key switching, so they can sit under any orchestral arrangement without remapping.

## Notes

Audio Imperia Nucleus Lite is developed and published by Audio Imperia. Windows, VST3, and AAX are trademarks of their respective owners. Content licensing and activation terms follow the vendor's current agreement.

<!-- m:55f209e5a8 -->

