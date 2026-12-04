---
reviewed: 2026-12-04
see-also: nest_parts, import_cut_list, cut_list, addons, create_job_sheet
---

The Cut List Optimizer plans how the pieces of a project come out of the sheets and boards you
have: which go to the table saw, which go to the CNC, and where each one sits. It is a free
add-on that does the planning; until it is installed, the window shows **Install Cut List Optimizer
Add-on** where the plan goes. You can add pieces and stock before it is installed.

## Steps

1. Open **Gadgets ▸ Cut List Optimizer**.
2. Pick the **Units** in the toolbar: **Inches**, **Millimetres** or **Same as the job**. The
   choice is kept for every job, and the printed plan and CSV use it too.
3. Add the pieces. Press **＋ Add Piece** and type a name, how many and its size; or pick
   shapes in the drawing and press **Add Selected Shapes** (their size then follows the shape);
   or press **Import CSV…** for a cut list made somewhere else.
   Each piece shows its name, how many and its size on one line; open its arrow for the rest
   (grain, banding, material and more), each with a line on what it does.
4. Add the stock. Press **＋ Add Stock** and pick a plywood size (4 × 8, 4 × 4, 2 × 4 or 2 × 2
   ft) or **Your own size**. Set how many you have, or leave it at *as many as needed*. A
   thickness of 0 takes a piece of any thickness, and a blank material takes any material.
5. Pick a **Cut preference** and tick what to **Optimize for**, then press **Optimize**.
6. Each sheet shows below: saw pieces in tan, CNC blanks in blue, offcuts grey, and the saw cuts
   in red, numbered in the order to make them. Sizes read like a tape: inches to the nearest
   1/16, millimetres to the tenth.

## Knots, splits and figure to save: photo and areas

A sheet with a knot, a split or a figure worth saving can have **areas** marked on it, and the
plan works around them. Press **Photo & Areas…** on that sheet's stock line. A line of several
sheets gives one up to a line of its own, since each sheet's marks are its own.

1. Press **Load Photo…** and pick a photo of the sheet (JPG, PNG, WebP, BMP or TIFF; optional, but it shows where to draw).
   The photo is made at most 2000 pixels long and kept with the cut list only: it is never sent
   to the add-on and never printed.
2. In **Pin the Corners**, drag pin 1 onto the sheet's bottom left corner in the photo, 2 onto
   its bottom right, 3 top right and 4 top left. A photo taken at a slant is straightened to fit
   the sheet. **Fit the photo** then moves, grows or turns it to line it up exactly; use either
   way or both. **Opacity** sets how solid it is drawn.
3. In **Draw Areas**, press **＋ Rectangle** or **＋ Ellipse**. Drag the area into place, drag
   a corner to size it, and drag the round handle to turn it; hold Shift for a square or
   circle, or to turn in steps of 15°. Or type its centre, size and turn.
4. Set each area's **Kind**:
   - **Scrap** (a knot or split): no piece holds it, but saw cuts may run through it.
   - **Keep** (a figure to save): no piece holds it and no cut crosses it, so it comes off
     whole.

Every area is kept clear by **Keep clear by** in Settings. On the diagrams, scrap is hatched red
and keep is outlined green; the photo shows under the sheet in this window only. Areas need the
add-on at version 0.2.0 or later: an older one is asked to update.

## Live-edge slabs: Slab from Photo

For a slab or any odd-shaped board, press **＋ Add Stock ▸ Slab from Photo…** and pick a photo of
it, taken from straight above on a plain background.

1. The slab's edge is found from the photo's colours and drawn dashed. It is a guide, not the
   truth: drag any point that is wrong, right-click a point to take it out, or move
   **Tolerance** (raise it if the edge takes in floor, lower it if it cuts into the slab).
2. Press **Use This Edge** once it looks right. Until then nothing is planned on the slab's
   shape.
3. Size it: press **Draw a Measure Line**, drag a line over something you have measured, and
   type how long it is. Or type its **overall length × width**; a typed size wins, and the
   measure line then says what it reads as a check. The slab's length runs along its longer
   side, whichever way it lies in the photo.
4. **Trim bark** (1/2 in to start) is taken off all round; the brown line inside the edge is
   what pieces are planned inside.

A new slab takes any piece (thickness 0, no material) until you set its thickness and wood in
its row. Pieces are kept wholly inside the trimmed edge; saw cuts may run through the waste
outside it. The edge shows as a heavy brown line on the diagrams, Print Plan and the Job Sheet,
and Send to Job draws it on the Saw layer as **Slab edge**. Scrap and keep areas can be drawn
on a slab too. Slabs need the add-on at version 0.3.0 or later.

## Send to Job

Press **Send to Job** to put the plan into the job. Each stock sheet becomes a sheet of its own,
with its saw pieces and CNC blanks drawn on the locked **Saw** layer as a guide for the table
saw. Each CNC blank becomes a sheet too, its size and material taken from the stock, with its
parts on the **CNC** layer ready for toolpaths. Every piece is a named part. A piece added from a
shape is that shape, turned the way the plan placed it; any other piece is a rectangle.

Press it again after changing the cut list and optimizing: the same sheets are updated, and
anything else on them, such as toolpaths, stays. A sheet no longer needed goes, unless you added
something to it. Send to Job won't change the sheet that is open: open another sheet first. The
whole send is one Undo step.

With **Add pieces to the drawing** set to **Straight away**, every Optimize sends the plan by
itself.

## Print and export

**Print Plan** opens the plan in your web browser, in the Job Sheet's style, to print and take to
the saw. **Export CSV…** saves each placed piece as a line of a spreadsheet: its sheet, table saw
or CNC (and which blank), cut size, place and whether it is turned. Once sent, the plan is also
the Cut List section of the [job sheet](help:create_job_sheet).

## Cut preference

- **Either (least waste)**: shapes go to the CNC and plain rectangles to the table saw, unless
  one fits in room left on a CNC blank.
- **Prefer table saw, then CNC**: everything the saw can cut goes to the saw.
- **CNC only**: every piece is cut on the CNC.
- **Table saw only**: every piece is cut on the saw; a shape comes out as the rectangle round it,
  to finish by hand.

A piece's **Cut on** column overrides the preference for that one piece. A piece bigger than your
machine's bed never goes to the CNC: it is listed in red. The bed size comes from Machine
Configuration.

## Pieces

**Size is** says whether the length and width are the **Finished** size or the **Cut** size.
For a finished size, the edge banding on each edge is taken off, so the piece comes out right
once banded. **Grain** keeps a piece's length along the grain of the stock, or lets it turn
(**Either**). A ◆ marks a shape that only the CNC can cut out.

## Settings

Press **⚙ Settings** for these. Each says what it does under it; **More** says where it is
used.

- **Saw kerf**: how wide your table saw's blade cuts.
- **Edge trim**: trimmed off every edge of a sheet first, for a clean factory edge.
- **Clamp margin**: CNC blanks only. Each blank is cut this much bigger than its parts on every
  side, for clamps or screws, and the same comes off the machine's bed on every side.
- **Extra for trimming**: added to both sizes of every saw piece, to trim to size later.
- **Smallest offcut kept**: smaller leftovers count as scrap.
- **Keep clear by**: left round every scrap or keep area of a sheet.
- **Bit between CNC parts**: the gap between parts on a blank. By default it is the job's
  Profile bit, or 1/4 in when there is none.
- **Add pieces to the drawing**: **When sent** (press Send to Job) or **Straight away** (each
  Optimize sends the plan).

The cut list is saved with the job, and each change to it is one Undo step.
