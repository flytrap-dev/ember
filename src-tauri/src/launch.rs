use crate::config::{GameOptions, LaunchMode};
use crate::model::{Game, LaunchTarget};
use crate::winsys::shell_open;
use std::ffi::OsStr;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

const ERROR_ELEVATION_REQUIRED: i32 = 740;

fn join_args(first: &str, second: &str) -> String {
    [first.trim(), second.trim()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn spawn(program: &Path, args: &str, options: &GameOptions) -> Result<(), String> {
    let dir = program.parent();
    let mut command = Command::new(program);
    command.raw_arg(args);
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    for variable in &options.env {
        let name = variable.name.trim();
        if !name.is_empty() && !name.contains(['=', '\0']) && !variable.value.contains('\0') {
            command.env(name, &variable.value);
        }
    }
    match command.spawn() {
        Ok(_) => Ok(()),
        Err(error) if error.raw_os_error() == Some(ERROR_ELEVATION_REQUIRED) => {
            shell_open("open", program.as_os_str(), args, dir)
        }
        Err(error) => Err(format!("Could not start {}: {error}", program.display())),
    }
}

fn launch_direct(game: &Game, options: &GameOptions, default_args: &str) -> Result<(), String> {
    let exe = options
        .exe
        .as_ref()
        .or(game.exe.as_ref())
        .ok_or("No executable was found. Choose one in launch options")?;
    if !exe.is_file() {
        return Err(format!("{} no longer exists", exe.display()));
    }
    spawn(exe, &join_args(default_args, &options.args), options)
}

pub fn launch(game: &Game, options: &GameOptions) -> Result<(), String> {
    match (&game.launch, options.mode) {
        (LaunchTarget::Direct { default_args }, _) => launch_direct(game, options, default_args),
        (_, LaunchMode::Direct) => launch_direct(game, options, ""),
        (LaunchTarget::Uri(uri), LaunchMode::Store) => shell_open("open", OsStr::new(uri), "", None),
        (LaunchTarget::Command { program, before_args }, LaunchMode::Store) => {
            let extra = if game.store_accepts_args { options.args.as_str() } else { "" };
            spawn(program, &join_args(before_args, extra), &GameOptions::default())
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn joins_only_non_empty_args() {
        assert_eq!(super::join_args("-applaunch 730", " -novid "), "-applaunch 730 -novid");
        assert_eq!(super::join_args("", ""), "");
    }
}
