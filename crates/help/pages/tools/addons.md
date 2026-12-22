---
reviewed: 2026-12-22
see-also: relief_from_photo, open_gadgets_folder, settings, language, icons, confirmation_choices, web_api
---

**Add-ons** brings in extra tools that are too big to come with PowerWhittle, such as the Depth
add-on that [Relief from Photo](help:relief_from_photo) uses, and gadgets other people have
written. Everything you install is listed in **Gadgets ▸ My Gadgets**, and gets a
**Gadgets** section among the tool buttons.

Some add-ons add operations to a part of PowerWhittle rather than a tool of their own: the
**ADV-Lib and Tag** add-on, for one, lets the [Library](help:clipart_library) suggest tags from
each file's picture and find files by meaning. Once installed, those show in the Library by
themselves.

## Everything installed, in one place

**Edit ▸ Options ▸ Add-ons** lists every add-on you have installed, whatever kind it is:
tools, modules, icon themes, language packs and gadgets. Each shows its version and whether it
is official, and:

- **Update to …** when a newer version is out. Opening the page looks for newer versions
  once; press the button and the newer one is downloaded and put in place.
- Its settings: a module's own settings are right there under its name. An add-on whose
  settings live on another page links to it: **ADV-Lib and Tag** to **Library**, an icon
  theme to **Icons**, a language pack to **Language**, and a module that draws with Google
  AI to **Google AI**.
- The tool it works through, for a tool add-on such as **Depth**, which is used by **Relief
  from Photo**.

**Get More Add-ons…** at the foot opens **Gadgets ▸ Add-ons…** to install more.

## Steps

1. Open **Gadgets ▸ Add-ons…** and press **Install** beside the add-on you want. One that is not official asks before it installs.

   ![Step 1](pictures/addons/step-1.png)

2. Once it is installed it is listed in **Gadgets ▸ My Gadgets**, and its button shows under **Gadgets** with the other tools. Click it there to use it.

   ![Step 2](pictures/addons/step-2.png)

## Install an add-on

1. Open **Gadgets ▸ Add-ons…** (also at the foot of **Gadgets ▸ My Gadgets**).
2. Press **Install** beside the add-on you want. For one that is not on the list, type its
   GitHub repository under **Install from GitHub** (such as `owner/name`, or paste its link)
   and press **Install**.
3. If the add-on is **not official**, PowerWhittle says so (**⚠ Not official**) and asks before
   installing it. You can still install it with **Install Anyway**, but nobody has checked
   what it does, so do that only if you trust whoever made it.
4. When it is done, the add-on shows in **Gadgets ▸ My Gadgets** straight away.

## Modules

A **module** brings tools of its own that work just like PowerWhittle's. Once it's
installed, close PowerWhittle and open it again: each of its tools is then in its tool group
with the others, in every layout, with its own icon, tooltip, settings form, measurement
pictures and help page. **Find Tool** finds it, you can add it to your favourites, and its tips
join the others in **Help ▸ Did You Know?**. Nothing about it says it came from a module.

A module may draw its icons for an [icon theme](help:icons) too, such as the 3D icons; one
that doesn't keeps its flat icon. It may also suggest a shortcut key for a tool. If that key
already does something else in PowerWhittle, the tool has no shortcut, the status bar says
so when PowerWhittle starts, and you can give it one yourself in **Edit ▸ Options ▸ Mouse and
Shortcuts** (see [Keyboard shortcuts](help:keyboard_shortcuts)).

A module's tools do their work in a program of the module's own, so a module that goes
wrong can't close PowerWhittle or lose your job. A small module may instead be a short script
that PowerWhittle runs the way it runs gadgets: it can't open files, run programs or reach the
internet, and it is stopped if it takes too long (the gadget limits in **Edit ▸ Options ▸
Advanced** apply). Either way, if it fails, the tool says why, the way any tool does, and
nothing in the job changes.

Some modules need a setting of their own before their tools work, such as the key for a
web service a module draws with. Put it in **Edit ▸ Options ▸ Add-ons**:

1. Open **Edit ▸ Options** and choose **Add-ons** on the left.
2. Find the module by its name. Under it are the settings it asks for.
3. Type the setting in, such as the module's **API key**. A key or password shows as dots
   while you type.
4. Press **Apply**. The module's tools use it from their next run.

A key or password you type there stays on this computer. It is never put in a job file or
a bug report, and a [backup](help:backups) leaves it out unless you tick **Include the Web API
access token and module keys**.

Only **official** modules are used for now. One that is not official stays installed, but
its tools are not offered, and the status bar says so when PowerWhittle starts.

## Icon themes

**3D Icons** draws every button in 3D, face-on or angled. Once it's installed, pick it in
**Edit ▸ Options ▸ Icons** (see [Choosing the icons](help:icons)). Anything it has no
picture for keeps its flat icon.

## Languages

Under **Languages**, each language with a pack has its own **Install** button. Each is
**Official, community supported**: checked and signed, but translated by volunteers (see
[Using PowerWhittle in another language](help:language)). An installed pack also says who
translated it and how much is done. A language
pack doesn't appear in My Gadgets. Pick it in **Edit ▸ Options ▸ Language** instead (see
[Using PowerWhittle in another language](help:language)).

## Use what you installed

- **From the menu**: open **Gadgets ▸ My Gadgets** and click it. An add-on opens the tool
  it brings: **Depth (Relief from Photo)** opens Relief from Photo.
- **From the tool buttons**: once a gadget, or an add-on that brings a tool (such as Depth),
  is installed, a **Gadgets** section appears. An add-on PowerWhittle has no tool for is only
  in My Gadgets, where clicking it opens Add-ons.
  It always comes after every other group, so no button you know moves for it.
  - **Classic**: on the Design page, under the sub-tabs. If the page shows only your
    favourites, right-click the **Design** side tab and pick **Show All Tools** first.
  - **Rail**: the last button in the column of group icons, after **★** Favourites.
  - **Ribbon**: a **Gadgets** tab, after Favourites.

  A gadget that comes without a picture of its own shows the first letters of its name on
  its button instead (**CL** for Cut List Optimizer). Rest the pointer on it to see the
  whole name.

While nothing is installed, My Gadgets says **Nothing installed yet** and there is no
Gadgets section.

## Official and not official

An **official** add-on is signed with PowerWhittle's release key: PowerWhittle's author made or
checked it, and PowerWhittle checks the signature when it downloads it. The Depth add-on is
official. A copy installed before it was signed still says **not official**: press
**Remove**, then **Install** again.

Anything else is **not official**: a gadget you put in the My Gadgets folder yourself, or an
add-on from someone else's GitHub repository. It still installs and works, but:

- PowerWhittle warns you before installing it, and asks before its code first runs (see
  below).
- The Add-ons window says so beside it, such as
  **Version 0.1.0 installed, ⚠ not official (not signed)**.
- **Gadgets ▸ My Gadgets** shows **⚠ (not official)** after its name.

## Running unsigned code

Nothing that is not official runs until you say so. The first time you use a gadget or
add-on that is not official, PowerWhittle asks **Do you want to run this unsigned code?** and
explains that nobody has checked it, and that PowerWhittle and its author are not responsible
for what it does. You choose:

1. **Run and Remember** runs it now, and from now on without asking, until it changes.
2. **Run This Time** runs it now, and asks again after PowerWhittle closes.
3. **Don't Run** leaves it alone. PowerWhittle asks again the next time you use it.

"Until it changes" means PowerWhittle remembers the code itself, not just its name. If an
update arrives, you edit the file, or someone puts a different file in its place, you are
asked again.

A gadget you have not said yes to is listed under its file's name (such as
**star-burst.lua ⚠ (not official)**). None of its code runs, not even to read its name,
until you say yes. After that it shows its own name and settings.

Changed your mind? **Edit ▸ Options ▸ Confirmation Choices ▸ Forget These Answers** makes
every unsigned gadget and add-on ask again ([Confirmation Choices](help:confirmation_choices)).
Scripts using the [Web API](help:web_api) can't answer the question for you: they can use
unsigned code only after you have said yes in the window.

## Update or remove

Open **Add-ons…** again: an add-on with a newer release shows an **Update** button.
**Remove** asks first, because you would have to download it again to use it. A removed
add-on leaves My Gadgets at once; a removed gadget leaves the menu when PowerWhittle restarts.

When one of PowerWhittle's own add-ons moves to a new home on GitHub (they moved to the
Power-Whittle organisation, then took PowerWhittle names), you don't need to do anything.
PowerWhittle knows every address and looks at the newest first, falling back to an old
address while the new one is still empty. Your copy keeps updating, and its next update
quietly records the new address. You never need to remove it and install it again.

## Your own gadgets

A gadget is a small `.lua` file. Pick **Gadgets ▸ My Gadgets ▸ Open My Gadgets Folder**,
put the file there, and restart PowerWhittle: it shows in My Gadgets and in the Gadgets
section. See [Open My Gadgets Folder](help:open_gadgets_folder).
