---
reviewed: 2026-12-23
see-also: find_tool, view_2d, settings, getting_started, screen_readers
---

# Keyboard shortcuts

Most tools have a key. **Help ▸ Keyboard Shortcuts** lists the key for every tool and
menu item, so you can work without hunting through the menus.

![Keyboard shortcuts: the key for every tool](pictures/basics/keyboard.svg)

On a Mac, read **⌘** (Command) where this help says **Ctrl**, and **⌥** (Option) for
**Alt**. The menus show each shortcut the Mac way, ⌘S for Save, and the delete key
deletes the selection.

## The keys worth learning first

- **Ctrl+Z** undoes the last change, as many times as you need. **Ctrl+Y** puts it back
  (on a Mac **⇧⌘Z** does too).
- **Esc** closes the open tool's form without making anything.
- **E** edits the selected shape in the tool that made it, with the settings you used.
- **Ctrl+K** [Find Tool](help:find_tool): type part of a tool's name and press Enter.
- **F1** the open tool's help; with no tool open, Help Contents.
- **F2** the 2D view, **F3** the 3D view, **F4** Snapping Options.
- **Ctrl+S** saves; **Ctrl+Alt+S** [Increment and Save](help:saving_jobs).

![Esc closes the open form without making anything](pictures/basics/esc_close.svg)

## More about some keys

- **Esc** closes a small window in front (Find Tool, a library file's Properties) on its
  own, else the open form. On Import 3D Model's form it is Cancel: the model is not
  imported. Pressed while dragging in the 2D or 3D view, it cancels the drag and changes
  nothing (see [Moving around the 2D view](help:view_2d)).
- **Esc** in a window of its own (Options, Save Toolpaths, View G-code…) closes it, as its
  close box does: one with changes not applied asks first. While you type in a text or
  number box (Width in Machine Configuration, say) or a
  list is open, Esc only leaves the box (putting back what was there) or closes the list;
  press Esc again to close the window.
- **F1** in a window of its own opens that window's help page.
- **Esc** in Move, Rotate, Set Size or another Transform Objects tool opened over a form
  you were filling in goes back to that form, as you left it. What you moved stays moved,
  and toolpaths it changes are out of date until recalculated.
- **E** edits the selected shape (or Create Shape component) in the tool that made it.
  Once a Create Shape component has been sculpted, smoothed, embossed or cut back with
  Replace Below or Reset, it is kept as you left it: E no longer remakes it from its
  settings, so your hand work is never thrown away.

  ![Select a shape and press E to change it in the tool that made it](pictures/basics/edit_again.svg)
- **F11** the designing layout, **F12** the machining layout.
- The arrow keys nudge the selection one square of the snap grid. Hold **Shift** for half
  a square, **Ctrl+Shift** for a tenth, or **Ctrl** for the **Fixed nudge distance** set in
  [Snapping Options](help:snapping).
- **Ctrl+Q** starts Quick Engrave, except on a Mac, where **⌘Q** quits: set it another key
  if you use it.
- Using PowerWhittle by keyboard alone, or with a screen reader (Narrator, NVDA, Orca,
  VoiceOver)? See [Screen readers](help:screen_readers).

## Finding a shortcut

**Edit ▸ Options ▸ Mouse and Shortcuts** lists every action, folded into groups:

- **Mouse and view**: panning, zooming, the 2D and 3D views, the window layouts. It starts
  open; the rest start folded.
- **File**: New, Open, Save, importing and exporting.
- **Edit and select**: Undo, Copy, Paste, Delete, picking and node editing.
- **Drawing tools**, **Modeling tools** and **Toolpath tools**: the tools on each tab.
- **Machine**: your machine, its bits and its post processors.
- **Windows, settings and help**: everything else.

Each group's name says how many actions and shortcuts it holds. Click a name to open or fold
it, or use **Open All** and **Close All**. Prefer one long list by name? Set **Shortcut
list** at the top of the page to **One list, A to Z**.

Three ways to narrow the list, which work together:

- **Find**: type part of an action's name (zoom) or a shortcut (Ctrl+Z). The groups with
  matches open, and the words found are marked. A whole shortcut finds only the action that
  has it: Ctrl+S finds Save, not Ctrl+Shift+V as well.
- **Press a Key…**: then press any key or mouse button. It goes in Find, and the list shows
  what it runs, or says the key is free to use. The key runs nothing while you look it up.
- **Show**: **All**, **With a shortcut** (only the actions that have one), or **Changed by
  me** (only the ones you changed).

## Changing a shortcut

1. Open **Edit ▸ Options ▸ Mouse and Shortcuts**.
2. Find the action's row, as above.
3. Press **Add** beside it, then press the key you want, with Ctrl, Alt or Shift if you
   like. A mouse button works too: the wheel click, or a thumb button (Back and Forward).
4. If that key already runs something else, PowerWhittle says so: **Move it here** takes it
   from the other action, and **Pick another** waits for a different key.
5. Press **Apply** at the foot of Options. Until then the old shortcut still runs.

Press **×** on a shortcut to take it away, and **Reset** to go back to PowerWhittle's own.
**Pan (hold and drag)**, at the top of Mouse and view, is the mouse button that moves the view
when held and dragged: the wheel to start with. **Close and keep these settings** is the click
on a tool form's **Close** that also keeps its settings for next time: the wheel click to
start with. It is the one shortcut that can be a left click with Ctrl, Alt or Shift held
(Alt+Click, say), since it is only ever a click on **Close**.

## What a held key does

Hold Ctrl, Alt or Shift (or two of them) and the status bar at the foot of the window says
what they do where the pointer is: over the drawing with Draw Rectangle open, Alt says
"Alt+drag: draw it out from its center" and Shift keeps its sides equal; with any drawing
tool, Ctrl turns snapping off while held (on, if it is off); over a selection's corner handle, it says how the
handle sizes it; over a form's **Close**, it names the click that keeps the form's settings.
Let go and the status bar goes back to what it said. A message just given, such as **Machines
saved** after OK, stays a few seconds before the status bar shows what the pointer is over
again, even with the pointer on the drawing when the window closes. Ctrl+C, Ctrl+X and Ctrl+V only ever copy,
cut and paste. See [Changing settings](help:settings) for Apply, Cancel and Close.
