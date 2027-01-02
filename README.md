# PawsomePointer

A small animal that trots after your mouse pointer, for Windows. [ภาษาไทย](README.th.md)

![The twelve characters: Som, Mek, Muek, Cookie, Pui, Pearl, Khaofang, Carrot, Cocoa, Salapao, Cinnamon and Plathu](docs/images/characters.png)

- **Small:** the program is one file of 1.5 MB. Install it without an administrator, or just unpack it.
- **Light:** about 2 MB of memory, and 0% of the processor while it sleeps. In its heaviest pose it takes under 1% at the normal size and about 2% at the largest ([measurements](docs/measurements.md)).
- **12 characters:** cats, dogs, a rabbit, bears, a red panda, an otter and a fox. Roll a new one with a click, or write your own as a small text file.
- **Private:** no accounts and no tracking. It goes online only when you click *Check for update*.

> PawsomePointer is an independent project. It was inspired by pointer pets such as Cat Cursor, but it is not affiliated with, endorsed by or based on the code of any of them. Its code and characters were made for this project; the animals are drawn by formulas, not from pictures.

## Start

From [Releases](https://github.com/PaulVio/PawsomePointer/releases/latest), take one of the two:

| | `PawsomePointer-Setup-….exe` | `PawsomePointer-….zip` |
|---|---|---|
| For | most people | those who would rather not install anything |
| How | Open it. It installs for you alone and asks for no administrator. | Unpack it into a folder of its own, and open `pawsomepointer.exe`. |
| To find it again | in the Start menu | in that folder |

Windows may say that it does not know the program, because it is [not signed](#known-limits). If you want to go on, choose *More info* and then *Run anyway*.

An animal appears next to the pointer, and a cat's face among the icons at the bottom right of the screen (press ^ next to the clock if you do not see it). Click the face to open the window. You can also [build the program yourself](#build).

**From 0.1.0:** quit it first, then open the new version. To bring your animals along, click *Add* in the window and choose their files from the old `characters` folder. Later versions need none of this.

## What it does

![An orange cat shows how it reacts to each thing the mouse does. The table below says the same in words.](docs/images/reactions.png)

| You | The animal |
|---|---|
| move the mouse | walks after it, or runs if you are fast |
| click left / right / middle | taps the spot with its left / right / both paws |
| drag something | jumps up and holds on with both paws |
| turn the wheel | rolls up and tumbles forwards or backwards |
| move gently to and fro near it | purrs |
| shake the mouse hard | gets dizzy and falls over |
| leave the mouse alone | sits after 2–3 seconds, stretches, and sleeps after about half a minute |

## The window

Choose an animal, and set its size, opacity and speed: the one at your pointer changes as you drag. The window is a program of its own that ends when you close it, so it takes nothing while you do not need it.

![The window with eight numbered parts, and what each of them does](docs/images/window.png)

Behind the gear are the pointer, the shortcut, when the animal hides, and updates. For the things you need most there is also a short menu: right-click the cat's face, or press **Ctrl+Alt+Shift+P**.

![The page behind the gear with nine numbered parts, what each of them does, and the short menu](docs/images/settings.png)

## Updates

Behind the gear, click *Check for update*. If there is a new version, click again and it is fetched, checked, put in place and started. Your animals and settings stay. If anything goes wrong, the old version comes back.

## Your own characters

- **Random:** click *Roll* as often as you like, and *Keep it* when you do.
- **Written:** click *Add* and choose its file. One character is one text file of shapes, proportions and colours. The [character guide](docs/CHARACTER_GUIDE.md) shows it step by step in pictures. An AI assistant can follow it too: open this folder in one and describe the animal you want.

## Privacy

- It goes online only when you click *Check for update*, and only to GitHub, which then sees your IP address as with any page you open there. Nothing about you or your animals is sent.
- It does not read what you type. Fading only notices input that is not the mouse, and the shortcut is registered with Windows. While its own menu closes it looks at the Alt key, so that the menu does not open again.
- It keeps its settings (`config.toml`) and your animals (`characters`) in its own folder. Outside of it there is *Start with Windows*, one value in your registry that goes away when you turn it off, and, if you installed it, the entry in the Start menu and the one in the list of installed programs.

**To remove it:** if you installed it, uninstall it in the Windows settings like any program; it asks whether to keep your animals and settings. If you unpacked the zip, turn off *Start with Windows*, quit, and delete the folder.

## Known limits

- **Programs that run as administrator**, some games among them: the animal does not tap when you click there, because Windows does not pass those clicks on.
- **Unsigned:** Windows or a virus scanner may warn about the files. Updates are checked against a key built into the program, so a file that was tampered with is not installed.
- **Its own folder:** it writes next to itself, so a folder where it may not, such as Program Files, will not do.
- **Tested on one computer:** Windows 11 with two 75 Hz screens. Windows 10, faster screens and real full-screen games have not been tried. It draws at most 80 pictures a second.
- **While the short menu is open** the animal stands still.

## If something is wrong

| What you see | Try |
|---|---|
| No animal | Open the window and see whether the switch at the top left is off, or whether a program fills the screen. |
| The shortcut does nothing | Another program may use it. Click the gear and choose another letter next to *Menu shortcut*. |
| An update does not work | Download the new version from [Releases](https://github.com/PaulVio/PawsomePointer/releases/latest). Installing it over the old one keeps your animals. With the zip, quit it and copy the new files over the old ones. |
| A message about a mistake in the settings | Correct the line it names in `config.toml`, or delete that file to start afresh. |

## Build

Needs Rust with the MSVC toolchain (made with 1.100). Quit the program first: Windows locks a file that is running.

```powershell
cargo build --release --workspace
```

```powershell
cargo test --workspace
```

`cargo clean` also deletes the settings in `target\release\config.toml`.

**To give the program to others**, use this instead. A plain build holds the folders of your computer, and so your user name; this one leaves them out, packs the licences along, and makes the installer, the zip and the files for the update button. It needs [Inno Setup 7](https://jrsoftware.org/isinfo.php) for the installer, and a signing key of your own for the updates.

```powershell
powershell -ExecutionPolicy Bypass -File tools/release.ps1
```

| Folder | What is in it |
|---|---|
| `core` | skeleton, poses, decisions and drawing; knows nothing of Windows |
| `ui` | shapes, words and controls for windows |
| `app` | the animal on the screen, its window, menu and updates, straight on Win32 |
| `studio` | `paw-studio` checks, previews and installs characters |
| `characters` | the characters built into the program |
| `tools` | scripts that measure, test on the real screen and pack a release |
| `compat` | what earlier versions wrote, to test that nobody loses anything |

Most of the code was written with an AI assistant (Claude), directed and tried out by a person.

## Licence

Copyright (C) 2026 PawsomePointer contributors

[GPL-3.0-or-later](LICENSE). Use it and change it for yourself as you like. If you pass it on, changed or not, free or for money, you must pass on the source code under the same licence. There is no warranty. The source code is at <https://github.com/PaulVio/PawsomePointer>.

The libraries and the typeface it uses keep their own licences: [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).
