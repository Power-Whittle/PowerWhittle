---
reviewed: 2026-12-15
see-also: import_component_3d_model, export_as_3d_clipart, component_properties, settings, addons
---

## Steps

1. The clipart library holds ready-made drawings, pictures and 3D models in your folders.

   ![Step 1](pictures/clipart_library/step-1.png)

2. Press **Clipart Library** on the toolbar, at the end of **File Operations** (it is under
   **Import** too).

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
The first time a tick needs them, files are measured in the background and **measuring N
files…** shows beside the ticks; until a file is measured it is shown whatever the ticks say.
The tiles on screen are still drawn first, so the Library stays quick even on a large
library of big models. Each file is measured once and the size is kept. The ticks are
remembered on this computer.

## Tags follow your files

Right-click a piece and choose **Add Tag** to give it a word to find it by, then type that
word in the search box above the pieces. The Library knows each file by what is in it, not
only by its name, so a tagged file keeps its tags when you rename it, move it to another
library folder, or your network share comes back under a different drive or mount. A file
saved again with changes keeps its tags too.

Two copies of the same file share their tags. Deleting one copy keeps the other's.

The **Tags** row above the pieces shows the tags of the pieces you have picked. A tag every
picked piece has is shown plainly. A tag only some have is shown faintly with how many, such
as `eagle 2/5`; click it to give it to all of them. Click **×** beside a tag to take it off
every picked piece, and **+** to add a new tag to all of them. The row stays one line high,
so picking a piece never moves the pieces under the pointer.

The Library reads a few small pieces of each file the first time it sees it, in the
background, so a large folder on a network share may take a minute before tags given by
name show on moved files.

## The sidecar folder

Everything the Library knows about your files (tags, favourites, previews, and when you last
used each one) is kept in a hidden `.powerwhittle-library` folder inside each library folder,
not in PowerWhittle's settings. So it comes back by itself after a reinstall, and after you
move the whole library folder somewhere else and add it again. Your own files are never
written to.

Previews in it are named by what is in each file and sorted into small folders by the first
two letters of that name, so even a library of tens of thousands of files opens quickly. A
preview one computer has drawn is never drawn again, by it or by another computer sharing the
folder. Previews drawn before this was always on move in by themselves the first time they are
shown.

Computers that share a network folder share its sidecar. Each writes its own file there and
reads the others'. When two computers change the same file's tags, the later change wins. A
folder PowerWhittle can't write to keeps its part in the settings folder instead.


## Set archives (zip files)

A set of models that belong together, such as a whole alphabet, can stay in one `.zip` file
(a model pack). Import it, or put it in any library folder, and the Library shows it as a folder of its own in the
folder tree, with one tile for each model in it. Nothing is unzipped into your folders, and
the zip itself is never changed.

1. Press **Import Model Pack…** under the folders (or **File ▸ Import ▸ Import Model Pack**,
   or right-click a folder in the tree and choose **Import Model Pack Here…**), and pick the
   zip. Dropping a zip anywhere on PowerWhittle does the same.
2. PowerWhittle checks the zip first and shows the pack's name and how many models it holds.
   Under **Copy to**, pick the library folder it goes in (the one you used last is offered),
   or press **Another Folder…** to pick any folder (it is added to your library). Press
   **Import**. The zip is copied in the background with a progress bar, so a big pack on a
   network share doesn't hold you up; **Cancel** stops it and leaves nothing behind. The
   zip you picked stays where it was. If the folder already has a file of that name, the
   copy is named `Name (2).zip`. When it is done, the Library opens the pack's folder.

   If the same pack (the same contents, whatever its name) is already in your library, the
   window says where and offers **Show It** instead of a second copy.

   You can also copy the zip into a library folder yourself: it shows the same way.
3. Find it in the folder tree, under the folder it is in, and click it. Its tiles show in the
   set's order. Rest the pointer on its name to see the file and how many models it holds.
4. Drag a tile onto the job, or double-click it, as with any other file. PowerWhittle takes
   just that one model out into its cache folder and opens it from there. The first time can
   take a moment on a network share; the next time it opens straight away.

Tags, favourites, **My Folders**, search, **Properties**, **Turn Preview** and **Check This
File** work on a set's tiles as on any other. They are kept by what is in the zip and where
each model sits in it, so they stay when you rename or move the zip.

Because the zip is never written to, **Delete from Disk** is greyed out for its tiles: rest
the pointer on it to see why. To change what is in a set, change the zip itself outside
PowerWhittle. **Locate** shows the zip in its folder.

The Library treats a zip as one file. If it goes missing, it shows as one **Missing** tile,
not one for every model in it, and **Forget** lets them all go. **Check This File** on any of
its models reads the whole zip through and checks every file in it. A zip that can't be read
still shows in the tree, marked **(can't be read)**.

### What a set's zip can hold

Any zip of models works. Without anything else in it, each STL, OBJ or 3MF model is a tile,
in name order, labelled by its file name. The same model saved as both STL and 3MF is one
tile, opened as the 3MF when PowerWhittle can import it, otherwise as the STL. Pictures and
other files in the zip are left out.

A zip made for PowerWhittle can also carry a `manifest.json` at its top level that names the
set, tags every model in it, and puts the tiles in order with their own labels:

```json
{
  "format": "powerwhittle-set",
  "version": 1,
  "name": "Biblica Letters",
  "kind": "Alphabet",
  "tags": ["letters", "biblica"],
  "units": "mm",
  "items": [
    { "label": "A", "files": ["A.stl", "A.3mf"], "heightmap": "A-heightmap.png" },
    { "label": "B", "files": ["B.stl", "B.3mf"], "heightmap": "B-heightmap.png" }
  ]
}
```

The set's tags are searched and shown like your own, but they belong to the zip, so they
can't be taken off. A manifest of another format or a newer version is passed over, and the
zip shows its models by name instead.

For safety, a file in a zip whose path leads outside it (with `..` or a drive in it), or
that is bigger than 1 GB, is left out.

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

## My Folders

**My Folders**, below your library folders, are folders of your own for sorting files. Your
files stay exactly where they are on disk: putting one in a folder here never moves, copies
or renames it, and one file can be in several folders at once.

- Click **New Folder**, type a name, and press Enter or click **✔** (Esc or **✖** to
  forget it).
- To put a folder inside another, right-click the outer one and choose **New Folder Inside**,
  or type a `/` in the name: `Gifts/Christmas` is **Christmas** inside **Gifts**. Click the
  arrow beside a folder to show or hide the folders inside it. Looking in a folder shows the
  files in the folders inside it too, and renaming or deleting it takes them along.
- Drag tiles onto a folder to put them in. Dragging one of several picked tiles puts all the
  picked ones in. You can also right-click a tile and choose **Put in My Folder**.
- Click a folder to see what is in it. Looking in a folder, right-click a tile and choose
  **Take Out of** to take it out again.
- Right-click a folder to **Rename** it, or **Delete Folder**. Deleting a folder leaves its
  files where they are.

Like tags, My Folders are kept in the library folder's sidecar by what is in each file. So a
file renamed on disk stays in its folders, and computers sharing the library share them.

## The tag tree

**Tags**, below My Folders, sorts every tag your files have, your own and suggested ones,
into families, with how many files are in each. An **eagle** is in **Animals ▸ Birds** and
also in **Patriotic and Military**, so a file can be in several places at once, and
**eagles** counts with **eagle**. Click a family or a tag to see only its files, wherever you
are looking in the folders; click it again, **All Tags**, or the **✖** beside **Tags** to see
every file again.

A tag no family knows yet is under **Unsorted**. Right-click any tag and choose **Also Put
Under** to put it in another family too, or type a new one (`Gifts/Kids`) and press Enter;
**Take Out of** takes it out of the family it is shown in. Files keep their tags either way.
Where you put tags is kept in the library's sidecar folder with the tags, so it goes with the
library, and computers sharing the library share it (the later change wins).
A tag typed with a `/` in it, such as `gifts/kids`, is its own place as typed.

## Recently used

A file you brought into a job in the last 90 days shows a small clock beside its star. Rest
the pointer on the clock to see how many days ago. Change the 90 days in **Edit ▸ Options ▸
Advanced ▸ Library: clock on files used within**. Like tags, the Library knows when a file
was used by what is in it, so renaming the file keeps its clock.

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

A DXF drawing shows its lines, dark on a white card. Each model's preview is drawn once and kept by what is in the file, so renaming or moving it,
or your network share coming back under a different drive or mount, keeps its preview. The
first time a large folder is shown, previews are drawn in the background, the tiles on screen
first.

A relief is shown square on to its flat back, from the side its carving is on, even when the
file was saved standing up, upside down or tilted. Other models are shown from whichever side
shows the most of them. If a preview still shows a model the wrong way, right-click it and
choose **Turn Preview**: **Turn Right**, **Turn Left**, or **Show the Other Side**. The Library
remembers it for that file; **Put Back as It Was** undoes it.

Rest the pointer on a tile for a moment to see it larger. The larger picture is drawn and
kept along with the tile's own, the one time the model is read, so it shows straight away;
**ADV-Lib and Tag** looks at that same picture rather than drawing its own. A model whose
tile was drawn before this draws its larger picture the first time you rest on it, then keeps
it.

The Library reads at most four files at a time, at low priority, so the rest of your computer
stays quick. A tile spins while its picture is being drawn; tiles waiting their turn show what
kind of file they are (**3D**) until it comes. Every tile on screen keeps its picture, however
low **Edit ▸ Options ▸ Advanced ▸ Library: previews kept on the graphics card** is set.

Hold **Ctrl** and turn the mouse wheel over the tiles to make them larger or smaller (pinch on
a touchpad does the same). Larger tiles get sharper pictures a moment later, so a big tile
is never a blurred small one stretched. The Library keeps the size for next time. The wheel on its own
still scrolls. Only the tiles scroll: the folders, search box, ticks and **Tags** row stay at the top.

## The Library window

The Library opens in a large window of its own, with the folders, My Folders and tags down the
left and the tiles filling the rest. Drag its edges to size it and its title to move it; close
it when you are done. Drag a tile out of it onto any part of the job you can see, or
double-click the tile to add it to the job.

## Tags from pictures (ADV-Lib and Tag)

Install the **ADV-Lib and Tag** add-on (**Gadgets ▸ Add-ons**, see [Add-ons](help:addons)) and
the Library also looks at each file's picture and suggests tags for what it shows: **eagle**,
**snowman**, **Celtic knot**, **lettering**. It runs on your own computer, works offline and
sends nothing anywhere. Tags name what a piece shows, never what it is made of.

- **Auto Tag.** Every file in the Library is looked at once, in the background, whether the
  Library is open or not, using half your computer's cores so it stays responsive. While it
  works the status bar says how far it has got, for example **Tagging pictures: 539 of 898**.
  A picture it can't read is skipped, not tried again, until the file changes or you choose
  **Retag**.
  What is done is kept: closing PowerWhittle midway loses nothing, and it carries on next time.
  Drawings (SVG, DXF) have no picture to look at and are left out. Its suggestions join the
  ones from its name, fainter than your own tags
  until you keep them (right-click ▸ **Keep Suggested Tag**). With **Accept suggested tags
  automatically** on, they are kept as they come.
- **Retag.** Right-click a tile (or several picked) and choose **Retag** to look at the
  picture again, for example after **Turn Preview**. Tags you gave are kept.
- **Search by meaning.** Files whose pictures look like what you typed show after those whose
  names or tags match, marked **looks like**. Search `snowman` and snowmen nobody tagged turn
  up too.

What the add-on sees in a picture is kept by the file's contents, like its other tags, so it
looks at each file only once even if you rename or move it. With the index kept in the library
folders, computers sharing them share what it saw. To stop it looking at pictures, turn off
**Edit ▸ Options ▸ Library ▸ Suggest tags from pictures**.

Without the add-on the Library works just the same: these three simply aren't there.
