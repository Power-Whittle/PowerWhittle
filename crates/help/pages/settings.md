---
reviewed: 2026-12-23
see-also: feeds_and_speeds, clipart_library, checks_before_cutting, toolbars, backups, view_2d, performance, setup_material, job_setup, web_api, bug_reports, favourites, keyboard_shortcuts, colors_on_screen, confirmation_choices, screen_readers
---

# Changing settings

**Edit ▸ Options** holds PowerWhittle's settings, page by page down the left: how it looks,
the mouse and shortcuts, toolpath previews, the [language](help:language), the
[icons](help:icons), the settings of the [modules](help:addons) you installed, your
[Google AI key](help:google_ai), the Web API and more.

## Finding your way round

The pages are listed under five headings: **How it looks**, **How you work**, **Files and
add-ons**, **Internet and privacy** and **Under the hood**. Each page has its own coloured
picture, the same in the list and over the page, with a line saying what the page is for
and **Tell me more**, which opens its help.

Every setting says what it does in small words under its name, so nothing needs hovering
to understand. Settings that belong together sit in a box with a heading, such as **View
cube** or **Background**, and a setting that only matters with another one (a gradient's
second colour, say) shows only while that one is picked.

![Options ▸ 3D View: the page's picture and what it is for, then each setting explained under its name](pictures/options-3d-view.png)

### Find a setting

Type in **Find a setting** over the list. Every setting on any page whose name or
explanation holds the words is listed, with its page. Click one and the page opens with
the setting brought into sight and lit up for a moment.

![Find a setting: dark turns up the theme, the 2D view's colours and more](pictures/options-find.png)

### New settings after an update

The first time PowerWhittle starts after an update that added settings, it shows them:
each one explained, under its page, ready to change there and then.

![New settings to try: each new setting under its page, explained](pictures/options-new-settings.png)

- **Use these settings** keeps them as shown.
- **Show me in Options** opens Options at the first one. Each new setting, and its page in
  the list, says **New** until PowerWhittle closes.
- **Ask me next time** changes nothing and shows them again at the next start.

A new install, or one updated from a version before this was kept, is not asked.

## Applying a change

A change you make there does **not** take effect straight away. It waits until you press
**Apply**, so you can try a few changes, look them over, and still back out.

![Options with a change not applied yet: the note at the foot and Apply ready to press](pictures/options-not-applied.png)

## The buttons along the foot

- **Apply** uses your changes now and keeps the window open. It is greyed out until you
  change something.
- **Cancel** throws away every change you have not applied and closes the window. The
  settings stay as they were.
- **Close** closes the window. If some changes are not applied yet it asks first, so
  nothing is lost or kept by surprise.

While changes are waiting, the foot of the window says **● Changes not applied yet**. Once
everything is applied it says **No changes waiting**.

**Reset to defaults** on each page puts that page's settings back as PowerWhittle first had
them. That is a change too: press **Apply** to use it.

## When you close with changes waiting

Closing the window, with **Close** or its own close box, while changes are waiting asks:

![Apply your changes? with Apply and Close, Discard Changes and Keep Editing](pictures/options-apply-question.png)

1. **Apply and Close** uses the changes and closes.
2. **Discard Changes** throws them away and closes.
3. **Keep Editing** takes you back to the settings. Pressing Esc does the same.

## Toolpaths: saving without ticking warnings

**Toolpaths ▸ Save without ticking warnings** is off at first, so Save Toolpaths waits
until you tick each ⚠ warning from the [checks before cutting](help:checks_before_cutting)
as read. Switch it on and the warnings still show, but saving no longer waits for them.
Errors, the collet or spindle touching the material, and anything that could damage the
machine still hold the save as before.

## Toolpaths: tab stubs in the preview

**Toolpaths ▸ Show tab stubs** is on at first. When you double-click the waste round a part
held by [tabs](help:tabs) in the 3D view, the preview snaps the tabs and leaves them
standing on the part as stubs, as they are after the real cut. Switch it off to see the part
as if already sanded flush: the tabs go with the waste instead. Only the preview changes,
never the toolpaths or the G-code. See [Toolpaths](help:toolpaths), Taking away the waste.

## Job Defaults: what every new job starts with

The **Job Defaults** page holds the settings every new job starts with: the material's kind
and size, the units, where Z zero and X0 Y0 are, the modelling resolution, the material and
its colour, the rapid heights and home. These are [Job Setup](help:job_setup)'s settings,
kept for every new job. Set them once for your machine.

![Options at Job Defaults: Classic Startup Flow, then the settings every new job starts with](pictures/options-job-defaults.png)

Changing them, and pressing **Apply**, changes the **next** job you start, never the one open.
To change the open job, use [Set Up Material](help:setup_material) and its **More settings
for this job…**.

At the top, **Classic Startup Flow** brings back the old start: PowerWhittle opens on its start
page (recent files, the sample project), and **New** asks for every setting before the job
opens. Left off, PowerWhittle opens straight to a blank job and New makes another.

**Reset to defaults** on this page puts back PowerWhittle's own starting job: 600 × 400 × 20 mm,
single sided, Z zero on top, X0 Y0 at the bottom left.

## Feeds and Speeds: what each bit cuts each material with

The **Feeds and Speeds** page shows what a toolpath would cut with, before you make one, and
holds every number that is worked out from in one place.

![Options at Feeds and Speeds: Try it with a 1/4 in bit in hard maple, and the start of the safe zone chart](pictures/options-feeds.png)

1. Under **Try it**, pick a **Bit** and a **Material**. The feed, spindle speed, plunge,
   depth per pass and chip load are what a toolpath gets.
2. Set **Cut depth** to see how many passes the whole cut takes. To try a pocket, set
   **Stepover** to the pocket's: under half the bit's width, the bit can feed faster. Leave it
   at 100 % for a cut as wide as the bit, such as a profile.
3. Read the line under it: it says which material the numbers are for. **No material** uses the
   one picked in the Bit Library, if there is one. In orange, the line says no material is
   known and the bit's own feeds are used, which may be too fast for a hard material: name the
   material in [Job Setup](help:job_setup).
4. Under **Materials**, pick a class (Wood, Metals, Plastics, Composites) to see each of its
   materials in the **safe zone** chart, and how fast the bit cuts it in the bars below. Click
   a dot or a bar to try that material. [How to read the chart](help:feeds_and_speeds) is
   under The safe zone chart.

A line starting with • under the results says what held the numbers back, such as the spindle's
fastest speed.

You can stop there. To change a number, open **Numbers** for a material's, or use **Class
defaults**, **Safety margin**, **This bit's chip load** and **Machine** below. The results
change as you type, and nothing is kept until you press **Apply**. What each number means is
in [Feeds and speeds by material](help:feeds_and_speeds).

Everything on the page reads, and is typed, in the open job's units: mm, mm/min and m/min, or
inches, in/min and ft/min. Change them with **Edit ▸ Units**: every number is converted, so it
still means the same. (The Bit Library shows each bit in the bit's own units.)

The page's numbers are the same ones as in the Materials Library, the Bit Library and Machine
Configuration, so while one of those windows is open the page waits: close it first.
Toolpaths already made keep their feeds: to use the new numbers in one, open it with **Edit
Toolpath**, press **Use These Feeds** under its bit, then **Calculate**.

**Reset to defaults** on this page puts back PowerWhittle's own materials, class defaults and
safety margin. Materials you added, your bits and your machine stay as they are.

## Performance: keeping the computer responsive

The **Performance** page sets how much of the computer calculations may use (80% of the
processor's cores to start with, at a priority that gives way to your other programs), and
holds the speed-or-detail choices for previews and the 3D view. See
[Keeping the computer responsive](help:performance).

## YAGNI features: kept out of sight

YAGNI stands for "you aren't gonna need it". Some parts of PowerWhittle are kept but hidden,
because most people never use them and they take room on every form. To show them, tick
**Show advanced settings** at the foot of the list of pages, open **Advanced**, and tick
**Turn on YAGNI features** under its settings. Untick it to hide them all again: what you
ticked under it is remembered for next time.

- **Redundant editing tool save and recall** has a tick for each drawing tool (Trim, Rotate,
  Draw Star…), in the same groups as the shortcuts, with **Find a tool…** to narrow the list
  and **All on** and **All off**. A ticked tool shows **Saved settings**, **Set as Default** and
  **Reset** on its form. Toolpaths always show theirs, so they are not listed. Clicking a
  form's **Close** with the wheel keeps its settings for next time and ticks its tool for
  you. A tool that had saved settings before this version starts ticked.
- **Close up slider in toolpath previews** adds a second slider under **Progress** while a
  preview plays. It moves the bit through just the 2 minutes of machine time either side of
  where it is, so you can go back and forth over one spot. Progress already moves it through
  the whole preview, so most people never need it.

Like every page, the ticks wait for **Apply**.

## Library: where it keeps what it knows

The [Library](help:clipart_library) keeps what it knows about your files (their tags,
previews, and when you last used them) in a hidden `.powerwhittle-library` folder inside each
library folder. It goes wherever the folder goes, so it comes back after a reinstall or a move,
and computers that share a network folder share it. There is nothing to set.

**Options ▸ Library ▸ Group variants** (on by default) shows files named alike but for an
ending such as `_2` or `_original` as one tile with a count on it. See
[Variants](help:clipart_library).

**Options ▸ Library ▸ Suggest tags from names and folders** (on by default) suggests tags from
each file's name and the folders it is in. **Accept suggested tags automatically** (off by
default) keeps them as tags as each file is first seen. See
[Finding files](help:clipart_library).

**Options ▸ Library ▸ Suggest tags from pictures** (on by default) matters only with the
ADV-Lib and Tag add-on installed: it looks at each file's picture once, in the background, and
suggests tags for what it shows. Off, no pictures are looked at. See
[Tags from pictures](help:clipart_library).

## Snapping Options, Machine Configuration and the Bit Library

The other windows that hold settings work the same way:

- **Snapping Options** (F4) has the same **Close**, **Cancel** and **Apply** along its foot.
  What drawing snaps to changes only once you press **Apply**.

![Snapping Options with a change not applied yet](pictures/snapping-not-applied.png)

- **Machine Configuration**, the **Bit Library** and the **Materials Library** keep their
  **OK**, **Cancel** and **Apply** along the window's foot, always in sight: in Machine
  Configuration the settings scroll above them on a short screen. **Apply** is greyed out until
  you change something, the same **● Changes not applied yet** note shows beside it while
  changes wait, and **OK** keeps them and closes.
- In **Machine Configuration**, tick **Laser fitted** if your machine has a laser on its head,
  and **4th axis** if it has a rotary. The [laser toolpaths](help:laser_cut_fill_toolpath)
  and the [rotary toolpaths](help:rotary_machining_toolpath) show on the Toolpaths page only
  for a machine that has them, so a machine without them has fewer tools to wade through.
- In **Machine Configuration ▸ Limits**, **Spindle power** (kW, with horsepower beside it)
  and **Rated speed** tell [feeds and speeds by material](help:feeds_and_speeds) how much
  your spindle can take; the **Spindle** slowest and fastest keep its speeds in range. 0 is
  not given, and a safe value is assumed.
- Closing any of them with its own close box while changes wait asks **Apply your
  changes?** first, just as Options does.

**Material Setup** and the other forms on the Design and Toolpaths pages are not windows:
their **Apply** button uses what you typed, as before.

## Shortcuts too

A shortcut you set or remove in **Mouse and Shortcuts** also waits for **Apply**. Until
then the old shortcut still runs.

The list of shortcuts is folded into groups, with **Find**, **Press a Key…** and **Show**
above it to narrow it: see [Keyboard shortcuts](help:keyboard_shortcuts).

**Mouse and Shortcuts** also holds **Trackpad mode** and an **Invert** box for each way of
moving the views: see [Moving the views](help:view_controls).

## How the window looks: four layouts, light or dark

PowerWhittle can arrange its tools four ways: **Ribbon** (the one it starts with), **Rail**,
**Canvas** and **Classic**. Press [Window Layout](help:interface_layout) under 2D View Control to see
each and pick one, or use **View ▸ Window Layout** or **Options ▸ General ▸ Window layout**.
Every tool is in every layout; only where the buttons sit changes. **Ctrl+K** finds a tool by
name whichever you use.

**General ▸ Customize Toolbars…**, at the top of the page, opens
[Customize Toolbars](help:customize_toolbars) at once, to build your own toolbars.

**General ▸ Show a tip when PowerWhittle starts** shows a [Did You Know?](help:tips) tip you have
not seen yet each time PowerWhittle opens. Which tips you have seen is kept with these settings,
on this computer only.

Each layout also comes light or dark: **Options ▸ Appearance ▸ Theme** picks **Light**,
**Dark**, or **System** to follow your desktop. In the pictures below the light theme is on
the left and the dark theme on the right. **Options ▸ Appearance ▸ Rotary wrap bands** sets
how far past each seam a rotary job's 2D view shows the other side of the material (see
[Moving around the 2D view](help:view_2d)).

**Options ▸ Appearance ▸ Form pictures** sets where a tool form's measurement pictures go.
**Beside the fields**, the setting it starts with, draws each one small at the right of the
settings it marks, so more of the form fits on the screen. **Full width** draws them across
the form, above their settings. Either way the letters on a picture are the same size as the
form's text, and **Text size** makes both bigger or smaller together.

**Options ▸ Appearance ▸ Tool forms** sets how a tool's form is laid out. **Tabs**, the
setting it starts with, splits a long one into a few short pages across its top: a
toolpath's into **Bit & Depth**, the toolpath's own, **Where**, **Movement**, **Finishing**
and **Defaults** (see [Toolpaths](help:toolpaths)); a design tool's into **Shape**, **Size &
Place**, **Options** and **Defaults** (see [Design](help:design)). A tab that would hold only
one setting is folded into its neighbour. **One page** shows every
setting in one long list, as before.

**Options ▸ Appearance ▸ Calculate button** sets where a tabbed form's **Calculate** is.
**Under every tab**, the setting it starts with, keeps it at the foot of every tab, so a
change on any tab can be calculated at once. **Last tab only** puts **Next** there instead
until the last tab, to go through every tab before calculating.

**Options ▸ Appearance ▸ Setting rows** sets how a form's settings are set apart, so the
choices stacked under one setting are not read as the next one's. **Lines**, the setting it
starts with, draws a thin line between settings. **Bands** shades every other setting.
**Both** does the two together, and **None** leaves them unsplit. None of them makes a form
any taller.

**Options ▸ Appearance ▸ Menu groups** sets how a menu's groups of items are set apart.
**Lines**, the setting it starts with, draws a thin line between groups, so every menu and
right-click menu is as short as it can be. **Boxes** puts each group in a box of its own.
Either way a menu is only as wide as its longest item and that item's shortcut.

**Options ▸ Appearance ▸ Tabs in the menu bar** puts the [Ribbon](help:layout_ribbon)'s
Design, Model and Toolpaths tabs, and the [Canvas](help:layout_canvas) layout's **Find a
tool** box, in the menu bar's row, after the menus, so your drawing gets a row more. It starts
on in a new install; options kept from before the setting keep the tabs in their own row. Turn
it off to give them a row of their own under the menus. While the window is too narrow for
the menus, the tabs and the window's buttons in one row, the tabs take their own row anyway,
and come back up when the window is wide enough again.

**Options ▸ Appearance ▸ 3D view buttons** sets where the [3D view](help:view_3d)'s **Top**,
**Front**, **Right**, **Iso**, **Fit**, **Perspective**, **Vectors** and **Auto-rotate**
buttons are. **Over the view** puts them in a small bar over the view's top left, so the view
gets a row more; a new install starts with it. **In a row** gives them a row of their own
above the view, as before the setting; options kept from before the setting keep it.

**Options ▸ Appearance ▸ Screen transitions** fades things in as they change: the Start page
to a job, another layout, the 2D and 3D views, a form's tabs, an Options page and the next tip.
The fade is short, so you see what changed without waiting for it. It starts on. Turn it off
and everything changes at once.

**[Ribbon](help:layout_ribbon)**: Design, Model and Toolpaths tabs across the top, each a row
of tool groups, the sheets, layers and toolpath list on the left, and the open form on the
right. A **Favourites** tab holds the tools you keep at hand.

Each Ribbon group shows the tools that fit under its name as icons. Click a group's name,
such as **Create Vectors ▾**, to list every tool in it; the pin beside each one puts it on
the Ribbon or takes it off. **General ▸ Ribbon icons** set to **Every Tool** shows every
tool as an icon instead (**Compact** is the starting choice). When the window is too narrow for every group on a tab, the groups
carry on along a second row, in the same order, so nothing is hidden.

A shape you can draw more than one way has one button: **Draw Rectangle** (from a corner or
the center) and **Draw Circle** (from the center or an edge). **Draw from**, at the top of its
form, picks the way. In every layout, **General ▸ Other ways to draw a shape** set to **As buttons**
gives [Draw Rectangle from Center](help:draw_rectangle_from_center) and
[Draw Circle from Edge](help:draw_circle_from_edge) buttons of their own again.

In the Canvas layout a group on the Modeling or Toolpaths bar lists its tools as soon as you
point at it. Set **General ▸ Canvas tool lists open** to **On Click** to open a list only
when you click its group. **General ▸ Hint box in pop-out lists** adds a box beside each
list with the hint of the tool you point at (off to begin with: the hint shows beside the
tool instead). **General ▸ Canvas modeling bar** and **Canvas toolpaths bar**
(both ticked to begin with) show or hide each bar.

A tool's form in the Canvas layout floats beside the bar or list you picked the tool from:
a drawing tool from the Modeling bar stays with the Modeling bar, a toolpath with the
Toolpaths bar, a tool from Favourites or a toolbar of your own beside that list. A tool
opened another way (its shortcut key, Find a Tool) goes beside the bar its kind is on.
Set **General ▸ Canvas forms open beside** to **The toolpaths bar** to keep every form
beside the Toolpaths bar.

Long tool lists come in parts with a thin line between them: **Create Vectors** has
Shapes, Text, Measure and Modify, and Trace. **General ▸ Tool list dividers** set to
**Lines with names** puts each part's name over it as well.

**X** turns what is selected into [construction lines](help:make_construction_line), and
back. **General ▸ Construction lines go on** picks where they go: **Their own layer** (a
layer called Construction, made the first time; made real again, each goes back to the
layer it came from) or **The layer they are on**.

Bars of tools (the Canvas Modeling and Toolpaths bars and [your own toolbars](help:toolbars)) can be snapped to a
side of the drawing. **General ▸ Bars snapped to a side** picks whether the drawing makes room
for them (**Push the drawing over**, the first choice) or they lie over its edge (**Over the
drawing**). **General ▸ New toolbars start** picks whether a toolbar you make floats over the
drawing (the first choice) or goes in the layout. **General ▸ Add to menus** picks whether a
tool's right-click menu lists **Add to** each toolbar by name (the first choice; past six
toolbars they go under **Add to Toolbar**) or always puts them under **Add to Toolbar**.

![The Ribbon layout, light theme on the left and dark on the right](pictures/layouts/ribbon-light-and-dark.png)

**[Rail](help:layout_rail)**: one icon for each tool group down the far left. Click one and
that group's tools are listed by name beside it. The open tool's form sits in the inspector
on the right.

![The Rail layout, light theme on the left and dark on the right](pictures/layouts/rail-light-and-dark.png)

**[Canvas](help:layout_canvas)**: the whole window is the drawing. The Modeling bar of tool groups
floats down the left and the Toolpaths bar down the right, the open tool's form floats
beside it, and the sheets, layers and
toolpaths open from chips along the foot. A box at the right of the menu bar (or in the
header) finds a tool by name.

![The Canvas layout, light theme on the left and dark on the right](pictures/layouts/canvas-light-and-dark.png)

**[Classic](help:layout_classic)**: the Design page with its tool groups down the left, tabs
down the side for Sheets, Layers, Components and Library, and the Toolpaths page on the
right.

![The Classic layout, light theme on the left and dark on the right](pictures/layouts/classic-light-and-dark.png)

In Rail and Ribbon, the panel that lists sheets, layers, components, the library and the
toolpaths has a **Checks** tab too. It runs the same
[checks before cutting](help:checks_before_cutting) as the Classic Toolpaths page's
**Analyse** tab, so you can see what would spoil the cut before you press Save.

Once you install a gadget, or an add-on that brings a tool, each layout gains a **Gadgets**
section holding it, always after everything else so no button moves: at the bottom of
Classic's Design page (when it shows all tools, not only favourites),
as the last button of the Rail (after ★), and as a **Gadgets** tab at the end of the Ribbon.
See [Add-ons](help:addons).

Each layout shows the tool you point at with what it does and the next step: under the
icons in Classic, under the open list in Rail, and at the foot of the left-hand panel in
Ribbon.

## Favourites: the tools you keep at hand

Right-click any tool button and pick **Add to Favourites**, then show just your favourites:
in Ribbon on the **Favourites** tab, in Rail with **★**, and in Classic from the Design or
Toolpaths side tab's right-click menu. See [Favourites](help:favourites) for every step.

To pick another layout, use [Window Layout](help:interface_layout).

## Backups

**Options ▸ Backups** lists the backups PowerWhittle has made by itself, and sets how often and
how many. **Help ▸ Back Up Settings** saves everything set up here, and more, in one file. See
[Backing up your settings](help:backups).

See also: [Web API](help:web_api), [3D View](help:view_3d), [Did You Know?](help:tips),
[Window Layout](help:interface_layout).
