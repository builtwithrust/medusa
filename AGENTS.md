# Medusa: instructions for coding agents

A CCTV monitoring app for Dahua NVRs, for Windows 10 and 11, written in Rust: live cameras and recordings, with playback that doesn't lag. The design is in [cctv-monitoring.md](cctv-monitoring.md) and the plan in [implementation-plan.md](implementation-plan.md); read both before any work.

**This repo stands alone.** This file holds all the rules for it. Rules, boards, scripts and names of any other project
on the same computer don't apply here, and nothing here applies to them.

## This repo is public

Everything pushed is readable by everybody, for good. Before every push:

- **Never in the repo, an issue, a commit message or a release:** a real NVR's address, login, serial number or camera
  names, pictures or footage from real cameras, real logs or captures of a real network, a client's name, passwords, keys,
  tokens, names of computers, paths of somebody's own folders, or a mention of any other project or company of the author.
- **Author and committer** are `builtwithrust <builtwithrust@gmail.com>`, set in this repo's own git config. Check it with
  `git config user.email` before the first commit in a new clone.
- Samples, fixtures and screenshots use made-up data only. Recordings used for measuring stay in `/testdata`, which is
  ignored. Measurement reports hold numbers, the model and the firmware, and nothing else from the NVR.
- A `pre-push` hook in the author's clone refuses other authors and a private list of words. Never go around it
  (`--no-verify`). A refusal is a leak that was stopped: remove it from the commits, not only from the last one.

## Written fresh

Medusa is its own work (owner, 2026-12-30).

- **Ideas are welcome** from any viewer, including the one the owner used (owner, 2026-12-30): what a recorder does, which
  traps it has, what a user needs. An idea is a starting point, to be confirmed on a real NVR (task 0.3 of the plan).
- **Nothing is copied:** no code, no names of types, functions or tests, no comments or texts, no layout of files. The
  code is written from the design, this file and the NVR's own answers. And no other viewer is named in the repo, an
  issue, a commit message or a release.
- What Medusa does with an NVR is checked against two places: Dahua's own published description of its HTTP and RTSP
  interface, and what `medusa-probe` sees on a real NVR.
- Libraries (FFmpeg, `retina`, `egui` and the other crates) are used through their public interfaces, with their
  notices in `THIRD-PARTY.md`.

## Work, issues and releases

- **GitHub is the only place for them:** <https://github.com/builtwithrust/medusa>. Issues, planning and releases use what
  GitHub offers. No other board or tracker.
- Every piece of work has an issue. Look for an existing one first. The pull request says `Closes #<n>`.
- **Never commit or push to `main`.** One branch per issue, from the newest `main`: `feature/<n>-<slug>`, or
  `bugfix/<n>-<slug>` for a fix. Push it, open a pull request, squash-merge it on GitHub, delete the branch.
- Never force-push, and never move a tag.
- Commit messages and pull requests have no `Co-Authored-By` or "generated with" lines.
- Every change adds or updates unit tests, and they pass before it reaches `main`. A bug fix starts with a failing test.
- `.github/workflows/build.yml` tests every push and pull request. There is no release yet; the plan's task 8.1 adds it. Never make a release or a tag by hand.

## Rules for the program

The plan's "Global constraints" hold for every change. The ones that protect somebody's NVR:

- **Read only.** Medusa sends the recorder only the calls on its allow-list. It never sets, deletes or restarts anything.
- **One wrong password, then stop.** A refused login is never repeated: a few wrong tries lock the user on the recorder.
- **Passwords** live in Windows Credential Manager only: never in files, logs, addresses or error texts.
- **Video stays in memory.** Nothing is written to disk except the clips and photos the user saves.
- Windows x64 only. No code for other systems.
- Only claim what the code does today, in the README and in the program.
- Say what was tried on a real window and a real NVR, and what was not. Passing tests don't show that the picture is smooth.

## Layout

| Path | What |
| --- | --- |
| `cctv-monitoring.md` | The design |
| `implementation-plan.md` | The plan |
| `crates/medusa-media` | Shared types, later live RTSP |
| `crates/medusa-dahua` | The NVR: API, search, downloads |
| `crates/medusa-cache` | The buffer and the fetcher |
| `crates/medusa-player` | The clock, jumps, decoding |
| `crates/medusa-render` | Direct3D 11 |
| `crates/medusa-app` | The window, `medusa.exe` |
| `crates/medusa-testkit` | Fake NVR and made-up video, for tests |
| `crates/medusa-update` | Release signature check, later |
| `tools/probe` | Measures an NVR |
| `tools/bench` | Checks the targets of the design |

## Build and test

```powershell
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo run -p medusa-app
```
