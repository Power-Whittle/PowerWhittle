# Edit ▸ Options.

# The Language page.
language-english = English (built in)
# $percent: how much of PowerWhittle the pack has words for, a whole number.
language-coverage = { $percent }% translated
# Beside an official (signed) pack: checked by PowerWhittle, but written and kept up by volunteers.
language-community-supported = Official, community supported
# $names: the pack's translators, separated by commas.
language-translated-by = Translated by { $names }
# Under the language picker, for a pack. $name: the language's name in its own words.
language-volunteers = { $name } is translated by volunteers.
language-report-a-word = Report a wrong or missing word
language-not-official = ⚠ not official
    .tooltip = Not signed with PowerWhittle's release key, so nobody has checked it
language-none-installed = No language packs are installed. Get one in Gadgets ▸ Add-ons, under Languages.
language-get-more = Get Language Packs…
    .tooltip = Opens Gadgets ▸ Add-ons, where language packs are found and installed, under Languages
language-test = Test language (longer words, to check layouts)
    .tooltip = English, accented and about 40% longer, in brackets: shows where a longer language would be cut off or pushed out of place
language-fallback = Words a pack has no translation for show in English. The language changes once you press Apply.
# Options ▸ Confirmations: unsigned gadgets and add-ons the user chose Run and Remember for.
options-unsigned-heading = Unsigned gadgets and add-ons
options-unsigned-remembered = { $count ->
    [0] You have not told any unsigned gadget or add-on to run without asking.
    [one] 1 unsigned gadget or add-on runs without asking (you chose Run and Remember), until it changes.
   *[other] { $count } unsigned gadgets and add-ons run without asking (you chose Run and Remember), each until it changes.
}
options-unsigned-forget = Forget These Answers
    .tooltip = Unsigned gadgets and add-ons ask again before they next run. This happens at once, without Apply.
options-unsigned-forgotten = Unsigned gadgets and add-ons will ask again before they next run.
options-customize-toolbars = Customize Toolbars…
    .tooltip = Every tool beside your toolbars and Favourites: add, take off, move, make, rename and delete
# The Icons page.
icons-flat = Flat (built in)
icons-none-installed = No icon themes are installed. Get one in Gadgets ▸ Add-ons.
icons-get-more = Get Icon Themes…
    .tooltip = Opens Gadgets ▸ Add-ons, where icon themes are found and installed
icons-fallback = Anything a set has no picture for keeps its flat icon. The icons change once you press Apply.
# Status bar, when the icon set chosen is gone (removed in Gadgets ▸ Add-ons).
icons-set-missing = The icon set you chose is not installed any more, so the flat icons are shown.
# The Add-ons page: every add-on installed, of every kind, with its updates and settings.
addons-page-about = Every add-on you have installed, whatever kind it is: its version, its updates, and its settings.
addons-none-installed = No add-ons are installed. Add-ons bring more tools, icons and languages; get them in Gadgets ▸ Add-ons.
addons-no-settings = It has no settings.
addons-settings-on-page = Its settings are on the page
addons-used-by-tool = Used by the { $tool } tool.
addons-put-in-by-hand = Put in the add-ons folder by hand, so it can't be updated from here.
addons-update-to = Update to { $version }
    .tooltip = Downloads the newer version and puts it in place of this one
addons-get-more = Get More Add-ons…
    .tooltip = Opens Gadgets ▸ Add-ons, where add-ons are found and installed
addons-kind-tool = tool
addons-kind-module = module
addons-kind-icons = icon theme
addons-kind-language = language pack
addons-kind-gadget = gadget
# A module's own settings, on the Add-ons page.
modules-uses-google-ai = Draws with Google AI, using the key saved once on the page
modules-secret = Typed hidden
    .tooltip = Kept on this computer only: never shown in full, and left out of job files, bug reports and backups unless you ask
