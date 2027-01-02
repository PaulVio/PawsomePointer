# Making characters

For AI assistants, and for people who like to do it themselves. [ภาษาไทย](CHARACTER_GUIDE.th.md)

A character is one `.toml` file. All of them share one skeleton and one set of poses, so there is nothing to draw: you choose shapes, proportions and colours.

The shortest way with an AI assistant: open this folder in it and ask, for example, *"Make a character with docs/CHARACTER_GUIDE.md: a calico cat with yellow eyes and a fluffy tail."* A longer message, ready to copy, is [below](#asking-an-ai-assistant).

## Three ways to a new animal

![Roll one for a quick surprise, let an AI make the animal you have in mind, or write it yourself for full control](images/ways.png)

### Rolling one

![Click Roll, then Again as often as you like, and Keep it when you like one. Below: twelve animals that came up, and how to rename, change or remove one.](images/roll.png)

Click the cat's face next to the clock to open the window, and there **Roll**. The animal changes at once. **Again** rolls another, as often as you like: each new one takes the place of the last random one.

If you like one, click **Keep it**. It is saved as `characters/mine-1.toml`, `mine-2.toml` and so on, and stays on the shelf, under **Mine**. You can rename it with `name` and `name_en` in its file.

To get rid of one, choose it on the shelf and click the bin next to its name. Its file goes to the Recycle Bin. The characters that come with the program have no bin.

The `characters` folder is always next to `pawsomepointer.exe`, wherever that is, and is made when you roll for the first time. If you installed the program, both are in `%LOCALAPPDATA%\Programs\PawsomePointer`; paste that into the address bar of a folder. Only an exe that was just built in this project (`target/release`) uses the project's own `characters/`.

On the command line, `target/release/paw-studio random out/new.toml` only **writes a file**. It shows once you have added it in the window. `random --seed NUMBER` gives the same animal every time.

### Asking an AI assistant

![Pick an AI, tell it what you want or send a photo, ask for changes, and look at the picture before you say yes](images/ask.png)

**One that works in a folder**, such as Claude Code or Cursor: open the folder with `pawsomepointer.exe` and `paw-studio.exe` in it (if you installed them, `%LOCALAPPDATA%\Programs\PawsomePointer`), and send this. Change the list to your own animal, and delete the lines you don't mind about.

```text
Make a character for PawsomePointer.
Follow this guide: https://raw.githubusercontent.com/PaulVio/PawsomePointer/main/docs/CHARACTER_GUIDE.md
paw-studio.exe is in this folder. Use it to check the file and to make the preview.

Animal: calico cat
Body: a little plump
Coat: creamy white
Markings: orange patches
Ears: pointed, dark brown
Tail: fluffy, not too long
Eyes: big and yellow
Extra: a red collar

Choose what I left out, and tell me what you chose.
Show me the preview picture, and install it only after I say yes.
```

**One you chat with**, such as Claude, ChatGPT or Gemini: download [this guide](CHARACTER_GUIDE.md) and attach it. Send the same list, with these lines in place of the first three and the last two:

```text
Make a character for PawsomePointer with the attached guide.
Use only the fields and values in the guide.
Give me the whole .toml file in one code block.
Choose what I left out, and tell me what you chose.
```

Save its answer and add it like `mochi.toml` [below](#writing-it-yourself). If there is a mistake in it, paste the message into the chat. To have the looks improved, attach a picture of it.

**With a photo**, attach it and write *"Make it look like the animal in the photo"* in place of the list. Best is a photo of the whole animal in daylight.

**To change it**, say it in plain words: *"bigger ears"*, *"chubbier, with shorter legs"*, *"grey patches instead of orange"*.

### Writing it yourself

![Save the text as mochi.toml, what each line changes in six steps, how to read a line, adding it in the window, what to do about mistakes, and two commands to check more](images/write.png)

This is the file in the picture. Paste it into Notepad and save it as `mochi.toml` in any folder; under *Save as type* choose *All files*, or Notepad adds `.txt` to the name. Then click **Add** in the window and choose it.

```toml
format = 1
id = "mochi"
name = "โมจิ"
name_en = "Mochi"

[coat]
base = "#FFF1DC"
belly = "#FFFFFF"
nose = "#4A3A36"
pattern = "patches"
pattern_color = "#C98A4B"

[ears]
shape = "floppy"
color = "#A9683A"

[tail]
shape = "curl"

[eyes]
color = "#8A5A33"

[extras]
collar = "#2F9E8F"
```

### All the choices

![The ears, eyes, tails, markings and sizes to choose from, and where each colour goes](images/choices.png)

The rest of this page says the same in more detail. Its commands are for a copy of the project (`target/release/paw-studio`); with the downloaded program, type `.\paw-studio` in its own folder, and leave out `out/`.

## Steps for an AI assistant

1. **Read the wish or look at the photo**, and note 3–5 things that make this animal what it is, such as the shape of its ears, its markings and the colour of its eyes. If you are not sure what the animal looks like, always find real photos first. Look at plush toys of it as well: their proportions are closer to this skeleton than those of the real animal. Use them only to see its features, and do not copy a picture. Choose what the user left open yourself, and say so when you hand it over.
2. **Write a draft** to `out/ID.toml`. Do not put it in `characters/` yet.
3. **Check the file** with `target/release/paw-studio check out/ID.toml`. It must say `ok`, without a `warning` (unless the user wants just that, as with an all-black cat).
4. **Look at it:** `target/release/paw-studio preview out/ID.toml out/ID.png`. Open the picture every time, and go through the list below.
5. **Improve it, three rounds at most.** If it is still not right, tell the user plainly what the skeleton cannot do.
6. **Show the user the picture and wait for a yes.**
7. **Install it** with `target/release/paw-studio install out/ID.toml`, and tell the user to choose it on the shelf in the window, under **Mine**. The command does not overwrite an id that is already there. Use `install --replace` only when the user wants to change that character.

**When the user asks for a change**, change only the fields it needs and leave the rest alone. Preview it again, and say which values you changed. A character that is installed already needs `install --replace`, after the user's yes.

**If you cannot run programs**, as in a chat, write the whole file in one code block, using only the fields and ranges below. Say that you have not seen the picture. Ask the user to save the file as `ID.toml`, click **Add** in the window, and send you the message, if there is one, and a picture of the animal. Then go on from step 5.

If the character is on the screen already, it changes by itself within about a second (two while it sleeps). If there is a mistake in the new file, the old looks stay.

## What to look for in the picture

- **Real size** (the bottom row): you can still tell which animal it is, and see its eyes, on light and on dark.
- **All 3–5 features** you noted can really be seen.
- **Nose and mouth** do not vanish into the colour of the face.
- **From the side and from behind** it is still the same animal, and shows a tail or ears.
- **The outline alone** tells you which animal it is. If not, change the head, neck and body before the markings.
- **Cute:** a big head and big eyes. Do not push several proportions to their limits at once.

The style of this set: big heads, big eyes that are not far apart, a thin white outline, face markings that are one clean shape, no pointed cheeks on a ragdoll, and no visible joints or floating legs.

## All fields

Only `format`, `id` and `name` are required. If a field is misspelled or a value is out of range, `check` names it.

| Field | Values | Default | Effect |
|---|---|---|---|
| `format` | `1` | – | version of the file format |
| `id` | `a-z 0-9 -`, up to 40 | – | name of the file, and what the program remembers |
| `name` | 1–40 characters | – | name in Thai |
| `name_en` | 1–40 characters | same as `name` | name in English; best always given |
| `body.length` | 0.75–1.6 | 1.0 | longer body |
| `body.girth` `body.legs` | 0.75–1.3 | 1.0 | stouter / longer legs |
| `body.neck` | 0–1 | 0 | a neck so thick that head and body become one line, like an otter. Together with `fluff` it becomes a round ball of fur with a tufted edge, like a Pomeranian |
| `head.size` `head.muzzle` | 0.75–1.3 | 1.0 | bigger head / bigger muzzle |
| `head.cheeks` | 0.2–1.3 | 1.0 | wider cheeks; the less, the narrower the head |
| `head.snout` | 0–1 | 0 | muzzle that sticks out, with a bigger nose: dog, fox and otter 0.3–0.5, bear 0.6–0.9 |
| `head.tuck` | 0–1 | 0 | head sunk towards the chest; use it with `body.neck` |
| `head.mouth` | `true` `false` | `true` | `false` draws no mouth in any pose, only the nose |
| `ears.shape` | `pointed` `round` `floppy` `long` `curved` | `pointed` | cat / bear / dog with hanging ears / rabbit / rounded sides, with only the upper rim dark in front, as on a ragdoll |
| `ears.size` | 0.6–1.5 | 1.0 | |
| `ears.spread` | 0.75–1.3 | 1.0 | distance between the ears |
| `ears.low` | 0–1 | 0 | moves the ears down the sides of the head, like an otter |
| `ears.color` | colour | from the pattern | ears of another colour than the head |
| `tail.shape` | `thin` `fluffy` `curl` `stub` `plume` `rudder` `brush` `bushy` | `thin` | thin / fluffy / curled / short tuft / upright plume, like a Pomeranian / thick at the root and stretched out behind, like an otter / thick with a blunt end, like a red panda / long smooth fur, thickest near the tip, like a ragdoll |
| `tail.length` | 0.75–1.3 | 1.0 | |
| `coat.base` `coat.belly` | colour | light grey / white | main colour / colour of the muzzle and chest |
| `coat.pattern` | see the next table | `solid` | |
| `coat.pattern_color` | colour | grey | colour of the markings |
| `coat.fluff` | 0–1 | 0 | long fur round the neck and chest |
| `coat.locks` | 0–1 | 1 | how tufted the edge of the fur is when `neck` and `fluff` are both used. At 0 the fur is long and smooth, the body widens down to the hips and the pointed ears show whole, like a ragdoll |
| `coat.bib` | 0–1.6 | 1.0 | size of the light area on chest and belly |
| `coat.inner_ear` `coat.nose` | colour | pink / orange-red | the blush on the cheeks takes the colour of the nose, or of the inner ear if the nose is dark |
| `eyes.shape` | `big` `bead` | `big` | big eyes / small beads like a plush toy (`eyes.color` then shows only while it is dizzy) |
| `eyes.color` | colour | green | |
| `eyes.size` | 0.4–1.3 | 1.0 | |
| `extras.collar` | colour | none | a collar with a bell |
| `motion.bounce` | 0–1.6 | 1.0 | how much it bounces when it walks and runs |

Colours are written like `"#F2A04E"`.

| Pattern | Looks | Notes |
|---|---|---|
| `solid` | one colour, muzzle and chest in `belly` | |
| `tabby` | stripes, paws in `belly` | |
| `patches` | big patches, one ear in the pattern colour | make `base` the light colour |
| `points` | dark face, ears, paws and tail, like a Siamese | the mask is one wide oval; make `nose` lighter than the face, and add `head.mouth = false` if the mouth looks cluttered |
| `tuxedo` | muzzle, chest and paws in `belly` | does not use `pattern_color` |
| `ragdoll` | white face, a dark patch round each eye, white before the ears | use `fluff` 0.6–0.9; for the plush look add `neck` 1, `locks` 0, `eyes.size` 0.5, `curved` ears and a `bushy` tail |
| `fox` | cheeks and chest in `belly`, ears and socks in the pattern colour, tip of the tail in `belly` | tail `fluffy`, length 1.2 or more |
| `panda` | ears, eye patches, shoulders and legs in the pattern colour | the eyes must be lighter than the patches |
| `redpanda` | brows and ears in `belly`, cheek stripes in `belly` curving down under the chin, belly and legs in the pattern colour, ringed tail | tail `brush` |
| `otter` | lower face and chest in `belly` | does not use `pattern_color`; goes with `rudder` and `ears.low` |

## From a wish or a photo to values

- **Colours:** take them from places in medium light, not from shadows or highlights, then make them a little brighter and stronger. The program adds the shading itself.
- **All white:** use a white with a hint of colour, such as `#F4EEE9`, or the animal melts into its white outline.
- **All black:** use `#1C1A20` for `base`, `belly`, `inner_ear` and `nose`, and give it bright eyes.
- **Proportions:** steps of 0.05–0.15 already show.
- **Dog:** `floppy` + `muzzle` 1.2–1.3 + dark nose + `ears.color` darker than the head.
- **Rabbit:** `long` + `stub` + `muzzle` about 0.85 + short legs + `bounce` 1.3–1.5.
- **Bear:** `round` ears, size 1.3, `low` 0.3 + `stub` + `girth` 1.2 + `snout` 0.9 + cream `belly` + `bead` eyes. With small ears, or a muzzle the colour of the face, it looks like a dog.
- **Pomeranian:** `neck` 1 + `tuck` 0.85 + `fluff` 1 + `plume` + `pointed` ears, size 0.9 + `bead` eyes. If the head stands apart from the body, it looks like a cat with a beard.
- **Otter:** `neck` 1 + `size` 0.75 + `cheeks` 0.2 + `girth` 0.95 + `length` 1.6 + `ears.low` 0.7 + `rudder` + `bead` eyes. The head must not be wider than the shoulders, and the body must be long and slim; short and stout, it looks like a puppy. A thick neck without fluff (`neck` above 0 and `fluff` 0) gives the back a single curve from head to tail by itself.
- **Pictures the user sends** are only for colours and features. If one shows a copyrighted character, offer a new one with a similar feeling instead of copying it.

The skeleton is a four-legged animal with a big head. It cannot make birds, snakes, fish or people, nor horns, wings or clothes. Say so plainly, and offer the closest thing it can do.

## Example: a puppy with floppy ears

The wish "a golden-brown puppy with floppy ears, cream muzzle and chest, a curled tail and a red collar" became [characters/kuki.toml](../characters/kuki.toml). The fluffy white rabbit is in [characters/pui.toml](../characters/pui.toml).
