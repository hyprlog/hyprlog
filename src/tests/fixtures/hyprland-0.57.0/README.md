# Real Hyprland socket2 events

227 unmodified socket lines covering **all 45 built-in event names** found in the
installed Hyprland source revision, including legacy/v2 pairs. Captured 2026-12-19.
These are actual compositor output, not examples assembled from documented formats.

- [`events.log`](events.log): the complete captured stream, in arrival order, with
  its trailing newlines, duplicate events, empty fields, and original addresses.
- [`coverage.json`](coverage.json): every event name, all its 1-based capture line
  numbers, an emitter location, version provenance, and the raw file's SHA-256.
  Emitter locations refer to the pinned source revision below, not this repository.

## Version and completeness

The installed binary reports `Hyprland 0.57.0`, commit
`898b2c5bcff5335e96e1de16c539587e5c08eb82`, with a `dirty` build marker.
The emitter inventory was read from that commit's upstream source; coverage was
then checked against the event names actually received from the installed binary.

- [Pinned Hyprland source](https://github.com/hyprwm/Hyprland/tree/898b2c5bcff5335e96e1de16c539587e5c08eb82/src)
- [Pinned wiki event list](https://github.com/hyprwm/hyprland-wiki/blob/bb9e935510ddeb983ae5b64eb3756d3eb94eea76/content/ipc/_index.md)
- Upstream HEAD checked at capture time:
  `4e734b41349341dd8453834a1dcd5ce7406e2129`. Its built-in socket2 emitter
  event-name set is identical: no additional event names to capture.

Two names missing from the current parser outline are present and captured:
`changeworkspaceid` (line 18) and `custom` (line 43).
Conversely, the wiki still lists `ignoregrouplock`, but this source revision has no
built-in emitter for it. No sample was invented for a nonexistent emitter.
Plugin-defined events are outside this inventory.

Coverage means every event **name**, not every possible payload, monitor backend,
screenshare target type, or event ordering.

## How these were collected

A separate instance of the installed Hyprland ran with a temporary Lua config.
Pure headless startup failed in this build, so it used the nested Wayland backend
with two headless outputs, `CAPTURE-A` and `CAPTURE-B`. A separate client copied
socket2 bytes directly to a file. All commands and test clients targeted that
disposable instance, not the user's existing compositor.

Real IPC actions exercised monitor/workspace changes, rename and ID changes,
special workspaces, submaps, window moves, fullscreen, floating, pinning, groups,
group locks, custom events, and config reload. Small disposable Wayland clients
supplied actual windows and protocol requests for:

| Events | Trigger |
| --- | --- |
| `openwindow`, `closewindow`, `activewindow*`, `windowtitle*` | `xdg-shell` windows, title changes, focus changes, and teardown |
| `openlayer`, `closelayer` | Mapping/unmapping a `wlr-layer-shell` surface |
| `bell` | `xdg-system-bell-v1`, both with a window and with a null surface |
| `urgent` | `xdg-activation-v1` token without an input serial, requesting attention |
| `minimized` | `wlr-foreign-toplevel-management` minimize/unminimize requests |
| `screencast*` | A completed `wlr-screencopy` capture of a headless output |
| `activelayout` | A virtual keyboard and its actual XKB keymap |
| `kill` | Interactive IPC kill mode and a virtual-pointer click on a dedicated disposable child window; only that child was killed |

The stream spans two client runs and compositor shutdown. Window addresses may be
reused after a window is destroyed; the capture preserves this. The disposable
compositor and clients were stopped afterward.

## Useful parsing cases already present

| Case | `events.log` lines |
| --- | --- |
| Numbered, named, and special workspace addresses | 12, 36, 28 |
| Workspace display name containing commas, Unicode, and `>>` | 17, 26 |
| Window titles containing commas, Unicode, and `>>` | 70, 71, 81 |
| A requested title newline replaced by a space by the compositor | 81 |
| Empty window title; a long title truncated by the compositor | 200, 202 |
| No active window | 98–99 |
| Opening and closing a special workspace, with empty close fields | 29–32 |
| Missing monitor description, retaining the trailing comma | 4, 54 |
| Submap entry and reset to an empty name | 55–56 |
| Bell with and without a window address | 109–110 |
| Both boolean states | 74–79, 112–113, 118–122, 44–45 |
| Empty config-reload payload | 133 |

Important for the next parsing step:

- Workspace addresses are **strings**, not always integer IDs. For example,
  `createworkspacev2>>capture,capture` and
  `activespecialv2>>special:capture,special:capture,CAPTURE-B`.
  `Event` now preserves these addresses as strings, including on rename.
  `ChangeWorkspaceId` alone retains integer IDs: its emitter only changes
  numbered workspaces.
- `>>` is a separator only at its **first** occurrence. Payloads can contain it.
- Commas are not escaped. A global `split(',')` cannot preserve free-text fields.
  `openwindow` needs its first three commas; `windowtitlev2` its first comma;
  `moveworkspacev2` has a free-text display name between the first and last comma.
  Some other combinations of comma-containing fields are inherently ambiguous
  on this wire protocol; fixtures cannot repair missing escaping.
- Empty payloads and empty trailing fields are meaningful; do not discard them.
- Screencast owner is the literal string `monitor` here, not a numeric enum.
- This is real-event input for future tests, not an implemented parser or
  exhaustive malformed-input test suite.

## Parser tests

`src/tests/parsing.rs` inlines captured inputs and explicit expected `Event`
values. It covers every distinct nonlegacy line, including the 512-byte title;
duplicate occurrences do not need duplicate assertions. Each supported event
type has its own test. The existing legacy-ignore test now uses real inputs for
all 12 legacy names rather than placeholder payloads. Line-number comments refer
to the original `events.log`; tests do not load either fixture file at runtime.

The parser remains a stub, so successful-parse tests are intentionally red.

## Follow-up group-lock probe (2026-12-20)

Started a fresh disposable nested instance of the same installed revision and
connected directly to its socket2 before sending commands. The complete
additional raw capture is [`group-lock-probe.log`](group-lock-probe.log);
[`group-lock-probe.json`](group-lock-probe.json) records commands, replies, and
events received after each command. The original capture and index are unchanged.

Both `hl.config({binds = {ignore_group_lock = ...}})` settings returned `ok` but
emitted no events. `hl.dsp.ignoregrouplock` is absent (Lua reports a nil field).
As positive controls on the same connection, global group locking/unlocking
emitted `lockgroups>>1` / `lockgroups>>0`, followed by a custom marker event.
The instance was stopped after capture; the user's compositor was not targeted.

This agrees with the pinned source: `ConfigValues.cpp:652` defines
`binds:ignore_group_lock`, but there is no `ignoregrouplock` emitter.
`ConfigActions.cpp:1388–1394` emits `lockgroups` from `lockAllGroups`.
Consequently, `IgnoreGroupLock` remains in the enum but has no real-input test.
No `ignoregrouplock` example has been synthesized or relabeled from `lockgroups`.
