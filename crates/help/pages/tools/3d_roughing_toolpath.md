---
reviewed: 2026-11-29
see-also: 3d_finishing_toolpath, create_shape
---

## Steps

![The steps, one after another](pictures/3d_roughing_toolpath/tour.gif)

1. 3D roughing clears away most of the wood above a 3D model quickly, leaving a little for the finishing toolpath. Make or load the model first: here, a dome.

   ![Step 1](pictures/3d_roughing_toolpath/step-1.png)

2. On the Toolpaths page, press **3D Roughing** (under 3D Toolpaths).

   ![Step 2](pictures/3d_roughing_toolpath/step-2.png)

3. On the **Finishing** tab, set the **Allowance**: the wood left on the model for the finishing toolpath to take off cleanly.

   ![Step 3](pictures/3d_roughing_toolpath/step-3.png)

4. On the **3D Roughing** tab, choose the **Strategy**: **Z level** clears flat steps, one pass depth at a time; **3D raster** rides over the model in rows.

   ![Step 4](pictures/3d_roughing_toolpath/step-4.png)

   With **Z level**, each level is cut an area at a time. An area is a stretch of floor the bit can reach at that level without touching the model, such as the flat all the way round a carving. The bit stays down inside an area: it goes round the model at depth, through floor it has already cleared where it can, and lifts to the safe height only when the area is done. **Order** chooses which area comes next: **Level by level** cuts every area on a level before going down, **Depth first** takes one area all the way down before moving to the next. When the whole job is one area at every level, the two orders cut the same way.

   **Fill pattern** chooses how each area is cleared: **Raster** cuts straight lines back and forth across it, **Offset** cuts rings that follow the area's edges and step in to its middle. Offset follows the shape of the floor round a carving, so it suits a border or frame; Raster is quicker over wide open floor. With Offset, the rings are never further apart than half the bit's width, so nothing is left standing between them.

5. Use a big end mill to clear quickly, then press **Calculate**.

   ![Step 5](pictures/3d_roughing_toolpath/step-5.png)

6. Press **Preview All Toolpaths**: the dome comes out in steps, ready for finishing.

   ![Step 6](pictures/3d_roughing_toolpath/step-6.png)

Then make a [3D Finishing](help:3d_finishing_toolpath) toolpath to take off the allowance. When it looks right in the preview, [save it for your machine](help:save_toolpaths).

The **Bit** box on the form says which bit cuts it: **Select…** picks another from the [Bit Library](help:tool_database), and **Edit…** changes its sizes, feeds and speeds there.
