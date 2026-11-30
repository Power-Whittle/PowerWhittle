---
reviewed: 2026-11-30
see-also: nest_parts, import_cut_list, cut_list, addons, create_job_sheet
---

The Cut List Optimizer plans how the pieces of a project come out of the sheets and boards you
have: which go to the table saw, which go to the CNC, and where each one sits. It is a free
add-on; the first time, press **Install Cut List Optimizer Add-on** in its window.

## Steps

1. Open **Gadgets ▸ Cut List Optimizer**.
2. Add the pieces. Press **＋ Add Piece** and type a name, how many and its size; or pick
   shapes in the drawing and press **Add Selected Shapes** (their size then follows the shape);
   or press **Import CSV…** for a cut list made somewhere else.
3. Add the stock. Press **＋ Add Stock** and pick a store size (4 × 8 ft sheets, 1× and 2×
   boards and more) or **Your own size**. Set how many you have, or leave it at *as many as
   needed*, and which way its grain runs.
4. Pick a **Cut preference** and tick what to **Optimize for**, then press **Optimize**.
5. Each sheet shows below: saw pieces in tan, CNC blanks in blue, offcuts grey, and the saw cuts
   in red, numbered in the order to make them. Sizes read like a tape: inches to the nearest
   1/16, millimetres to the tenth.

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

Press **⚙ Settings** for:

- **Saw kerf**: how wide your table saw's blade cuts.
- **Edge trim**: trimmed off every edge of a sheet first, for a clean factory edge.
- **Clamp margin**: kept clear round the parts on a CNC blank, for clamps or screws.
- **Extra for trimming**: added to both sizes of every saw piece, to trim to size later.
- **Smallest offcut kept**: smaller leftovers count as scrap.
- **Bit between CNC parts**: the gap between parts on a blank. By default it is the job's
  Profile bit, or 1/4 in when there is none.
- **Add pieces to the drawing**: **When sent** (press Send to Job) or **Straight away** (each
  Optimize sends the plan).

The cut list is saved with the job, and each change to it is one Undo step.
