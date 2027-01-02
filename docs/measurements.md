# Measurements

Version 0.2.0, 2 January 2027, on an i7-11800H (16 logical processors) with Windows 11 and a 75 Hz screen. The processor is counted as a share of the whole computer; multiply by 16 for a share of one core.

**The animal**, at the normal size (128 px):

| | Goal | Measured |
|---|---|---|
| Private memory | 10 MB at most | 1.7–2.0 MB |
| Processor, heaviest pose (Mek holding on to the pointer) | 1% at most | 0.76% |
| Processor, asleep | under 0.05% | 0.000% |
| Size of the exe | 1.5 MB at most | 1.5 MB |

**The window**, which is a process of its own and ends when it is closed:

| | Goal | Measured |
|---|---|---|
| Private memory | 25 MB at most | 9.9 MB |
| Processor, while the animal in it moves | 2% at most | 1.5% |
| Processor, while it is minimised | 0% | 0.00% |
| Processor, while a slider is pulled | – | 1.6%, and 1.0% for the animal at the pointer |

## By pose

| % of the processor | run | walk | hold | roll | tap | both paws | purr | dizzy | sit | sleep |
|---|---|---|---|---|---|---|---|---|---|---|
| Mek (ragdoll cat, the heaviest) | 0.60 | 0.61 | 0.76 | 0.50 | 0.46 | 0.39 | 0.45 | 0.48 | 0.14 | 0.000 |
| Som (ginger cat) | 0.46 | 0.45 | 0.54 | 0.36 | 0.25 | 0.29 | 0.32 | 0.36 | 0.11 | 0.000 |
| Khaofang (Pomeranian) | 0.72 | 0.60 | 0.65 | 0.50 | 0.41 | – | – | – | 0.11 | 0.000 |
| Plathu (otter) | 0.55 | 0.53 | 0.65 | 0.38 | 0.40 | – | – | – | 0.17 | 0.000 |

The other eight, running and holding on only: 0.38–0.57% and 0.51–0.63%.

**A larger animal costs more.** At the largest size (256 px, four times the area):

| % of the processor | run | hold | sit | sleep | private memory |
|---|---|---|---|---|---|
| Mek | 1.60 | 1.90 | 0.45 | 0.005 | 2.1–2.4 MB |
| Som | 1.41 | 1.65 | 0.40 | 0.010 | 1.9–2.3 MB |

**Smoothness:** 75 pictures a second, the same as the screen, while it runs, walks, holds on and rolls.

## How

- `tools/measure.ps1` repeats one pose for 20 seconds (12 for Khaofang and Plathu, 7 for the other eight), every pose in a process of its own, all at once. Single runs differ by about 0.1.
- `tools/window.ps1` tries every part of the window, and measures it on the way.
- The work Windows itself does to put the picture on the screen is not counted.

## Measured with version 0.1.0 and not again

- **Real use:** over 19 minutes of following, sitting and sleeping it averaged 0.20%.
- **Fast mice:** 125 and 1000 reports a second cost the same, 0.68% and 0.70%.

## Not measured

- Other computers, batteries and the graphics card.
- Screens faster than 75 Hz. It draws at most 80 pictures a second there.
- Other pointer pets, so no claim is made about being lighter than any of them.
