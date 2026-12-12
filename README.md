<h1 align="center">Colorfront On Set Dailies - HDR/SDR Dailies and CDL Grading for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2563eb?style=flat" alt="Release 2026"></p>

<p align="center"><i>Colorfront On Set Dailies - on set dailies software, HDR transcoding, CDL and LUT grading, camera media sync</i></p>

<p align="center"><img src="./assets/cover.png" alt="Colorfront On Set Dailies on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://iherrera11.github.io/colorfront-on-set-dailies/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Colorfront On Set Dailies

Colorfront On Set Dailies is a Windows application from Colorfront for on set dailies processing and color grading. It handles real-time HDR and SDR transcoding, CDL and LUT application, and automated sync of camera media and audio from set to review.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2 or later) |
| CPU | 8-core Intel or AMD, 2.5 GHz | 16-core Intel Xeon or AMD Ryzen 9, 3.5 GHz+ |
| RAM | 16 GB | 32 GB or more |
| GPU | 4 GB VRAM, OpenGL 4.5 | 8 GB+ VRAM, NVIDIA RTX or AMD Radeon Pro |
| Storage | 512 GB SSD, plus source media volume | NVMe SSD for cache, 10 GbE attached media storage |
| Sync | Local folder watch | Watch folders over SMB/NFS with audio sidecar matching |

## Recipes

### Recipe 1: Transcode camera media to HDR and SDR dailies

Deliver matched HDR and SDR review files from one source clip in a single pass.

1. Open the Dailies job and add the camera folder to the Source Media list.
2. In the Outputs panel, add an HDR deliverable (for example PQ or HLG) and an SDR deliverable, both using the same render template.
3. Set the source color space and input transform in the Color tab so the camera format is read correctly.
4. Queue the job and click Start Render to produce both versions from the same decode.

**Gotcha:** If the input transform is left on Auto and the clip metadata is missing, HDR and SDR outputs will both be wrong, so verify the source color space per camera before rendering.

### Recipe 2: Apply a CDL grade to a whole dailies reel

Use a single CDL to keep look consistent across every clip shot that day.

1. In the Color tab, load the .cdl file from the show's grade folder.
2. Set the CDL application mode to apply the values on top of the source transform.
3. Add all clips from the reel to the job and confirm the CDL is bound at the job level, not per clip.
4. Render a short test clip and check the waveform before committing the full reel.

**Gotcha:** CDL slope, offset, power, and saturation order matters, so a CDL authored in another tool may look different if its values were written in a different order.

### Recipe 3: Load a show LUT and burn it into review files

Bake the approved show LUT into the deliverable so editorial sees the final look.

1. Open the LUT manager and import the .cube file supplied by the colorist.
2. Assign the LUT to the output transform slot for the SDR deliverable.
3. Enable burn-in of the LUT name in the burn-in settings if the client requires it.
4. Render and confirm the LUT name appears in the burn-in and the image matches the reference still.

**Gotcha:** A 3D LUT applied after a tone map can clip highlights, so apply the LUT before the display transform unless the colorist specifies otherwise.

### Recipe 4: Sync camera cards and audio automatically

Pull new media and matching audio as cards are mounted, without manual copying.

1. In the Sync panel, add the camera card mount point and the destination media folder as a watch pair.
2. Add the audio recorder folder as a second source and enable audio sidecar matching by timecode.
3. Set the checksum verification option to confirm copies before the source is released.
4. Leave the job running and confirm the transfer log lists each new clip with its matched audio.

**Gotcha:** Audio matching by timecode fails when the recorder's timecode drifts from camera, so check the sync report for unmatched audio at the end of each card.
​
### Recipe 5: Build a review package with burn-ins and metadata
​
Create a review deliverable with clip name, timecode, and show metadata burned in.

1. Open the burn-in editor and enable clip name, source timecode, and show and reel fields.
2. Set the font size and safe-area position so burn-ins stay readable on a phone screen.
3. Choose the review render template and confirm the frame rate matches the source.
4. Render the package and spot-check three clips for correct burn-in text.

**Gotcha:** If the render template frame rate differs from the source, timecode burn-ins will not match the camera original, so set the template to follow source.

### Recipe 6: Export graded stills for client approval
​
Pull select frames with the grade applied so the client can approve a look before full render.

1. Move the playhead to the frame and click the Grab Still button in the viewer.
2. Choose the still export format and enable the current grade and LUT in the export options.
3. Add a note field with the shot and take, then save the still to the approval folder.
4. Repeat for each select and send the folder for review.

**Gotcha:** Stills exported without the display transform applied will look different from the rendered dailies, so enable the same output transform used in the render template.
​
## FAQ

### Does Colorfront On Set Dailies support both HDR and SDR outputs from a single render job?

Yes. A job can carry multiple output deliverables, each with its own transform and template, and all are produced from the same source decode.

### Which LUT and CDL file formats can I load?

The LUT manager imports common 1D and 3D LUT files including .cube, and the Color tab loads ASC CDL files (.cdl) at job or clip level.

### Can it match audio files to camera clips automatically by timecode?

Yes. The Sync panel matches audio sidecar files to clips by timecode when both sources are added as watch folders, and the transfer log reports unmatched items.

### What happens to a job if a camera card is unmounted mid-sync?

The transfer pauses and logs the failed file. Reconnect the card and resume; checksum verification prevents partially copied files from being marked complete.

## Notes

Colorfront On Set Dailies is a product of Colorfront. Windows, Intel, AMD, and NVIDIA are trademarks of their respective owners. Feature names, menus, and file handling described here reflect the Windows release and may change between versions.

<!-- m:fe32232cea -->
