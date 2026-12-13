<h1 align="center">Plogue Sforzando - Free SFZ Sample Player on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ffa500?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Plogue Sforzando - SFZ player, sample library loader, virtual instrument host, MIDI playback</i></p>

<p align="center"><img src="./assets/cover.png" alt="Plogue Sforzando on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Download and Install</h2>

<p align="center">
  <a href="https://warmlabs64.github.io/plogue-sforzando/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds
​
* Sforzando is a free SFZ sample player that turns any SFZ library into a playable instrument.
* Open an .sfz file, load its samples, and play it from your MIDI keyboard or computer keys.
* After loading, the instrument responds instantly to note input with the library's mapped sounds.
​
## First 3 clicks

1. Click **File > Open** and pick an .sfz file from your library folder.
2. Select your MIDI input device from the **MIDI** menu so notes reach the player.
3. Click **File > Save As** to store the loaded instrument as a preset for quick recall.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New empty instrument |
| Ctrl+O | Open an .sfz file |
| Ctrl+S | Save current preset |
| Ctrl+Shift+S | Save preset under a new name |
| Ctrl+R | Reload the current SFZ file |
| Ctrl+M | Open the MIDI input menu |
| Ctrl+P | Open preferences |
| F5 | Refresh the sample file list |
| F11 | Toggle full screen view |
| Esc | Close the active dialog |
​
## Next steps

* **Build a library folder** - Collect your SFZ files and samples in one directory, then reload with Ctrl+R.
* **Save presets per project** - Use Save As to keep an instrument and its tuning settings together.
* **Route into a DAW** - Load Sforzando as a plugin so the standalone and your host share the same libraries.

## FAQ

### Can Sforzando play libraries that use multiple sample layers?
Yes. Sforzando reads SFZ opcodes for velocity layers, round robins, and key ranges, so layered libraries play back as authored.

### Does Sforzando need the samples stored next to the .sfz file?
By default it looks for samples in the paths written in the SFZ file, so keep the folder structure intact when moving a library.

### Can I use my MIDI controller with Sforzando?
Yes. Pick your controller under the MIDI menu and notes, velocity, and mapped controllers pass straight to the loaded instrument.

## Notes
​
Sforzando is a product of Plogue Art et Technologie. SFZ is an open sample format. All trademarks belong to their respective owners.

<!-- m:571919a159 -->
