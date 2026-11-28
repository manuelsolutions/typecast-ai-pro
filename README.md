<h1 align="center">Typecast AI Pro - AI Voiceover & Speech Synthesis for Windows 10/11</h1>

<p align="center"><i>Desktop studio for generating natural-sounding voiceovers from scripts with selectable AI voices, pitch and emotion tuning, and export to common audio formats. Written for voice talent, video editors, podcast producers, and e-learning authors who need the protocol, configuration, and CLI reference in one place.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a65c2?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Typecast AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://manuelsolutions.github.io/typecast-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Typecast AI Pro renders speech locally and via cloud inference, letting a script be split across voices with per-segment pitch, rate, and emotion controls before mixing down to a single audio file. The sections below document the Windows build's storage paths, settings surface, export formats, and automation hooks.

### What It Does

Accepts plain text or SSML, assigns a voice and prosody profile per paragraph or speaker tag, previews in real time, and exports the assembled timeline to WAV, MP3, FLAC, or OGG with optional chapter markers. Batch queues let you render multiple scripts overnight against a saved voice preset.

### Who It Is For

Video editors dubbing scratch tracks, podcasters producing intro and ad reads, accessibility teams generating narrated documentation, and e-learning authors who need per-module voice consistency. It also suits developers wiring narration into build pipelines via the CLI.

### What Ships in the Build

The installer bundles the desktop editor, the headless `typecast-cli.exe` renderer, a system-tray helper for clipboards and hotkeys, offline voice models for a subset of voices, and a local HTTP bridge on `127.0.0.1:8770` used by the editor and CLI to share the render queue.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1909 (x64) | Windows 11 22H2 or later |
| CPU | 4-core x64, AVX2 | 8-core x64, AVX-512 |
| RAM | 8 GB | 16 GB or more |
| GPU / display | DirectX 11 GPU, 1366x768 | DirectX 12 GPU, 1920x1080, 4 GB VRAM |
| Storage | 4 GB free (1 offline voice) | 25 GB SSD (full offline voice set) |
| Cloud inference | Account + outbound HTTPS to `api.typecast.ai` on port 443 | Wired or low-jitter connection, 20 Mbps up |

## Key Features

* **Per-Segment Prosody** , set pitch, rate, and emotion independently for each paragraph or SSML segment.
* **Multi-Voice Timeline** , assign different speakers to tagged blocks and render them as a single mixed track.
* **Offline Voice Pack** , run supported voices without network access using the bundled model set.
* **Batch Render Queue** , enqueue dozens of scripts against a saved preset and monitor progress in the tray.
* **SSML Import/Export** , round-trip `<prosody>`, `<break>`, and `<say-as>` markup with the editor's timeline.
* **Chapter Markers** , write cue and chapter metadata into WAV and MP3 output for downstream editors.
* **Preset Library** , save and share voice plus prosody combinations as `.tcvp` preset files.
* **Headless CLI** , drive renders from scripts or CI with `typecast-cli.exe` and parse exit codes.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\TypecastAIPro\config.json` | Active user settings, last-used voice presets, and UI layout. |
| `%APPDATA%\TypecastAIPro\presets\` | Saved `.tcvp` voice and prosody presets. |
| `%LOCALAPPDATA%\TypecastAIPro\cache\` | Rendered previews, waveform cache, and temporary WAV chunks. |
| `%LOCALAPPDATA%\TypecastAIPro\logs\` | Rotating log files (`editor.log`, `cli.log`, `bridge.log`). |
| `%PROGRAMDATA%\TypecastAIPro\models\` | Machine-wide offline voice models installed by an administrator. |
| `%PROGRAMDATA%\TypecastAIPro\render-queue\` | Shared drop folder used by the local HTTP bridge and CLI. |

| Setting | Default | Notes |
|---------|---------|-------|
| Auto-start with Windows | Off | Toggles the tray helper at login. |
| Update channel | Stable | Options: Stable, Beta, Nightly. Beta and Nightly pull newer voice models. |
| Telemetry | Minimal | Options: Off, Minimal, Full. Controls anonymous usage counters only. |
| Log level | Info | Options: Error, Warn, Info, Debug, Trace. Debug writes per-segment timings. |
| Local bridge port | 8770 | Change if another process owns the port; the editor and CLI must match. |
| Default export format | MP3 192 kbps | Overridable per project and via CLI `--format`. |
| Offline-only mode | Off | Forces local voice models; blocks cloud inference and account sync. |

## Format Comparison

| Format | Bitrate (default) | Channels | Best for | When to pick |
|--------|-------------------|----------|----------|--------------|
| WAV (PCM 16-bit) | 1411 kbps | Mono / Stereo | Video edit handoff, mastering | You need lossless and chapter markers in one file. |
| FLAC | ~700 kbps | Mono / Stereo | Archival, long e-learning modules | You want lossless at roughly half the WAV size. |
| MP3 | 192 kbps | Mono / Stereo | Podcasts, quick drafts | Fast delivery and small file size; widely compatible. |
| OGG Vorbis | 160 kbps | Mono / Stereo | Web embed, game audio | You need small files with better quality per bit than MP3. |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New script | `Ctrl+N` |
| Open script | `Ctrl+O` |
| Save project | `Ctrl+S` |
| Assign voice to selected segment | `Ctrl+Shift+V` |
| Preview selected segment | `Space` |
| Stop preview | `Esc` |
| Add break at cursor | `Ctrl+B` |
| Enqueue current project for render | `Ctrl+Enter` |
| Open settings | `Ctrl+,` |
| Focus tray quick-capture clipboard script | `Ctrl+Alt+T` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--script` | path | Input text or SSML file to render. |
| `--voice` | name or id | Voice to use for the whole script when no inline tag is present. |
| `--preset` | path | Load a `.tcvp` preset (overrides `--voice` and `--prosody`). |
| `--format` | `wav`, `flac`, `mp3`, `ogg` | Output container. Bitrate follows `--bitrate`. |
| `--bitrate` | kbps | Target bitrate for compressed formats; ignored for WAV and FLAC. |
| `--out` | path | Destination file or directory for batch output. |
| `--offline` | none | Force offline voice models; fails if the voice is cloud-only. |
| `--chapters` | path | CSV of `start_ms,title` rows written as markers into the output. |

```bash
typecast-cli.exe --script intro.ssml --preset narrators/calm.tcvp --format mp3 --bitrate 192 --out .\out\intro.mp3
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Render completed successfully. |
| 2 | Invalid arguments or preset file could not be parsed. |
| 4 | Voice unavailable (cloud-only voice in offline mode, or model missing). |
| 5 | Local bridge unreachable; the CLI could not reach `127.0.0.1:8770`. |
| 8 | Output write failed (path locked or disk full). |

## Troubleshooting

### Render Stalls at 0 Percent

The queue accepts the job but progress never advances, usually after a model update.

1. Check `%LOCALAPPDATA%\TypecastAIPro\logs\bridge.log` for `queue: no worker` lines.
2. Quit the tray helper from its context menu and relaunch the editor so the bridge restarts cleanly.
3. Confirm the port in `config.json` is not held by another process with `netstat -ano | findstr 8770`.
4. If offline-only mode is enabled, verify the required voice model exists under `%PROGRAMDATA%\TypecastAIPro\models\`.

### Cloud Voice Fails With TLS Error

Render returns a handshake failure while offline voices continue to work.

1. Confirm outbound HTTPS to `api.typecast.ai:443` is allowed by the corporate firewall.
2. If a proxy is in use, set `HTTPS_PROXY` in the user environment before launching the editor.
3. Disable the local bridge port reservation if an endpoint security agent blocks loopback traffic on `127.0.0.1`.
4. Switch the update channel back to Stable after a Nightly model change if the failure began after an update.

### Exported Audio Cuts Off the Final Word

MP3 exports occasionally clip the tail of a segment that ends on a truncating consonant.

1. Reproduce with `--format wav` to confirm the cut is in export, not synthesis.
2. Add a 250 ms break at the end of the script or an SSML `<break time="250ms"/>` after the last segment.
3. Raise the MP3 bitrate to 256 kbps and re-render if the cut persists at 192 kbps.
4. Check `%LOCALAPPDATA%\TypecastAIPro\cache\` for stale chunk files and clear them before retrying.

### Chapters Missing From MP3 Output

The `--chapters` CSV is accepted but no markers appear in players.

1. Verify the CSV is comma-separated with a header row `start_ms,title`.
2. Ensure timestamps are strictly increasing and within the audio duration.
3. Render to WAV once to confirm marker generation, then re-export to MP3.
4. Update the player used for verification; some readers ignore ID3 chapter frames.

## FAQ

### Can voice presets be shared between the editor and the CLI?

Yes. Presets are plain `.tcvp` files under `%APPDATA%\TypecastAIPro\presets\` and can be passed with `--preset` or loaded from the editor. Copy the file to another machine's preset folder to share it, provided the referenced voices are installed or reachable.

### Does offline-only mode cover every voice in the catalogue?

No. Only voices with a downloaded model under `%PROGRAMDATA%\TypecastAIPro\models\` are available offline; cloud-only voices fail with exit code 4. Install additional offline voice packs before enabling the mode for a batch run.

### How does the local bridge affect multi-user machines?

The bridge binds to `127.0.0.1:8770` per session, so only the logged-in user's editor and CLI share the queue. Administrators installing shared voice models to `%PROGRAMDATA%` should keep per-user presets in `%APPDATA%` to avoid cross-user overwrites.

## Notes

Typecast AI Pro is a product of its publisher; Windows, DirectX, and the listed file formats are trademarks of their respective owners. Version-specific behavior, voice availability, and cloud endpoints are defined by the installed release notes and may change between update channels.