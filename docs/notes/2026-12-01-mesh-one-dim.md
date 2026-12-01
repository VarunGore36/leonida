# Optional one-dimensional indirect mesh records (`LEONIDA_MESH_ONE_DIM`)

Hand port of the `JAXE_MESH_ONE_DIM` rule in eikkapine/jaxe 8a1a3ca (`indirect.rs` and
`indirect/batch.rs`), which jaxe took from Rejaxe f165475. Not a cherry-pick: jaxe is one squashed
commit with no history shared with ours.

## What it does

The console's mesh dispatches are one-dimensional: only the first count says how many groups
run. By jaxe's account the title's terrain tessellation stores its indirect mesh records as
`(n, 0, 0)`. Both of our clamp shaders bounded the second and third counts to at most 1, so such
a record came out as `(n, 0, 0)`, ran no groups, and jaxe saw beaches shaded black.

With `LEONIDA_MESH_ONE_DIM=1`, both clamps (`indirect.rs` and `indirect/batch.rs`) run a mesh
record whose first count is above 0 as `(x, 1, 1)`, whatever its other two counts hold. It is
charged to the list's budget as `x` mesh groups. A record of 0 groups stays empty, and the
existing bound (more than 65,535 groups: empty) comes first, as before. A direct mesh dispatch
already runs as `(x, 1, 1)` (`draw.rs`), so this makes the indirect path match it.

The shaders read a `ONE_DIM` define, 0 when nothing defines it, and `make_from` adds
`#define ONE_DIM 1` only when the switch is on. With it off the clamps compile from the same
text as before.

## Off by default

jaxe turns it on by default. Here it is off: the switch is read once, only the exact value `1`
turns it on, and no profile in `gpu-profiles.json` sets it. It makes mesh groups run that ran
empty before, so it could change a picture or cost card time, and it has not been run in the
game here.

## Tested

- `the_mesh_rule_follows_the_switch`: only `1` turns it on, and only then is a define added.
- `warp_one_dim_mesh_records_run_their_first_count`, on the software adapter, for both clamps:
  `(519, 0, 0)` comes out unchanged and uncharged without the define, and as `(519, 1, 1)`
  charged 519 * 128 with it; `(519, 7, 0)` comes out as `(519, 1, 1)`; `(0, 0, 0)` stays empty.

## Not measured

No run of the game, on any card. Whether it brings back the beaches here is jaxe's account, not
ours. If you see black beaches or missing terrain, try the switch in an opt-in profile in
`gpu-profiles.local.json` and report your card, driver, scene, and a shot with and without it.
