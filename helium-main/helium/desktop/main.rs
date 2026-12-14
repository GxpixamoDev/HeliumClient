// SPDX-License-Identifier: MIT
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::{
    env, io,
    path::PathBuf,
    process::{Command, ExitCode},
};

#[cfg(windows)]
#[path = "../../launcher/src/console.rs"]
mod console;

#[cfg(windows)]
fn run_windows(mut command: Command) -> io::Result<ExitCode> {
    use std::{fs, os::windows::process::CommandExt};

    if env::args_os().nth(1).is_some() {
        console::attach_for_cli()?;
        return Ok(ExitCode::from(command.status()?.code().unwrap_or(1) as u8));
    }

    // Node is a console executable. Explorer should show only the GUI it starts.
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    command.creation_flags(CREATE_NO_WINDOW);
    // Windows desktop services may outlive our window and inherit the process working
    // directory. Let Explorer users uninstall or move the installation after closing it.
    if let Some(dir) = env::var_os("LOCALAPPDATA") {
        command.current_dir(dir);
    }
    let home = env::var_os("HORIZON_LAUNCHER_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("XDG_DATA_HOME")
                .or_else(|| env::var_os("LOCALAPPDATA"))
                .map(|dir| PathBuf::from(dir).join("helium-launcher"))
        });
    let log = home.and_then(|dir| {
        let logs = dir.join("logs");
        fs::create_dir_all(&logs).ok()?;
        let path = logs.join("desktop-startup.log");
        command.stderr(fs::File::create(&path).ok()?);
        Some(path)
    });
    let status = command.status()?;
    if !status.success() {
        let mut message = format!("The launcher exited with {status}.");
        if let Some(path) = log {
            message.push_str(&format!("\n\nStartup log: {}", path.display()));
        }
        return Err(io::Error::other(message));
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(windows)]
fn show_startup_error(message: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            owner: *mut std::ffi::c_void,
            text: *const u16,
            title: *const u16,
            flags: u32,
        ) -> i32;
    }
    let text: Vec<_> = message.encode_utf16().chain([0]).collect();
    let title: Vec<_> = "Helium Client".encode_utf16().chain([0]).collect();
    // Both strings are null-terminated and stay alive for the modal call.
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), 0x10);
    }
}

fn launch() -> io::Result<ExitCode> {
    let entry = env::current_exe()?;
    let dir = entry
        .parent()
        .ok_or_else(|| io::Error::other("Missing application folder"))?;
    let root: PathBuf = if cfg!(target_os = "macos") {
        dir.join("../Resources")
    } else {
        dir.into()
    };
    let node = root
        .join("bin")
        .join(if cfg!(windows) { "node.exe" } else { "node" });
    let mut command = Command::new(node);
    command
        .arg(root.join("helium/desktop/start.mjs"))
        .args(env::args_os().skip(1))
        .env("HELIUM_LAUNCHER_ENTRY", entry);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(command.exec())
    }
    #[cfg(windows)]
    {
        run_windows(command)
    }
}

fn main() -> ExitCode {
    launch().unwrap_or_else(|error| {
        let message = format!("Could not open Helium Client: {error}");
        #[cfg(windows)]
        if env::args_os().nth(1).is_none() {
            show_startup_error(&message);
            return ExitCode::FAILURE;
        }
        eprintln!("{message}");
        ExitCode::FAILURE
    })
}
