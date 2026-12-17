---
reviewed: 2026-12-16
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
   picked under **Picture size**, then saved.

To turn the job in the window, **drag** the picture; **roll the wheel** over it to zoom.

## Turntable: the piece turning

A turntable is a short animation of the piece turning, made from the same pictures. Save it
as a looping **GIF** to share in a message or on a forum, or as numbered **PNG frames** to
put in a video editor.

![The "Whittle" sign turning slowly once round, lit from one side so the shadows move across the carved letters](pictures/final-rendering-turntable.gif)

1. Turn the picture in the window to the view you want the turntable to start from.
2. Open **Turntable**, just below More settings.
3. Pick **Full turn** (once all the way round) or **Swing** (back and forth either side of
   the view, good for a sign whose back is plain), and how many seconds it lasts.
4. Tick **GIF**, **PNG frames**, or both. The line under them says how many frames that
   makes and their size (the **Picture size** above).
5. Press **Save GIF…** (or **Save PNG frames…**, or **Save GIF and frames…**) and pick where
   to save. With both ticked, the frames go in a folder named after the GIF, beside it.
6. Wait while each frame is made. The bar says **Frame 12 of 90** and about how long is
   left. You can keep using the window; its own picture waits until the turntable is done.

**Cancel** stops after the frame being made. The frames finished so far are kept, and the
GIF is made from them. Closing the window while a turntable or a picture is being made asks
first: **Keep making it** carries on, **Stop and close** stops it.

Every frame is made to the same **Quality**, so the grain doesn't flicker from frame to
frame. The light stays where it is beside the camera while the piece turns, as a lamp in a
room does, so the shadows move over the carving.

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
  The turntable's frames are this size too: pick a smaller **Custom** size for a GIF, as a
  big one makes a big file.

### Turntable settings

- **Turn**: **Full turn** goes once round and loops with no jump. **Swing** rocks either
  side of the view, slowing at each end.
- **Length**: how long one turn takes to play, from 1 to 60 seconds (6 to start). Longer is
  slower and smoother, and takes longer to make.
- **GIF**: a looping animation that plays almost anywhere. A GIF has at most 256 colours:
  they are picked once from frames across the whole turn, so the colours don't jump between
  frames. A **Transparent** background stays see-through.
- **PNG frames**: each frame as `name_0001.png`, `name_0002.png` and on, full colour, in the
  folder you pick. Video editors can load them as an image sequence.
- **Frames per second** (under **Turntable settings**): 15 for a GIF and 24 when PNG frames
  are ticked, the rate video editors expect. More is smoother; fewer is quicker to make and a
  smaller file. **Usual** puts it back.
- **Swing width** (under **Turntable settings**): how far a swing goes from one end to the
  other, 60° to start: half of it each side of the view.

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
