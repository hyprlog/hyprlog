use crate::events::{Event, WindowAddress};

pub fn parse_event(event: String) -> Option<Event> {
    let (event_name, event_data) = event.split_once(">>").or_else(|| {
        eprintln!("Malformed event string: {event}");
        None
    })?;

    let parsed = match event_name {
        "workspacev2" => parse_workspace(event_data),
        "focusedmonv2" => parse_focused_mon(event_data),
        "activewindowv2" => parse_active_window(event_data),
        "fullscreen" => parse_fullscreen(event_data),
        "monitorremovedv2" => parse_monitor_removed(event_data),
        "monitoraddedv2" => parse_monitor_added(event_data),
        "createworkspacev2" => parse_create_workspace(event_data),
        "destroyworkspacev2" => parse_destroy_workspace(event_data),
        "moveworkspacev2" => parse_move_workspace(event_data),
        "renameworkspace" => parse_rename_workspace(event_data),
        "changeworkspaceid" => parse_change_workspace_id(event_data),
        "activespecialv2" => parse_active_special(event_data),
        "activelayout" => parse_active_layout(event_data),
        "openwindow" => parse_open_window(event_data),
        "closewindow" => parse_close_window(event_data),
        "kill" => parse_kill(event_data),
        "movewindowv2" => parse_move_window(event_data),
        "openlayer" => parse_open_layer(event_data),
        "closelayer" => parse_close_layer(event_data),
        "submap" => parse_submap(event_data),
        "changefloatingmode" => parse_change_floating_mode(event_data),
        "urgent" => parse_urgent(event_data),
        "screencastv2" => parse_screencast(event_data),
        "windowtitlev2" => parse_window_title(event_data),
        "togglegroup" => parse_toggle_group(event_data),
        "moveintogroup" => parse_move_into_group(event_data),
        "moveoutofgroup" => parse_move_out_of_group(event_data),
        "ignoregrouplock" => parse_ignore_group_lock(event_data),
        "lockgroups" => parse_lock_groups(event_data),
        "configreloaded" => parse_config_reloaded(event_data),
        "custom" => parse_custom(event_data),
        "pin" => parse_pin(event_data),
        "minimized" => parse_minimized(event_data),
        "bell" => parse_bell(event_data),
        _ => return None,
    };

    if parsed.is_none() {
        eprintln!("Malformed event string: {event}");
    }

    println!("{:?}", parsed);
    parsed
}

// Event-specific payload parsers. None means malformed input; parse_event logs it.
// Socket2 does not escape commas. Split fixed prefixes and preserve trailing text;
// for workspace moves, preserve display names between the first and last comma.
// Commas inside earlier string fields remain inherently ambiguous (notably the
// workspace and class in openwindow). Revisit when upstream adds an escaped format.

fn parse_workspace(event_data: &str) -> Option<Event> {
    let (id, name) = event_data.split_once(',')?;
    if id.is_empty() {
        return None;
    }

    Some(Event::Workspace {
        workspace_id: id.to_owned(),
        workspace_name: name.to_owned(),
    })
}

fn parse_focused_mon(event_data: &str) -> Option<Event> {
    let (monitor, id) = event_data.split_once(',')?;
    if monitor.is_empty() {
        return None;
    }
    // Hyprland sends an empty address when this monitor has no active workspace.
    Some(Event::FocusedMon {
        monitor_name: monitor.to_owned(),
        workspace_id: id.to_owned(),
    })
}

fn parse_active_window(event_data: &str) -> Option<Event> {
    let address = match event_data {
        "" => None,
        _ => Some(parse_window_address(event_data)?),
    };
    Some(Event::ActiveWindow {
        window_address: address,
    })
}

fn parse_fullscreen(event_data: &str) -> Option<Event> {
    Some(Event::Fullscreen {
        is_fullscreen: parse_bool(event_data)?,
    })
}

fn parse_monitor_removed(event_data: &str) -> Option<Event> {
    let (id, remainder) = event_data.split_once(',')?;
    let (name, description) = remainder.split_once(',')?;
    if name.is_empty() {
        return None;
    }
    Some(Event::MonitorRemoved {
        monitor_id: id.parse().ok()?,
        monitor_name: name.to_owned(),
        monitor_description: description.to_owned(),
    })
}

fn parse_monitor_added(event_data: &str) -> Option<Event> {
    let (id, remainder) = event_data.split_once(',')?;
    let (name, description) = remainder.split_once(',')?;
    if name.is_empty() {
        return None;
    }
    Some(Event::MonitorAdded {
        monitor_id: id.parse().ok()?,
        monitor_name: name.to_owned(),
        monitor_description: description.to_owned(),
    })
}

fn parse_create_workspace(event_data: &str) -> Option<Event> {
    let (id, name) = event_data.split_once(',')?;
    if id.is_empty() {
        return None;
    }
    Some(Event::CreateWorkspace {
        workspace_id: id.to_owned(),
        workspace_name: name.to_owned(),
    })
}

fn parse_destroy_workspace(event_data: &str) -> Option<Event> {
    let (id, name) = event_data.split_once(',')?;
    if id.is_empty() {
        return None;
    }
    Some(Event::DestroyWorkspace {
        workspace_id: id.to_owned(),
        workspace_name: name.to_owned(),
    })
}

fn parse_move_workspace(event_data: &str) -> Option<Event> {
    let (id, remainder) = event_data.split_once(',')?;
    let (name, monitor) = remainder.rsplit_once(',')?;
    if id.is_empty() || monitor.is_empty() {
        return None;
    }
    Some(Event::MoveWorkspace {
        workspace_id: id.to_owned(),
        workspace_name: name.to_owned(),
        monitor_name: monitor.to_owned(),
    })
}

fn parse_rename_workspace(event_data: &str) -> Option<Event> {
    let (id, name) = event_data.split_once(',')?;
    if id.is_empty() {
        return None;
    }
    Some(Event::RenameWorkspace {
        workspace_id: id.to_owned(),
        new_name: name.to_owned(),
    })
}

fn parse_change_workspace_id(event_data: &str) -> Option<Event> {
    let (old_id, new_id) = event_data.split_once(',')?;
    Some(Event::ChangeWorkspaceId {
        old_workspace_id: old_id.parse().ok()?,
        new_workspace_id: new_id.parse().ok()?,
    })
}

fn parse_active_special(event_data: &str) -> Option<Event> {
    let (id, remainder) = event_data.split_once(',')?;
    let (name, monitor) = remainder.rsplit_once(',')?;
    if monitor.is_empty() {
        return None;
    }
    let (workspace_id, workspace_name) = if id.is_empty() {
        if !name.is_empty() {
            return None;
        }
        (None, None)
    } else {
        (Some(id.to_owned()), Some(name.to_owned()))
    };
    Some(Event::ActiveSpecial {
        workspace_id,
        workspace_name,
        monitor_name: monitor.to_owned(),
    })
}

fn parse_active_layout(event_data: &str) -> Option<Event> {
    let (keyboard, layout) = event_data.split_once(',')?;
    if keyboard.is_empty() {
        return None;
    }
    Some(Event::ActiveLayout {
        keyboard_name: keyboard.to_owned(),
        layout_name: layout.to_owned(),
    })
}

fn parse_open_window(event_data: &str) -> Option<Event> {
    let (address, remainder) = event_data.split_once(',')?;
    let (workspace, remainder) = remainder.split_once(',')?;
    let (class, title) = remainder.split_once(',')?;
    if workspace.is_empty() {
        return None;
    }
    Some(Event::OpenWindow {
        window_address: parse_window_address(address)?,
        workspace_name: workspace.to_owned(),
        window_class: class.to_owned(),
        window_title: title.to_owned(),
    })
}

fn parse_close_window(event_data: &str) -> Option<Event> {
    Some(Event::CloseWindow {
        window_address: parse_window_address(event_data)?,
    })
}

fn parse_kill(event_data: &str) -> Option<Event> {
    Some(Event::Kill {
        window_address: parse_window_address(event_data)?,
    })
}

fn parse_move_window(event_data: &str) -> Option<Event> {
    let (address, remainder) = event_data.split_once(',')?;
    let (id, name) = remainder.split_once(',')?;
    if id.is_empty() {
        return None;
    }
    Some(Event::MoveWindow {
        window_address: parse_window_address(address)?.address,
        workspace_id: id.to_owned(),
        workspace_name: name.to_owned(),
    })
}

fn parse_open_layer(event_data: &str) -> Option<Event> {
    Some(Event::OpenLayer {
        namespace: event_data.to_owned(),
    })
}

fn parse_close_layer(event_data: &str) -> Option<Event> {
    Some(Event::CloseLayer {
        namespace: event_data.to_owned(),
    })
}

fn parse_submap(event_data: &str) -> Option<Event> {
    Some(Event::Submap {
        submap_name: if event_data.is_empty() {
            None
        } else {
            Some(event_data.to_owned())
        },
    })
}

fn parse_change_floating_mode(event_data: &str) -> Option<Event> {
    let (address, floating) = event_data.split_once(',')?;
    Some(Event::ChangeFloatingMode {
        window_address: parse_window_address(address)?,
        is_floating: parse_bool(floating)?,
    })
}

fn parse_urgent(event_data: &str) -> Option<Event> {
    Some(Event::Urgent {
        window_address: parse_window_address(event_data)?.address,
    })
}

fn parse_screencast(event_data: &str) -> Option<Event> {
    let (state, remainder) = event_data.split_once(',')?;
    let (owner, name) = remainder.split_once(',')?;
    if owner.is_empty() {
        return None;
    }
    Some(Event::Screencast {
        state: parse_bool(state)?,
        owner: owner.to_owned(),
        name: name.to_owned(),
    })
}

fn parse_window_title(event_data: &str) -> Option<Event> {
    let (address, title) = event_data.split_once(',')?;
    Some(Event::WindowTitle {
        window_address: parse_window_address(address)?,
        window_title: title.to_owned(),
    })
}

fn parse_toggle_group(event_data: &str) -> Option<Event> {
    let (state, addresses) = event_data.split_once(',')?;
    Some(Event::ToggleGroup {
        state: parse_bool(state)?,
        window_addresses: addresses
            .split(',')
            .map(parse_window_address)
            .collect::<Option<Vec<_>>>()?,
    })
}

fn parse_move_into_group(event_data: &str) -> Option<Event> {
    Some(Event::MoveIntoGroup {
        window_address: parse_window_address(event_data)?,
    })
}

fn parse_move_out_of_group(event_data: &str) -> Option<Event> {
    Some(Event::MoveOutOfGroup {
        window_address: parse_window_address(event_data)?,
    })
}

fn parse_ignore_group_lock(event_data: &str) -> Option<Event> {
    Some(Event::IgnoreGroupLock {
        enabled: parse_bool(event_data)?,
    })
}

fn parse_lock_groups(event_data: &str) -> Option<Event> {
    Some(Event::LockGroups {
        enabled: parse_bool(event_data)?,
    })
}

fn parse_config_reloaded(event_data: &str) -> Option<Event> {
    if !event_data.is_empty() {
        return None;
    }
    Some(Event::ConfigReloaded)
}

fn parse_custom(event_data: &str) -> Option<Event> {
    Some(Event::Custom {
        payload: event_data.to_owned(),
    })
}

fn parse_pin(event_data: &str) -> Option<Event> {
    let (address, pinned) = event_data.split_once(',')?;
    Some(Event::Pin {
        window_address: parse_window_address(address)?,
        is_pinned: parse_bool(pinned)?,
    })
}

fn parse_minimized(event_data: &str) -> Option<Event> {
    let (address, minimized) = event_data.split_once(',')?;
    Some(Event::Minimized {
        window_address: parse_window_address(address)?,
        is_minimized: parse_bool(minimized)?,
    })
}

fn parse_bell(event_data: &str) -> Option<Event> {
    let address = match event_data {
        "" => None,
        _ => Some(parse_window_address(event_data)?),
    };
    Some(Event::Bell {
        window_address: address,
    })
}

// Shared scalar validation. Diagnostics belong to parse_event, where the full
// event name and payload are available.

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

fn parse_window_address(value: &str) -> Option<WindowAddress> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some(WindowAddress {
        address: value.to_owned(),
    })
}
