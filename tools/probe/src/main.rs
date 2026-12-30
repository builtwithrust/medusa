//! Measures a Dahua NVR. The password is read from a prompt, never from the command line.

use std::io::{self, Write};

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("help") | None => print_help(),
        Some(command) => {
            eprintln!("medusa-probe: '{command}' needs a recorder. The login is asked for when measuring starts.");
            std::process::exit(2);
        }
    }
}

fn print_help() {
    let _ = writeln!(
        io::stdout(),
        "medusa-probe info\nmedusa-probe search --channel N --day YYYY-MM-DD\nmedusa-probe download --channel N --from ... --seconds 300\nmedusa-probe dav <file>\nmedusa-probe rtsp --channel N"
    );
}
