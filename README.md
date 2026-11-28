<h1 align="center">Mcdsp Fb 6500 V7 - Multiband Filter Bank Plugin for Windows 10/11</h1>

<p align="center"><i>A precision filter bank processor for mixing and mastering engineers who need surgical tonal control across multiple frequency bands. This page documents requirements, configuration paths, keyboard and CLI controls, and fixes for common Windows 10/11 issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-8957e5?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Mcdsp Fb 6500 V7 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rizkim4rtins66.github.io/mcdsp-fb-6500-v7/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Mcdsp Fb 6500 V7 is a multiband filter bank plugin that runs as VST3, AAX, and AU (host-dependent) inside a Windows digital audio workstation. It applies overlapping high-pass, low-pass, and peaking filter stages to shape a mix or master bus.

### What It Does

The plugin splits incoming audio into configurable filter stages, each with independent frequency, Q, and gain controls, then sums the result. Processors can be reordered, bypassed per band, and automated from the host.

### Who It Is For

Mix engineers, mastering engineers, and sound designers working in Pro Tools, Cubase, Nuendo, Reaper, Studio One, and other Windows hosts. It suits users who need repeatable tonal correction rather than broad EQ sweeps.

### What Ships in the Build

The installer deploys the 64-bit VST3 and AAX plugin binaries, a standalone settings utility, factory presets, and the command-line helper `fb6500cli.exe` for offline preset validation and license checks.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | 4-core x86-64, SSE4.2 | 8-core x86-64, AVX2 |
| RAM | 4 GB | 16 GB |
| Display | 1280x800, 100% scaling | 1920x1080, 125% scaling |
| Storage | 500 MB free | 1 GB free (presets and logs) |
| Host | VST3 or AAX 64-bit host | Pro Tools 2023+, Cubase 12+, Reaper 6.8+ |

## Key Features

* **Multi-stage filter bank** , routes audio through up to eight serial or parallel filter stages with per-band bypass.
* **Independent band automation** , exposes frequency, Q, and gain as host-automatable parameters per stage.
* **Mid/side and stereo modes** , processes channels jointly or with separate left/right filter curves.
* **Oversampling selector** , runs internal processing at 1x, 2x, or 4x to reduce aliasing on steep slopes.
* **Factory preset library** , loads categorized presets from the plugin menu and the standalone utility.
* **A/B compare buffer** , stores two parameter snapshots for quick switching during mixing.
* **Offline preset validation** , uses `fb6500cli.exe` to verify preset XML against the installed schema.
* **Per-stage metering** , displays gain reduction and output level for each active band.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Mcdsp\Fb6500V7\settings.json` | Per-user plugin settings, oversampling, and UI scale |
| `%LOCALAPPDATA%\Mcdsp\Fb6500V7\logs\` | Rotating runtime logs (`fb6500.log`, `install.log`) |
| `%APPDATA%\Mcdsp\Fb6500V7\presets\` | User preset XML files and A/B snapshots |
| `%PROGRAMDATA%\Mcdsp\Fb6500V7\factory\` | Read-only factory presets and schema definitions |
| `%PROGRAMDATA%\Mcdsp\Fb6500V7\license\` | Machine-bound license cache and activation token |
| `C:\Program Files\Common Files\VST3\Mcdsp\` | Installed VST3 plugin binary |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| `oversampling` | `2x` | Valid values `1x`, `2x`, `4x`. Higher values raise CPU cost. |
| `uiScale` | `auto` | `auto`, `100`, `125`, `150`. Applies on next plugin reload. |
| `logLevel` | `warn` | `error`, `warn`, `info`, `debug`. Debug writes large logs. |
| `updateChannel` | `stable` | `stable` or `beta`. Beta may break preset compatibility. |
| `aaxCacheFlush` | `true` | Clears AAX cache on host start to avoid stale parameter maps. |
| `telemetryEnabled` | `false` | Opt-in crash reporting only. No audio or preset data sent. |
| `cliPath` | `auto` | Overrides the location of `fb6500cli.exe` for helper calls. |

## Engine Comparison

| Processing mode | Internal rate | Relative CPU load | Reported latency (samples) | When to pick |
|-----------------|---------------|-------------------|----------------------------|--------------|
| 1x (native) | Host rate | 1.0x baseline | 0 | Tracking, low-latency monitoring |
| 2x oversample | 2x host rate | ~1.8x | 32 | Standard mixing on steep slopes |
| 4x oversample | 4x host rate | ~3.4x | 64 | Mastering, high-frequency shelf work |
| Mid/side split | Host rate | ~1.3x | 0 | Stereo bus tonal balancing |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Toggle plugin bypass | `Ctrl+B` |
| Compare A/B buffers | `Ctrl+Shift+A` |
| Copy current preset snapshot to B | `Ctrl+Shift+C` |
| Reset focused stage to default | `Ctrl+R` |
| Duplicate focused stage | `Ctrl+D` |
| Toggle stage bypass | `Alt+Click` on stage header |
| Fine-tune frequency knob | `Shift+Drag` |
| Reset knob to default | `Ctrl+Click` |
| Open preset browser | `Ctrl+P` |
| Copy focused parameter value | `Ctrl+Shift+V` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--validate` | `<file.xml>` | Validates a preset against the installed schema |
| `--list-presets` | none | Prints factory and user presets with categories |
| `--license-check` | none | Verifies the local license cache and returns status |
| `--export` | `<in.xml> <out.json>` | Converts a preset to JSON for inspection |
| `--log-level` | `error\|warn\|info\|debug` | Sets CLI verbosity for the current run |
| `--settings` | `<path.json>` | Uses an alternate settings file instead of the default |
| `--reset-cache` | none | Clears the AAX parameter cache and plugin registry keys |

```bash
fb6500cli.exe --validate "%APPDATA%\Mcdsp\Fb6500V7\presets\master-bus.xml" --log-level info
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 2 | Preset failed schema validation |
| 3 | License cache invalid or missing |
| 4 | Settings file unreadable or malformed |
| 5 | Host registry or AAX cache locked by another process |

## Troubleshooting

### Plugin does not appear in host

The VST3 or AAX binary is missing or the host cache is stale.

1. Confirm `C:\Program Files\Common Files\VST3\Mcdsp\` contains the `.vst3` bundle.
2. In the host, run a full plugin rescan rather than an incremental one.
3. Run `fb6500cli.exe --reset-cache` to clear the AAX registry entries.
4. Restart the host as administrator once to let it rebuild the plugin database.

### Crackling or dropouts at 4x oversampling

CPU headroom is insufficient for the selected oversampling mode on dense sessions.

1. Lower `oversampling` to `2x` in `settings.json` or the plugin UI.
2. Increase host buffer size to 512 or 1024 samples.
3. Freeze or bounce unrelated tracks during mastering passes.
4. Confirm CPU is not downclocking by checking Windows power plan is set to High performance.

### Preset loads but parameters stay at default

Preset XML targets a schema version not supported by the installed build.

1. Run `fb6500cli.exe --validate <file.xml>` and note the schema version error.
2. Reinstall the matching Mcdsp Fb 6500 V7 build or migrate the preset with `--export`.
3. Remove stale copies from `%APPDATA%\Mcdsp\Fb6500V7\presets\` before retrying.
4. Reload the host so the plugin re-reads the factory schema.

### GUI is blurry on a high-DPI monitor

The plugin is rendering at 100% while Windows reports 125% or 150% scaling.

1. Set `uiScale` to `125` or `150` in `settings.json`.
2. Reload the plugin instance in the host.
3. Alternatively, set the host executable's High DPI compatibility override to "Application" in Windows properties.
4. Sign out and back in if the change does not apply to existing instances.

## FAQ

### Can I run Fb 6500 V7 on the master bus alongside another oversampling plugin?

Yes, but keep combined latency in check. The plugin reports its own latency to the host, so delay compensation handles alignment, provided the host's PDC is enabled for the bus.

### Does the plugin share presets between VST3 and AAX instances?

Preset XML under `%APPDATA%\Mcdsp\Fb6500V7\presets\` is shared by format. The host preset manager may keep its own wrapper around those files, so export from one format and import into the other if a host-specific preset does not appear.

### How does the AAX cache flush setting affect Pro Tools startup?

With `aaxCacheFlush` set to `true`, the plugin clears its cached parameter map each time Pro Tools launches. This prevents stale automation from older sessions but adds a few seconds to the first plugin instantiation.

## Notes

Mcdsp and Fb 6500 are trademarks of their respective owners. This documentation covers the Windows 10/11 build only. Plugin format support, licensing, and host integration are governed by the vendor's terms.