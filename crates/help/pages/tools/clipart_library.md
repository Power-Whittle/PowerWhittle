---
reviewed: 2026-12-04
see-also: import_component_3d_model, export_as_3d_clipart, component_properties, settings
---

## Steps

1. The clipart library holds ready-made drawings, pictures and 3D models in your folders.

   ![Step 1](pictures/clipart_library/step-1.png)

2. On the Design page, press **Clipart Library** (under Import).

   ![Step 2](pictures/clipart_library/step-2.png)

3. The Library opens: drag a piece onto the job.

   ![Step 3](pictures/clipart_library/step-3.png)

## Finding files

Type in the search box above the tiles to find files by name, by the names of the folders they
are in, or by tag. Press **Ctrl+F** with the pointer over the Library to jump to the box. Every
word you type must match, so `eagle carved` finds only files matching both. Put words in quotes
to match them whole: `"bull"` finds a bull, not a bulldog.

The Library suggests tags from each file's name and folders: `0330. Bull.stl` in an `Animals`
folder suggests **bull** and **animals**. Suggested tags are searched straight away and show
fainter than your own when you rest the pointer on a tile. To make them your own, right-click
and choose **Keep Suggested Tag**, or **Keep All Suggestions**. To keep them all without
asking, turn on **Edit ▸ Options ▸ Library ▸ Accept suggested tags automatically**; to have
none, turn off **Suggest tags from names and folders**.

Tick **Wide**, **Tall** or **Square** under the search box to see only files of that shape (as
their previews show them), and **Fits my material** to see only models that, scaled to fill the
open job's material across, are no deeper than it is thick. Pictures and drawings always fit.
Files not measured yet show until their previews are made in the background. The ticks are
remembered on this computer.

## Tags follow your files

Right-click a piece and choose **Add Tag** to give it a word to find it by, then type that
word in the search box above the pieces. The Library knows each file by what is in it, not
only by its name, so a tagged file keeps its tags when you rename it, move it to another
library folder, or your network share comes back under a different drive or mount. A file
saved again with changes keeps its tags too.

Two copies of the same file share their tags. Deleting one copy keeps the other's.

The Library reads a few small pieces of each file the first time it sees it, in the
background, so a large folder on a network share may take a minute before tags given by
name show on moved files.

## Sharing tags between computers

By default each computer keeps its own Library index in PowerWhittle's settings folder, and
nothing is written beside your files. To share tags between computers that use the same
network folder, set **Edit ▸ Options ▸ Library ▸ Keep the Library index** to **In each
library folder**. Each computer then writes its own file into a hidden
`.powerwhittle-library` folder in each library folder, and reads the others'. When two
computers change the same file's tags, the later change wins. A folder PowerWhittle can't
write to keeps its part in the settings folder instead.

Kept that way, the previews are shared too: a preview one computer has drawn is never drawn
again by another.


## Missing and damaged files

When a file the Library knew is gone from a library folder, its tile stays where it was,
greyed and marked **Missing**, with its tags kept. If the file turns up in any library folder,
even renamed, the Library finds it by what is in it and the tile comes back by itself.
Right-click a missing tile for:

- **Find It Again…** to pick a folder to look through. The file is found by what is in it,
  whatever it is called now. Found outside the library, its folder is added to the library.
- **Locate Last Folder** to open the folder it was last seen in.
- **Forget** to let it go, tags and all. Nothing on disk changes.

A network share that can't be reached shows as one message saying so, not as a tile for
every file on it.

The Library also checks each file quickly as it first sees it. A file that is empty, cut
short while downloading or copying, has no triangles, or is a picture that won't open gets a
red **!** in its corner; rest the pointer on it to see what is wrong and how to fix it. To read
a file all the way through, right-click it and choose **Check This File** (pick several to
check them all). That also finds models with broken points, and says how many open edges a
model has: a relief with no back has many, and is fine.

Pick **Missing** or **Damaged** in the Show list above the tiles to see only those.

## Favourites

Rest the pointer on a tile and click the **☆** in its top corner to make it a favourite; the
star stays lit on favourites. To star many at once, pick them, right-click, and choose **Add
to Favourites**. Pick **Favourites** in the Show list to see only those. Favourites follow
your files like tags do, and are shared between computers the same way.

## Duplicates

Pick **Duplicates** in the Show list to see files with exactly the same contents side by side,
whatever they are called and wherever they are in the library. Files that look alike are read
all the way through first to be sure, which can take a moment on a network share. To see one
file's copies, right-click it and choose **Show Its Copies**. Nothing is ever deleted for being
a copy; use **Delete from Disk** on the ones you don't want.

## Variants

Files named alike but for an ending such as `_1`, `_2` or `_original` (for example
`Welcome_1.stl` to `Welcome_4.stl`) are variants of one design, and show as one tile with
**+4** in its corner. Click the count to show them all, and click it again to fold them back.
To show every variant as its own tile, turn off **Edit ▸ Options ▸ Library ▸ Group variants**.

## Previews

Each model's preview is drawn once and kept by what is in the file, so renaming or moving it,
or your network share coming back under a different drive or mount, keeps its preview. The
first time a large folder is shown, previews are drawn in the background, the tiles on screen
first.

A relief is shown square on to its flat back, from the side its carving is on, even when the
file was saved standing up, upside down or tilted. Other models are shown from whichever side
shows the most of them. If a preview still shows a model the wrong way, right-click it and
choose **Turn Preview**: **Turn Right**, **Turn Left**, or **Show the Other Side**. The Library
remembers it for that file; **Put Back as It Was** undoes it.

Rest the pointer on a tile for a moment to see it larger. The larger picture waits until the
pointer stops, so moving across the tiles doesn't keep the computer busy drawing each one.

## Open Large

To look through a big library, click **Open Large** beside **Folders**. The Library opens in a
large window of its own, with the folders down the left and room for many more tiles; search,
the Show list, the ticks and the right-click menu all work the same there. Drag the window's
edges to size it. Click **Put Back**, or close the window, to bring the Library back to the
panel.
