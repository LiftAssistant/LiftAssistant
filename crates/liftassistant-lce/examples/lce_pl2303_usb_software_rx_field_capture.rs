#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "support/pl2303_usbfs_artifact.rs"]
mod pl2303_usbfs_artifact;

#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "support/pl2303_usbfs.rs"]
mod pl2303_usbfs;

#[cfg(target_os = "linux")]
#[path = "support/pl2303_usbfs_field_runner.rs"]
mod pl2303_usbfs_field_runner;

#[cfg(target_os = "linux")]
use std::{env, process::ExitCode};

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    match pl2303_usbfs_field_runner::run_with_arguments(env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("LCE PL2303GT software-RX-only field capture failed: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("lce_pl2303_usb_software_rx_field_capture is available only on Linux");
    std::process::exit(1);
}
