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

# The list of pages, its chapters and Find (src/app/options_guide.rs).
options-chapter-looks = How it looks
options-chapter-working = How you work
options-chapter-files = Files and add-ons
options-chapter-connections = Internet and privacy
options-chapter-inside = Under the hood
options-find-hint = 🔍 Find a setting…
options-find-nothing = No setting has those words. Try fewer, or another word for it.
options-tell-me-more = Tell me more
options-new = New
# $count: how many settings on the page are new, 2 or more.
options-new-count = { $count } new

# Under each page's name: what the page is for, in a line.
options-page-appearance = Colours, light or dark, text size and how busy the window looks.
options-page-view-3d = What the 3D view draws, what is behind the job, and how the view turns.
options-page-language = The language PowerWhittle's words are in.
options-page-icons = The pictures on PowerWhittle's buttons.
options-page-general = How the window is laid out, what PowerWhittle does as it starts, and the tips.
options-page-job-defaults = What every new job starts with: the material, where zero is, and safe heights.
options-page-toolpaths = How toolpaths are worked out, previewed and saved for the machine.
options-page-feeds = How fast each bit cuts each material, so you can check it before you cut.
options-page-controls = What the mouse, trackpad and keys do, and every shortcut.
options-page-space-mouse = Moving the 3D view with a 3D mouse.
options-page-confirmations = The questions PowerWhittle asks before doing something, and the answers you told it to keep.
options-page-import = How drawings, pictures and models come in, and how they go out.
options-page-library = Where your Library keeps its models and pictures, and how it looks for new ones.
options-page-backups = The copies PowerWhittle keeps of your settings and jobs, so a mistake can be undone.
options-page-modules = Every add-on you have installed, with its version, its updates and its settings.
options-page-updates = Checking for a newer PowerWhittle, and the team's announcements.
options-page-bug-reports = What PowerWhittle may send to help fix a crash. Nothing goes without you saying so.
options-page-google-ai = Asking Google's AI for pictures and ideas, with your own key.
options-page-web-api = Letting other programs on this computer drive PowerWhittle.
options-page-performance = How hard PowerWhittle works your computer, and how fine previews are.
options-page-advanced = Settings for how exactly things are worked out. Change these only if you know why.

# The New Settings window, at the first start after an update that added settings
# (src/app/new_settings.rs).
new-settings-title = New settings to try
# $count: how many settings are new.
new-settings-intro = { $count ->
    [one] This version of PowerWhittle adds a setting. Here it is, with what it does. Change it now, or leave it as it is.
   *[other] This version of PowerWhittle adds { $count } settings. Here they are, with what each one does. Change any of them now, or leave them as they are.
}
new-settings-use = Use these settings
    .tooltip = Keep the settings as they are shown here, and carry on.
new-settings-show-in-options = Show me in Options
    .tooltip = Open Edit ▸ Options at the first new setting. Each new one is marked New there until PowerWhittle closes.
new-settings-later = Ask me next time
    .tooltip = Change nothing now and show this again the next time PowerWhittle starts.
new-settings-used = New settings kept. Change them any time in Edit ▸ Options.
