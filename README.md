# PawsomePointer

A small animal that trots after your mouse pointer, for Windows. [ภาษาไทย](README.th.md)

![The twelve characters: Som, Mek, Muek, Cookie, Pui, Pearl, Khaofang, Carrot, Cocoa, Salapao, Cinnamon and Plathu](docs/images/characters.png)

- **One small file**, under 1 MB. Nothing to install.
- **Light:** about 2 MB of memory, around 1% of the processor at most in its heaviest pose, and 0% while it sleeps ([measurements](docs/measurements.md)).
- **12 characters:** cats, dogs, a rabbit, bears, a red panda, an otter and a fox. Roll a new one from the menu, or write your own as a small text file.
- **Offline:** no network code, no accounts, no tracking.

> PawsomePointer is an independent project. It was inspired by pointer pets such as Cat Cursor, but it is not affiliated with, endorsed by or based on the code of any of them. Its code and characters were made for this project; the animals are drawn by formulas, not from pictures.

## Start

1. Download the zip from [Releases](https://github.com/PaulVio/PawsomePointer/releases/latest).
2. Unpack it into a folder of its own.
3. Open `pawsomepointer.exe`. Windows may warn that it does not know the program, because it is [not signed](#known-limits).

You can also [build it yourself](#build). An animal appears next to the pointer, and a cat's face among the icons at the bottom right of the screen (press ^ next to the clock if you do not see it).

Open the menu by clicking that icon or with **Ctrl+Alt+Shift+P**. The menu is in English, or in Thai if your Windows is; change it under **Language / ภาษา**.

The program keeps `config.toml` and `characters` next to itself, so a folder it may not write to, such as Program Files, will not do.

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

## The menu

The menu has the characters, size, following speed, opacity, a dot or a paw instead of the arrow, fading while you type, hiding from full-screen programs or from screenshots, starting with Windows, the language and the shortcut itself.

![The menu, and what each of its entries does](docs/images/menu.png)

## Your own characters

- **Random:** choose *Random character* in the menu as often as you like, and *Keep this random one* when you do.
- **Written:** one character is one text file of shapes, proportions and colours. The [character guide](docs/CHARACTER_GUIDE.md) shows it step by step in pictures. An AI assistant can follow it too: open this folder in one and describe the animal you want.

## Privacy

- It never connects to anything.
- It does not read what you type. Fading only notices input that is not the mouse, and the shortcut is registered with Windows. While its own menu closes it looks at the Alt key, so that the menu does not open again.
- It writes only in its own folder, except for *Start with Windows*, which is one value in your registry and goes away when you turn it off.

To remove it, turn off *Start with Windows*, quit, and delete the folder.

## Known limits

- **Programs that run as administrator**, some games among them: the animal does not tap when you click there, because Windows does not pass those clicks on.
- **Unsigned:** Windows or a virus scanner may warn about the exe.
- **Tested on one computer:** Windows 11 with two 75 Hz screens. Windows 10, faster screens and real full-screen games have not been tried. It draws at most 80 pictures a second.
- **While the menu is open** the animal stands still.

## If something is wrong

| What you see | Try |
|---|---|
| No animal | Open the menu and see whether *Take a break* is ticked, or whether a program fills the screen. |
| The shortcut does nothing | Click the icon and choose another under *Shortcut for this menu*. |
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

**To give the program to others**, use this instead. A plain build holds the folders of your computer, and so your user name; this one leaves them out, and packs the licences along with it.

```powershell
powershell -ExecutionPolicy Bypass -File tools/release.ps1
```

| Folder | What is in it |
|---|---|
| `core` | skeleton, poses, decisions and drawing; knows nothing of Windows |
| `app` | window, mouse, menu and settings, straight on Win32 |
| `studio` | `paw-studio` checks, previews and installs characters |
| `characters` | the characters built into the program |
| `tools` | scripts that measure, test on the real screen and pack a release |

Most of the code was written with an AI assistant (Claude), directed and tried out by a person.

## Licence

Copyright (C) 2026 PawsomePointer contributors

[GPL-3.0-or-later](LICENSE). Use it and change it for yourself as you like. If you pass it on, changed or not, free or for money, you must pass on the source code under the same licence. There is no warranty. The source code is at <https://github.com/PaulVio/PawsomePointer>.

The libraries it uses keep their own licences: [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).
