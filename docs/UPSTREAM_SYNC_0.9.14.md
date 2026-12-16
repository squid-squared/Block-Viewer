# Aurora Viewer v0.9.12 → v0.9.14 sync

Block was on Aurora `v0.9.12` (PR #97 and its follow-ups #99, #103, #104).
This sync takes Aurora `v0.9.14` (the latest stable tag; the `v0.9.15-beta.*`
tags were left out).

## Method: a three-way merge, not a tree copy

The 0.9.12 sync copied Aurora's tree over Block's and then restored Block's
branding by hand, which took three follow-up PRs. This time only Aurora's
*changes* were applied:

1. `git archive` both tags (`v0.9.12`, `v0.9.14`).
2. Rename paths `aurora` → `block` (every Aurora path maps onto Block's tree).
3. Rename text **word by word, per file, the way Block already names it in
   that file**: a word Block kept (`state.aurora`, `<auroraPose>`,
   `AURORA_UPDATE_ACK`, `.auroraanim`) stays, a word Block renamed is renamed.
   With this, the renamed 0.9.12 matches Block on all but the ~380 files Block
   really changed.
4. Commit the renamed 0.9.12 and 0.9.14 as two throw-away commits and
   cherry-pick the second onto Block: Git merges Aurora's changes into Block's
   files with 0.9.12 as the base. 2,036 files changed; 78 conflicted.

## What was kept from Block

| Area | Decision |
|---|---|
| Updater (`block-updater` feed and package) | Block's: releases verified by their published `.sha256`. Aurora 0.9.14 refuses any release not signed with Aurora's keys; taking that would have stopped every Block update. `signature.rs` is compiled but unused; `install::ended_by_update` (a crash-report fix) is taken. |
| Release, CI and repository scripts, `.github/`, `.claude/`, AGENTS.md, HUMANS.md, docs/UPDATES.md | Block's. Aurora's review-queue, lure-guard and release-signing tooling is its own team's process. Only `scripts/dlss-setup.*` and `scripts/generate-inventory-icons.py` are added. |
| Login and loading stage (`ui/block_bg.rs`) | Block's grid and signal cubes, on Aurora's new signatures; Aurora's December snow falls over it. |
| Login sidebar (`ui/login/chrome.rs`) | Block's destinations panel. |
| Icons | Block's Phosphor set. 27 names Aurora's code now asks for are aliased to the nearest Block icon (`ui/icons.rs`, "Aurora 0.9.14 sync"). |
| Staff marks (`world/staff.rs`) | Block's team list and roles, unchanged. |
| Theme colours, README, news, BRANDING.md, peers, update-policy.json | Block's. |
| Bridge and AO folders | Aurora's rewrite, still accepting the folder and bridge names from before the rename (`#Aurora`, `#Aurora Bridge v1.0`). |
| Translations | Key by key: Block's wording where both have a key, Aurora's new keys added, keys Aurora renamed dropped. |
| Director recording pace | Kept through Aurora's new frame cap (`frame_cap_paced` takes `pace_fps`). |
| Cargo.lock | Aurora 0.9.14's, plus Block's `discord-rich-presence` (and its `uuid 0.8.2`) and reqwest's `blocking` feature, written in Cargo's own order. |
| NOTICE.md | Aurora's "Authors of the ported code" table and licence sections added (credits for the code now in Block), with Block's own asset rows. |

## Not verified here

The sync was prepared without a build (no Windows PC, no crates.io). Every
changed Rust file was parsed and formatted with Block's `rustfmt.toml`, every
translation key the code uses exists, every `include_bytes!` and icon file
exists, and every crate's dependencies match `Cargo.lock`. `check.ps1`, the
demo and the grid test remain (TASKS.md).
