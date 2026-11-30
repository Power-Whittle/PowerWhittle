---
reviewed: 2026-11-24
see-also: save_toolpaths, material_setup
---

## Steps

1. Tiling cuts a job bigger than your machine in pieces: the board is moved along between tiles. On the Toolpaths page (the **Toolpaths** tab in the Ribbon), press **Toolpath Tiling** under **Big Jobs** (on the **Output** tab in the Classic layout).

   ![Step 1](pictures/toolpath_tiling/step-1.png)

2. Tick it on, and set how the job is split into tiles: their size and how much they overlap.

   ![Step 2](pictures/toolpath_tiling/step-2.png)

3. Press **Apply**. The tiles are drawn on the job, and **Save Toolpaths** writes one file for each tile.

   ![Step 3](pictures/toolpath_tiling/step-3.png)

## Good to know

A tile's file leaves out a toolpath with nothing to cut in that tile, along with its bit change and spindle start.
