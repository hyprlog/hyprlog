use crate::events::{Event, WindowAddress};
use crate::parsing::parse_event;

// Inputs are verbatim socket lines from fixtures/hyprland-0.57.0/events.log.
// Comments cite its 1-based line numbers, indexed by coverage.json. No fixtures
// are loaded at test runtime; inputs and expectations stay visible together.
// IgnoreGroupLock has no real example: this Hyprland revision has no emitter.
// See fixtures/hyprland-0.57.0/README.md for the isolated-instance probe.

fn assert_parses(input: &str, expected: Event) {
    assert_eq!(parse_event(input.to_owned()), Some(expected), "{input:?}");
}

fn window_address(address: &str) -> WindowAddress {
    WindowAddress {
        address: address.to_owned(),
    }
}

#[test]
fn ignore_v1_events() {
    // Lines 13, 9, 72, 53, 3, 1, 15, 25, 29, 86, 118, 69.
    for input in [
        "workspace>>901",
        "focusedmon>>CAPTURE-A,2",
        "activewindow>>hyprlog-capture-a,Real fixture, α >> original",
        "monitorremoved>>WAYLAND-1",
        "monitoradded>>CAPTURE-A",
        "createworkspace>>2",
        "destroyworkspace>>2",
        "moveworkspace>>902,CAPTURE-B",
        "activespecial>>special:capture,CAPTURE-B",
        "movewindow>>5f0843658e00,911",
        "screencast>>1,monitor",
        "windowtitle>>5f0843658e00",
    ] {
        assert_eq!(parse_event(input.to_owned()), None, "{input:?}");
    }
}

#[test]
fn parse_workspace() {
    // Lines 14, 38, 60, 66.
    for (input, id, name) in [
        ("workspacev2>>901,901", "901", "901"),
        ("workspacev2>>capture,capture", "capture", "capture"),
        ("workspacev2>>905,905", "905", "905"),
        ("workspacev2>>910,910", "910", "910"),
        ("workspacev2>>911,911", "911", "911"), // Line 91.
    ] {
        assert_parses(
            input,
            Event::Workspace {
                workspace_id: id.into(),
                workspace_name: name.into(),
            },
        );
    }
}

#[test]
fn parse_focused_mon() {
    // Lines 10, 22, 42, 166.
    for (input, monitor, id) in [
        ("focusedmonv2>>CAPTURE-A,2", "CAPTURE-A", "2"),
        ("focusedmonv2>>CAPTURE-B,3", "CAPTURE-B", "3"),
        ("focusedmonv2>>WAYLAND-1,1", "WAYLAND-1", "1"),
        ("focusedmonv2>>CAPTURE-A,911", "CAPTURE-A", "911"),
    ] {
        assert_parses(
            input,
            Event::FocusedMon {
                monitor_name: monitor.into(),
                workspace_id: id.into(),
            },
        );
    }
}

#[test]
fn parse_active_window() {
    // Lines 73, 101, 144, 176, 99. Empty payload means no focused window.
    for (input, address) in [
        ("activewindowv2>>5f0843658e00", Some("5f0843658e00")),
        ("activewindowv2>>5f08436f6af0", Some("5f08436f6af0")),
        ("activewindowv2>>5f08436454f0", Some("5f08436454f0")),
        ("activewindowv2>>5f08436e2c70", Some("5f08436e2c70")),
        ("activewindowv2>>", None),
    ] {
        assert_parses(
            input,
            Event::ActiveWindow {
                window_address: address.map(window_address),
            },
        );
    }
}

#[test]
fn parse_fullscreen() {
    // Lines 74–75.
    for (input, is_fullscreen) in [("fullscreen>>1", true), ("fullscreen>>0", false)] {
        assert_parses(input, Event::Fullscreen { is_fullscreen });
    }
}

#[test]
fn reject_invalid_fullscreen() {
    assert_eq!(parse_event("fullscreen>>2".to_owned()), None);
    assert_parses(
        "fullscreen>>1",
        Event::Fullscreen {
            is_fullscreen: true,
        },
    );
}

#[test]
fn parse_monitor_removed() {
    // Line 54. The trailing empty description is part of the captured input.
    assert_parses(
        "monitorremovedv2>>0,WAYLAND-1,",
        Event::MonitorRemoved {
            monitor_id: 0,
            monitor_name: "WAYLAND-1".into(),
            monitor_description: "".into(),
        },
    );
}

#[test]
fn parse_monitor_added() {
    // Lines 4, 8, 132.
    for (input, id, name) in [
        ("monitoraddedv2>>1,CAPTURE-A,", 1, "CAPTURE-A"),
        ("monitoraddedv2>>2,CAPTURE-B,", 2, "CAPTURE-B"),
        ("monitoraddedv2>>0,WAYLAND-1,", 0, "WAYLAND-1"),
    ] {
        assert_parses(
            input,
            Event::MonitorAdded {
                monitor_id: id,
                monitor_name: name.into(),
                monitor_description: "".into(),
            },
        );
    }
}

#[test]
fn parse_create_workspace() {
    // Lines 2, 6, 12, 28, 36, 58, 64, 85, 130.
    for (input, id, name) in [
        ("createworkspacev2>>2,2", "2", "2"),
        ("createworkspacev2>>3,3", "3", "3"),
        ("createworkspacev2>>901,901", "901", "901"),
        (
            "createworkspacev2>>special:capture,special:capture",
            "special:capture",
            "special:capture",
        ),
        ("createworkspacev2>>capture,capture", "capture", "capture"),
        ("createworkspacev2>>905,905", "905", "905"),
        ("createworkspacev2>>910,910", "910", "910"),
        ("createworkspacev2>>911,911", "911", "911"),
        ("createworkspacev2>>1,1", "1", "1"),
    ] {
        assert_parses(
            input,
            Event::CreateWorkspace {
                workspace_id: id.into(),
                workspace_name: name.into(),
            },
        );
    }
}

#[test]
fn parse_destroy_workspace() {
    // Lines 16, 24, 34, 40, 52, 68, 128, 139, 227.
    for (input, id, name) in [
        ("destroyworkspacev2>>2,2", "2", "2"),
        ("destroyworkspacev2>>3,3", "3", "3"),
        (
            "destroyworkspacev2>>special:capture,special:capture",
            "special:capture",
            "special:capture",
        ),
        (
            "destroyworkspacev2>>902,capture, α >> title",
            "902",
            "capture, α >> title",
        ),
        ("destroyworkspacev2>>1,1", "1", "1"),
        ("destroyworkspacev2>>905,905", "905", "905"),
        ("destroyworkspacev2>>910,910", "910", "910"),
        ("destroyworkspacev2>>911,911", "911", "911"),
        ("destroyworkspacev2>>capture,capture", "capture", "capture"),
    ] {
        assert_parses(
            input,
            Event::DestroyWorkspace {
                workspace_id: id.into(),
                workspace_name: name.into(),
            },
        );
    }
}

#[test]
fn parse_move_workspace() {
    // Lines 26, 48. Preserve the free-text name between first and last commas.
    for (input, id, name, monitor) in [
        (
            "moveworkspacev2>>902,capture, α >> title,CAPTURE-B",
            "902",
            "capture, α >> title",
            "CAPTURE-B",
        ),
        ("moveworkspacev2>>1,1,CAPTURE-A", "1", "1", "CAPTURE-A"),
    ] {
        assert_parses(
            input,
            Event::MoveWorkspace {
                workspace_id: id.into(),
                workspace_name: name.into(),
                monitor_name: monitor.into(),
            },
        );
    }
}

#[test]
fn parse_rename_workspace() {
    // Line 17.
    assert_parses(
        "renameworkspace>>901,capture, α >> title",
        Event::RenameWorkspace {
            workspace_id: "901".into(),
            new_name: "capture, α >> title".into(),
        },
    );
}

#[test]
fn parse_change_workspace_id() {
    // Line 18. This event changes numbered IDs, not workspace names.
    assert_parses(
        "changeworkspaceid>>901,902",
        Event::ChangeWorkspaceId {
            old_workspace_id: 901,
            new_workspace_id: 902,
        },
    );
}

#[test]
fn parse_active_special() {
    // Lines 30, 32. Closing clears both optional workspace fields.
    assert_parses(
        "activespecialv2>>special:capture,special:capture,CAPTURE-B",
        Event::ActiveSpecial {
            workspace_id: Some("special:capture".into()),
            workspace_name: Some("special:capture".into()),
            monitor_name: "CAPTURE-B".into(),
        },
    );
    assert_parses(
        "activespecialv2>>,,CAPTURE-B",
        Event::ActiveSpecial {
            workspace_id: None,
            workspace_name: None,
            monitor_name: "CAPTURE-B".into(),
        },
    );
}

#[test]
fn parse_active_layout() {
    // Line 120.
    assert_parses(
        "activelayout>>hl-virtual-keyboard-python3.14,English (US)",
        Event::ActiveLayout {
            keyboard_name: "hl-virtual-keyboard-python3.14".into(),
            layout_name: "English (US)".into(),
        },
    );
}

#[test]
fn parse_open_window() {
    // Lines 71, 97, 142, 172, 213. These inputs have comma-free workspace/class
    // fields, so splitting the first three commas preserves the title.
    for (input, address, workspace, class, title) in [
        (
            "openwindow>>5f0843658e00,910,hyprlog-capture-a,Real fixture, α >> original",
            "5f0843658e00",
            "910",
            "hyprlog-capture-a",
            "Real fixture, α >> original",
        ),
        (
            "openwindow>>5f08436f6af0,911,hyprlog-capture-b,Second real fixture",
            "5f08436f6af0",
            "911",
            "hyprlog-capture-b",
            "Second real fixture",
        ),
        (
            "openwindow>>5f08436454f0,910,hyprlog-capture-a,Real fixture, α >> original",
            "5f08436454f0",
            "910",
            "hyprlog-capture-a",
            "Real fixture, α >> original",
        ),
        (
            "openwindow>>5f08436e2c70,911,hyprlog-capture-b,Second real fixture",
            "5f08436e2c70",
            "911",
            "hyprlog-capture-b",
            "Second real fixture",
        ),
        (
            "openwindow>>5f08436454f0,911,hyprlog-disposable-kill-target,Disposable fixture target",
            "5f08436454f0",
            "911",
            "hyprlog-disposable-kill-target",
            "Disposable fixture target",
        ),
    ] {
        assert_parses(
            input,
            Event::OpenWindow {
                window_address: window_address(address),
                workspace_name: workspace.into(),
                window_class: class.into(),
                window_title: title.into(),
            },
        );
    }
}

#[test]
fn parse_close_window() {
    // Lines 123, 124, 203, 206.
    for (input, address) in [
        ("closewindow>>5f0843658e00", "5f0843658e00"),
        ("closewindow>>5f08436f6af0", "5f08436f6af0"),
        ("closewindow>>5f08436e2c70", "5f08436e2c70"),
        ("closewindow>>5f08436454f0", "5f08436454f0"),
    ] {
        assert_parses(
            input,
            Event::CloseWindow {
                window_address: window_address(address),
            },
        );
    }
}

#[test]
fn parse_kill() {
    // Line 218.
    assert_parses(
        "kill>>5f08436454f0",
        Event::Kill {
            window_address: window_address("5f08436454f0"),
        },
    );
}

#[test]
fn parse_move_window() {
    // Lines 87, 158.
    for (input, address) in [
        ("movewindowv2>>5f0843658e00,911,911", "5f0843658e00"),
        ("movewindowv2>>5f08436454f0,911,911", "5f08436454f0"),
    ] {
        assert_parses(
            input,
            Event::MoveWindow {
                window_address: address.into(),
                workspace_id: "911".into(),
                workspace_name: "911".into(),
            },
        );
    }
}

#[test]
fn parse_open_layer() {
    // Line 114. The comma is part of the namespace.
    assert_parses(
        "openlayer>>hyprlog-capture, α",
        Event::OpenLayer {
            namespace: "hyprlog-capture, α".into(),
        },
    );
}

#[test]
fn parse_close_layer() {
    // Line 115.
    assert_parses(
        "closelayer>>hyprlog-capture, α",
        Event::CloseLayer {
            namespace: "hyprlog-capture, α".into(),
        },
    );
}

#[test]
fn parse_submap() {
    // Lines 55–56. Reset is an empty payload, not the literal name "reset".
    assert_parses(
        "submap>>capture",
        Event::Submap {
            submap_name: Some("capture".into()),
        },
    );
    assert_parses("submap>>", Event::Submap { submap_name: None });
}

#[test]
fn parse_change_floating_mode() {
    // Lines 76, 79, 147, 150.
    for (input, address, is_floating) in [
        ("changefloatingmode>>5f0843658e00,1", "5f0843658e00", true),
        ("changefloatingmode>>5f0843658e00,0", "5f0843658e00", false),
        ("changefloatingmode>>5f08436454f0,1", "5f08436454f0", true),
        ("changefloatingmode>>5f08436454f0,0", "5f08436454f0", false),
    ] {
        assert_parses(
            input,
            Event::ChangeFloatingMode {
                window_address: window_address(address),
                is_floating,
            },
        );
    }
}

#[test]
fn parse_urgent() {
    // Lines 111, 186.
    for (input, address) in [
        ("urgent>>5f0843658e00", "5f0843658e00"),
        ("urgent>>5f08436454f0", "5f08436454f0"),
    ] {
        assert_parses(
            input,
            Event::Urgent {
                window_address: address.into(),
            },
        );
    }
}

#[test]
fn parse_screencast() {
    // Lines 119, 122. Owner is the literal string "monitor".
    for (input, state) in [
        ("screencastv2>>1,monitor,CAPTURE-A", true),
        ("screencastv2>>0,monitor,CAPTURE-A", false),
    ] {
        assert_parses(
            input,
            Event::Screencast {
                state,
                owner: "monitor".into(),
                name: "CAPTURE-A".into(),
            },
        );
    }
}

#[test]
fn parse_window_title() {
    // Lines 70, 81, 96, 141, 152, 171, 200, 212.
    for (input, address, title) in [
        (
            "windowtitlev2>>5f0843658e00,Real fixture, α >> original",
            "5f0843658e00",
            "Real fixture, α >> original",
        ),
        (
            "windowtitlev2>>5f0843658e00,Changed, α >> title second line",
            "5f0843658e00",
            "Changed, α >> title second line",
        ),
        (
            "windowtitlev2>>5f08436f6af0,Second real fixture",
            "5f08436f6af0",
            "Second real fixture",
        ),
        (
            "windowtitlev2>>5f08436454f0,Real fixture, α >> original",
            "5f08436454f0",
            "Real fixture, α >> original",
        ),
        (
            "windowtitlev2>>5f08436454f0,Changed, α >> title second line",
            "5f08436454f0",
            "Changed, α >> title second line",
        ),
        (
            "windowtitlev2>>5f08436e2c70,Second real fixture",
            "5f08436e2c70",
            "Second real fixture",
        ),
        ("windowtitlev2>>5f08436454f0,", "5f08436454f0", ""),
        (
            "windowtitlev2>>5f08436454f0,Disposable fixture target",
            "5f08436454f0",
            "Disposable fixture target",
        ),
    ] {
        assert_parses(
            input,
            Event::WindowTitle {
                window_address: window_address(address),
                window_title: title.into(),
            },
        );
    }
    // Line 202. The compositor truncated the requested title to 512 bytes.
    assert_parses(
        "windowtitlev2>>5f08436454f0,xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
        Event::WindowTitle {
            window_address: window_address("5f08436454f0"),
            window_title: "x".repeat(512),
        },
    );
}

#[test]
fn parse_toggle_group() {
    // Lines 94, 108, 169, 183. These real captures each contain one address.
    for (input, state, address) in [
        ("togglegroup>>1,5f0843658e00", true, "5f0843658e00"),
        ("togglegroup>>0,5f0843658e00", false, "5f0843658e00"),
        ("togglegroup>>1,5f08436454f0", true, "5f08436454f0"),
        ("togglegroup>>0,5f08436454f0", false, "5f08436454f0"),
    ] {
        assert_parses(
            input,
            Event::ToggleGroup {
                state,
                window_addresses: vec![window_address(address)],
            },
        );
    }
}

#[test]
fn parse_move_into_group() {
    // Lines 107, 182.
    for (input, address) in [
        ("moveintogroup>>5f08436f6af0", "5f08436f6af0"),
        ("moveintogroup>>5f08436e2c70", "5f08436e2c70"),
    ] {
        assert_parses(
            input,
            Event::MoveIntoGroup {
                window_address: window_address(address),
            },
        );
    }
}

#[test]
fn parse_move_out_of_group() {
    // Lines 104, 179.
    for (input, address) in [
        ("moveoutofgroup>>5f08436f6af0", "5f08436f6af0"),
        ("moveoutofgroup>>5f08436e2c70", "5f08436e2c70"),
    ] {
        assert_parses(
            input,
            Event::MoveOutOfGroup {
                window_address: window_address(address),
            },
        );
    }
}

#[test]
fn parse_lock_groups() {
    // Lines 44–45.
    for (input, enabled) in [("lockgroups>>1", true), ("lockgroups>>0", false)] {
        assert_parses(input, Event::LockGroups { enabled });
    }
}

#[test]
fn parse_config_reloaded() {
    // Line 133.
    assert_parses("configreloaded>>", Event::ConfigReloaded);
}

#[test]
fn parse_custom() {
    // Line 43. Preserve the entire payload, including commas and embedded >>.
    assert_parses(
        "custom>>hyprlog,capture,α >> payload",
        Event::Custom {
            payload: "hyprlog,capture,α >> payload".into(),
        },
    );
}

#[test]
fn parse_pin() {
    // Lines 77–78, 148–149.
    for (input, address, is_pinned) in [
        ("pin>>5f0843658e00,1", "5f0843658e00", true),
        ("pin>>5f0843658e00,0", "5f0843658e00", false),
        ("pin>>5f08436454f0,1", "5f08436454f0", true),
        ("pin>>5f08436454f0,0", "5f08436454f0", false),
    ] {
        assert_parses(
            input,
            Event::Pin {
                window_address: window_address(address),
                is_pinned,
            },
        );
    }
}

#[test]
fn parse_minimized() {
    // Lines 112–113, 187–188.
    for (input, address, is_minimized) in [
        ("minimized>>5f0843658e00,1", "5f0843658e00", true),
        ("minimized>>5f0843658e00,0", "5f0843658e00", false),
        ("minimized>>5f08436454f0,1", "5f08436454f0", true),
        ("minimized>>5f08436454f0,0", "5f08436454f0", false),
    ] {
        assert_parses(
            input,
            Event::Minimized {
                window_address: window_address(address),
                is_minimized,
            },
        );
    }
}

#[test]
fn parse_bell() {
    // Lines 109–110, 184. An empty payload means no associated window.
    for (input, address) in [
        ("bell>>5f0843658e00", Some("5f0843658e00")),
        ("bell>>", None),
        ("bell>>5f08436454f0", Some("5f08436454f0")),
    ] {
        assert_parses(
            input,
            Event::Bell {
                window_address: address.map(window_address),
            },
        );
    }
}

// Synthetic regression cases below, separate from the captured inputs above.

#[test]
fn parse_ignore_group_lock() {
    for (input, enabled) in [("ignoregrouplock>>1", true), ("ignoregrouplock>>0", false)] {
        assert_parses(input, Event::IgnoreGroupLock { enabled });
    }
}

#[test]
fn parse_group_with_multiple_members() {
    for (flag, state) in [("0", false), ("1", true)] {
        assert_parses(
            &format!("togglegroup>>{flag},abc123,DEF456,789"),
            Event::ToggleGroup {
                state,
                window_addresses: vec![
                    window_address("abc123"),
                    window_address("DEF456"),
                    window_address("789"),
                ],
            },
        );
    }
}

#[test]
fn preserve_text_after_fixed_prefixes() {
    assert_parses(
        "workspacev2>>named,Display, α >> name",
        Event::Workspace {
            workspace_id: "named".into(),
            workspace_name: "Display, α >> name".into(),
        },
    );
    assert_parses(
        "focusedmonv2>>DP-1,named,workspace",
        Event::FocusedMon {
            monitor_name: "DP-1".into(),
            workspace_id: "named,workspace".into(),
        },
    );
    assert_parses(
        "monitoraddedv2>>7,DP-1,Example, display",
        Event::MonitorAdded {
            monitor_id: 7,
            monitor_name: "DP-1".into(),
            monitor_description: "Example, display".into(),
        },
    );
    assert_parses(
        "activelayout>>keyboard,Custom, layout",
        Event::ActiveLayout {
            keyboard_name: "keyboard".into(),
            layout_name: "Custom, layout".into(),
        },
    );
    assert_parses(
        "movewindowv2>>abc123,special:notes,Notes, α >> title",
        Event::MoveWindow {
            window_address: "abc123".into(),
            workspace_id: "special:notes".into(),
            workspace_name: "Notes, α >> title".into(),
        },
    );
    assert_parses(
        "activespecialv2>>special:notes,Notes, α >> title,DP-1",
        Event::ActiveSpecial {
            workspace_id: Some("special:notes".into()),
            workspace_name: Some("Notes, α >> title".into()),
            monitor_name: "DP-1".into(),
        },
    );
    assert_parses(
        "screencastv2>>1,window,Title, α >> text",
        Event::Screencast {
            state: true,
            owner: "window".into(),
            name: "Title, α >> text".into(),
        },
    );
}

#[test]
fn preserve_empty_text_fields() {
    assert_parses(
        "focusedmonv2>>DP-1,",
        Event::FocusedMon {
            monitor_name: "DP-1".into(),
            workspace_id: "".into(),
        },
    );
    assert_parses(
        "openwindow>>abc123,named,,",
        Event::OpenWindow {
            window_address: window_address("abc123"),
            workspace_name: "named".into(),
            window_class: "".into(),
            window_title: "".into(),
        },
    );
    assert_parses(
        "renameworkspace>>named,",
        Event::RenameWorkspace {
            workspace_id: "named".into(),
            new_name: "".into(),
        },
    );
    assert_parses(
        "activespecialv2>>special:notes,,DP-1",
        Event::ActiveSpecial {
            workspace_id: Some("special:notes".into()),
            workspace_name: Some("".into()),
            monitor_name: "DP-1".into(),
        },
    );
    assert_parses(
        "screencastv2>>0,window,",
        Event::Screencast {
            state: false,
            owner: "window".into(),
            name: "".into(),
        },
    );
    assert_parses(
        "openlayer>>",
        Event::OpenLayer {
            namespace: "".into(),
        },
    );
    assert_parses("custom>>", Event::Custom { payload: "".into() });
}

#[test]
fn comma_ambiguity_uses_documented_positional_policy() {
    // These bytes cannot tell us whether commas came from workspace, class,
    // or title. Deliberately use the first three separators, without guessing.
    assert_parses(
        "openwindow>>abc123,a,b,c,d",
        Event::OpenWindow {
            window_address: window_address("abc123"),
            workspace_name: "a".into(),
            window_class: "b".into(),
            window_title: "c,d".into(),
        },
    );
    // Backslashes are literal data in the current protocol, not escape markers.
    assert_parses(
        r"windowtitlev2>>abc123,one\,two",
        Event::WindowTitle {
            window_address: window_address("abc123"),
            window_title: r"one\,two".into(),
        },
    );
}

#[test]
fn reject_malformed_events_without_stopping_subsequent_parsing() {
    for input in [
        "",
        "fullscreen",
        "workspacev2>>missing-comma",
        "workspacev2>>,name",
        "focusedmonv2>>DP-1",
        "focusedmonv2>>,named",
        "activewindowv2>>not-hex",
        "fullscreen>>",
        "fullscreen>>2",
        "monitorremovedv2>>0,DP-1",
        "monitorremovedv2>>bad,DP-1,",
        "monitoraddedv2>>0,DP-1",
        "monitoraddedv2>>bad,DP-1,",
        "monitoraddedv2>>9223372036854775808,DP-1,",
        "monitoraddedv2>>0,,description",
        "createworkspacev2>>named",
        "destroyworkspacev2>>named",
        "moveworkspacev2>>named,display",
        "moveworkspacev2>>named,display,",
        "renameworkspace>>named",
        "changeworkspaceid>>old,1",
        "changeworkspaceid>>1,new",
        "changeworkspaceid>>1,2,3",
        "changeworkspaceid>>1,9223372036854775808",
        "activespecialv2>>special:notes,name",
        "activespecialv2>>,name,DP-1",
        "activespecialv2>>,,",
        "activelayout>>keyboard",
        "openwindow>>abc123,named,class",
        "openwindow>>abc123,,class,title",
        "openwindow>>not-hex,named,class,title",
        "closewindow>>",
        "closewindow>>abc123,extra",
        "kill>>not-hex",
        "movewindowv2>>abc123,named",
        "changefloatingmode>>abc123,2",
        "urgent>>",
        "screencastv2>>1,monitor",
        "screencastv2>>2,monitor,DP-1",
        "windowtitlev2>>abc123",
        "togglegroup>>1",
        "togglegroup>>1,",
        "togglegroup>>1,abc123,",
        "togglegroup>>1,abc123,,def456",
        "togglegroup>>1,abc123,not-hex",
        "togglegroup>>2,abc123",
        "moveintogroup>>",
        "moveoutofgroup>>not-hex",
        "ignoregrouplock>>true",
        "lockgroups>>2",
        "configreloaded>>unexpected",
        "pin>>abc123",
        "pin>>abc123,2",
        "minimized>>abc123,1,extra",
        "bell>>not-hex",
    ] {
        assert_eq!(parse_event(input.to_owned()), None, "{input:?}");
        assert_parses(
            "fullscreen>>1",
            Event::Fullscreen {
                is_fullscreen: true,
            },
        );
    }
}

#[test]
fn ignore_unknown_events() {
    assert_eq!(parse_event("futureevent>>arbitrary,data".into()), None);
}
