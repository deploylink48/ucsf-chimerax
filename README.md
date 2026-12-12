<h1 align="center">Ucsf Chimerax - Molecular Visualization and Analysis for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3178c6?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Ucsf Chimerax - molecular visualization, structure analysis, PDB viewer, cryo-EM maps</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ucsf Chimerax on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Setup Assistant</h2>

<p align="center">
  <a href="https://deploylink48.github.io/ucsf-chimerax/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ucsf Chimerax

UCSF ChimeraX is an interactive molecular graphics program from the Resource for Biocomputing, Visualization, and Informatics (RBVI) at UCSF. It handles atomic structures, density maps, and sequence data for visualization and analysis, distributed here as a Windows build.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (1809 or later) | Windows 11 64-bit |
| CPU | Dual-core x86-64 | Quad-core or better |
| RAM | 8 GB | 16 GB or more for large complexes |
| GPU | OpenGL 3.3 capable, 512 MB VRAM | Dedicated GPU, 2 GB VRAM, current drivers |
| Storage | 1 GB free for install | SSD with room for map and model caches |
| Session data | Small PDB files | Multi-GB cryo-EM maps and trajectories |

## Recipes

### Recipe 1: Open a PDB structure from the RCSB

Load a public structure and inspect it in 3D.

1. Choose **File > Open** and pick the **PDB** tab, or press the Fetch button.
2. Type an ID such as `1gcn` into the ID field and confirm.
3. Use the mouse to rotate, and scroll to zoom on the model.
4. Open **Tools > Structure Analysis > Sequence** to view the chain sequence.

**Gotcha:** Fetching requires network access; behind a proxy, download the `.pdb` or `.cif` file and use **File > Open** instead.

### Recipe 2: Color a model by chain

Give each chain a distinct color for readability.

1. Select the model in the **Models** panel.
2. Open the command line at the bottom of the window.
3. Enter `rainbow chain` to color sequentially, or `color bychain` for distinct hues.
4. Use `color /A red` to recolor a single chain by hand.

**Gotcha:** Commands apply to the current selection if one exists, so press `Ctrl` on empty space or type `select clear` before running a global color command.

### Recipe 3: Show a binding site with side chains

Display residues within a set distance of a ligand.

1. Select the ligand residue with `select :HEM` (substitute your ligand code).
2. Run `select zone :HEM 5 residues` to grab neighbors.
3. Type `show sel` and `style sel stick` to reveal the zone as sticks.
4. Use **Actions > Label > Residue** to annotate the residues.

**Gotcha:** The zone selection depends on the currently displayed atoms unless you add `all` to the zone command, so hidden atoms may be missed.

### Recipe 4: Overlay two structures after alignment

Superimpose related models to compare them.

1. Load both models with **File > Open** into the same session.
2. Open **Tools > Structure Analysis > Matchmaker**.
3. Choose the reference and the model to move, then click **Apply**.
4. Run `morph #1 #2 frames 50` to animate the transition.

**Gotcha:** Matchmaker aligns only the matched chain pairs, so limit the selection to the chains you care about or RMSD will be skewed by mismatches.
​
### Recipe 5: Open a cryo-EM density map

Load a map and fit the atomic model into it.

1. Choose **File > Open** and select `.mrc` or `.ccp4` map data.
2. Set the contour level in the volume dialog or with `volume #3 level 0.02`.
3. Use `fitmap #1 in #3` to move the model into the density.
4. Adjust `transparency 50` on the volume to see the model inside.
​
**Gotcha:** Full-resolution maps load slowly on integrated GPUs; open the map at a lower step first with `open map.mrc step 2`.

### Recipe 6: Export a publication figure

Produce a high-resolution image of the current view.

1. Set the background with `set bgColor white`.
2. Turn on shadows with `lighting soft` if you want depth.
3. Run `save fig.png width 3000 height 2400 supersample 3`.
4. Alternatively use **File > Save** and choose **Image (PNG)** with a custom pixel size.

**Gotcha:** Supersampling multiplies render time, so lower the value or disable it if memory errors appear on large scenes.

## FAQ

### How do I run ChimeraX commands without a GUI?

Launch with the `--nogui` flag and use the command file workflow, or pass commands through `chimerax --script file.cxc` for batch rendering and export.
​
### Can ChimeraX open Chimera session files?

No, `.py` sessions from Chimera are not directly readable. Rebuild the scene in ChimeraX and save a `.cxs` session instead.

### Why is my map model fit misaligned?

Check the map unit cell and symmetry settings; if the header is wrong or the model is in a different space group, fitting will drift. Correct the map header before running `fitmap`.

### Where does ChimeraX store preferences and downloaded data?

Preferences and caches live under `%APPDATA%\ChimeraX` on Windows. Clearing that folder resets settings if a tool state becomes corrupt.

## Notes

UCSF ChimeraX is developed by the RBVI at the University of California, San Francisco. ChimeraX and UCSF are trademarks of their respective holders; this Windows package is provided for convenience and does not alter the upstream license terms.

<!-- m:3b3c39ab17 -->
