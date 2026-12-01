---
reviewed: 2026-12-01
see-also:
---

# Design

![The Ribbon: the Design, Model and Toolpaths tabs across the top, light theme on the left and dark on the right](pictures/layouts/ribbon-light-and-dark.png)

The Design page draws and edits vectors, then models them in 3D: the **Design** tab (and
**Model** for 3D) in the Ribbon, the page down the left in Classic. Its lists are tabs of their
own: **Sheets**, **Layers**, **Components** and **Library** (your own folders of models,
pictures and drawings: pick a folder in the tree, or All folders, then double-click or drag one
in; right-click for more). In the Ribbon they are in the left-hand panel; in Classic they are
side tabs beside **Design**.
Pick a tool to open its form. Drag on the canvas to draw, or type the numbers
and press **Create**. Once drawn, the shape changes as you change the form, so there is
nothing more to press; **New Shape** leaves it as it is to type another. Tools that change
what is selected say **Apply**, toolpaths say **Calculate**. At the right of the same row,
**Close** (the red cross, or Esc) puts the tool away, keeping what is there, and **Cancel**
(the orange back arrow) takes back what the tool did. They are pictures so the row fits
even a narrow form; point at one to see its name and what it does.

A tool with a long form splits it into tabs across its top, the same on every tool:
**Shape** (what it makes: its style, text, pattern and counts), **Size & Place** (how big it
is and where), **Options** (layers, groups, combining, its switches and its name) and
**Defaults**. A tab with nothing on it is left out, and a tab that would hold only one
setting is folded into its neighbour (**Options** onto **Size & Place**). A short form, such
as Draw Rectangle, stands on one page.

### Keeping a drawing tool's settings for next time

Click **Close** with the mouse wheel: the form closes, and the tool opens with these
settings next time. Point at **Close** to see the click it is set to; change it in **Edit ▸
Options ▸ Mouse and Shortcuts ▸ Close and keep these settings**, to a thumb button or a
click with Ctrl, Alt or Shift held, say, on a touchpad with no wheel.

Drawing tools hide their **Saved settings**, **Set as Default** and **Reset** to save
space: few people need named settings for Trim or Rotate. To show them for a tool, tick
**Show advanced settings** in **Edit ▸ Options**, open **Advanced**, tick **Turn on YAGNI
features**, then tick the tool under **Redundant editing tool save and recall**. Keeping a
tool's settings with the wheel click switches that tool on for you, so its **Reset** shows to
take them back. With them showing, **Save as…** keeps the form's settings under a name to
pick again later, **Set as Default** makes them what the tool opens with next time (sizes
and places it takes from what you selected stay the job's), and **Reset** puts back
PowerWhittle's own: on the **Defaults** tab, or at the foot of a one-page form. A tool
switched off opens with PowerWhittle's own settings; what it kept is not deleted, and comes
back when you switch it on. See [Toolpaths](help:toolpaths) for how saved settings are kept,
and [Changing settings](help:settings) for the switches.

On the **Layers** tab, the eye shows or hides a layer and the padlock locks it against
changes. Neither touches anything else about the layer: its name and its material (set
with right-click ▸ Rename, which toolpaths use to pick feeds and speeds) stay as they are.
A layer belongs to the whole job, so one that is empty on this sheet may hold work on
another: Delete ▸ Empty leaves it, Delete Layer tells you which sheet still uses it, and
Merge Visible brings the other sheets' vectors onto the layer it merges into.

Hover over a tool's button to see what it does, and what to do next, in the box under the
buttons (at the foot of the left-hand panel in the Ribbon). The buttons stay where they are while you hover; tools that do one job different
ways sit together in a box named for that job.

**Notes** keeps notes with the job, with headings, lists, check boxes, links and live
values (the material's thickness, each toolpath's bit and run time…) picked from its
Variable Explorer. See [Notes](help:notes).
