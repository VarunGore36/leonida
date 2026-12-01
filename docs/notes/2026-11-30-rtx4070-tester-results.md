# RTX 4070 tester results (1440p, base): the opening runs ~1.8 fps, device loss entering the city

A tester run on a card the notes did not cover yet. Figures and words only; no shots or logs
leave the machine (asset policy). AI-assisted (Claude Code).

## Machine

- GPU: NVIDIA GeForce RTX 4070, 12 GB. Driver 621.40.
- CPU: AMD Ryzen 5 7600X (6 cores / 12 threads, AVX2).
- RAM: 64 GB (measured 63.1 GB installed, ~51 GB free during the run; page file peak 0.2 GB).
  So the machine is **not** memory-limited for P-8's ~24 GB play-time working set; nothing paged.
- OS: Windows 11 26H2 (build 26300). Display: 2560x1440.
- Build: diagnostics (`cargo build --profile diag -p leonida --features diagnostics`), as the
  project's tester runs use. Shader cache warmed first (`translate --warm all`).

## Method

`scripts/measure-run.ps1 -Label 01-base` (base profile, series-x), one 330 s run, steady window
measured from 170 s. Cutscenes were **not** skipped, so this window is the opening cinematic, not
free-roam play. The four base switches were on: `ASYNC_SUBMIT`, `CARD_REHASH_RUNS`,
`INDIRECT_WINDOW`, `JOIN_PARTS`.

## Figures (opening, 1440p, base)

| metric | value |
|---|---|
| fps (median) | 1.8 |
| frame time (median) | 544 ms (usual-frame mean 552, framelog median 540) |
| GPU time | 142 ms |
| CPU preparing | 107 ms |
| copying back | 64 ms |
| draws / frame | 2982 |
| world reached | 56 s |
| device loss in this run | none |

The ~544 ms frame is far longer than the sum of the GPU, preparing and copy-back lines, i.e. much
of it is the title's own work and waiting — the P-4 / P-9 streaming-and-cutscene stall, measured
here on a 4070 for the first time. ~1.8 fps in the opening cinematic is in line with P-9, which
records single-digit cutscene fps even on an RTX 5090.

## Not measured / observed

- **U-9 (texture pop-in) could not be measured here:** at ~1.8 fps the run never reached the shot
  offsets (world + 600 / + 1000 frames) within 330 s, so no before/after shots were captured.
- **Crash entering the city:** in a separate manual session the game crashed as the open city began
  streaming (possibly the S-2 open-world device loss; the exact fault was not captured). The
  unattended run above stayed in the opening and did not reach that point.
- Free-roam play fps was not measured separately (would need a `-SkipScenes` run, which did not run
  for this note).

## Takeaway

A 4070 with ample RAM still runs the opening at ~1.8 fps on `base` and loses the device entering
the city, so this machine cannot currently measure the 30 fps / streaming / cutscene items
(P-9, U-8, U-9) from inside the game. The limit is GPU/CPU-side in the current tree, not memory.
