# measure-run.ps1 says which shots it missed and how long a run reaches them

`scripts/measure-run.ps1` takes its shots 600 and 1,000 frames after the world's first frame and
closes the game after 330 s. A slow card does not get that far: the
[RTX 4070 tester run](2026-11-30-rtx4070-tester-results.md) (1440p, `base`, opening, 544 ms a frame,
world reached at 56 s) needed about 326 s after the world for 600 frames and got no shot. The
summary then had an empty `shots` line and nothing that said why.

## What changed

- `summary.txt` has a new line, `shots_missed`. Each shot that is not there is listed with one of:
  `-Seconds <n>`, the run length that reaches it; `not written`, when the run was long enough and
  the picture is still missing; `the world was not reached`.
- When a longer run would have reached a shot, the script ends with a warning that names the
  `-Seconds` to run it again with.
- The length is worked out from the run itself: the seconds the world took to start, plus the
  shot's frames at the median frame time of every frame line from the world on, plus a tenth,
  rounded up to 10 s.

No switch: the script takes the same shots and measures the same window as before.

## Measured

No run of the game. The new lines were run alone with figures from the notes:

| Case | `shots_missed` |
|---|---|
| RTX 4070 note: world at 56 s, 544 ms a frame, 330 s run, no shots | `world-600 (-Seconds 430), world-1000 (-Seconds 660)` |
| RTX 3080 note: world at 66 s, 80 ms a frame, both shots there | empty |
| the same with only `world-600.png` there | `world-1000 (not written)` |
| no frame line of 500 draws or more | both `the world was not reached` |

Not checked: a real run on a slow card with the `-Seconds` the script names.
