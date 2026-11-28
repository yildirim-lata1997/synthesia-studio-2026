<h1 align="center">Synthesia Studio 2026 - AI Avatar Video Generator on Windows 10/11</h1>

<p align="center"><i>Synthesia Studio 2026 lets L&D teams, technical writers, and internal comms staff turn typed scripts into presenter-led training clips on Windows 10 and 11. This page documents the render pipeline, configuration paths, CLI helper, and known Windows fixes.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0891b2?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Synthesia Studio 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://yildirim-lata1997.github.io/synthesia-studio-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Synthesia Studio 2026 composes avatar-narrated video from a script, a chosen presenter, and optional slide or screen assets, then renders locally or queues a cloud render depending on the selected engine.

### What It Does

Converts a plain text or SSML script into a timeline: each paragraph becomes a scene, each scene gets a presenter track, and slide or voiceover layers are attached per scene. Rendering produces MP4 (H.264) or WebM, with optional burned-in captions and a separate SRT sidecar.

### Who It Is For

Instructional designers producing compliance and onboarding modules, IT trainers recording software walkthroughs without a camera, and localization teams swapping presenter and voice profiles per language track.

### What Ships in the Build

The installer bundles the Studio editor, the `synthctl` helper binary, a local presenter cache, three default avatar presenters, and offline neural TTS voice packs for en-US and en-GB. Additional presenters and voices download on first use.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4-core Skylake-class, AVX2 | 8-core Ryzen 5 / Core i5 12th gen or better |
| RAM | 8 GB | 16 GB |
| GPU / display | DirectX 11 GPU, 1920x1080 | DirectX 12 GPU with 6 GB VRAM, 2560x1440 |
| Storage | 6 GB free, SSD | 25 GB free NVMe (presenter cache + render scratch) |
| Local render engine | CPU-only, 720p max | GPU-accelerated, 1080p |

## Key Features

* **Script-to-Scene Timeline** , splits paragraphs into scenes and maps each to a presenter, slide, or voiceover track automatically.
* **Presenter Library** , swaps avatars per scene and preserves lip-sync timing across presenter changes.
* **Slide and Screen Layers** , imports PPTX, PNG, and recorded screen captures as overlay tracks behind the presenter.
* **Voice and SSML Control** , sets rate, pitch, and pronunciation overrides per scene with SSML tags.
* **Local and Cloud Rendering** , renders on-device for drafts or queues a cloud job for 4K and multi-language output.
* **Caption Export** , generates burned-in captions plus a timed SRT sidecar per render.
* **Batch Script Import** , ingests CSV or Markdown script tables and builds one project per row.
* **Render Presets** , saves encoder, resolution, and bitrate combinations for repeatable exports.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\SynthesiaStudio\cache\presenters` | Cached avatar models and lip-sync weights |
| `%LOCALAPPDATA%\SynthesiaStudio\logs` | Per-session render and helper logs |
| `%APPDATA%\SynthesiaStudio\projects` | Default project library location |
| `%APPDATA%\SynthesiaStudio\settings.json` | User preferences, engine selection, keybinds |
| `%PROGRAMDATA%\SynthesiaStudio\voices` | Machine-wide neural TTS voice packs |
| `%PROGRAMDATA%\SynthesiaStudio\render-queue` | Shared render queue for multi-user seats |

| Setting | Default | Notes |
| --- | --- | --- |
| `render.engine` | `local` | Values: `local`, `cloud`, `auto` (auto falls back to cloud on GPU failure) |
| `render.resolution` | `1920x1080` | Local engine caps at 1080p; cloud allows up to 3840x2160 |
| `update.channel` | `stable` | Values: `stable`, `beta`; beta receives presenter packs early |
| `telemetry.enabled` | `false` | Set to `true` to send anonymous render-duration metrics |
| `log.level` | `warn` | Values: `error`, `warn`, `info`, `debug` |
| `startup.launchOnLogin` | `false` | Adds a per-user Run entry, disabled by default |
| `captions.burnIn` | `true` | Also writes `.srt` sidecar unless `captions.sidecarOnly` is set |

## Engine Comparison

| Engine | Resolution cap | Typical render speed (1 min script) | GPU load | When to pick |
| --- | --- | --- | --- | --- |
| Local CPU | 1280x720 | 6 to 9 min | 0% | Drafts on laptops without a dGPU |
| Local GPU | 1920x1080 | 45 to 90 s | 70 to 95% | Final clips on a workstation |
| Cloud Standard | 1920x1080 | 30 to 60 s | 0% | Offloading renders while editing |
| Cloud 4K | 3840x2160 | 2 to 4 min | 0% | Delivery-grade masters, multi-language batches |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New project | `Ctrl+N` |
| Open project | `Ctrl+O` |
| Save project | `Ctrl+S` |
| Import script (TXT/SSML/CSV) | `Ctrl+I` |
| Split scene at playhead | `Ctrl+K` |
| Add slide layer to scene | `Ctrl+Shift+L` |
| Add voiceover layer | `Ctrl+Shift+V` |
| Start or pause preview | `Space` |
| Queue render with current preset | `Ctrl+Enter` |
| Toggle caption overlay in preview | `Ctrl+Shift+C` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--project` | `<path.syn>` | Opens a project file and loads it into the render pipeline |
| `--engine` | `local\|cloud\|auto` | Overrides `render.engine` for the job |
| `--preset` | `<name>` | Applies a saved render preset by name |
| `--resolution` | `<WxH>` | Sets output resolution, subject to engine cap |
| `--presenter` | `<id>` | Forces a presenter ID across all scenes |
| `--voice` | `<locale-voice>` | Overrides TTS voice, e.g. `en-US-Ava` |
| `--captions` | `burnin\|sidecar\|both\|none` | Controls caption output mode |
| `--out` | `<path>` | Destination folder for the rendered MP4 and sidecar |

```bash
synthctl render --project "C:\Projects\onboarding.syn" --engine cloud --resolution 1920x1080 --captions both --out "D:\Renders"
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Render completed and output verified |
| `2` | Invalid flag or unresolved preset name |
| `4` | Local GPU engine unavailable, job not started |
| `6` | Cloud queue rejected the job (quota or auth) |
| `8` | Script parse error in project timeline |

## Troubleshooting

### Render stalls at 100% with no output file

The local GPU engine can hang when the encoder driver resets mid-render, leaving the progress bar pinned.

1. Open `%LOCALAPPDATA%\SynthesiaStudio\logs` and confirm the last line mentions a device-removed or encoder-reset event.
2. Switch `render.engine` to `cloud` in `settings.json` and re-queue the job.
3. Update the GPU driver to a Studio/Pro branch release, not a Game Ready branch.
4. If the hang persists, set `render.engine` to `local` and confirm it completes at 720p, which isolates the GPU path.

### Presenter lip-sync drifts after editing a script

Editing a scene mid-project can desynchronize phoneme timing from the presenter track.

1. Select the affected scene and run `Ctrl+K` to split, then re-merge the scene so timing recalculates.
2. Re-select the presenter for the scene to force a re-sync pass.
3. Regenerate the scene voiceover layer before previewing.
4. Re-run the render; lip-sync recalculates at render time, not preview time.

### Cloud render returns exit code 6

The cloud queue rejects jobs when the signed-in seat lacks render quota or the auth token expired.

1. Sign out and back in from the account menu to refresh the token.
2. Check the seat's render quota in the account panel.
3. Re-run with `--engine cloud` and `--out` pointing to a local path to rule out output-path issues.
4. If quota is exhausted, fall back to `--engine local` for drafts.

### Captions appear shifted by one scene

Burned-in captions can lag when a scene has a voiceover layer offset from the presenter track.

1. Open the scene's caption track and confirm its offset matches the voiceover start.
2. Set `captions.burnIn` to `false` and export a sidecar to inspect timing in the SRT.
3. Align the voiceover layer start to the scene playhead, then re-export.
4. Re-enable `captions.burnIn` and re-render.

## FAQ

### Can I keep presenter models and voice packs on a network share?

Yes, `%PROGRAMDATA%\SynthesiaStudio\voices` can be redirected to a UNC path via a junction, but presenter models must stay local because the loader maps them into process memory at startup. Voice packs tolerate network latency better than avatar weights.

### How does the local GPU engine handle multiple simultaneous renders?

It serializes them. Only one GPU render runs at a time; additional jobs queue in `%PROGRAMDATA%\SynthesiaStudio\render-queue` and start as slots free up. Cloud jobs are not subject to this limit.

### Does switching presenters mid-scene break SSML pronunciation overrides?

No. SSML overrides are bound to the scene's voice track, not the presenter. Swapping the avatar preserves the pronunciation dictionary, but swapping the voice profile resets per-scene SSML unless `voice.preserveSSML` is enabled in `settings.json`.

## Notes

Synthesia Studio is a product of Synthesia, and avatar presenter names, voice pack identifiers, and account quotas are defined by that vendor. Windows path behavior and render timing figures here were verified on Windows 10 21H2 and Windows 11 23H2 builds.