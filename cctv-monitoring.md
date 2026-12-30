# Medusa: CCTV monitoring app for Dahua NVRs, for Windows

**Status:** restarted 2026-12-30 (owner). This design is **proposed and waits for the owner's approval**; nothing is built.
**Plan:** [implementation-plan.md](implementation-plan.md).
**Name:** "Medusa". The program is `medusa.exe`.
**Repo:** <https://github.com/builtwithrust/medusa>, public. Issues, planning and releases are on GitHub.

Each part says where it comes from: **Owner** (you said it), **Proposed** (a suggestion to correct), **Found** (from public documentation or from looking at another viewer, not tested by us) or **Open**.

## 1. Why (Owner)

- Dahua's own software is hard to use, and alternatives are very hard to find.
- The viewer the owner uses today has the right features, but it lags and hangs, especially in playback.
- It lags in two places: **after clicking the NVR, until its live cameras show**, and **at every start of playback**.

## 2. Goals (Owner)

1. A CCTV monitoring app written in Rust, for Windows only.
2. Dahua NVRs first.
3. Live cameras and recordings.
4. Playback as smooth as it can be made. This is what Medusa is for.
5. **Written fresh.** Medusa is its own work: no code, names, tests or texts taken from another viewer. Ideas from one may be used (owner, 2026-12-30).

## 3. Where the waiting comes from (Found, not measured)

From looking at how the viewer the owner uses today is built. Milestone 0 of the plan measures it on the owner's NVR.

| Where | What happens before a picture shows |
| --- | --- |
| **Clicking the NVR** | The recorder is asked several things one after the other (names, connected cameras, settings). Only then do the cameras open, each with its own connection and login, each waiting for a full picture. The list is not remembered from the last visit, and leaving the live view closes the cameras. |
| **Starting playback** | The day's recordings are searched first. Then each camera opens a new connection, logs in and waits for a full picture. |
| **Every jump and every change of speed** | The connection is closed and a new one opened at the new time. Nothing received is kept. |
| **The NVR goes quiet** | A recording counts as stopped only after many seconds without pictures, and it is not opened again: the picture stands still, then ends. |
| **Several cameras in step** | Each connection is paced by the recorder on its own. A camera that drifts is reopened, and may stay seconds behind. |
| **Fast playback** | From 8x only full pictures are shown. No frame step, no picture while dragging. |

Behind most rows: the viewer shows what the NVR sends, when the NVR sends it. Medusa's answer is in section 6: don't wait for what isn't needed (6.4), and keep the video (6.1).

## 4. First version (Proposed)

### Included

- **Connect** to one or more NVRs by address, user name and password, and list their cameras by name.
- **Live grid** on the sub stream, several named grids. Enlarging a camera switches it to the main stream, with digital zoom.
- **Recordings:** calendar of recorded days, a timeline per camera with events marked, the list of the day's events, jump to the next or previous event.
- **Playback:** jump anywhere, drag along the timeline and see pictures while dragging, step picture by picture, speeds from 0.25x to 16x with no pause when the speed changes.
- **Up to 4 cameras in sync**, on one clock.
- **Save** an MP4 clip without re-encoding, or a photo.
- **Says what it is doing:** a camera that is waiting, reconnecting or refused shows so. The window never stands still.

### Not included

- **Recording.** The NVR keeps doing that.
- **NVR settings.** Medusa changes nothing on the NVR (section 8).
- **Viewing from outside the network**, including Dahua's P2P cloud. Use a VPN.
- **Other brands, Linux, macOS, Android.** Dahua code is in its own part, so another brand could be added.
- **Sound, backwards play, video kept on disk, AI detection.** Listed under "Later" in the plan.

### What would make it a failure

- Playback is no smoother than in the viewer the owner uses today, on the same NVR and PC.
- A picture stands still and the app doesn't say why.
- Medusa changes or deletes anything on the NVR, or locks the user's account with repeated wrong passwords.

## 5. What "smooth" means, in numbers (Proposed)

Milestone 0 measures today's viewer and the NVR first; these targets are then set for real. On the local network, on the owner's PC:

| Action | Target |
| --- | --- |
| **Click an NVR** | its cameras are listed at once, the first live picture within 1 s, a grid of 16 complete within 3 s |
| **Start playback of a camera** | a picture within 1 s; the timeline fills in while the search answers |
| Jump to a time already held | a picture within 100 ms, the exact picture within 250 ms |
| Jump to a time not held | a picture within 1 s (the NVR's own delay sets the floor) |
| Change speed, pause, resume | no pause: the next picture comes on time |
| Drag along the timeline | a new picture at least every 100 ms where video is held, every 500 ms elsewhere |
| Play at 1x for 10 minutes | 99 of 100 pictures shown within one screen refresh of their time |
| 4 cameras in sync | never more than one picture (40 ms) apart |
| The NVR stops sending | "buffering" shown within 2 s, and playback goes on by itself from the same picture |
| The window | answers within 16 ms at all times: no network, disk or decoding work on its thread |
| Live grid of 16 | at most 0.5 s behind, and a dead camera says so within 5 s |

## 6. How it is built (Proposed)

The owner gave the language, the system and the goal. The rest are my calls, with the reason for each.

### 6.1 Playback: the app keeps the video

| | Trade-off |
| --- | --- |
| A. The NVR does it | Each jump or speed change is a request to the NVR, and a wait (section 3). |
| **B. The app buffers (chosen)** | Medusa downloads the recording around the current time faster than it plays, and keeps it in memory. Jumps, dragging, stepping and speed changes inside it never touch the network. More work, and it needs an NVR that sends faster than real time. |
| C. Dahua's NetSDK | Closed, license unclear, and Dahua's own player is what the owner wants to leave. |

B rests on one thing: how fast the owner's NVR hands out a recording over HTTP (`loadfile.cgi`). On some Dahua-family recorders it is about 10 times real time (Found, to confirm). Milestone 0 measures the owner's NVR. If it is too slow or refuses, the fallback is the NVR's RTSP playback feeding the same buffer at the speed the NVR allows.

Parts of B:

- **Buffer:** the recording as the camera made it, grouped from one full picture to the next, indexed by time, in memory up to a limit (1 GB by default).
- **Fetcher:** keeps 30 s behind and 2 minutes ahead of the current time, more at higher speeds. A jump outside starts a new download at once and drops the old one without waiting for it.
- **One clock** for all open cameras. Each shows the picture that belongs to the clock's time, so they can't move apart.
- **Two-step jump:** the nearest full picture first, the exact picture right after.

### 6.2 Video: FFmpeg on the graphics card, drawn with Direct3D 11

| | Trade-off |
| --- | --- |
| **FFmpeg (`avcodec`) with Direct3D 11 decoding, and a software fallback (chosen)** | Gives the app every picture, which 6.1 needs. H.264 and H.265 on any graphics card, or on the processor when the card can't. Three DLLs ship with the app (LGPL). |
| Windows' own decoders (Media Foundation) | Nothing to ship. H.265 needs a Store extension that not every PC has, and there is no fallback. Can be added behind the same interface. |
| GStreamer | A pipeline hides the pictures from the app and is heavy to ship. |
| libmpv | A whole player: quick to start, but its buffer isn't ours to control. |

Pictures stay on the graphics card from decoder to screen.

### 6.3 Interface: egui on the same Direct3D 11 device

| | Trade-off |
| --- | --- |
| **egui, drawn by a small Direct3D 11 painter of our own (chosen)** | All Rust. Video and interface share one device and one frame, so names, marks and the timeline draw over video with no tricks. The look is made with our own theme and widgets. |
| Slint | Rust. Its renderers don't take Direct3D 11 pictures directly; the video would need its own child window. |
| Tauri 2 + web interface | Many videos under a web view are the weak point. |
| Qt | Not Rust. |

If the trial in milestone 0 shows egui in the way, the fallback is the video area as its own child window under any of the others.

### 6.4 Starting fast

For the owner's two lags. Nothing waits for something it doesn't need:

- **The camera list is remembered.** A click on an NVR draws its cameras from the last visit at once, and asks the recorder again in the background.
- **Live cameras open at the click, all together,** without waiting for that answer.
- **Live cameras stay open for a minute** after leaving the live view, so going to the recordings and back shows them at once.
- **Playback starts its download at the click,** at the same moment as the search of the day. The picture shows as soon as it arrives; the timeline fills in when the search answers.
- **A day already searched is remembered** while Medusa is open. Only today is searched again.
- **One login is shared** by everything that asks the recorder a question.

### 6.5 The rest

- **Live video:** the `retina` RTSP library (Rust), over TCP. It can't jump or change speed ([open request](https://github.com/scottlamb/retina/issues/174)), which live doesn't need.
- **Windows only, used fully:** Direct3D 11 decoding, a low-delay swap chain, Credential Manager for passwords, per-monitor DPI. No layer for other systems.
- **Ideas may come from other viewers; code does not.** What Medusa does with the NVR is checked against Dahua's published interface and against what Medusa's measuring tool sees on a real NVR (section 7). Libraries are used through their public interfaces.

## 7. What we know about Dahua NVRs

The owner's NVR is a Dahua, with cameras on H.264 (owner, 2026-12-30). Nothing below is tested on it yet.

What is known before the first test (Found):

| Need | How | Confidence |
| --- | --- | --- |
| Live video | RTSP: `/cam/realmonitor?channel=1&subtype=0` (main) or `subtype=1` (sub) | Good |
| Camera names, model, clock | HTTP `configManager.cgi`, `magicBox.cgi`; a logged-in session of the recorder's web page can read the clock without a new login each time | Good |
| List recordings and events | HTTP `mediaFileFind.cgi`, or the same through the session: 100 files a page; one search stops after about 1000 | Good |
| Download a recording | HTTP `loadfile.cgi?action=startLoad&channel=&startTime=&endTime=&subtype=0`, as a `.dav` stream, about 10 times real time on some recorders | Fair: some users get empty files on newer firmware |
| Play a recording | RTSP: `/cam/playback?channel=1&starttime=2026_11_30_10_15_00&endtime=...` | Good |
| Speed over RTSP | a `Speed` header on PLAY; from 8x the recorder sends only full pictures | Fair, needed only for the fallback |
| Wrong passwords | A few in a row lock the account for a time; each login also writes a line in the recorder's log | Good |

Traps to handle, to confirm in milestone 0:

- **A search returns about 1000 files at most.** A busy camera fills that before the day ends; continue from the last file.
- **A download can start with leftovers:** a few pictures of older footage from the same disk block, told apart by their numbering.
- **The time written inside a picture is the camera's clock,** which can be minutes away from the recorder's.
- **Times are the recorder's local time,** and "today" is the recorder's today.
- Some recorders answer 404 over RTSP for cameras with recent firmware.
- Dahua's private protocol on port 37777 has no maintained open implementation. Not used.

To find out on the NVR itself, in milestone 0 (Open):

1. **How fast does a download arrive,** and how many can run at once? This decides the buffer and how many cameras play in sync.
2. **How long until the first byte and the first full picture** of a download, and of a live stream? Does a live stream start with a full picture?
3. **Does a download start exactly at the time asked for?** And do the times written inside its pictures agree with the recorder's clock?
4. **How is the `.dav` stream laid out?** The reader is written from what the tool sees, and checked against FFmpeg's reading of the same file.
5. **How many files does one search return at most,** and how long does a busy camera's day take?
6. **Does the recorder's web page use a logged-in session** that Medusa could share, instead of logging in for each request? How many lines does a login add to the recorder's log?
7. **Does the sub stream have recordings?**
8. **Does RTSP playback follow a requested speed?** Needed only for the fallback of 6.1.
9. Some users report empty downloads on newer firmware: does this NVR have it?

## 8. Rules Medusa keeps with the NVR (Proposed)

1. **Read only.** Medusa sends only the calls on a fixed list (log in, read names, read the clock, search, download, play). No call that sets anything.
2. **One wrong password, then stop.** No request goes to that recorder again until the user changes the password in Medusa.
3. **Few logins.** One login is reused; nothing logs in on a timer.
4. **Passwords** live in Windows Credential Manager only: not in files, logs or addresses.
5. **Video stays in memory.** Nothing is written to disk except what the user saves.

## 9. Open questions

Answered on 2026-12-30: where Medusa lives (the repo above), where the waiting is (section 1), and the NVR's brand and codec (section 7).

1. **Which NVR model and firmware, and how many cameras?** Read from the NVR in milestone 0.
2. **Which graphics card** does the PC have, and how many screens?
3. **One NVR or several?** Who else will use it?

## 10. Next steps

1. The owner corrects and approves this design.
2. Milestone 0 of the [plan](implementation-plan.md): measure today's viewer and the NVR, and try the video path.
3. Set the numbers of section 5, then build milestone by milestone.

**Needed from the owner for milestone 0:** network access to the NVR and a view-only account on it. The owner gives the login when testing starts. This repo is public: the NVR's address, login, serial number, camera names and pictures never go into it.

## Sources

- Dahua's published description of its HTTP interface (the `cgi-bin` calls) and RTSP addresses
- [retina: request for jump, speed and pause](https://github.com/scottlamb/retina/issues/174)
- [Dahua NVR channels and streams](https://www.smartrtsp.com/guides/dahua-nvr-rtsp-channel-subtype)
- [Empty downloads on a Dahua NVR5216](https://www.ipcamtalk.com/threads/help-not-work-api-request-for-archive-on-dahua-dhi-nvr5216-4ks2.55248)
- [Port 37777 and Dahua's private protocol](https://www.videoexpertsgroup.com/glossary/port-37777)
