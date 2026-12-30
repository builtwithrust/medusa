# Medusa Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to build this plan task by task. Every task follows the steps under "How each task is built".

**Goal:** A Windows-only CCTV monitoring app in Rust for Dahua NVRs: live cameras and recordings, with playback that doesn't lag or hang.

**Architecture:** Medusa downloads the recording around the current time faster than it plays and keeps it in memory, so jumps, dragging, stepping and speed changes never wait for the NVR. One clock drives every open camera. FFmpeg decodes on the graphics card, and the pictures go to the screen through one Direct3D 11 device that also draws the interface.

**Tech stack:** Rust (stable, MSVC), `tokio`, `reqwest` + `digest_auth` (NVR API), `retina` (live RTSP), FFmpeg `avcodec`/`avutil`/`avformat` through `ffmpeg-sys-next` (decoding, MP4), `windows` (Direct3D 11, DXGI, Credential Manager), `winit` + `egui` (interface).

**Spec:** [cctv-monitoring.md](cctv-monitoring.md). Read it first: sections 5 (targets), 6 (choices), 7 (NVR traps) and 8 (rules with the NVR).

**Repo:** <https://github.com/builtwithrust/medusa>, public.

**Status:** written 2026-12-30. Waits for the owner's approval of the design. Nothing is built.

## Global constraints

- **Windows x64 only:** Windows 11 and Windows 10 22H2. No code for other systems, and no layer kept "for later".
- **Rust, except FFmpeg.** FFmpeg ships as LGPL shared DLLs, and its notice and those of the crates are in `THIRD-PARTY.md`.
- **Written fresh.** Ideas may come from other viewers; code, names, tests and texts may not, and no other viewer is named in the repo (`AGENTS.md`). What Medusa does with the NVR is checked against Dahua's published interface and against what `medusa-probe` sees on a real NVR. Libraries are used through their public interfaces.
- **The NVR is read only.** `medusa-dahua` sends only the calls on its allow-list (task 1.1).
- **One wrong password, then stop** (task 1.2). No request repeats a refused login.
- **No network, disk or decoding work on the window's thread.** It only draws and passes commands.
- **Closing a connection never delays opening the next one.**
- **Passwords** only in Windows Credential Manager: never in files, logs, addresses or error texts.
- **Video stays in memory.** Nothing is written to disk except the clips and photos the user saves.
- **Times** are the recorder's clock, as `RecMs` (below). The date inside a `.dav` picture is used as a time only if task 0.5 finds it within a second of the recorder's clock; otherwise times come from the request and the steps between pictures.
- **No Dahua NetSDK, no port 37777, no P2P.**
- **Names:** product "Medusa", program `medusa.exe`, crates `medusa-*`.
- **Every task has a GitHub issue** in its milestone, one branch and one pull request per issue (`AGENTS.md`).
- **The repo is public.** No real NVR address, login, serial number, camera name, picture or footage goes into it. Fixtures and samples are made up. Measurement reports hold numbers, the model and the firmware, and nothing else from the NVR.
- **H.264 first:** it is what the owner's cameras send. H.265 is built and tested with the made-up samples.

## Review focus

The conditions most likely to bite a person using Medusa. Each is pinned by a test in the task named.

The owner's two lags come first. They are targets of design section 5, pinned in tasks 1.4 and 2.4 (clicking the NVR) and 4.5 (starting playback), and measured in task 4.7.

1. **The NVR stops sending in the middle of a download**, with no error and the connection open. Expected: "buffering" within 2 s, the download starts again from the last picture by itself, the window keeps answering. Test in task 4.3.
2. **Ten clicks on the timeline in one second.** Expected: only the last one is fetched and shown; the others leave no download and no login behind. Test in task 4.5.
3. **The playhead reaches a gap, midnight, or the end of today's recording that is still growing.** Expected: it goes to the next recording, goes into the next day, and at the live edge waits for more instead of ending. Tests in task 4.6.
4. **A camera with a long gap between full pictures** (Dahua "Smart Codec", 10 s or more), **or a video the graphics card can't decode** (4K H.265 10 bit). Expected: a full picture at once and the exact one when ready; software decoding with a note on the tile; never a black tile that counts as playing. Tests in tasks 2.2 and 4.4.
5. **A wrong password, a locked account, or no permission on one camera.** Expected: one attempt, a plain message, and the other cameras go on. Test in task 1.2.
6. **The PC sleeps, or the network cable is pulled.** Expected: live cameras say so within 5 s and come back by themselves; playback keeps what it holds. Test in task 2.4.

---

## How each task is built

1. Find or open the task's issue, and make its branch from the newest `main`: `feature/<n>-<slug>`.
2. Write the tests the task lists. Run them and see them fail.
3. Write the code. Run the tests and see them pass, with `cargo test --workspace` and `cargo clippy --workspace -- -D warnings` clean.
4. Tasks with a window also get the manual check the task names, on the real NVR.
5. Push the branch, open a pull request that says `Closes #<n>`, squash-merge it on GitHub when its checks are green, delete the branch.

A task whose tests need the real NVR or a graphics card is marked **(manual)**; everything else runs on any Windows PC against the fake NVR of task 1.1.

## Folder layout

```
medusa/
  AGENTS.md  CLAUDE.md  README.md  LICENSE  CHANGELOG.md  THIRD-PARTY.md
  Cargo.toml  rust-toolchain.toml
  .github/workflows/build.yml tests every push and pull request; later also makes the release
  cctv-monitoring.md          the design
  implementation-plan.md      this file
  docs/measurements/          reports of milestone 0 and of each benchmark run
  crates/
    medusa-media/             shared types, H.264/H.265 helpers, live RTSP
    medusa-dahua/             the NVR: API, search, .dav reader, downloads
    medusa-cache/             the buffer and the fetcher
    medusa-player/            the clock, jumps, decoding
    medusa-render/            Direct3D 11: device, swap chain, video tiles, egui painter
    medusa-app/               the window, settings, passwords  ->  medusa.exe
    medusa-update/            finds a newer release, checks its signature (milestone 8)
    medusa-testkit/           fake NVR and made-up video, for tests only
  tools/
    probe/                    measures an NVR                  ->  medusa-probe.exe
    bench/                    checks the targets of design section 5
  packaging/                  the release zip: FFmpeg DLLs list, license notices
```

Dahua-specific code stays in `medusa-dahua`. The other crates know only the types below.

## Names the crates share

Later tasks use these exactly as written here.

```rust
// medusa-media
/// Milliseconds on the recorder's own clock: its wall time read as if it were UTC, since 1970-01-01.
pub struct RecMs(pub i64);
pub enum Codec { H264, H265 }
/// One picture as the camera encoded it (Annex B). `pts_ms` is `RecMs` for a recording,
/// and milliseconds since the stream opened for live video.
pub struct Frame { pub pts_ms: i64, pub key: bool, pub codec: Codec, pub data: bytes::Bytes }
/// From one full picture up to the next. `frames[0].key` is always true.
pub struct Gop { pub frames: Vec<Frame> }
pub struct Span { pub start: RecMs, pub end: RecMs, pub event: bool }   // end not included
pub enum SourceError { Unreachable, Refused, Locked, Denied, NotFound, Stalled, Protocol(String) }
pub trait RecordingSource: Send + Sync {
    /// Pictures of `channel` from `from`, in order, ending at `to`. Dropping the stream closes it at once.
    fn open(&self, channel: u32, from: RecMs, to: RecMs) -> BoxStream<'static, Result<Frame, SourceError>>;
}

// medusa-dahua
pub struct Endpoint { pub host: String, pub http_port: u16, pub rtsp_port: u16, pub user: String }
pub struct Channel { pub number: u32, pub name: String, pub main: Option<StreamInfo>, pub sub: Option<StreamInfo> }
pub enum StreamKind { Main, Sub }
impl Client {
    pub fn new(endpoint: Endpoint, password: SecretString, guard: Arc<LoginGuard>) -> Self;
    pub async fn device(&self) -> Result<Device, SourceError>;
    pub async fn channels(&self) -> Result<Vec<Channel>, SourceError>;
    pub async fn clock(&self) -> Result<RecMs, SourceError>;
    pub async fn recorded_days(&self, channel: u32, year: i32, month: u32) -> Result<Vec<u32>, SourceError>;
    pub async fn recordings(&self, channel: u32, day: NaiveDate) -> Result<Vec<Span>, SourceError>;
    pub fn live_url(&self, channel: u32, stream: StreamKind) -> String;     // no user name or password in it
}
impl RecordingSource for Client { /* loadfile.cgi + the .dav reader */ }

// medusa-render
impl Device { pub fn new() -> Result<Self, RenderError>; }     // the one Direct3D 11 device: decoding, video and interface
/// A decoded picture that stays on the graphics card.
pub struct Picture { pub pts_ms: i64, pub texture: ID3D11Texture2D, pub slice: u32, pub width: u32, pub height: u32,
                     pub ten_bit: bool, pub full_range: bool, pub matrix: ColorMatrix }
pub enum TileState { Connecting, Playing, Buffering, NoSignal, Refused, Denied, NoRecording }

// medusa-cache
pub struct CamId(pub u32);
impl Cache {
    pub fn new(budget_bytes: usize) -> Self;
    pub fn begin_run(&self, cam: CamId, from: RecMs);      // a new download starts here
    pub fn push(&self, cam: CamId, frame: Frame);
    pub fn gop_at(&self, cam: CamId, t: RecMs) -> Option<Arc<Gop>>;
    pub fn gop_after(&self, cam: CamId, t: RecMs) -> Option<Arc<Gop>>;
    pub fn gop_before(&self, cam: CamId, t: RecMs) -> Option<Arc<Gop>>;
    pub fn held(&self, cam: CamId) -> Vec<(RecMs, RecMs)>;
    pub fn set_playhead(&self, t: RecMs);                  // what is farthest from it is dropped first
}
pub struct Tuning { pub behind_ms: i64, pub ahead_ms: i64, pub stall_ms: u64, pub budget_bytes: usize }
pub struct FetchInput { pub playhead: RecMs, pub rate: f64, pub held: Vec<(RecMs, RecMs)>, pub spans: Vec<Span>,
                        pub fetching: Option<(RecMs, RecMs)>,   // the download now running: where it started, where it reached
                        pub live_edge: Option<RecMs> }           // the recorder's clock, when the day is today
pub enum FetchStep { Keep, Hold, Start { from: RecMs, to: RecMs } }
pub fn plan_fetch(input: &FetchInput, tuning: &Tuning) -> FetchStep;
pub enum FetchEvent { Buffering { cam: CamId, on: bool }, Held { cam: CamId, ranges: Vec<(RecMs, RecMs)> }, Failed { cam: CamId, error: SourceError } }
impl FetcherHandle {
    pub fn open(&self, cam: CamId, source: Arc<dyn RecordingSource>, channel: u32);
    pub fn set(&self, cam: CamId, playhead: RecMs, rate: f64, spans: &[Span]);
    pub fn close(&self, cam: CamId);                        // returns at once
}

// medusa-player
impl Clock {   // every method takes the wall time, so tests need no sleeping
    pub fn new(at: RecMs) -> Self;
    pub fn now(&self, wall: Instant) -> RecMs;
    pub fn play(&mut self, wall: Instant);   pub fn pause(&mut self, wall: Instant);
    pub fn seek(&mut self, to: RecMs, wall: Instant);   pub fn set_rate(&mut self, rate: f64, wall: Instant);
}
pub enum SeekKind { Preview, Exact }        // Preview: the full picture only, while dragging
pub struct CamSpec { pub cam: CamId, pub source: Arc<dyn RecordingSource>, pub channel: u32, pub spans: Vec<Span> }
pub enum Command { Open { cams: Vec<CamSpec>, at: RecMs }, Play, Pause, Seek { to: RecMs, kind: SeekKind }, Rate(f64), Step(i32), Close }
pub enum Event { Position(RecMs), Playing(bool), Buffering { cam: CamId, on: bool }, Held { cam: CamId, ranges: Vec<(RecMs, RecMs)> },
                 NoRecording { cam: CamId }, Software { cam: CamId }, Failed { cam: CamId, error: SourceError }, Ended }
pub trait Decoder: Send {
    fn decode(&mut self, frame: &Frame) -> Result<Vec<Picture>, DecodeError>;
    fn flush(&mut self);
    fn is_hardware(&self) -> bool;
}
```

Who depends on whom: `medusa-media` on nothing of ours; `medusa-dahua` and `medusa-cache` on `medusa-media`; `medusa-render` on nothing of ours; `medusa-player` on `medusa-media`, `medusa-cache` and `medusa-render`; `medusa-app` on all; `medusa-testkit` on `medusa-media` and `medusa-render`.

Starting values of `Tuning`: `behind_ms` 30 000, `ahead_ms` 120 000 times the speed (at least 1), `stall_ms` 2 000, `budget_bytes` 1 GiB for all cameras together. Milestone 0 corrects them.

---

## Milestone 0: measure and prove

Nothing here is product code except `medusa-probe`. It ends with numbers, and with the owner's yes to go on.

### Task 0.1: the repo

- The repo exists with its license, and `AGENTS.md`, this plan and the design are in it.
- The folder layout above with empty crates that build, `rust-toolchain.toml` pinned to the stable in use (1.100 today), `.gitignore` with `/target` and `/testdata` (real recordings used for measuring stay there, on the author's disk only).
- `.github/workflows/build.yml`: `cargo test --workspace` and `cargo clippy --workspace -- -D warnings` on `windows-latest`, for every push and pull request.
- On GitHub: one milestone per milestone of this plan, and an issue per task of milestone 0.
- **Done when:** `cargo build --workspace` passes locally and the workflow is green on the pull request.

### Task 0.2: the bar to beat (manual)

- With the viewer the owner uses today, on the owner's PC and NVR, record the screen at 60 pictures a second and read the times off the recording. The recording stays out of the repo, and the report doesn't name the viewer.
- **The owner's two lags first** (10 tries each): from the click on the NVR to the first live picture and to the last one of the grid; from choosing a camera's recordings to the first picture.
- Then: a jump on the timeline to the first picture, a change of speed to the first picture, how far 4 cameras are apart after 5 minutes, processor and graphics use with 1 and 4 cameras. Write down the steps that end in a hang.
- **Produces:** `docs/measurements/<date>-baseline.md`. These numbers are the bar.

### Task 0.3: `medusa-probe`

- **Files:** `tools/probe/src/main.rs`, and the first pieces of `medusa-dahua` it needs (Digest login, the published `cgi-bin` calls).
- **Commands:** `medusa-probe info`, `search --channel N --day YYYY-MM-DD`, `download --channel N --from ... --seconds 300 [--parallel K] [--subtype 1] [--save]`, `dav <file>`, `rtsp --channel N [--from ...] [--speed 4]`. The password comes from a prompt, never from the command line. Each prints a table in Markdown.
- **It answers the nine questions of design section 7,** and measures: model and firmware; how long each question of the camera list takes; for a live stream, sub and main, the time to the first picture and whether it starts with a full one; for each camera the codec, size, pictures a second and the gap between full pictures; how long a day's search takes and how many files one search returns at most; for a download the time to the first byte and to the first full picture, how many times faster than real time it arrives, and the same with 2, 4 and 8 at once; whether closing one in the middle upsets the next; whether the sub stream has recordings; for RTSP playback the time to the first picture and whether a requested speed of 2, 4 and 8 is followed; how many lines one run adds to the NVR's log.
- **`dav <file>`** prints how a saved download is laid out: where each picture starts and ends, what its header holds, whether the first pictures belong to the time asked for, and how the times inside compare with the recorder's clock. The same file read by FFmpeg (`ffprobe -show_frames`) is the check. Saved downloads stay in `/testdata`.
- **How the recorder's own web page logs in** is read in the browser's developer tools, and written down as a list of calls.
- **Tests:** the table printer and the arithmetic (times faster, gaps) as unit tests. The run itself is **(manual)**.
- **Produces:** `docs/measurements/<date>-nvr.md`. The tables name cameras by number only, and print no address or serial number.

### Task 0.4: the video path, tried (manual, throwaway)

- **Files:** `spikes/render/` (not a workspace member; deleted after the milestone).
- A window that decodes a `.dav` saved by task 0.3 with FFmpeg's Direct3D 11 decoder, draws 1, 4 and 16 copies as tiles with a shader, draws egui buttons and text over them with a painter of our own, and presents with a flip-model swap chain.
- **It measures:** the time between presented frames (the share later than one refresh), processor and graphics use, how many pictures a second one decoder reaches (this bounds the exact jump of review focus 4), and the same with software decoding.
- **It settles:** the exact FFmpeg version and build that `ffmpeg-sys-next` links (and that LLVM is installed for it), whether the decoder's textures can be sampled directly or need a copy, and whether `egui` draws well through our painter.
- **Produces:** `docs/measurements/<date>-render-spike.md`.

### Task 0.5: decide

- Fill these in the design, from the three reports, and have the owner approve:

| Decision | From | If the numbers are bad |
| --- | --- | --- |
| Recordings arrive over HTTP (`loadfile.cgi`) | 0.3: 4x real time or more, no empty files | RTSP playback feeds the buffer; add our own small RTSP client that can ask for a speed as task 4.8 |
| How a picture of a download gets its time | 0.3: the times inside agree with the recorder's clock within a second | the time asked for, plus the steps from picture to picture |
| API calls share a logged-in session | 0.3: the web page's session works for our calls and adds no log lines | HTTP Digest for every call, with its challenge reused |
| How many cameras play in sync | 0.3: downloads at once | start with 2 |
| Sync playback and dragging use the sub stream | 0.3: sub stream recorded | main stream only |
| FFmpeg + Direct3D 11 + egui in one device | 0.4: under 1 in 100 frames late with 16 tiles | video in its own child window |
| The targets of design section 5 | 0.2 and 0.3 | set each at least twice as good as the bar of 0.2, or say why it can't be |

---

## Milestone 1: connect

Ends with: Medusa opens, a recorder is added, its cameras are listed by name.

### Task 1.1: the NVR client and the fake NVR

- **Files:** `crates/medusa-dahua/src/{lib,client,digest,session,allow}.rs`, `crates/medusa-testkit/src/{lib,fake_nvr}.rs`.
- **Produces:** `Client::new`, the private `get(path)`; `FakeNvr::start() -> FakeNvr` with `.url()`, `.requests()`, `.set_password()`, `.add_channel()`, `.add_recording()`, and the switches later tasks use: `.throttle(times_real_time)`, `.first_byte_delay(ms)`, `.stall_after(bytes)`, `.fail_with(status)`.
- HTTP Digest (RFC 7616) with the challenge reused between requests. When task 0.5 chose a shared session, `session.rs` logs in the way the recorder's web page does and logs out when dropped, and Digest stays as the fallback. The recorder is reached directly, never through the system's proxy, and a redirect is not followed: either could carry the login to another host. An answer that doesn't come within 10 s is `Unreachable`.
- `allow.rs` holds the only calls that may be sent: `magicBox.cgi?action=get*`, `configManager.cgi?action=getConfig`, `global.cgi?action=getCurrentTime`, `mediaFileFind.cgi`, `loadfile.cgi?action=startLoad`, and the session's read-only calls listed in task 0.5.
- **Tests:** a Digest answer matches the example of RFC 7616; the challenge is reused (the fake counts logins: 1 for 5 requests); a session logs out when dropped; `a_call_off_the_list_never_leaves` (for `configManager.cgi?action=setConfig` and `magicBox.cgi?action=reboot`); a redirect to another host is not followed.

### Task 1.2: one wrong password, and plain errors

- **Files:** `crates/medusa-dahua/src/guard.rs`, `error.rs`.
- **Produces:** `LoginGuard::{new, may_try, refused, accepted, reset}`; every failure mapped to a `SourceError`.
- **Tests:** `one_refusal_ends_all_logins` (the fake sees exactly 1 login after 20 calls from 8 tasks started together); `reset` after a new password lets one attempt through; a 401 with Dahua's locked answer gives `Locked`, not `Refused`; no permission on channel 3 gives `Denied` for 3 while channel 1 still answers; the password never appears in `Debug` or `Display` of any error or of `Client`.

### Task 1.3: device, cameras, clock

- **Files:** `crates/medusa-dahua/src/{device,channels,clock}.rs`.
- **Produces:** `device`, `channels` (names from `ChannelTitle`, sizes and codecs from `Encode`, cameras without a device left out), `clock`, `live_url`.
- **Tests:** answers in `tests/fixtures/`, in the shape task 0.3 saw but with made-up names, addresses and serial numbers, parse to the expected values; channels are numbered from 1 and sorted; a name with control characters is cleaned; `live_url` holds no user name or password; `clock` parses `2026-12-30 18:41:07` to the right `RecMs`.

### Task 1.4: the window

- **Files:** `crates/medusa-render/src/{device,swapchain,ui_painter}.rs`, `crates/medusa-app/src/{main,app,settings,secrets,recorders_panel}.rs`.
- **Produces:** `Device::new()`, `SwapChain::{new, resize, present}`, `UiPainter::paint(&egui::FullOutput)`; `Settings` saved as `%APPDATA%\Medusa\medusa.json` (recorders without passwords, grids, options) and written in the background; `secrets::{save, load, delete}(recorder_id)` on Credential Manager.
- A side panel with the recorders and their cameras, and a dialog to add, edit and remove a recorder with a "show password" switch. A refused login shows "wrong password" once and waits for the user.
- **The camera list is remembered** in the settings. A click on a recorder draws it in the same frame and asks the recorder again in the background; only a difference redraws the list.
- **Tests:** `a_known_recorder_lists_its_cameras_before_it_answers` (the fake answers after 3 s; the list is there at once and is corrected when a camera was renamed); `Settings` round trip; a damaged file opens as empty and is kept aside as `medusa.json.bad`; two recorders can't share an id; the settings file never holds a password.
- **Manual:** add the owner's NVR, see its camera names, restart and see them again; drag the window between screens of different scaling.

---

## Milestone 2: first pictures, the live grid

Ends with: the cameras of a recorder play live in a grid, and double click enlarges one on the main stream.

### Task 2.1: live video from RTSP

- **Files:** `crates/medusa-media/src/{live,backoff}.rs`, `crates/medusa-testkit/src/{sample,fake_rtsp}.rs`.
- **Produces:** `live::open(url, user, password) -> BoxStream<Result<Frame, SourceError>>` with `retina` over TCP, video only; `Backoff` (1 s doubling to 20 s, each wait moved by up to a quarter at random so cameras don't all retry together, reset once video arrived).
- `medusa-testkit::sample::barcode(codec, frames, gop, fps) -> Vec<Frame>`: a small made-up video whose every picture carries its own number as a row of black and white squares. Generated once with the FFmpeg command line and committed (under 300 KB each for H.264 and H.265). `FakeNvr` gains an RTSP side that sends it over TCP.
- **Tests:** against `FakeNvr`'s RTSP side: frames arrive with rising `pts_ms` and the first is a full picture; 401 gives `Refused` after one try; 404 gives `NotFound`; no data for 5 s gives `Stalled`; `Backoff` gives 1, 2, 4, 8, 16, 20, 20 within its spread.

### Task 2.2: the decoder

- **Files:** `crates/medusa-player/src/decode/{mod,ffmpeg,software}.rs`. All `unsafe` FFmpeg calls stay in `ffmpeg.rs`.
- **Produces:** `Decoder`, `decode::open(codec, &Device) -> Box<dyn Decoder>` which tries Direct3D 11 and falls back to software (pictures uploaded to a texture, so the renderer sees one kind of `Picture`); `medusa-testkit::sample::read_number(&Device, &Picture) -> u32`, which reads the squares of a barcode picture back from the graphics card.
- **Tests:** every picture of the sample decodes and `read_number` gives 0, 1, 2, ... in order, for both codecs, hardware **(manual on machines without one)** and software; `flush` then a full picture decodes cleanly; a damaged picture gives `DecodeError` and the next full picture decodes; a 10 bit H.265 sample decodes with `ten_bit` set; `is_hardware` is false after a forced fallback.

### Task 2.3: video tiles

- **Files:** `crates/medusa-render/src/{tiles,shader,layout}.rs`.
- **Produces:** `layout::grid(count, area) -> Vec<Rect>` and `layout::fit(video_w, video_h, tile) -> Rect` (pure); `Tiles::draw(&[(Rect, Option<&Picture>, TileState)])` with one shader for 8 and 10 bit, limited and full range, BT.601 and BT.709. The state is drawn as text over the tile by egui, with a small "software" mark on a camera decoded by the processor.
- **Tests:** `grid` for 1, 4, 9, 16, 25 and 36 in areas of several shapes; `fit` keeps the shape of the video; a rendered frame of the barcode sample read back from the graphics card has the right squares **(needs a graphics device; runs on the build machine)**.

### Task 2.4: a live camera from end to end

- **Files:** `crates/medusa-player/src/live.rs`, `crates/medusa-app/src/live_view.rs`.
- **Produces:** `LiveCamera::{new, set_stream(StreamKind), latest(wall) -> Option<&Picture>, state()}`: its own network task and decode thread, a small playout delay (the 95th percentile of the arrival jitter, between 50 and 300 ms) so motion is even, reconnecting with `Backoff`.
- **A click on a recorder opens every camera of the grid at once and together,** from the remembered list of task 1.4, without waiting for the recorder's answer about its cameras.
- Enlarging keeps the sub stream on screen until the first main-stream picture is ready. Minimized for 30 s, or 60 s after leaving the live view: the streams close and their video memory is freed. Coming back within that time shows the cameras at once. After sleep or a network change: every stream is opened again at once.
- **Tests:** with `FakeNvr`: `a_click_shows_pictures_without_waiting_for_the_camera_list` (the fake answers its list after 3 s: the first picture is there within 1 s and all 16 within 3 s); going to the recordings and back within 60 s opens no new stream; a stream that stalls shows `NoSignal` within 5 s and `Playing` again after the fake resumes; pictures that arrive in a burst of 10 are shown evenly (their show times differ by one picture step, give or take 5 ms); no picture is shown more than 500 ms after it arrived; switching to main never shows an empty tile; a refused camera is not tried again.
- **Manual:** 16 cameras for 30 minutes: no tile freezes silently; pull the network cable and put it back; let the PC sleep and wake it.

---

## Milestone 3: the recordings of a day

Ends with: pick a camera and a day, and see what was recorded on a timeline. No video yet.

### Task 3.1: search

- **Files:** `crates/medusa-dahua/src/search.rs`.
- **Produces:** `recordings`, `recorded_days`; `merge_spans`.
- A day already searched is kept while Medusa is open; only today is searched again.
- Files are read page by page until a page comes back empty. When a search stops after about 1000 files (design section 7; task 0.3 confirms the number), it continues from the end of its last file. Files are cut at midnight. A file that touches the next (within 1 s) joins it; `event` is true for anything that isn't continuous recording. Today's last file ends at the recorder's clock. The calendar asks in the background, with as few searches as task 0.3 found to work.
- **Tests:** `a_search_cut_short_continues_from_its_last_file` (with the fake's limit at 500 files, 1500 files of one minute give one unbroken span, cut to the day); a file over midnight adds only its part; smaller pages than asked for still give the whole day; a search that fails is an error, not an empty day; a search that never returns an empty page stops after 500 pages with an error; a month's calendar logs in once.

### Task 3.2: the timeline, as arithmetic

- **Files:** `crates/medusa-player/src/timeline.rs`.
- **Produces:** `Timeline::new(spans_per_cam)`, `snap(t) -> Option<RecMs>` (a time in a gap goes to the next recording), `event_after(t)`, `event_before(t)` (the start of the event the playhead is in, or of the one before when the playhead is within its first 2 s of playing time), `skip(t, ms)`, `events() -> Vec<EventRun>`, `View { start, ms_per_px }` with `time_at(x)`, `x_of(t)`, `zoom(at_x, factor)` from 24 hours down to 1 minute across the width.
- **Tests:** each function at its edges: before the first recording, in a gap, at the last millisecond, after the last; events split by the recorder into files come back as one; `time_at(x_of(t))` gives `t` at every zoom; zooming keeps the time under the mouse in place.

### Task 3.3: the recordings view

- **Files:** `crates/medusa-app/src/{recordings_view,timeline_widget,calendar,event_list}.rs`.
- A calendar with recorded days marked; one timeline row per open camera (recording, event, nothing), the time under the mouse, zoom with the wheel, pan by dragging its ruler; the list of the day's events. Searching shows as searching; an error shows on its row with a retry.
- **Tests:** the widget's drawing list for a fixed set of spans and a fixed size matches a saved one (a snapshot test of rectangles, not of pixels).
- **Manual:** a busy camera's day shows whole; today grows each minute without the list jumping.

---

## Milestone 4: smooth playback of one camera

This is what Medusa is for. Ends with: one camera plays, and every target of design section 5 for one camera is met on the fake NVR and on the real one.

### Task 4.1: the `.dav` reader

- **Files:** `crates/medusa-dahua/src/dav.rs`, written from the layout `medusa-probe dav` printed in task 0.3; `crates/medusa-dahua/src/source.rs`; `crates/medusa-testkit/src/dav.rs` (`to_dav(frames) -> Vec<u8>` in that layout, with switches for everything odd that task 0.3 saw in real downloads).
- **Produces:** `dav::Reader::{new(from: RecMs), push(&[u8]) -> Vec<Frame>, finish() -> Vec<Frame>}`; `impl RecordingSource for Client`.
- A frame's time follows the decision of task 0.5: the time written in it, or the time asked for plus the steps from picture to picture, walked over the gaps of the day's `Span`s. Leftovers at the start, pictures of older footage whose numbering doesn't follow (design section 7), are dropped. The reader never holds more than one picture's bytes beyond what it has handed on, and a picture larger than 16 MiB is treated as damage. A long download is asked for in pieces of 10 minutes; a picture that two pieces both hold is handed on once.
- **Tests:** bytes fed one at a time give the same frames as all at once; `pictures_outside_the_time_asked_for_are_dropped`; `times_stay_right_when_the_camera_clock_is_wrong` (only when task 0.5 chose the second way); bytes inside a picture that look like the start of one don't break the reading; a stream cut in the middle of a picture gives every whole picture before it; damage in the middle is skipped up to the next full picture; two pieces that overlap give each picture once; the codec is read from the first full picture. On the author's machine only: the frames of a saved real download match what FFmpeg reads from the same file **(manual)**.

### Task 4.2: the buffer

- **Files:** `crates/medusa-cache/src/{lib,cache,run}.rs`.
- **Produces:** `Cache` as above. Frames of one download form a run; runs that meet are joined; `gop_at` answers only from whole groups (a group is whole when the next full picture, or the end of the span, arrived).
- **Tests:** `gop_at` inside, at both edges and outside what is held; two runs that meet become one range in `held`; over budget, the groups farthest from the playhead go first and never the one under it; a jump back into a dropped stretch reports it as not held; 4 cameras share the budget; pushing and reading from two threads for 10 s loses and duplicates nothing.

### Task 4.3: the fetcher

- **Files:** `crates/medusa-cache/src/{plan,fetcher}.rs`.
- **Produces:** `plan_fetch` (pure), and `Fetcher::spawn(cache: Arc<Cache>, tuning: Tuning) -> (FetcherHandle, Receiver<FetchEvent>)`. Each camera has its own source, so cameras of different recorders play together.
- Rules: keep downloading while the playhead is inside what this download is extending and less than `ahead_ms` is held ahead (`Keep`); stop reading when enough is held (`Hold`; after 20 s of holding, close, and open again when needed); start a new download at the full picture at or before the playhead when it is outside (`Start`), dropping the old stream without waiting. No bytes for `stall_ms`: drop it and `Start` from the last frame held. Three stalls in a row without progress: `Failed`, with a retry every 10 s. `Refused` and `Denied` are never retried.
- **Tests:** `plan_fetch` as a table of cases (inside, ahead full, outside before, outside after, in a gap, at the live edge, at speed 8); **review focus 1:** `a_download_that_stalls_resumes_from_the_last_frame` (the fake stops after 3 MB: `Buffering{on:true}` within 2 s, then frames continue with no gap and none twice); dropping a stream returns in under 10 ms even while the fake holds the connection; a refused download makes exactly one request.

### Task 4.4: the player

- **Files:** `crates/medusa-player/src/{clock,seek,queue,player}.rs`.
- **Produces:** `Clock`; `plan_seek(gop: &Gop, to: RecMs, kind: SeekKind) -> SeekPlan { show_key_first: bool, decode_until: RecMs }`; `Player::spawn(cache, fetcher, fetch_events, device) -> PlayerHandle` with `.send(Command)`, `.events() -> Receiver<Event>` (the fetcher's events are passed on as `Event`s), `.picture(cam, wall) -> Option<Picture>`.
- A decode thread per camera keeps up to 6 pictures ahead of the clock. Each screen refresh shows the newest picture at or before the clock's time. A jump flushes, shows the group's full picture, decodes without showing up to the target, then shows the exact picture. Speeds 0.25, 0.5, 1, 2, 4, 8, 16: a change only changes the clock. When decoding can't keep up with the speed, it goes to full pictures only, and back when it can. `Step(1)` and `Step(-1)` move by one picture while paused; the last 16 decoded pictures are kept so stepping back a few is instant, and further back decodes the group again. When the buffer runs dry the clock stops and `Buffering` is sent; it starts again by itself.
- **Tests:** `Clock` with made-up wall times: pause, play, rate changes and jumps give exact positions; `plan_seek` for the first, a middle and the last picture of a group; with the barcode sample and the software decoder: `Seek{Exact}` to picture 137 shows 137 (and the full picture before it first); `Step(-1)` from 137 shows 136; `Step(-1)` over a group's edge shows the last picture of the group before; at 4x, the numbers shown rise by about 4 per picture step and none goes back; a rate change shows no repeated and no skipped stretch; **review focus 4:** with a group of 250 pictures, the full picture shows within 100 ms and the exact one follows; a camera whose hardware decoder fails goes on in software and sends `Event::Software`.

### Task 4.5: playback in the window

- **Files:** `crates/medusa-app/src/{playback_view,playback_controls,shortcuts}.rs`, and `timeline_widget.rs` for the playhead and the held ranges.
- **Starting playback doesn't wait for the search.** Choosing a camera's recordings sends `Open` at once, for the time asked (or one minute before the recorder's clock, for today), while the day is searched. Until the search answers, the day counts as recorded throughout; when it answers, the timeline is drawn and a playhead that stands in a gap moves to the next recording.
- Click on the timeline jumps (`Exact`); dragging sends `Preview` jumps, at most one per screen refresh and only the newest; letting go sends `Exact`. The timeline shows what is held as a lighter band. Buttons and keys: Space (play, pause), Left and Right (5 s), Shift+Left and Shift+Right (1 minute), `,` and `.` (one picture), PageUp and PageDown (previous and next event), `-` and `+` (speed), Home and End (the day's first and last recording). Shortcuts don't act behind an open dialog.
- Outside what is held, dragging shows full pictures from short downloads of 2 s each, dropped as soon as the mouse moves on; never more than one at a time per camera.
- **Tests:** `playback_shows_a_picture_before_the_search_answers` (the fake answers the search after 5 s and downloads as `lan`: a picture within 1 s, and the timeline drawn after 5 s without the picture stopping); a start in a gap moves to the next recording once the search answers; **review focus 2:** `ten_jumps_in_a_second_fetch_only_the_last` (the fake sees at most 2 downloads and no extra login; the picture shown is the last target's); dragging for 5 s over held video sends `Preview` at most once per refresh; shortcuts are ignored while a dialog is open.
- **Manual:** the steps written down in task 0.2, now in Medusa.

### Task 4.6: the edges of a recording

- **Files:** `crates/medusa-player/src/edges.rs`, tests in `crates/medusa-player/tests/edges.rs`.
- **Review focus 3**, each as a test with the fake NVR: the playhead reaches a gap and continues at the next recording without a pause longer than one second; it passes midnight into the next day, whose spans are searched when the playhead is within 5 minutes of it; it reaches the end of today's recording and waits as "up to date", continuing when the recorder has more (spans of today are searched again each minute through the session, with no new login); it reaches the end of the last recording of a past day and sends `Ended`; a jump into a gap lands on the next recording.

### Task 4.7: the benchmark

- **Files:** `tools/bench/src/main.rs`, `crates/medusa-app/src/stats_overlay.rs` (Ctrl+Shift+D: the picture times, queue, buffer and download speed of each camera).
- **Produces:** `medusa-bench --profile lan|slow [--nvr <address>]`: runs the actions of design section 5 against `FakeNvr` (`lan`: 10x real time, 30 ms to first byte; `slow`: 2x, 400 ms) or the real NVR, and writes `docs/measurements/<date>-bench.md` with each target, the measured value and pass or fail. Through every action it also times the window's thread: 99 of 100 of its frames must take under 16 ms. It exits with an error when a target fails on `lan`.
- It starts with the owner's two lags: the click on a recorder to the first and to the last live picture of a grid of 16, and the start of playback to the first picture.
- **Done when:** every one-camera target passes on `lan`, and the run on the owner's NVR is at least as good as the numbers set in task 0.5. The report sets each number next to the bar of task 0.2.

---

## Milestone 5: cameras in sync

Ends with: up to 4 cameras play on one clock (the number from task 0.5).

### Task 5.1: one clock for all

- **Files:** `crates/medusa-player/src/sync.rs`, changes in `player.rs` and `crates/medusa-cache/src/plan.rs`.
- Every camera shows the picture for the clock's time. The clock stops while a camera that has a recording at this time has no picture for more than 250 ms; after 3 s that camera is marked `Buffering` and the others go on, and it joins again at the clock's time when its video arrives. A camera without a recording at this time shows `NoRecording`. The buffer budget is shared, with the fetch of each camera planned for the same playhead. When task 0.5 found sub-stream recordings, sync playback of 3 or 4 cameras uses them, and a single camera the main stream.
- **Tests:** with 4 barcode samples of different picture rates: at any moment the numbers shown match the clock within one picture of each camera; one camera's fake stalls: the others pause for at most 3 s, then go on, and the stalled one comes back on the same time; a jump moves all four; `medusa-bench` gains the 4-camera target (40 ms).

### Task 5.2: the sync view

- **Files:** `crates/medusa-app/src/playback_view.rs`, `crates/medusa-render/src/zoom.rs`.
- Layouts for 1, 2 and 4 cameras, cameras added by dragging from the side panel, digital zoom per tile (wheel and drag) that stays while the time changes, double click enlarges one.
- **Tests:** `zoom` arithmetic (the point under the mouse stays, limits 1x to 8x, never shows outside the picture).
- **Manual:** 4 cameras that see the same door: a person passes in all four at once.

---

## Milestone 6: save

### Task 6.1: MP4 clips

- **Files:** `crates/medusa-player/src/export.rs`, `crates/medusa-app/src/export_dialog.rs`.
- **Produces:** `export::clip(source, cache, channel, from, to, path, progress, cancel) -> Result<(), ExportError>`: frames from the buffer where held, else downloaded; written with `avformat` without re-encoding, starting at the full picture at or before `from`; written as `<name>.part` and renamed when whole.
- **Tests:** a clip of the barcode sample opens again and holds exactly the pictures from the group of `from` to `to`; cancel leaves no file; too little free space is said before starting; a file name from a camera name with `\ / : * ? " < > |`, control characters, a reserved Windows name such as `CON`, or 300 characters is made safe and keeps the date and time; a download that stalls is resumed as in task 4.3, and the export ends with an error when that gives up.

### Task 6.2: photos

- **Files:** `crates/medusa-render/src/snapshot.rs`.
- **Produces:** `snapshot(&Picture) -> image::RgbImage` at the size of the video, without zoom or overlays; saved as JPEG to the folder in the settings (default `Pictures\Medusa`), from live and from playback.
- **Tests:** a photo of barcode picture 42 reads back as 42, for 8 and 10 bit.

---

## Milestone 7: the live grid, complete

### Task 7.1: grids

- **Files:** `crates/medusa-app/src/{grids,live_view}.rs`.
- Several named grids with their own size and cameras, cameras placed by dragging, switched from tabs above the grid, with Ctrl+Tab and with Ctrl+1 to Ctrl+9; an option shows them in turn, at an interval the user sets from 5 s to 5 minutes; names over the tiles can be hidden; full screen with F11; digital zoom on an enlarged camera (the `zoom` of task 5.2); "open in recordings" from a live camera starts on today.
- **Tests:** the grid model: add, rename, remove, reorder, move a camera, and a grid saved by an older settings file opens.

---

## Milestone 8: the first release

### Task 8.1: the release, made by the workflow

- **Files:** `.github/workflows/build.yml`, `packaging/package.ps1`, `THIRD-PARTY.md`, `packaging/licenses/`.
- When `version` in the root `Cargo.toml` on `main` has no release yet, the workflow builds `medusa-<version>-win-x64.zip` and publishes `v<version>` with the version's section of `CHANGELOG.md` as its text. No release or tag is made by hand.
- The zip holds `medusa.exe`, the three FFmpeg DLLs and the license notices of FFmpeg and of every crate (`cargo about`). A version resource and an icon on the program.
- **Tests:** the packaging script's own: the zip holds exactly the listed files; a version without a changelog section fails the build.
- **Done when:** the zip unpacked on a clean Windows 11 and Windows 10 22H2 opens and plays.

### Task 8.2: logs and about

- **Files:** `crates/medusa-app/src/{log,about}.rs`, `CHANGELOG.md`.
- A log in `%LOCALAPPDATA%\Medusa\logs`, 5 files of 5 MB, with addresses but never a password; an About window with the version, the author, the repo, the licenses and the log folder.
- **Tests:** a log line made from an address with `user:password@` in it holds no password.

### Task 8.3: updates

- Medusa asks GitHub for the newest release and says when there is one. Nothing downloads until the user asks. An update is installed only when its signature is valid for this program and that exact version; the signing key is a secret of the repo, never in it.
- **Files:** `crates/medusa-update/` (no interface in it), `packaging/signer/`.
- **Tests:** a zip with a wrong signature, for another program, or for another version is refused; an update that fails leaves the old version running.

---

## Later, not in the first release

Each is its own issue when the owner asks for it.

- **Backwards play:** decode a group forwards into a pool of pictures and show them in reverse; full rate for one camera, full pictures only for the others.
- **Buffer on disk:** so a stretch watched once is there the next day. Needs a rule for when it is deleted.
- **Sound.**
- **A video wall** across several screens.
- **Other recorder brands**, behind `RecordingSource`.
