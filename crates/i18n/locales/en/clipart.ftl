# src/clipart.rs
clipart-add-folder = Add Folder…
clipart-add = Add
clipart-cancel = Cancel
clipart-clear = Clear
clipart-click-a-folder-in-the = Click a folder in the list first.
clipart-click-one-of-your-folders = Click one of your folders in the list first.
clipart-deletes-the-file-for-good = Deletes the file for good. You're asked first.
clipart-each-model-on-a-new = Each model on a new level named after it.
clipart-folders = Folders
clipart-its-size-date-tags-and = Its size, date, tags and where it is.
clipart-locate = Locate
clipart-new-level = New Level
clipart-no-folders-yet-add-a = No folders yet. Add a folder of your models and pictures to see them here.
clipart-nothing-here-matches-clear-the = Nothing here matches. Clear the search or choose Everything.
clipart-nothing-here-yet-3d-models = Nothing here yet. 3D models (STL, OBJ, .ccclip), pictures and drawings (SVG, DXF) show up here.
clipart-open-folder = Open Folder
clipart-properties = Properties
clipart-reading-your-folders = Reading your folders…
clipart-remove-folder = Remove Folder
clipart-remove-tag = Remove Tag
clipart-show-one-kind-of-file = Show one kind of file. Depth maps are greyscale pictures, or pictures you've tagged "depth map".
clipart-shows-the-file-in-its = Shows the file in its folder.
clipart-shows-the-folder-in-your = Shows the folder in your file manager.
clipart-shows-what-s-in-every = Shows what's in every folder at once.
clipart-takes-the-folder-out-of = Takes the folder out of the Library; its files stay on disk.
clipart-e-g-animals-depth-map = e.g. animals, depth map
# Where the files shown are.
clipart-place-everywhere = all your folders
clipart-place-folder = { $folder } and the folders in it
# $place is one of the clipart-place lines.
clipart-files-in = { $count ->
    [one] { $count } file in { $place }
   *[other] { $count } files in { $place }
}
clipart-some-files-in = { $count ->
    [one] { $shown } of { $count } file in { $place }
   *[other] { $shown } of { $count } files in { $place }
}
clipart-connecting = Connecting to { $place }…
clipart-no-preview = No preview: { $trouble }
clipart-tag-files = { $count ->
    [one] Tag:
   *[other] Tag for { $count }:
}
clipart-tags = Tags: { $tags }
clipart-too-many-files = There are more than { $most } files in your folders, so only the first { $most } are shown. Add smaller folders to see the rest.
# Clipart files the Library cannot show; Vectric clipart is a kind of file.
clipart-locked-files = { $count ->
    [one] { $count } Vectric clipart file here can't be shown: .3dclip and .v3m files only open in the program that made them. Export them from it as STL to use them here.
   *[other] { $count } Vectric clipart files here can't be shown: .3dclip and .v3m files only open in the program that made them. Export them from it as STL to use them here.
}
clipart-picked = { $count } picked

# The Show list: which kinds of file the Library shows.
clipart-show-everything = Everything
clipart-show-models = 3D models
clipart-show-drawings = 2D drawings
clipart-show-pictures = Pictures
clipart-show-depth-maps = Depth maps
clipart-could-not-delete = Couldn't delete { $name }: { $error }
clipart-could-not-read = Couldn't read { $name }: { $error }
clipart-nothing-to-show = { $name } has nothing in it to show
clipart-could-not-save-tags = Couldn't save the Library's tags: { $error }
clipart-all-folders = All folders ({ $count })
# Beside a Library folder that isn't there right now.
clipart-folder-connecting = connecting…
clipart-folder-cant-reach = can't reach
clipart-folder-not-found = not found
clipart-cant-reach-on-network = Can't reach { $place } on the network right now. Check that the computer or NAS it's on is turned on and that you're on the same network. If your file manager asks for a password for it, open it there once. It shows up here again by itself as soon as it can be reached.
clipart-folder-is-not-there = { $place } isn't there. If it's on a drive that isn't plugged in, plug it in; if it was moved, use Remove Folder and add it again from where it is now.
clipart-tile-hint = { $name }: double-click to add it to the project, or drag it onto a view. Click to pick it (Ctrl or Shift for more), right-click for more.
# The right-click menu on Library files; with more than one picked, how many.
clipart-menu-count = { $what } ({ $count })
clipart-menu-add-to-project = Add to Project
clipart-menu-add-to-level = Add to Level
clipart-menu-add-tag = Add Tag…
clipart-menu-delete-from-disk = Delete from Disk…
clipart-show-missing = Missing
clipart-show-damaged = Damaged
clipart-missing = Missing
clipart-missing-hint = Not found where it was last seen, in { $place }. Right-click: Find It Again, Locate Last Folder or Forget. Its tags are kept.
clipart-find-it-again = Find It Again…
clipart-find-it-again-hint = Pick a folder to look through: the file is found by what is in it, even renamed. Found outside the library, its folder is added to the library.
clipart-locate-last-folder = Locate Last Folder
clipart-locate-last-folder-hint = Shows the folder it was last seen in.
clipart-forget = Forget
clipart-forget-hint = Lets the missing file go, and its tags with it. Nothing on disk changes.
clipart-not-found-in = { $name } isn't in { $folder } or the folders in it.
clipart-found-at = Found it: { $place }
clipart-menu-check = Check This File
clipart-check-hint = Reads the whole file to see whether it is damaged: points that aren't numbers, a file cut short. Large models take a few seconds each.
clipart-checking = Checking…
clipart-checked-fine = { $name } is fine: { $triangles } triangles, { $open } open edges (a relief with no back has many; that is fine).
clipart-checked-damaged = { $name } is damaged: { $trouble }
clipart-checked-many = Checked { $count } files: { $damaged } damaged. A red mark shows on each damaged one.
clipart-damage-empty = Empty: the file holds nothing. Download or copy it again.
clipart-damage-cut-short = Cut short: the file stops part way. Download or copy it again.
clipart-damage-no-triangles = No triangles: the model has nothing in it. Export it again from where it was made.
clipart-damage-no-end = Cut short: the text file stops before its end. Download or copy it again.
clipart-damage-unreadable = Can't be read: check the file's permissions, or whether the drive is failing.
clipart-damage-bad-picture = The picture won't open: download or copy it again.
clipart-damage-bad-numbers = Broken points: some points aren't numbers. Export it again from where it was made.

## Favourites, duplicates and variants

clipart-show-favourites = Favourites
clipart-show-duplicates = Duplicates
clipart-menu-favourite = Add to Favourites
clipart-menu-unfavourite = Remove from Favourites
clipart-favourite-add-hint = Add to Favourites: show it with Show ▸ Favourites.
clipart-favourite-remove-hint = A favourite: click to take it out of Favourites.
clipart-tag-strip-tags = Tags:
clipart-tag-strip-none = none yet
clipart-tag-strip-pick = pick files to see and change their tags
clipart-tag-strip-some-hint = { $count ->
    [one] Only one of the files picked has this tag: click to give it to all of them.
   *[other] Only { $count } of the files picked have this tag: click to give it to all of them.
}
clipart-tag-strip-remove-hint = Takes "{ $tag }" off every file picked.
clipart-tag-strip-add-hint = Adds a new tag to every file picked.
clipart-used-recently-hint = { $days ->
    [0] Used in a job today.
    [one] Used in a job yesterday.
   *[other] Used in a job { $days } days ago.
}
clipart-show-its-copies = Show Its Copies
clipart-show-its-copies-hint = Shows the other files with exactly the same contents, wherever they are in the library. Nothing is deleted.
clipart-copies-of = Copies of { $name }
clipart-all-copies = All Duplicates
clipart-copies-reading = Reading files through to be sure they're copies…
clipart-variants = +{ $count }
clipart-variants-open = −{ $count }
clipart-variants-hint = Variants of one design. Click to show them all, or to fold them back into one tile.

## Turn Preview

clipart-turn-preview = Turn Preview
clipart-turn-preview-hint = When a preview shows a model the wrong way, turn it here. The Library remembers it for that file.
clipart-turn-right = Turn Right
clipart-turn-left = Turn Left
clipart-turn-over = Show the Other Side
clipart-turn-over-hint = Shows the model from behind: for a relief seen from its flat back.
clipart-turn-back = Put Back as It Was

## Search, suggestions, shape and size

clipart-search-names-folders-and-tags = Search names, folders and tags
clipart-search-hint = Every word must match the file's name, its folders' names or its tags. Put words in quotes to match them whole. Ctrl+F puts the cursor here.
clipart-suggested-tags = Suggested: { $tags }
clipart-keep-suggested-tag = Keep Suggested Tag
clipart-keep-suggested-tag-hint = Tags suggested from the file's and folders' names. Keep one to make it your own.
clipart-keep-all-suggestions = Keep All Suggestions
clipart-wide = Wide
clipart-wide-hint = Only files at least a quarter wider than they are high.
clipart-tall = Tall
clipart-tall-hint = Only files at least a quarter higher than they are wide.
clipart-square = Square
clipart-square-hint = Only files close to square.
clipart-fits = Fits my material
clipart-fits-hint = Only models that, scaled to fill the job's material across, are no deeper than the material is thick. Pictures and drawings always fit.
clipart-fits-no-job = Needs a job open, to know the material's size.
clipart-first-tip = Tip: type in the search box (Ctrl+F) to find files by name, folder or tag; click a tile's ☆ to make it a favourite; right-click for Add Tag.
clipart-got-it = Got It

## Open Large

clipart-library = Library

## ADV-Lib and Tag add-on: Auto Tag, Retag, search by meaning

clipart-looks-like = looks like
clipart-retag = Retag
clipart-retag-hint = Looks at the picture again and suggests tags for what it shows. Tags you gave are kept.
clipart-adv-lib-tag-stopped = ADV-Lib and Tag stopped, so pictures aren't being tagged for now: { $error } Remove it in Gadgets ▸ Add-ons and install it again if this keeps happening.
clipart-adv-lib-tag-ended = the add-on's program ended without saying why.
clipart-preview-not-kept = The preview of { $name } could not be kept, so it can't be looked at for tags.
clipart-my-folders = My Folders
clipart-my-folders-hint = Folders of your own, to sort files into. The files stay where they are on disk: putting one in a folder here never moves, copies or renames it, and one file can be in several.
clipart-my-folders-none = None yet: click New Folder, then drop tiles on it.
clipart-tag-tree = Tags
clipart-tag-tree-hint = Every tag your files have, given or suggested, in its family: an eagle is in Animals ▸ Birds and in Patriotic and Military, so a file can be in several places. Click a place or tag to see only its files; right-click a tag to put it somewhere else too.
clipart-tag-tree-none = No tags yet: right-click a file and choose Add Tag.
clipart-all-tags = All Tags
clipart-tag-tree-clear = See every file again, whatever its tags
clipart-tag-put-under = Also Put Under
clipart-tag-new-place-hint = New place, then Enter
clipart-tag-take-out = Take Out of { $place }
clipart-tag-take-out-hint = Files with this tag are no longer shown here. They keep the tag, and the files stay where they are.
clipart-new-folder = New Folder
clipart-new-folder-hint = Folder name, then Enter
clipart-name-ok = Use this name (Enter)
clipart-name-cancel = Forget it (Esc)
clipart-my-folder-hint = Click to see what is in it. Drop tiles on it to put them in.
clipart-rename-folder = Rename
clipart-new-folder-inside = New Folder Inside
clipart-delete-my-folder = Delete Folder
clipart-delete-my-folder-hint = Deletes this folder of My Folders, and the folders inside it. The files in them stay where they are on disk.
clipart-put-in-my-folder = Put in My Folder
clipart-take-out-of-my-folder = Take Out of { $folder }
clipart-take-out-of-my-folder-hint = Takes it out of this folder of My Folders only. The file stays where it is on disk.
clipart-measuring = { $count ->
    [one] measuring 1 file…
   *[other] measuring { $count } files…
}
clipart-measuring-hint = Each file is measured once, the first time a shape tick needs it, and the size is kept. Until a file is measured it is shown whatever the ticks say.
clipart-archive-could-not-open = Couldn't take { $name } out of { $archive }: { $error }. Check the archive opens on your computer, or copy it to a local folder and try again.
clipart-archive-no-cache = Couldn't open { $name }: there is no cache folder to take it out of its set archive into. Unzip the archive into a library folder instead.
clipart-archive-in-set = In the set archive { $archive }. Files in a set can't be deleted, renamed or moved one by one: change the archive itself (outside PowerWhittle) to do that.
clipart-archive-set-hint = A set archive ({ $file }): { $count ->
    [one] 1 model
   *[other] { $count } models
} in it, opened straight from the archive. Nothing in the archive is ever changed.
clipart-archive-unreadable = { $name } (can't be read)
clipart-pack-import-button = Import Model Pack…
    .tooltip = Copies a zip of models (a model pack) into one of your library folders, where it shows as a folder of its own. The zip is copied, never moved or unzipped.
clipart-pack-import-here = Import Model Pack Here…
    .tooltip = Copies a zip of models into this folder, where it shows as a folder of its own.
clipart-pack-title = Import Model Pack: { $file }
clipart-pack-checking = Checking the pack…
clipart-pack-holds = { $count ->
    [one] 1 model
   *[other] { $count } models
}, { $size }
clipart-pack-with-manifest = Named, ordered and tagged by the pack's own list of models.
clipart-pack-without-manifest = No list of models in it: they are shown by their file names.
clipart-pack-already = This pack is already in your library, at { $place }.
clipart-pack-show-it = Show It
clipart-pack-copy-to = Copy to:
clipart-pack-no-folder = (no folder yet)
clipart-pack-another-folder = Another Folder…
    .tooltip = Pick any folder. If it isn't in your library yet, it is added.
clipart-pack-import = Import
    .tooltip = Copies the zip into the folder. The original stays where it is.
clipart-pack-copy-anyway = Copy Anyway
clipart-pack-pick-a-folder = Pick a folder to copy the pack into first: press Another Folder….
clipart-pack-copying = Copying the pack into your library…
clipart-pack-close = Close
clipart-pack-cancelled = The copy was stopped
clipart-pack-stopped = The import stopped unexpectedly. Try again; if it keeps happening, send a bug report from Help.
clipart-pack-could-not-read = { $name } can't be read as a model pack: { $error }. Check it is a .zip file and that it opens on your computer.
clipart-pack-no-models = { $name } has no models in it that PowerWhittle can open (STL, OBJ or 3MF). A model pack is a zip of 3D models.
clipart-pack-could-not-copy = Couldn't copy { $name }: { $error }. Check there is room in the folder and that you can write to it.
