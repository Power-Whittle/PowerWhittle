---
reviewed: 2026-12-05
see-also: generate_border, settings, addons, backups
---

# Your Google AI key

Some tools draw with Google's picture model: [Generate Border](help:generate_border), and any
module from [Add-ons](help:addons) that says it uses Google AI. They all share **one key of
your own**, saved once in **Edit ▸ Options ▸ Google AI**.

Google bills the pictures to your own Google account. There are no free pictures: the key needs
billing turned on in Google AI Studio before a tool can draw. PowerWhittle charges nothing and
sees none of it.

## Saving your key

1. Press **Get a Google AI key (Google AI Studio)** on the Google AI page, sign in to Google,
   and make an API key. Turn on billing for it there.
2. Copy the key, paste it into the **Google AI key** box, and press **Save Key**.
3. Press **Test Key** to ask Google whether it takes the key. Nothing is drawn or billed, so
   this can't tell you whether billing is on: the first picture does that.

- The key is kept in your computer's password store (Windows Credential Manager, the macOS
  Keychain, or the Linux keyring). If the computer has none, it goes in a private file in
  PowerWhittle's settings folder that only you can read.
- It is never saved in your jobs, your settings, [backups](help:backups) or bug reports.
- **Forget Key** removes it from this computer.

## A daily limit, so a slip can't run up a bill

**Pictures a day, at most** (25 at first) caps how many pictures the tools may ask Google for
in one day. Generate Border asks for two (the picture and its depth), or one when the Depth
add-on works out the depth. Set it to 0 for no limit, and press **Apply**: settings wait for
Apply (see [Changing settings](help:settings)).

Below it the page shows how many pictures have been asked for today and this month. A picture
counts once Google has drawn it, even if what came back was no use. When today's limit is
used up, the tools say so and send nothing; raise the limit or try again tomorrow.

## For module makers

A module asks for the key by name with `uses = ["google_ai_key"]` in its `module.toml`. Its
program is then handed the key as the setting `google_ai_key`, and how many pictures it may
still ask for today as `ai_pictures_left` (empty for no limit), and it answers with
`ai_pictures_made`. A module never asks for the key as a setting of its own.
