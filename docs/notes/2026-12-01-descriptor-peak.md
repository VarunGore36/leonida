# R-1 adjacent: measuring how far the title reaches into its view heap

The host's shader-visible view heap is capped at 1,000,000 descriptors on this
NVIDIA card (`probe_view_limit`), but the title's own heap is larger (about
1.25 M). Descriptors past the host's `fitted` limit read a null slot, which is
one possible source of missing surfaces. To decide whether a compaction scheme
(packing the title's used slots into the host cap) could ever help, this adds a
diagnostic and records what a world run shows.

## Diagnostic

`PEAK_TITLE_SLOT` (diagnostics builds only): the highest title view-heap slot
index the title has written a view to, by `fetch_max` in `note_buffer`, printed
in the frame line as "highest title view-heap slot written". Off in release
builds (gated on the `diagnostics` feature), so no cost there.

## What a world run shows (RTX 5070, first gameplay room)

- Highest title slot written: 737,854 — essentially exactly the host's `fitted`
  limit (`null - extra` = 1,000,000 - 262,144 = 737,856). The near-exact match
  means the host mirrors title slots only up to `fitted`; the title's true peak
  (it sized its heap at ~1.25 M) is almost certainly higher and clamped there.
- Raw view clamp past the end: SRV and UAV both zero. No buffer view that a
  shader picks by a computed index reached past the cap in this scene.
- The texture queue held about 40,000 slots in the first gameplay area: the
  concurrent live descriptor set is far below the 1 M cap. Cumulative placed
  slots were about 2.7 M, i.e. heavy re-use of a small working set (streaming),
  not 2.7 M live at once.
- Captured frames rendered correctly: no visible missing surface in the
  reachable scenes.

## What this means for compaction

The concurrent live set is small (~40 K), so a dense remap of the title's used
slots into the host cap is *feasible* in principle, and the title does reach the
clamp, so some high-slot descriptors are being dropped (invisible in reachable
scenes). But the fix is large: every shader indexes the view heap by the title's
own slot number, and the host cannot address beyond 1 M at all, so supporting
the title's high indices needs a per-access index indirection in the shaders —
a multi-week renderer change with real device-loss risk. The open-world scenes
where the drop would actually show are not reachable by an unattended opening
run, so a fix could not be validated here either.

Verdict: feasible but out of scope for a single change; recorded, not
implemented. This note ships only the measuring diagnostic.

## Not measured

The title's true peak slot (above the clamp) and the open-world live set are not
measured; the instrumentation sits after the host's mirror clamp, and the heavy
scenes are not reached unattended.
