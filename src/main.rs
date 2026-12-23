mod events;
mod parsing;
mod socket1;
mod socket2;
mod socket_helpers;

#[cfg(test)]
#[path = "tests/parsing.rs"]
mod parsing_tests;

use socket1::get_command_socket_path;
use socket2::get_event_socket_path;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::net::{UnixListener, UnixStream};
use std::thread;

use crate::parsing::parse_event;

fn main() -> std::io::Result<()> {
    // get path to hyprland event socket
    let event_socket_path = match get_event_socket_path() {
        Ok(path) => path,
        Err(err) => {
            eprintln!("{}", err);
            std::process::exit(1);
        }
    };

    let command_socket_path = match get_command_socket_path() {
        Ok(path) => path,
        Err(err) => {
            eprintln!("{}", err);
            std::process::exit(1);
        }
    };

    // connect to hyprland event socket, start listening for events
    match UnixStream::connect(event_socket_path) {
        Ok(mut stream) => {
            /* connection succeeded */
            handle_event_stream(stream, command_socket_path);
        }
        Err(err) => {
            /* connection failed */
            eprintln!("failed to connect to event socket: {}", err);
        }
    }

    Ok(())
}

fn handle_event_stream(mut event_stream: UnixStream, command_socket_path: String) {
    let reader = BufReader::new(&event_stream);
    // when no new lines, reader.lines() blocks until more data arrives
    // loop continues as long as stream is open
    for line in reader.lines() {
        if let Some(line) = match line {
            Ok(line) => Some(line),
            Err(e) => {
                eprintln!("failed to read line from event stream: {}", e);
                None
            }
        } {
            if let Some(event) = parse_event(line) {
                println!("{:?}", event);
            }
        }
    }
}
