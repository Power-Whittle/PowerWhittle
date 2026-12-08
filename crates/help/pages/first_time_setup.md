---
reviewed: 2026-12-08
see-also: getting_started, interface_layout, settings, setup_material, bug_reports, post_processor_management
icon: file/setup_material.png
---

# First-Time Setup

The first time PowerWhittle starts, it welcomes you and asks five quick questions, one a
page, so your first job matches your machine. **Help ▸ Run First-Time Setup Again** asks
them again: for a new machine, or if you set it up wrong the first time.

![The welcome: draw your design, shape it in 3D, preview the cut and send it](pictures/basics/welcome-1.png)

Under each picture is a row of five pockets, one for each question, carved dark as you
answer it, with which question you are on beside them. **Next** (or Enter) moves on, **Back** goes back, and **Skip setup** at the foot leaves at any time.

## The five questions

1. **Which machine do you have?** Pick its **Maker**, then its **Model**. Not in the list?
   Pick **Mine is not listed** and type its **Working area width (X)** and **length
   (Y)**, and pick its **Controller**: the board or program that runs the machine. Not
   sure? Most hobby routers run grbl. **Next** waits until the machine is picked.
2. **Millimetres or inches?** Click the card. It is picked to match your machine; choose
   whichever your rulers and bits use.
3. **What do you usually cut?** Its **Width (X)**, **Length (Y)** and **Thickness**, or
   one click on **Full sheet**, **Half sheet** or **Small board**. The board beside them is
   drawn to scale as you type, so a slip such as 60 for 600 shows at once. New jobs start
   this size; each job can still be changed with [Set Up Material](help:setup_material).

   ![What do you usually cut? The sizes, the common sheets and the board drawn to scale](pictures/basics/welcome-4.png)

4. **How should the window look?** Click **Ribbon**, **Rail**, **Canvas** or **Classic**.
   Each shows a picture of it. Ribbon is picked to start with and suits most people.
   Change it any time with [Window Layout](help:interface_layout).
5. **If PowerWhittle ever crashes…** **Yes** sends the crash report on its own, **Ask me
   each time** shows it to you first, **No** sends nothing. A crash report says what
   PowerWhittle was doing when it closed; your user name, folders and file names are left
   out of it. See [Reporting a bug](help:bug_reports).

## Ready

The last page shows your answers as a **job ticket**. Two ways to start:

- **Open the sample sign**: a small sign with its toolpaths already made. Press Preview
  and watch it carve.
- **Start with a blank job**: an empty sheet the size you gave.

![Your workshop is ready: the job ticket, and the two ways to start](pictures/basics/welcome-7.png)

Either way PowerWhittle adds the machine and makes it the one you use, sets the job every
new file starts with, puts the starter bits in your units at the top of the Bit Library,
and arranges the window as picked. The status bar says what was set up.

**Skip setup** starts with PowerWhittle's usual 600 × 400 × 20 mm job and no machine, and
keeps the layout already in use (Ribbon on a new install).

## Asking again

**Help ▸ Run First-Time Setup Again** opens the same questions, filled in with your
answers from before, so change only what is wrong:

- **A new machine**: pick it, and it is added and made the one you use. Your other
  machines are kept.
- **A machine you set up as not listed** (**My Machine**) is corrected, not added again:
  it takes the working area, units and controller you answer now. Post-processors you
  added to it yourself in Machine Configuration are kept.
- **The material and units** become the job every new file starts with (the same as
  [Job Defaults](help:settings) in Edit ▸ Options).

Run again, setup changes My Machine and the layout, so PowerWhittle
[backs up your settings](help:backups) first.

Every answer can also be changed on its own later: the machine in **Machine ▸ Machine
Configuration**, new jobs in **Edit ▸ Options ▸ Job Defaults**, crash reports in **Edit ▸
Options ▸ Bug Reports**.
