---
reviewed: 2026-12-10
see-also: settings, updates, first_time_setup, interface_layout
---

# Backing up your settings

Everything you set up in PowerWhittle (your settings and window layout, your machines and post
processors, the Bit Library, templates and the rest) can be saved in one **backup file**. Keep
it somewhere safe, or take it to a new computer.

PowerWhittle also makes backups by itself, so you have one from just before anything big
changes.

## Saving a backup yourself

1. Choose **Help ▸ Back Up Settings…**.
2. Every part is ticked to start with. **Untick** any you don't want in this backup.
   Point at a part to see what it holds.
3. Press **Save Backup…** and choose where to save it. The file ends in `.ccbackup`.

The status bar says where the backup was saved.

### What goes in, and what doesn't

| Part | What it holds |
|---|---|
| Settings and window layout | Everything in **Edit ▸ Options**, the layout, your favourite tools and Job Defaults |
| Machines and post processors | Your machines from **Machine Configuration**, and the post processors you added |
| Bit Library | Your bits, their groups and their cutting data |
| Materials Library | The materials and their settings |
| Templates | Your job, toolpath and form settings templates |
| Brushes, textures and fonts | Sculpting brushes, textures and fonts you added |
| My Gadgets | The gadgets you added |
| Library folders and tags | The folders the Library looks in, and your tags |
| Spelling words | The words you added to the spelling list |
| Add-ons list | Which add-ons are installed. The add-ons themselves are not in it, so a backup stays small: install them again from **Help ▸ Add-ons** |
| Unsigned code you allowed | The unsigned add-ons and gadgets you said may run |

Never in a backup: your **recent files list**, unsaved work kept in case PowerWhittle closes
unexpectedly, logs, and pictures PowerWhittle can make again.

**The Web API access token** and the **keys and passwords your modules use** (set in **Edit ▸
Options ▸ Add-ons**) are left out unless you tick **Include the Web API access token and module
keys**. Anyone with a backup that holds them could drive PowerWhittle over your network or
use your keys, so keep that backup private. The key for the AI border tiles stays in your computer's password store and
is never put in a backup.

## The backups PowerWhittle makes by itself

A backup is made just before:

- an **update** is installed,
- the **window layout** changes (**File ▸ Window Layout**, or the layout question),
- **first-time setup** is run again, which changes My Machine,
- PowerWhittle changes a library itself, as when it joined each bit's copies for different
  materials into one,
- a backup is **restored**.

It also makes one **every week**, when PowerWhittle starts. If nothing has changed since a
backup it already has, no new one is made.

They are kept in a `backups` folder inside PowerWhittle's settings folder:

| Computer | Folder |
|---|---|
| Windows | `%APPDATA%\powerwhittle\backups` |
| Mac | `~/Library/Application Support/powerwhittle/backups` |
| Linux | `~/.config/powerwhittle/backups` (`$XDG_CONFIG_HOME/powerwhittle/backups` if you set `XDG_CONFIG_HOME`) |

## Options ▸ Backups

**Edit ▸ Options ▸ Backups** lists the backups kept, newest first, with when each was made
and why. Its settings:

- **Back up every week**: on to start with.
- **Backups to keep**: 10 to start with. When there are more, the oldest automatic backup is
  removed. Backups you save yourself, even into that folder, are never removed.

**Back Up Now…** opens **Help ▸ Back Up Settings**, **Open Backups Folder** shows
the folder, and **Restore…** beside a backup restores it (see below).

## Restoring a backup

1. Choose **Help ▸ Restore Settings…** and pick a backup file, or press **Restore…** beside a
   backup in **Edit ▸ Options ▸ Backups**.
2. A preview lists each part in the backup: how many things it holds (bits, machines, words,
   files...) and how many you have now. "(3 not here)" counts what the backup has that you
   don't.
3. For each part choose:
   - **Skip**: leave it as it is.
   - **Merge**: add what the backup has that is missing here, and keep everything you have as
     it is. A bit, machine or material you have under the same name keeps your settings.
   - **Replace**: make the part just as it is in the backup. Anything you added since is taken
     away.
4. Press **Restore**.

Nothing changes until you press **Restore**. Then PowerWhittle first makes a backup of how
things are now ("Before restoring a backup" in **Options ▸ Backups**), so you can undo the
restore by restoring that one. If that backup can't be made, nothing is restored.

| Part | Ways to restore |
|---|---|
| Settings and window layout | Skip or Replace: they are one set of choices |
| Machines, Bit Library, Materials Library | Skip, Merge (by name) or Replace |
| Templates, brushes, textures and fonts, My Gadgets | Skip, Merge (files you don't have are added) or Replace |
| Library folders and tags, Spelling words | Skip, Merge or Replace |
| Add-ons list | Shown only. The add-ons themselves aren't in a backup: install any that are missing from **Help ▸ Add-ons** |
| Unsigned code you allowed | Shown only. Each unsigned add-on or gadget asks again the first time it runs, so a backup from someone else can't let code run without asking you |

Your settings, machines, bits, materials and spelling words are used straight away. The
Library's folders and **My Gadgets** are used when PowerWhittle starts again; the status bar
says so. The Library's tags only come back on a computer where the Library has not indexed its
files yet.

**The Web API access token and module keys** are only restored when the backup holds them
and you tick **Restore the Web API access token and module keys**. Otherwise the ones you have
now are kept. The backup made before a restore never holds them.

A backup that is damaged, was not made by PowerWhittle, or would put a file anywhere outside
the parts it holds is refused before anything changes, and the status bar says why.

A backup is also an ordinary zip file: its `settings` folder holds the files as they were.

See also: [Changing settings](help:settings), [Updates](help:updates).
