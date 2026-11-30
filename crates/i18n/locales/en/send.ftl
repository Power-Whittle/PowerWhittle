# src/app/send.rs
send-asks-once-more-before-deleting = Asks once more before deleting
send-cancel = Cancel
send-copy-files-from-this-computer = Copy files from this computer into this folder. If a file of the same name is here already, you are asked before it is replaced
send-delete = Delete
send-keep = Keep
send-make = Make
send-new-folder = New Folder
send-new-folder-2 = New folder
send-nothing-here-yet-send-to = Nothing here yet. Send to Machine in Save Toolpaths puts files here
send-ok = OK
send-open-this-folder = Open this folder
send-refresh = Refresh
send-rename = Rename
send-upload-files = Upload Files…
send-folder = folder
send-up = ⬆ Up
send-machine-files-at = The machine's files at { $place }
send-machine-files-title = Machine Files: { $machine }
# $busy says why the machine cannot take files now.
send-not-sent-busy = Not sent: { $busy }
send-sent-one = Sent { $file } to { $machine }, in its folder { $folder }
send-sent-many = { $count ->
    [one] Sent { $count } file to { $machine }, in its folder { $folder }
   *[other] Sent { $count } files to { $machine }, in its folder { $folder }
}
# $names: the files' names, one a line, each after "• ".
send-ask-replace =
    These files are on the machine already:

    • { $names }

    Replace them?

    If the machine is cutting one of them now, choose No and send again once it has finished.
send-uploaded = { $count ->
    [one] Uploaded { $count } file
   *[other] Uploaded { $count } files
}
send-renamed = Renamed { $from } to { $to }
send-renamed-as = Renamed { $from } to { $to } (as { $to }: the machine's card can't hold the name as typed)
send-deleted = Deleted { $name }
send-made-folder = Made the folder { $name }
send-made-folder-as = Made the folder { $name } (as { $name }: the machine's card can't hold the name as typed)
