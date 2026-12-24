---
reviewed: 2026-12-24
see-also: profile_toolpath, vcarve_engrave_toolpath, stepover
---

## Steps

1. Draw the shape to hollow out on the Design page. Here it is a circle.

   ![Step 1](pictures/pocket_toolpath/step-1.png)

2. Click the shape to select it. A pocket clears everything inside the selected shapes.

   ![Step 2](pictures/pocket_toolpath/step-2.png)

3. On the Toolpaths page, press **Pocket** (under Cut Out and Clear).

   ![Step 3](pictures/pocket_toolpath/step-3.png)

4. Check the bit, first in the form, drawn beside its name. **Select…** picks another one from your Bit Library; its feeds, speeds and depth per pass come with it.

   ![Step 4](pictures/pocket_toolpath/step-4.png)

5. Set the **Cut Depth** (D): how far below the top of the material the floor of the pocket ends up. Here it is 10 mm. The picture above the setting marks it D, in magenta.

   ![Step 5](pictures/pocket_toolpath/step-5.png)

6. Under **Clear Pocket**, leave **Clearing** on **Auto** unless you want to choose for yourself. Auto clears the pocket with a thin, steady bite (adaptive clearing), so the bit never cuts its full width, even in corners. Each pass goes as deep as the bit is wide, never past its flutes, and the feed is raised because each tooth takes a thinner chip. Under the settings it says what it picked: the bite, how many passes and how deep, and the feed. **Pass Depth** makes Auto's passes deeper or shallower, as a share of the bit's width; 100 % is a safe start on a hobby router.

   Pick **Manual** to choose the pattern (Offset rings, Raster rows or Adaptive), the motion along it and the passes yourself. Manual starts from what Auto had.

7. Press **Calculate** to make the toolpath.

   ![Step 7](pictures/pocket_toolpath/step-6.png)

8. The orange lines are the path the bit will follow, round and round until the inside is cleared.

   ![Step 8](pictures/pocket_toolpath/step-7.png)

9. Press **Preview All Toolpaths** to watch it cut in 3D before you send it to the machine.

   ![Step 9](pictures/pocket_toolpath/step-8.png)

## Good to know

The bit clears the inside in rows that overlap a little. How far over each row moves is the [stepover](help:stepover): it starts at the bit's, from the Bit Library, and the form's **Stepover** on the **Bit & Depth** tab can lower it for this pocket, never raise it. **Pocket Allowance** (PA on the picture beside the Clear Pocket settings) is left on the walls after all of it, for a later finishing pass; a negative one cuts past the vectors.

The rings or rows can also be cut in small trochoidal loops, a sliver of the bit's edge at a time: press **Cutting…** and pick **Trochoidal** under Motion ([how the loops work](help:toolpaths)).

## Several pockets in one toolpath

Select several shapes before you press **Pocket** and one toolpath clears them all. **Cut Order**, with the Cut Depth, says in what order:

- **One pocket at a time** (the usual choice): the bit cuts one pocket all the way to its Cut Depth, edge pass and all, then moves to the nearest pocket left. It starts with the pocket nearest the job's origin. This is the fewest trips across the job, so the fastest and least wear on the machine.
- **All pockets each pass**: the bit clears every pocket to the first pass depth, then goes back round them all for the next pass, and so on. Pick it when pockets sit so close that the thin wall between them is better cut down evenly from both sides.

![One pocket at a time against all pockets each pass, for six pockets cut in two passes](pictures/pocket_toolpath/cut-order.png)

With clearance bits added, a big pocket can take a while to calculate. The progress window
gives each bit its share of the bar and says about how long is left
([Long jobs and the time left](help:progress)).
