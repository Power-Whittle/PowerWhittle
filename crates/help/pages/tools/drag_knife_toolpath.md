---
reviewed: 2026-12-17
see-also: profile_toolpath, quick_engrave_toolpath, surfacing_toolpath, rotary_firmware, save_toolpaths
---

## Steps

1. A drag knife cuts thin sheet (vinyl, card, thin plastic) with a blade that trails behind like a castor. Select the shapes to cut.

   ![Step 1](pictures/drag_knife_toolpath/step-1.png)

2. On the Toolpaths page, press **Drag Knife** (under Cut Out and Clear).

   ![Step 2](pictures/drag_knife_toolpath/step-2.png)

3. Type the **Blade Offset** from the knife's maker: how far the tip trails behind the pivot. The knife swings round sharp corners by this much so the blade faces the new way.

   ![Step 3](pictures/drag_knife_toolpath/step-3.png)

4. Set the **Pressure**: how hard the blade presses while it cuts, as a share of the holder's **Spring Travel** (T in the picture beside them). Use more for thicker or tougher sheet.

   ![Step 4](pictures/drag_knife_toolpath/step-4.png)

5. **Overshoot** runs each cut on a little past a sharp corner, so the cuts meet and the corner peels away cleanly.

   ![Step 5](pictures/drag_knife_toolpath/step-5.png)

6. Press **Calculate** to make the toolpath. Switch the spindle off: the knife does not spin.

   ![Step 6](pictures/drag_knife_toolpath/step-6.png)

7. The path follows each line, with small loops at the sharp points where the blade swivels round.

   ![Step 7](pictures/drag_knife_toolpath/step-7.png)

## With a knife axis (C)

A **tangential knife** is turned by a motor of its own, the machine's **knife axis (C)**, so the blade always faces along the cut instead of trailing behind. It cuts thicker card, leather, foam board and gasket sheet cleanly. To use one:

1. In **Machine ▸ Machine Configuration**, pick **Knife (C)** as the machine's **Fourth axis** and say which way the blade faces at C0 (see [The 4th Axis and Your Firmware](help:rotary_firmware)). That also adds PowerWhittle's **Knife C** posts for the machine.
2. Open **Drag Knife**. On that machine **Blade turned by** is already set to **Knife axis (C)**. Blade Offset, Swivel Pressure and the tolerance angle are hidden: a knife turned by C needs none of them, and the tip follows your lines exactly.
3. Gentle bends and curves are cut in one go, C turning the blade as it moves. The blade never turns while it stands still in the material: that would tear it.
4. Corners sharper than the **Sharp Corner Angle** are cut as **Sharp Corners** says:

   ![Sharp Corners, left to right: lift and turn with an undercut, lift and turn with an overcut, a loop outside, and a rounded corner](pictures/drag_knife_toolpath/knife_axis_corners.svg)

   - **Lift and turn, undercut** (the safe choice, picked for you): each cut stops the **Overshoot** short of the corner and the knife lifts out to turn. The pieces stay joined at their corners, so nothing moves while it cuts. Cut the corners free with a craft knife once the job is done.
   - **Lift and turn, overcut**: each cut runs the Overshoot past the corner, so it comes out clean, but pieces cut free can move under the knife. Hold the sheet down with a vacuum table or clamps.
   - **Loop outside**: the knife carries on past the corner and loops round through the waste without lifting, turning as it goes. Where there is no room for the loop it lifts and overcuts; where the loop would cut into the piece (the corners of a hole, an inside corner) it lifts and undercuts.
   - **Round the corner**: the cut rounds the corner off with the **Corner Radius**, so the corner of the piece comes out slightly rounded.
5. Press **Calculate**. Along the path in the 2D view, small blades show which way the blade faces, each with an arrow ahead of it showing which way the knife travels.

   ![The star's toolpath in the 2D view, small blades and arrows along it](pictures/drag_knife_toolpath/knife_blade_marks.png)

   Press **Preview All Toolpaths** to watch it cut in 3D. A knife turned by C is drawn as its flat blade in a round holder, point down, turned to face the way C turns it, with an arrow on the material ahead of its point. At a lifted corner you see it rise, turn and drop again.

   ![The preview part way round the star: the blade in its holder, turned along the cut, its arrow ahead](pictures/drag_knife_toolpath/knife_blade_preview.png)
6. [Save the toolpath](help:save_toolpaths) through a **Knife C** post: other posts can't write C, and PowerWhittle says so rather than save a file that cuts with the blade facing the wrong way.

The Sharp Corner Angle (60°) and the Overshoot (0.5 mm) are starting values. Try a test cut on a scrap of your material and change them to suit your knife and sheet.

## Good to know

A knife needs a flat surface: make it the first toolpath, or put it straight after a [Surfacing](help:surfacing_toolpath) toolpath. When it looks right in the preview, [save it for your machine](help:save_toolpaths).
