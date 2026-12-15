<h1 align="center">Acdsee Luxea Video Editor 7 - Video Editing and Timeline Tools for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-e11d48?style=flat" alt="Version 2026"></p>
​
<p align="center"><i>Acdsee Luxea Video Editor 7 - video editor, timeline editing, clip trimming, project export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Acdsee Luxea Video Editor 7 on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Windows Setup Button</h2>

<p align="center">
  <a href="https://colinio4424.github.io/acdsee-luxea-video-editor-7/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added nested sequence support so multi-cam projects can be edited as timeline clips with their own audio tracks.
* Improved timeline playback in the 4K preview window, reducing dropped frames on integrated graphics by roughly 18 percent.
* Fixed an export failure in the H.265 HEVC encoder when a project contained more than 40 color-graded clips.
* Added hardware decoding for AV1 source files on GPUs that support it, with automatic fallback to software decode.
* Removed the legacy MPEG-2 preset group from the Export dialog to simplify codec selection.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 7.4.2 | 2026-02-10 | Nested sequences, AV1 decode, HEVC export fix |
| 7.4.1 | 2026-01-22 | Timeline snap tuning, proxy refresh fix |
| 7.4.0 | 2025-12-08 | Text animation presets, faster 4K preview |
| 7.3.3 | 2025-11-04 | Audio sync fix, batch proxy generation |
| 7.3.2 | 2025-10-15 | Stabilizer update, crash on project close fixed |
​
## Core features

* Cut, trim, and split clips on a multi-track timeline with frame-level scrubbing.
* Assemble projects from a media bin that supports drag and drop, filters, and keyword tagging.
* Apply color adjustments through a grade panel with lift, gamma, gain, and white balance controls.
* Keyframe opacity, position, scale, and rotation on any clip in the timeline.
* Record voice-over directly to a dedicated audio track while previewing the sequence.
* Export to MP4, MOV, AVI, and MKV with hardware-accelerated encoding where available.
* Save and reuse project templates, including timeline tracks and export presets.
* Undo and redo history across timeline edits, media bin changes, and color panel adjustments.

## Migration from previous versions

Projects saved in version 6 load into version 7 and are converted to the new nested-sequence project format on first save. Version 7 no longer opens the legacy trimmer-only workspace, so saved workspace layouts from version 6 are replaced by defaults. Export presets from version 6 are carried over, except MPEG-2 presets, which were removed.

Before upgrading, open each active version 6 project and use File > Export > Project Archive to make a backup copy, since version 7 cannot save back to the older format. After installing version 7, run Settings > Import Previous Version Settings to bring across custom export presets and keyboard shortcuts from the version 6 profile folder in `%APPDATA%\ACD Systems`.
​
## FAQ

### Can I open a version 6 project without converting it?
No. Version 7 converts the project to the current format when you first save it, so keep the archived copy if you need to reopen the file in version 6.

### Where are proxy files stored after the update?
Proxies now live in a single managed folder under `%LOCALAPPDATA%\ACD Systems\Luxea\Proxies` rather than beside each project, so they can be cleared without touching source media.

### Why did my MPEG-2 export preset disappear?
MPEG-2 presets were removed in 7.4.2. Switch affected projects to the MP4 or MOV H.264 presets to keep thumbnails and chapter markers intact.
​
### Does the AV1 decode option change export output?
No. AV1 hardware decoding only affects playback and scrubbing of source files, and export codec behavior is unchanged.

## Notes

Acdsee Luxea Video Editor 7 is a product of ACD Systems International Inc. ACDSee and Luxea are trademarks of their owner. Windows is a trademark of Microsoft Corporation. Feature availability may vary by release, license edition, and hardware configuration.

<!-- m:d26a9787bf -->
