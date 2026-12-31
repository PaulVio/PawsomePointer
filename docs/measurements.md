# Measurements

31 December 2026, on an i7-11800H (16 logical processors) with Windows 11 and a 75 Hz screen, animal at medium size (128 px). The processor is counted as a share of the whole computer; multiply by 16 for a share of one core.

| | Goal | Measured |
|---|---|---|
| Private memory | 10 MB at most | 1.5–2.0 MB |
| Processor, heaviest pose (Mek holding on to the pointer) | 1% at most | 0.80% on a quiet computer, 0.98–1.06% on a busier one |
| Processor, asleep | under 0.05% | 0.000% |
| Size of the exe | 1.5 MB at most | 945 KB |

In real use, over 19 minutes of following, sitting and sleeping, it averaged **0.20%**.

## By pose

| % of the processor | run | walk | hold | roll | tap | both paws | purr | dizzy | sit | sleep |
|---|---|---|---|---|---|---|---|---|---|---|
| Mek (ragdoll cat, the heaviest) | 0.66 | 0.55 | 0.80 | 0.52 | 0.46 | 0.45 | 0.45 | 0.54 | 0.15 | 0.000 |
| Som (ginger cat) | 0.48 | 0.46 | 0.56 | 0.36 | 0.35 | 0.27 | 0.32 | 0.36 | 0.12 | 0.000 |
| Khaofang (Pomeranian) | 0.65 | 0.57 | 0.62 | 0.48 | 0.36 | – | – | – | 0.13 | 0.000 |
| Plathu (otter) | 0.61 | 0.60 | 0.61 | 0.40 | 0.35 | – | – | – | 0.17 | 0.000 |

The other eight, running and holding on only: 0.42–0.54% and 0.47–0.61%.

- **Smoothness:** 75 pictures a second, the same as the screen, while it runs, walks, holds on and rolls.
- **Fast mice:** 125 and 1000 reports a second cost the same, 0.68% and 0.70%.

## How

- `tools/measure.ps1` repeats one pose for 20–25 seconds (8 for the other eight), every pose in a process of its own, all at once. Single runs differ by about 0.1.
- The table and the real use were measured just before the project got its present name. Since then only names and the length of three poses changed. Both versions were then run side by side, twice, on a busier computer: holding on took 1.05 and 1.12% before, 0.98 and 1.06% after.
- The work Windows itself does to put the picture on the screen is not counted.

## Not measured

- Other computers, batteries and the graphics card.
- Screens faster than 75 Hz. It draws at most 80 pictures a second there.
- Other pointer pets, so no claim is made about being lighter than any of them.
