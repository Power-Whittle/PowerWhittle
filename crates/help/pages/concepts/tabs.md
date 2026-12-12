---
reviewed: 2026-12-11
see-also: profile_toolpath, nest_parts, tool_database, toolpaths
---

# Tabs

Tabs (also called bridges or hold-downs) are small bits of material a
[Profile](help:profile_toolpath) leaves uncut round a part. When the bit cuts all the way
through, they keep the part joined to the sheet, so it can't come loose, spin into the bit
or fly off. Once the job is done, snap or cut the part free and sand the tabs flush.

Use tabs whenever a profile cuts **through** the material and the part isn't held down
another way (screws, tape or a vacuum table).

## Adding tabs

![Tabs, on the Profile form's Movement tab](pictures/profile_toolpath/step-6.png)

1. Open the [Profile Toolpath](help:profile_toolpath) form and tick **Add tabs to
   toolpath**.
2. Press **Edit Tabs…**. The Edit Tabs window opens over the form.
3. Pick how many and where:
   - **Automatic** (a safe start): about one every **Distance apart**, 3 or more on a shape,
     but never more than a third of it in tabs, so a small shape gets 1 or 2.
   - **Number**: this many on every shape, spread along it.
   - **Distance apart**: one about every this far along each shape, with **At least** and
     **At most** per shape.
   - **Where clicked**: click on the selected vectors in the 2D view to add a tab, click one
     to take it off, or drag one to move it.
4. To start from a spread and then adjust by hand, select the vectors and press **Add Tabs**.
   The tabs go where the choice above puts them, and the choice stays as you picked it, so
   pressing **Add Tabs** again spreads them the same way. Once tabs are placed, those are
   the tabs that get cut, and you can click or drag them as with **Where clicked**. Hold the
   pointer over a placed tab and the status bar says how long and thick it is. **Delete All
   Tabs** goes back to spreading them by the choice.
5. Leave **Not on corners** ticked so tabs sit on straight or gently curved parts, where
   they are easier to clean up.
6. Press **Calculate** in the Profile form. The preview shows each tab as a bump left
   standing in the cut.
7. Preview the toolpath, then double-click the waste round the part in the 3D view. The
   preview snaps the tabs and takes the waste away, leaving the part with its tab stubs on,
   as it comes off the machine (see [Toolpaths](help:toolpaths), Taking away the waste).

## Size

- **Size from the bit** (on to start): each tab is as thick as one pass of the bit (at most
  half the cut) and twice as long as it is thick. A 1/4" bit taking 1/4" passes leaves tabs
  1/2" long and 1/4" thick.
- Turn it off to type a **Length** (along the path) and **Thickness** (up from the bottom
  of the cut) yourself. When the cut goes deeper than the material, to cut cleanly into the
  spoilboard, the tabs stand up from the material's bottom instead, so they are never lost
  under it. Thin tabs are easier to break; thick ones hold small parts better.
- **2D Tabs** are flat-topped blocks: the bit goes straight up at the start of each tab,
  across it, and straight down at its end.
- **3D Tabs** have the same flat top, at the full length and thickness, with a slope at each
  end instead of a straight lift. That is gentler on the bit and the machine. **Ramp angle**
  sets how steep the slopes are: 45° to start; a lower angle is gentler and makes the tab
  longer at its foot, and 90° is straight up, the same as a 2D tab.

Tabs that are too few or too thin for a heavy part can let it shift on the last pass. If in
doubt, use more tabs rather than thicker ones.
