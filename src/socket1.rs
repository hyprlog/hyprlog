use crate::socket_helpers::{instance_is_active, search_for_current_hyprland_instance_signature};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

pub(crate) fn get_command_socket_path() -> Result<String, String> {
    let xdg_runtime_dir = match std::env::var("XDG_RUNTIME_DIR") {
        Ok(val) => val,
        Err(_) => return Err("XDG_RUNTIME_DIR is not set".to_string()),
    };

    let hyprland_instance_signature = match std::env::var("HYPRLAND_INSTANCE_SIGNATURE") {
        Ok(signature) if instance_is_active(&xdg_runtime_dir, &signature) => signature,
        _ => search_for_current_hyprland_instance_signature(
            &xdg_runtime_dir,
            std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
        ),
    };

    let command_socket_path = format!(
        "{}/hypr/{}/.socket.sock",
        xdg_runtime_dir, hyprland_instance_signature
    );

    return Ok(command_socket_path);
}

/// Sends a command unchanged on a fresh connection and reads the response until EOF.
pub(crate) fn send_command(socket_path: &str, command: &str) -> std::io::Result<String> {
    let mut stream = UnixStream::connect(socket_path)?;
    stream.write_all(command.as_bytes())?;

    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    Ok(response)
}
