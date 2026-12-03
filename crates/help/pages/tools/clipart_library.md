---
reviewed: 2026-12-03
see-also: import_component_3d_model, export_as_3d_clipart, component_properties, settings
---

## Steps

1. The clipart library holds ready-made drawings, pictures and 3D models in your folders.

   ![Step 1](pictures/clipart_library/step-1.png)

2. On the Design page, press **Clipart Library** (under Import).

   ![Step 2](pictures/clipart_library/step-2.png)

3. The Library opens: drag a piece onto the job.

   ![Step 3](pictures/clipart_library/step-3.png)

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

