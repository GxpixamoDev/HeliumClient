// SPDX-License-Identifier: MIT
use std::{env, io, path::PathBuf, process::{Command, ExitCode}};

fn launch() -> io::Result<ExitCode> {
    let entry = env::current_exe()?;
    let dir = entry.parent().ok_or_else(|| io::Error::other("Missing application folder"))?;
    let root: PathBuf = if cfg!(target_os = "macos") {
        dir.join("../Resources")
    } else {
        dir.into()
    };
    let node = root.join("bin").join(if cfg!(windows) { "node.exe" } else { "node" });
    let mut command = Command::new(node);
    command.arg(root.join("helium/desktop/start.mjs"))
        .args(env::args_os().skip(1))
        .env("HELIUM_LAUNCHER_ENTRY", entry);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(command.exec())
    }
    #[cfg(not(unix))]
    {
        Ok(ExitCode::from(command.status()?.code().unwrap_or(1) as u8))
    }
}

fn main() -> ExitCode {
    launch().unwrap_or_else(|error| {
        eprintln!("Could not open Helium Client: {error}");
        ExitCode::FAILURE
    })
}
