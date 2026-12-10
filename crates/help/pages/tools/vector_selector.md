---
reviewed: 2026-12-09
see-also: select_vectors_inside, select_all_vectors, select_all_open_vectors, select_layer_vectors, unselect_all
---

**Vector Selector** (Edit ▸ Selection ▸ Vector Selector…) selects vectors by what they are, not
by clicking them: open ones, closed ones, circles, or circles of one size. Use it to pick every
hole of one size to drill.

## Steps

1. Choose **Edit ▸ Selection ▸ Vector Selector…** to select vectors by what they are, not by clicking.

   ![Step 1](pictures/vector_selector/step-1.png)

2. Pick circles only, or circles of one size (**Circle diameter**): every hole of one size, ready to drill.

   ![Step 2](pictures/vector_selector/step-2.png)

3. Press **Apply**. Every vector that passes is selected, on the layers you chose.

   ![Step 3](pictures/vector_selector/step-3.png)

## Settings

- **Open vectors** and **Closed vectors**: pick vectors whose ends don't or do meet.
- **Closed kind**: every closed shape, or circles only.
- **Circles**, **Circle diameter** and **Circle tolerance**: every circle, or only circles of one size, and how
  far off that size one may be.
- **Select vectors on**: every visible layer, the current one, or the layers you name.
- **Only vectors at a Z**, **Z from** and **Z to**: only vectors whose Z (the height a drawing
  file such as a DXF gave them; a vector with none counts as 0) is from one height to the
  other. Both ends count, so a vector exactly at a height is picked. Set both to the same
  height to pick one depth, such as every line drawn at -3 mm.

The filters work together: a vector is picked only when it passes every one you set (closed,
and a circle, and on the layer, and at the Z).

Vectors on hidden or locked layers are never selected: the form says in red how many were left
out. Toolpaths can follow the same filters, so new holes join the toolpath when it is made again.

## In a toolpath's form

Tick **Associate a Vector Selector with this toolpath** on the form's **Where** tab (on the
toolpath's own tab when it is all **Where** would hold, as on Drill Bank) and the
toolpath takes whatever vectors pass these filters each time it is calculated.

- Right under the tick a line counts what passes now, such as **7 vectors match now (2 open,
  5 closed)**, and changes as you tick. While the form is open, the vectors that pass are lit
  in the selection colour in the 2D view.
- **Select them** selects those vectors in the drawing, to see exactly which they are.
- When nothing passes the line turns orange: the toolpath would cut nothing. Turn some
  filters off, or loosen them.
- With **Only circles**, **Circles the bit's size** picks the holes this toolpath's bit fits:
  circles within the **Tolerance** of its diameter. Pick another bit and it picks the circles
  of that size instead.
- **Cut depth from the vectors' Z** cuts as deep as the height a DXF gave the vectors that
  pass (see [Import Vectors](help:import_vectors)), with the **Offset** added: more to cut
  deeper, below 0 to leave some. The form's **Cut Depth** shows the depth it gives and
  follows the vectors when they change. A line under it says the depth and the vectors' Z,
  such as **Cuts 4.5 mm deep (the vectors' Z: -4 mm)**. If their Z differ, it cuts to the one
  furthest from 0, so put each depth on its own layer and pick that layer. When none of them
  has a Z the line turns orange and the Cut Depth you typed stands.
