<h1 align="center">Keyshot Enterprise 2024 - CAD Rendering and Animation Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-44cc11?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Keyshot Enterprise 2024 - CAD rendering, photorealistic visualization, product animation, real-time renderer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Keyshot Enterprise 2024 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Quick Setup for Windows</h2>
​
<p align="center">
  <a href="https://wojcikhao41.github.io/keyshot-enterprise-2024/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added the Render Queue export profile dialog so batch jobs can target multiple output formats (PNG, TIFF, EXR) in a single pass.
* Fixed crashes when importing large STEP assemblies with more than 5,000 parts in the Model Import panel.
* Improved GPU denoising on NVIDIA RTX cards, cutting multi-layer render times by roughly 18 percent on scenes above 2M polygons.
* Removed the legacy KeyShot 10 material library and migrated bundled materials into the Resources folder under a unified naming scheme.
* Updated the bundled OSL shader compiler to version 1.13.4 and refreshed the camera HDRI environment set.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2024.3.1 | 2026-02-10 | Render queue export profiles, STEP assembly crash fix, faster GPU denoise |
| 2024.3.0 | 2026-01-22 | Animation timeline markers, color managed EXR export, OSL compiler bump |
| 2024.2.4 | 2025-11-18 | HDRI light manager, fixed tag pinning, viewport navigation tweaks |
| 2024.2.0 | 2025-09-30 | Live CAD update, material graph undo, faster metal reflections |
| 2024.1.0 | 2025-07-08 | New render queue, denoise GPU pass, refreshed environment library |

## Core features

* Real-time raytraced rendering of CAD models with interactive material, lighting, and camera controls.
* Supports direct import of STEP, IGES, OBJ, FBX, 3MF, and SolidWorks files without mesh conversion.
* Material library with physically based shaders, procedural textures, and HDRI environment lighting.
* Animation timeline for turntable, camera, and object motion with keyframe interpolation and motion blur.
* Render queue for batch processing stills, frame sequences, and animation output to PNG, TIFF, and EXR.
* Denoising pass available on both CPU and supported GPU hardware for lower sample counts.
* Headless rendering mode for scripted or scheduled jobs via command line arguments.

## Migration from previous versions
​
Version 2024.3 changes how bundled materials and environments are stored. The legacy KeyShot 10 material library has been retired, replaced by the unified Materials and Environments folders inside the Resources directory. Scenes created in Keyshot Enterprise 2023 or earlier will prompt a material remap dialog on first open, and any custom library paths stored in `Documents\KeyShot\Libraries` must be re-pointed after the update. The OSL shader compiler bump also means older compiled OSL nodes need to be recompiled on first render.

To upgrade, first back up your `Documents\KeyShot` folder and any custom environment or material libraries. Then run the 2024.3.1 installer, which upgrades in place and preserves user presets. After launch, use the material remap dialog to confirm substitutions, then open Preferences and re-add any custom library paths. Animation projects and render queue templates carry over without changes.

## FAQ

### Can Keyshot Enterprise 2024 render animation frame sequences from the command line?

Yes. The command line interface accepts a scene file and an output template, and the render queue handles frame ranges across multiple GPUs when nodes are configured in the cluster settings.

### How do I recover materials after upgrading from an earlier major version?

When a scene references a material that no longer ships, Keyshot prompts a remap dialog that maps old names to the new library. For scenes without prompts, open the Material Library and use the Library Relink option under Edit.

### Does the GPU denoiser work with AMD cards?

The denoiser runs on NVIDIA RTX hardware. On AMD GPUs it falls back to the CPU pass, which is slower but produces the same output when sample counts are high enough.

### Where are user presets and custom environments stored on Windows?
​
User presets, libraries, and environment files live under `Documents\KeyShot\` by default. Backup or transfer that folder before reinstalling or changing machines.

## Notes

Keyshot Enterprise 2024 is a product of Luxion. KeyShot is a registered trademark of Luxion ApS. Windows and Windows 10/11 are trademarks of Microsoft Corporation. All other product names and file format references are the property of their respective owners.

<!-- m:6cd75a44f6 -->
