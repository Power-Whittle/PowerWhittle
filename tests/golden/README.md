# Golden G-code

Jobs kept with the G-code they make. Every build recalculates each job's toolpaths with today's
code and compares the G-code, move by move, with the file here (`crates/app/src/golden_gcode.rs`,
in the Toolpath generation suite). Numbers within 0.002 of each other count as the same;
comments are not compared. A second check makes sure every toolpath makes moves and stays inside
its stock.

There are two kinds of part:

- **Cut parts**: parts cut on a real machine that came out right, kept with the G-code that cut
  them and a photo. Their `expected.nc` is known to be right.
- **Standard parts** (`standard-*`): plain jobs that use each kind of toolpath once, built in code
  by `crates/app/src/golden_gcode/standard.rs`. They were never cut and are not for the machine.
  Their `expected.nc` is what the code made when they were added, read through by eye. They catch
  changes, not mistakes that were already there.

A failure means a change moved the bit. Either the change is a mistake, or it is meant: then
check the new G-code (for a cut part, cut it and check the part) and write the files again
(below).

## A part's folder

`tests/golden/<part>/`, named for the part in lower case with hyphens:

- the job, `<part>.pwjob`
- `post.txt`: the built-in post, by file name (such as `grbl_arcs_mm.pp`)
- `expected.nc`: the G-code the job makes
- `notes.md`: what the part is, and for a cut part the machine, material, bits and date

A cut part also keeps `cut.nc`, the G-code that was run on the machine, and a photo or two of the
finished part (`.jpg`), small enough to keep in the repository.

## Adding a cut part

1. Make the folder with the job, `post.txt`, `cut.nc`, `notes.md` and the photos.
2. Write `expected.nc`: `GOLDEN_GCODE_UPDATE=1 cargo nextest run -p powerwhittle golden_gcode`.
3. Compare `expected.nc` with `cut.nc`. Where they differ, the code changed since the cut: make
   sure each difference is one you meant, or cut the new file first.

## Changing a standard part

Edit `standard.rs`, build the jobs again with
`cargo nextest run -p powerwhittle --run-ignored only -E 'test(make_the_standard_parts)'`, then
write `expected.nc` as in step 2 and read the difference through before committing.

## After a change that is meant to move the bit

For each part that failed, check the new G-code (cut a cut part again and check it), then run
step 2 and commit the new `expected.nc` files, with a photo of the new cut for a cut part.

## The checks before cutting

`standard-warnings.txt` is what the checks before cutting find on a job that is wrong on
purpose (`crates/app/src/golden_gcode/warnings.rs`), on a small test machine: one mistake each,
such as a part cut free with no tabs, a cut past the end of the flutes, a toolpath under a
clamp, feeds faster than the machine and a cut into the spoilboard. Each line names the check,
how serious it is and the toolpath. A change that stops a check firing, or makes one fire that
should not, fails until the file is written again with `GOLDEN_GCODE_UPDATE=1`.

Each standard part's `preview.png` is its stock once every toolpath has cut it, drawn with
`cargo nextest run -p powerwhittle --run-ignored only -E 'test(draw_the_standard_parts)'`.
