---
reviewed: 2026-12-17
see-also: view_3d, preview_detail, toolpaths
---

Final Rendering makes a lifelike picture of the finished piece: soft shadows, real wood grain
(end grain on the cut walls), and light that bounces into the cuts. Use it to show a customer
what they will get, or to post a project before it is cut. It draws what the
[3D view](help:view_3d) shows, from the same angle.

![A cherry sign with "Whittle" V-carved into it, drawn by Final Rendering: wood grain on the top, the carved letters lit from the front left, soft shadows in the cuts](pictures/final-rendering.png)

## Steps

1. Open the 3D view (**F3**) and turn it to the angle you want in the picture.
2. Press **Final Rendering** on the 3D view's button bar, or right-click the view and pick
   **Final Rendering…** (it is in the **View** menu too). Its window opens, looking at the job
   as the 3D view does.
3. Pick what to show: **As carved** (what your toolpaths will cut) or **As designed** (the
   model as you drew it). As carved uses the [toolpath preview](help:toolpaths): when the
   preview is out of date, or there is none yet, it is run first, and the foot of the window
   says so while it runs.
4. Wait while the picture **warms up**. A path-traced picture starts grainy and gets cleaner
   with every pass; nothing is shown until it is clean enough, and the bar shows how far it
   has got. Most pictures take a few seconds.
5. Open **More settings** to change the material, its finish, the light, the background or
   the picture's size. The picture is made again as you change them.
6. Press **Save PNG…** and pick where to save it. The picture is made again at the size you
   picked under **Picture size**, then saved. Closing the window before it is done asks
   first: **Keep making it** carries on, **Stop and close** throws the picture away.

To turn the job in the window, **drag** the picture; **roll the wheel** over it to zoom.

## Settings

- **Show**: **As carved** draws the toolpath preview; **As designed** draws the model. A job
  with no toolpaths ticked in the Toolpaths list is always drawn as designed, and the foot of
  the window says so.
- **Quality**: how clean the picture must be before it shows. **Draft** is quick, with a
  little grain left, for trying out the light. **Clean** (the default) is smooth enough to
  share. **Best** is for printing big, and can take a minute or more.
- **Stop** (while a picture is being made) stops it and keeps the best picture so far. The
  window marks it *not finished*; press **Save PNG…** again for a clean one.
- **Material**: the job's own (the one picked in Job Setup), a wood, MDF, foam, plastic or
  metal. A job with a colour of its own is drawn plain in that colour.
- **Finish** (wood only): **Raw** is bare wood, pale and dry. **Oil** deepens the colour with
  a soft sheen. **Satin** (the default) is a varnish with a gentle shine.
- **Light**: **Workshop** is one lamp to the side with clear shadows. **Soft daylight** is
  a big high window, gentle and even. **Raking light** skims low across the surface: long
  shadows that show the finest detail.
- **Light direction**: drag the dot on the dial. Round the dial is round the job (its front
  edge is at the bottom), and nearer the edge is lower in the sky, with longer shadows. The
  picture is drawn quickly while you drag, then cleaned up when you let go. **Reset** puts
  the light back where the light setting has it.
- **Background**: a **Gradient** of two colours, one **Plain** colour, or **Transparent**:
  the PNG is see-through round the piece, to lay over a photo or a web page. The window shows
  a grey chequer where it is see-through.
- **Picture size**: 1920 × 1080 (a screen or a video), 3840 × 2160 (a big screen or
  print), 1080 × 1080 (listings and posts), or **Custom**, from 16 to 8192 pixels each way.

## When it can't draw

A red line at the foot of the window says what is in the way and what to do:

- **No graphics card it can use**: Final Rendering runs on the graphics card the 3D view
  draws with. Updating the graphics driver may help.
- **A rotary job wrapped round its axis**: untick **View ▸ Auto-Wrapping View** to draw it
  flat.
- **Too detailed for this graphics card**: lower the detail on the Toolpaths page's
  [Preview tab](help:preview_detail), then press **Try again**.
- **The graphics card stopped answering**: close other programs that use it, then press
  **Try again**.

A double-sided job is drawn with both sides cut, once both have been previewed.
