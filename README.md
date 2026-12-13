<h1 align="center">Goodhertz Midside - Stereo Width and Mid/Side Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-8957e5?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Goodhertz Midside - stereo width plugin, mid/side balance, mono compatibility check, VST3 for Windows</i></p>

<p align="center"><img src="./assets/cover.png" alt="Goodhertz Midside on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Quick Setup for Windows</h2>

<p align="center">
  <a href="https://ninganderson222.github.io/goodhertz-midside/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Goodhertz Midside

Goodhertz Midside is a stereo width and mid/side processing plugin from Goodhertz for Windows. It provides mid/side balance control, stereo width adjustment, and mono compatibility checking inside a VST3 or AAX host.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Not required | Not required |
| Storage | 150 MB free | 250 MB free |
| Plugin host | VST3 or AAX capable DAW | 64-bit DAW with VST3 support |

## Recipes

### Recipe 1: Widen a stereo synth bus without losing the center

Push a narrow synth pad outward while keeping the lead anchored in the middle.

1. Insert Midside on the synth bus and open the plugin window.
2. Set the width control above 100% in small increments while the mix plays.
3. Lower the mid/side balance toward mid if the center feels thin.
4. A/B against bypass to confirm the lead vocal or melody still holds position.

**Gotcha:** Extreme width settings can smear transients, so back off on percussive material.

### Recipe 2: Check mono compatibility before export

Confirm the mix survives a mono fold-down before you print the master.

1. Place Midside as the last insert on the master bus.
2. Engage the mono check control to sum the signal.
3. Listen for level drops or phase cancellation in wide reverb and doubled guitars.
4. Disengage mono, then narrow the offending elements while still in stereo.

**Gotcha:** Mono summing reveals phase issues that stereo playback hides, so fix the source track, not the output.

### Recipe 3: Narrow an overly wide drum room

Rein in a room mic pair that spreads the kit too far across the field.

1. Insert Midside on the drum room bus.
2. Reduce width below 100% until the kit sits inside the rest of the mix.
3. Nudge mid/side balance toward side to keep air without the spread.
4. Compare against the close mics and adjust until the kit locks together.

**Gotcha:** Narrowing the room can expose the close mics, so rebalance those after width changes.

### Recipe 4: Center a bassline in the stereo field

Move a wandering bass part back to the middle for translation on club systems.

1. Load Midside on the bass track or bass bus.
2. Set width to 0% to fully collapse the part to mono.
3. Adjust mid/side balance toward mid if any stereo bleed remains.
4. Verify the low end holds level on a mono playback check.

**Gotcha:** Sub frequencies belong in the mid channel, so never widen a bass bus for extra size.

### Recipe 5: Save a mid/side preset for a mix template

Store your width and balance settings for reuse across sessions.

1. Dial in your preferred width and mid/side balance for the bus.
2. Open the preset menu in the plugin header and choose Save As.
3. Name the preset by bus type, such as Drum Bus Wide, and confirm.
4. Reload it in another session and confirm the values restore.

**Gotcha:** Presets store settings, not routing, so reinsert the plugin on the same bus type.

### Recipe 6: Automate width across a song section
​
Open the stereo image in the chorus and pull it back in the verse.

1. Enable host automation on the Midside width parameter.
2. Write a verse value near 90% and a chorus value near 130%.
3. Add short ramps at the section transitions instead of hard jumps.
4. Play the full song and smooth any width jumps that distract.
​
**Gotcha:** Fast width automation can cause audible pumping, so use gradual ramps.

## FAQ

### Can I run Midside on a mono track?

Midside expects a stereo signal. On a mono track the mid/side controls have little effect, so use it on stereo buses or summed pairs.

### Does Midside work in Pro Tools on Windows?

Yes, an AAX build is available alongside the VST3 version. Confirm the 64-bit AAX format matches your Pro Tools installer.

### Where does Midside sit in the signal chain?

Place it after EQ and compression, usually on a bus or the master. Putting it before dynamics can change how the compressor reacts to width.

### Can the mono check stay on during mixing?

You can leave it on, but it defeats the purpose of stereo. Toggle it on for periodic checks and off for normal monitoring.

## Notes

Goodhertz Midside is developed and sold by Goodhertz, Inc. Windows, VST3, AAX, and Pro Tools are trademarks of their respective owners. Feature availability and system requirements can change between plugin versions.

<!-- m:ad17f42571 -->

