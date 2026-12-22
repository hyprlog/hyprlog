// Workspace IDs are wire addresses: numbered ("901"), named ("capture"), or
// special ("special:capture"). Preserve them rather than coercing them to i64.
#[derive(Debug, PartialEq)]
pub enum Event {
    Workspace {
        workspace_id: String,
        workspace_name: String,
    },
    FocusedMon {
        monitor_name: String,
        workspace_id: String,
    },
    ActiveWindow {
        window_address: Option<WindowAddress>,
    },
    Fullscreen {
        is_fullscreen: bool,
    },
    MonitorRemoved {
        monitor_id: i64,
        monitor_name: String,
        monitor_description: String,
    },
    MonitorAdded {
        monitor_id: i64,
        monitor_name: String,
        monitor_description: String,
    },
    CreateWorkspace {
        workspace_id: String,
        workspace_name: String,
    },
    DestroyWorkspace {
        workspace_id: String,
        workspace_name: String,
    },
    MoveWorkspace {
        workspace_id: String,
        workspace_name: String,
        monitor_name: String,
    },
    RenameWorkspace {
        workspace_id: String,
        new_name: String,
    },
    ChangeWorkspaceId {
        // This event specifically changes one numbered workspace ID to another.
        old_workspace_id: i64,
        new_workspace_id: i64,
    },
    ActiveSpecial {
        workspace_id: Option<String>,
        workspace_name: Option<String>,
        monitor_name: String,
    },
    ActiveLayout {
        keyboard_name: String,
        layout_name: String,
    },
    OpenWindow {
        window_address: WindowAddress,
        workspace_name: String,
        window_class: String,
        window_title: String,
    },
    CloseWindow {
        window_address: WindowAddress,
    },
    Kill {
        window_address: WindowAddress,
    },
    MoveWindow {
        window_address: String,
        workspace_id: String,
        workspace_name: String,
    },
    OpenLayer {
        namespace: String,
    },
    CloseLayer {
        namespace: String,
    },
    Submap {
        submap_name: Option<String>,
    },
    ChangeFloatingMode {
        window_address: WindowAddress,
        is_floating: bool,
    },
    Urgent {
        window_address: String,
    },
    Screencast {
        state: bool,
        owner: String,
        name: String,
    },
    WindowTitle {
        window_address: WindowAddress,
        window_title: String,
    },
    ToggleGroup {
        state: bool,
        window_addresses: Vec<WindowAddress>,
    },
    MoveIntoGroup {
        window_address: WindowAddress,
    },
    MoveOutOfGroup {
        window_address: WindowAddress,
    },
    IgnoreGroupLock {
        enabled: bool,
    },
    LockGroups {
        enabled: bool,
    },
    ConfigReloaded,
    Custom {
        payload: String,
    },
    Pin {
        window_address: WindowAddress,
        is_pinned: bool,
    },
    Minimized {
        window_address: WindowAddress,
        is_minimized: bool,
    },
    Bell {
        window_address: Option<WindowAddress>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) struct WindowAddress {
    pub(crate) address: String,
}

struct Window {
    address: WindowAddress,
    class: String,
    title: String,
}
