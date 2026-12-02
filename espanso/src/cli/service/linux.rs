/*
 * This file is part of espanso.
 *
 * Copyright (C) 2019-2021 Federico Terzi
 *
 * espanso is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * espanso is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with espanso.  If not, see <https://www.gnu.org/licenses/>.
 */

use anyhow::Result;
use const_format::formatcp;
use regex::Regex;
use std::fs::create_dir_all;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use thiserror::Error;

use crate::{error_eprintln, info_println, warn_eprintln};

const LINUX_SERVICE_NAME: &str = "espanso";
const LINUX_SERVICE_CONTENT: &str = include_str!("../../res/linux/systemd.service");
#[allow(clippy::transmute_bytes_to_str)]
const LINUX_SERVICE_FILENAME: &str = formatcp!("{}.service", LINUX_SERVICE_NAME);

pub fn register() -> Result<()> {
    let service_file = get_service_file_path()?;

    if service_file.exists() {
        warn_eprintln!("服务文件已存在，本次操作将覆盖原有文件");
    }

    info_println!("正在创建服务文件：{:?}", service_file);
    let espanso_path = get_binary_path().expect("unable to get espanso executable path");

    let service_content = String::from(LINUX_SERVICE_CONTENT)
        .replace("{{{espanso_path}}}", &espanso_path.to_string_lossy());

    std::fs::write(service_file, service_content)?;

    info_println!("正在启用 systemd 服务");

    match Command::new("systemctl")
        .args(["--user", "enable", LINUX_SERVICE_NAME])
        .status()
    {
        Ok(status) => {
            if !status.success() {
                return Err(RegisterError::SystemdEnableFailed.into());
            }
        }
        Err(err) => {
            error_eprintln!("unable to call systemctl: {}", err);
            return Err(RegisterError::SystemdCallFailed(err.into()).into());
        }
    }

    Ok(())
}

#[derive(Error, Debug)]
pub enum RegisterError {
    #[error("systemctl command failed `{0}`")]
    SystemdCallFailed(anyhow::Error),

    #[error("systemctl enable failed")]
    SystemdEnableFailed,
}

pub fn unregister() -> Result<()> {
    let service_file = get_service_file_path()?;

    if !service_file.exists() {
        return Err(UnregisterError::ServiceFileNotFound.into());
    }

    info_println!("正在禁用 Espanso systemd 服务");

    match Command::new("systemctl")
        .args(["--user", "disable", LINUX_SERVICE_NAME])
        .status()
    {
        Ok(status) => {
            if !status.success() {
                return Err(UnregisterError::SystemdDisableFailed.into());
            }
        }
        Err(err) => {
            error_eprintln!("无法调用 systemctl：{}", err);
            return Err(UnregisterError::SystemdCallFailed(err.into()).into());
        }
    }

    info_println!("正在删除 Espanso systemd 服务文件");
    std::fs::remove_file(service_file)?;

    Ok(())
}

#[derive(Error, Debug)]
pub enum UnregisterError {
    #[error("service file not found")]
    ServiceFileNotFound,

    #[error("failed to disable systemd service")]
    SystemdDisableFailed,

    #[error("systemctl command failed `{0}`")]
    SystemdCallFailed(anyhow::Error),
}

pub fn is_registered() -> bool {
    let res = Command::new("systemctl")
        .args(["--user", "is-enabled", LINUX_SERVICE_NAME])
        .output();
    if let Ok(output) = res {
        if !output.status.success() {
            return false;
        }

        // Make sure the systemd service points to the right binary
        static EXEC_PATH_REGEX: LazyLock<Regex> =
            LazyLock::new(|| Regex::new("ExecStart=(?P<path>.*?)\\s").unwrap());

        match Command::new("systemctl")
            .args(["--user", "cat", LINUX_SERVICE_NAME])
            .output()
        {
            Ok(cmd_output) => {
                let output = String::from_utf8_lossy(cmd_output.stdout.as_slice());
                let output = output.trim();
                if cmd_output.status.success() {
                    let caps = EXEC_PATH_REGEX.captures(output).unwrap();
                    let path = caps.get(1).map_or("", |m| m.as_str());
                    let espanso_path =
                        get_binary_path().expect("unable to get espanso executable path");

                    if espanso_path.to_string_lossy() == path {
                        true
                    } else {
                        error_eprintln!("Espanso 已注册为 systemd 服务，但指向了其他路径的可执行文件：");
                        error_eprintln!("");
                        error_eprintln!("  {}", path);
                        error_eprintln!("");
                        error_eprintln!("这可能是更新后程序路径变化引起的。");
                        error_eprintln!("如需解决，请运行以下命令重新注册 Espanso：");
                        error_eprintln!("");
                        error_eprintln!("  espanso service unregister && espanso service register");
                        error_eprintln!("");

                        false
                    }
                } else {
                    error_eprintln!("systemctl command returned non-zero exit code");
                    false
                }
            }
            Err(err) => {
                error_eprintln!("failed to execute systemctl: {}", err);
                false
            }
        }
    } else {
        false
    }
}

pub fn start_service() -> Result<()> {
    // Check if systemd is available in the system
    if let Ok(status) = Command::new("systemctl")
        .args(["--version"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
    {
        if !status.success() {
            return Err(StartError::SystemctlNonZeroExitCode.into());
        }
    } else {
        error_eprintln!("当前系统未检测到 systemd，因此 Espanso 无法以托管服务模式运行");
        error_eprintln!("你可以使用非托管模式运行：`espanso service start --unmanaged`");
        error_eprintln!("");
        error_eprintln!("提示：非托管模式不依赖系统服务管理器运行，");
        error_eprintln!("      因此需要你自行按需启动或停止 Espanso。");
        return Err(StartError::SystemdNotFound.into());
    }

    if !is_registered() {
        error_eprintln!("无法以服务方式启动 Espanso，因为它尚未注册。");
        error_eprintln!("你可以先运行 `espanso service register` 进行注册，");
        error_eprintln!("或使用非托管模式运行：`espanso service start --unmanaged`");
        error_eprintln!("");
        error_eprintln!("提示：非托管模式不依赖系统服务管理器运行，");
        error_eprintln!("      因此需要你自行按需启动或停止 Espanso。");
        return Err(StartError::NotRegistered.into());
    }

    match Command::new("systemctl")
        .args(["--user", "start", LINUX_SERVICE_NAME])
        .status()
    {
        Ok(status) => {
            if !status.success() {
                return Err(StartError::SystemctlStartFailed.into());
            }
        }
        Err(err) => {
            return Err(StartError::SystemctlFailed(err.into()).into());
        }
    }

    Ok(())
}

#[derive(Error, Debug)]
pub enum StartError {
    #[error("not registered as a service")]
    NotRegistered,

    #[error("systemd not found")]
    SystemdNotFound,

    #[error("failed to start systemctl: `{0}`")]
    SystemctlFailed(anyhow::Error),

    #[error("systemctl non-zero exit code")]
    SystemctlNonZeroExitCode,

    #[error("failed to launch espanso service through systemctl")]
    SystemctlStartFailed,
}

fn get_service_file_dir() -> Result<PathBuf> {
    // User level systemd services should be placed in this directory:
    // $XDG_CONFIG_HOME/systemd/user/, usually: ~/.config/systemd/user/
    let config_dir = dirs::config_dir().expect("Could not get configuration directory");
    let systemd_dir = config_dir.join("systemd");
    let user_dir = systemd_dir.join("user");

    if !user_dir.is_dir() {
        create_dir_all(&user_dir)?;
    }

    Ok(user_dir)
}

fn get_service_file_path() -> Result<PathBuf> {
    Ok(get_service_file_dir()?.join(LINUX_SERVICE_FILENAME))
}

fn get_binary_path() -> Result<PathBuf> {
    // If executed as part of an AppImage, get the app image path instead of
    // the binary itself (which was extracted in a temp directory).
    if let Some(app_image_path) = std::env::var_os("APPIMAGE") {
        return Ok(PathBuf::from(app_image_path));
    }

    Ok(std::env::current_exe()?)
}
