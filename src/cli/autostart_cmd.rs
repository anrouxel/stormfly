use anyhow::{Context, Result};
#[cfg(target_os = "linux")]
use auto_launch::LinuxLaunchMode;
#[cfg(target_os = "windows")]
use auto_launch::WindowsEnableMode;
use auto_launch::{AutoLaunch, AutoLaunchBuilder};
use clap::{Args, Subcommand, ValueEnum};
use stormfly::fl;

#[derive(Debug, Subcommand)]
pub enum AutostartAction {
    Enable(LaunchModes),
    Disable(LaunchModes),
    Status(LaunchModes),
}

#[derive(Debug, Args)]
pub struct LaunchModes {
    #[cfg(target_os = "linux")]
    #[arg(long, value_enum, default_value_t)]
    mode: LinuxMode,

    #[cfg(target_os = "windows")]
    #[arg(long, value_enum, default_value_t)]
    mode: WindowsMode,
}

#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Copy, Default, ValueEnum)]
enum LinuxMode {
    #[default]
    Systemd,
    Xdg,
}

#[cfg(target_os = "windows")]
#[derive(Debug, Clone, Copy, Default, ValueEnum)]
enum WindowsMode {
    #[default]
    User,
    System,
    Dynamic,
}

pub fn execute(action: AutostartAction) -> Result<()> {
    match action {
        AutostartAction::Enable(modes) => {
            build_auto_launch(modes)?.enable()?;
            println!("{}", fl!("autostart-enabled"));
        }
        AutostartAction::Disable(modes) => {
            build_auto_launch(modes)?.disable()?;
            println!("{}", fl!("autostart-disabled"));
        }
        AutostartAction::Status(modes) => {
            let message = if build_auto_launch(modes)?.is_enabled()? {
                fl!("autostart-status-enabled")
            } else {
                fl!("autostart-status-disabled")
            };
            println!("{message}");
        }
    }
    Ok(())
}

fn build_auto_launch(modes: LaunchModes) -> Result<AutoLaunch> {
    let app_path = std::env::current_exe()?.to_string_lossy().into_owned();
    let args = ["run"];

    let mut builder = AutoLaunchBuilder::new();
    builder
        .set_app_name(env!("CARGO_PKG_NAME"))
        .set_app_path(&app_path)
        .set_args(&args);
    #[cfg(target_os = "linux")]
    builder.set_linux_launch_mode(match modes.mode {
        LinuxMode::Systemd => LinuxLaunchMode::Systemd,
        LinuxMode::Xdg => LinuxLaunchMode::XdgAutostart,
    });
    #[cfg(target_os = "windows")]
    builder.set_windows_enable_mode(match modes.mode {
        WindowsMode::User => WindowsEnableMode::CurrentUser,
        WindowsMode::System => WindowsEnableMode::System,
        WindowsMode::Dynamic => WindowsEnableMode::Dynamic,
    });
    builder.build().context("failed to configure autostart")
}
