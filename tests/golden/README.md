# Known-good G-code

Parts that were cut on a real machine and came out right, kept with the G-code that cut them.
Every build recalculates each part's toolpaths with today's code and compares the G-code, move by
move, with the file here (`crates/app/src/golden_gcode.rs`, in the Toolpath generation suite).
Numbers within 0.002 of each other count as the same; comments are not compared.

A failure means a change moved the bit somewhere a part that was right no longer goes. Either the
change is a mistake, or it is meant: then cut the new G-code, check the part, and write the files
again (below). Never write them again without a cut that checks them.

## A part's folder

`tests/golden/<part>/`, named for the part in lower case with hyphens:

- the job, `<part>.pwjob`, as it was when it was cut
- `post.txt`: the built-in post it was cut with, by file name (such as `grbl_arcs_mm.pp`)
- `expected.nc`: the G-code today's code makes, checked against `cut.nc`
- `cut.nc`: the G-code that was actually run on the machine, kept as the record
- `notes.md`: machine, material, bits, the date it was cut, and anything to look at on the part
- a photo or two of the finished part (`.jpg`), small enough to keep in the repository

## Adding a part

1. Make the folder with the job, `post.txt`, `cut.nc`, `notes.md` and the photos.
2. Write `expected.nc`: `GOLDEN_GCODE_UPDATE=1 cargo nextest run -p powerwhittle golden_gcode`.
3. Compare `expected.nc` with `cut.nc`. Where they differ, the code changed since the cut: make
   sure each difference is one you meant, or cut the new file first.

## After a change that is meant to move the bit

Cut the new G-code for each part that failed, check the parts, then run step 2 again and commit
the new `expected.nc` files with a photo of the new cut.
