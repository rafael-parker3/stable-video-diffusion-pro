<h1 align="center">Stable Video Diffusion Pro - Image-to-Video Generation Suite for Windows 10/11</h1>

<p align="center"><i>Stable Video Diffusion Pro turns still images into short animated clips with configurable motion strength, frame count, and sampler settings. This page documents requirements, local configuration paths, CLI flags, shortcuts, and fixes for common render issues on Windows 10/11. Written for editors, concept artists, and ops staff who deploy it on workstation fleets.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2563eb?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Stable Video Diffusion Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rafael-parker3.github.io/stable-video-diffusion-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Stable Video Diffusion Pro is a Windows desktop application for generating short video clips from a single still image or a small image batch. It bundles the video diffusion model, a CUDA inference runtime, and a project-based UI for managing renders.

### What It Does

Loads a source image, applies a motion preset or custom motion bucket value, and renders a fixed-length clip (14 to 25 frames by default) at selectable resolution. Output is written as MP4, WebM, or a PNG frame sequence with an optional audio-free container.

### Who It Is For

Concept artists producing animatics, editors needing looping B-roll from stills, and IT administrators maintaining shared render workstations. The CLI and per-user config layout suit scripted batch jobs and OEM imaging.

### What Ships in the Build

The installer deploys the main executable, a headless render helper (`svdpro-cli.exe`), the model weights manifest, CUDA runtime dependencies, and a default preset library. Model checkpoints download on first launch to the user cache.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or later |
| CPU | 4-core x86-64 | 8-core x86-64 with AVX2 |
| RAM | 16 GB | 32 GB |
| GPU / Display | NVIDIA GTX 1080, 8 GB VRAM | NVIDIA RTX 4070, 12 GB VRAM |
| Storage | 40 GB free SSD space | 120 GB NVMe for model and output cache |
| Video output | 14 frames @ 512x512 | 25 frames @ 1024x576 |

## Key Features

* **Motion Bucket Control** , sets the global motion intensity from 1 to 255 before rendering a clip.
* **Frame Count Presets** , selects 14, 21, or 25 frame output length per project.
* **FPS Remap** , exports the same frame sequence at 7, 14, 24, or 30 fps without re-rendering.
* **Seed Lock** , pins the latent seed to reproduce an identical clip across runs.
* **Batch Queue** , queues multiple source images with per-item motion and seed overrides.
* **Headless CLI** , renders projects from scripts through `svdpro-cli.exe` with the same flags as the UI.
* **VRAM Governor** , caps peak allocation to avoid driver timeouts on 8 GB cards.
* **Frame Sequence Export** , writes lossless PNG frames alongside the encoded video.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\StableVideoDiffusionPro\config.json` | Per-user UI, render, and sampler settings |
| `%LOCALAPPDATA%\StableVideoDiffusionPro\cache\models` | Downloaded model checkpoints and weight manifest |
| `%APPDATA%\StableVideoDiffusionPro\presets` | User-defined motion and output presets |
| `%PROGRAMDATA%\StableVideoDiffusionPro\policies.json` | Machine-wide defaults pushed by administrators |
| `%LOCALAPPDATA%\StableVideoDiffusionPro\logs` | Rotating render and CLI logs |
| `%USERPROFILE%\Videos\SVD Pro` | Default output directory for exported clips |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| `motion_bucket` | 127 | Global motion strength, range 1 to 255 |
| `num_frames` | 25 | Accepted values 14, 21, 25 |
| `fps` | 7 | Export frame rate; does not affect render cost |
| `seed_lock` | `-1` | Any value `>= 0` reproduces the exact clip |
| `vram_governor` | `true` | Limits peak VRAM on 8 GB GPUs |
| `update_channel` | `stable` | Values: `stable`, `beta`, `pinned` |
| `log_level` | `info` | Values: `error`, `warn`, `info`, `debug` |

## Engine Comparison

| Engine | Motion Fidelity | VRAM @ 25 frames 576p | Render Time (RTX 4070) | When to Pick |
|--------|-----------------|------------------------|------------------------|--------------|
| SVD Standard | Medium | 9.8 GB | ~48 s | Quick previews, 8 GB cards |
| SVD Pro (default) | High | 11.4 GB | ~62 s | Final clips, 12 GB+ cards |
| SVD Pro + Frame Interp | High | 11.4 GB | ~94 s | Smooth 24 fps delivery |
| SVD Pro + Upscale Pass | High | 13.1 GB | ~140 s | 1024x576 master output |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Import source image | Ctrl+O |
| New project | Ctrl+N |
| Start render | F5 |
| Queue current frame set | Ctrl+Enter |
| Cancel active render | Esc |
| Toggle motion preview overlay | M |
| Step forward one frame | Right Arrow |
| Step back one frame | Left Arrow |
| Toggle VRAM governor | Ctrl+Shift+V |
| Open log folder | Ctrl+Shift+L |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--input` | path | Source image or directory to process |
| `--output` | path | Destination directory for clips and frames |
| `--motion` | 1-255 | Motion bucket value override |
| `--frames` | 14/21/25 | Frame count per clip |
| `--fps` | 7/14/24/30 | Export frame rate |
| `--seed` | integer | Reproducible latent seed |
| `--engine` | standard/pro | Selects the diffusion engine |
| `--frames-out` | true/false | Also write PNG frame sequence |

```
svdpro-cli.exe --input "C:\art\concept.png" --output "C:\clips" --motion 140 --frames 25 --fps 24 --seed 42
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Render completed successfully |
| 2 | Invalid argument or missing input file |
| 3 | GPU or CUDA runtime unavailable |
| 4 | VRAM governor aborted render |
| 5 | Output directory not writable |

## Troubleshooting

### Render aborts with a VRAM allocation error

The render stops mid-clip on 8 GB cards with an out-of-memory message from the driver.

1. Confirm the VRAM governor is on (`Ctrl+Shift+V`).
2. Lower `num_frames` to 14 and rerender.
3. Switch the engine to Standard for the current project.
4. Close other GPU consumers (browsers, NLEs) and retry.

### Model download fails on first launch

The setup screen stalls at "Fetching weights" or returns a manifest checksum error.

1. Check that `%LOCALAPPDATA%\StableVideoDiffusionPro\cache\models` is writable.
2. Delete the partial `.part` files in that folder.
3. Verify outbound HTTPS to the model CDN through your proxy.
4. Relaunch and let the manifest redownload.

### CLI render produces a static clip

`svdpro-cli.exe` completes but output shows no motion between frames.

1. Verify `--motion` is above 80 in your invocation.
2. Confirm `--seed` is not reused from a low-motion prior run.
3. Check the log in `%LOCALAPPDATA%\StableVideoDiffusionPro\logs` for sampler fallback warnings.
4. Re-run with `--engine pro --frames 25`.

### UI freezes at frame export

The progress bar stops at "Encoding" when writing MP4 output.

1. Confirm the output drive has at least 5 GB free.
2. Switch container to PNG sequence to bypass the encoder.
3. Close any app locking the destination file.
4. Restart and rerender the project from the queue.

## FAQ

### Why does the same seed produce different clips after a driver update?

Different CUDA or driver versions change the sampler's numerical path. The `seed_lock` reproduces output only on the same driver and engine build. Re-render with the original driver branch for a bit-identical clip.

### Can I queue multiple images with different motion values?

Yes. The batch queue accepts per-item overrides for `motion_bucket`, `seed`, and `num_frames`. Queue items with distinct overrides from the UI or via repeated CLI invocations.

### Does the CLI require the GUI to have been launched first?

No. `svdpro-cli.exe` initializes the model cache and config independently. The first headless run downloads weights if they are missing, so pre-provision machines with the GUI or a warm cache.

## Notes

Stable Video Diffusion Pro is an independent Windows product. Stable Diffusion, CUDA, and NVIDIA are trademarks of their respective owners; their names appear only for compatibility reference. Model licensing terms are provided in the installed `licenses` folder.