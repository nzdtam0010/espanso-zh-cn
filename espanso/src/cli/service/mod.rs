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

use std::time::Instant;

use super::{CliModule, CliModuleArgs, PathsOverrides};
use crate::{
    error_eprintln,
    exit_code::{
        SERVICE_ALREADY_RUNNING, SERVICE_FAILURE, SERVICE_NOT_REGISTERED, SERVICE_NOT_RUNNING,
        SERVICE_SUCCESS, SERVICE_TIMED_OUT,
    },
    info_println,
    lock::acquire_worker_lock,
};

#[cfg(target_os = "macos")]
mod macos;
use crate::path::Paths;
use clap::ArgMatches;
#[cfg(target_os = "macos")]
use macos::*;

#[cfg(not(target_os = "windows"))]
mod unix;
#[cfg(not(target_os = "windows"))]
use unix::*;

#[cfg(target_os = "windows")]
mod win;
#[cfg(target_os = "windows")]
use win::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux::*;

mod stop;

pub fn new() -> CliModule {
    CliModule {
        enable_logs: true,
        disable_logs_terminal_output: true,
        requires_paths: true,
        subcommand: "service".to_string(),
        log_mode: super::LogMode::AppendOnly,
        entry: service_main,
        ..Default::default()
    }
}

fn service_main(args: CliModuleArgs) -> i32 {
    let paths = args.paths.expect("missing paths argument");
    let cli_args = args.cli_args.expect("missing cli_args");
    #[allow(unused_variables)]
    let paths_overrides = args.paths_overrides.expect("missing paths_overrides");

    if cli_args.subcommand_matches("register").is_some() {
        if let Err(err) = register() {
            error_eprintln!("无法注册服务：{}", err);
            return SERVICE_FAILURE;
        }
        info_println!("服务注册成功！");
    } else if cli_args.subcommand_matches("unregister").is_some() {
        if let Err(err) = unregister() {
            error_eprintln!("无法取消注册服务：{}", err);
            return SERVICE_FAILURE;
        }
        info_println!("服务已取消注册！");
    } else if cli_args.subcommand_matches("check").is_some() {
        if is_registered() {
            info_println!("已注册为系统服务");
        } else {
            error_eprintln!("尚未注册为系统服务");
            return SERVICE_NOT_REGISTERED;
        }
    } else if let Some(sub_args) = cli_args.subcommand_matches("start") {
        return start_main(&paths, &paths_overrides, sub_args);
    } else if cli_args.subcommand_matches("stop").is_some() {
        return stop_main(&paths);
    } else if cli_args.subcommand_matches("status").is_some() {
        return status_main(&paths);
    } else if let Some(sub_args) = cli_args.subcommand_matches("restart") {
        stop_main(&paths);
        std::thread::sleep(std::time::Duration::from_millis(300));
        return start_main(&paths, &paths_overrides, sub_args);
    } else {
        eprintln!("用法无效，请运行 `espanso service --help` 查看说明。");
    }

    SERVICE_SUCCESS
}

fn start_main(paths: &Paths, _paths_overrides: &PathsOverrides, args: &ArgMatches) -> i32 {
    let lock_file = acquire_worker_lock(&paths.runtime);
    if lock_file.is_none() {
        error_eprintln!("Espanso 已在运行中！");
        return SERVICE_ALREADY_RUNNING;
    }
    drop(lock_file);

    if args.is_present("unmanaged") && !cfg!(target_os = "windows") {
        // Unmanaged service
        #[cfg(unix)]
        {
            if let Err(err) = fork_daemon(_paths_overrides) {
                error_eprintln!("无法启动服务（非托管模式）：{}", err);
                return SERVICE_FAILURE;
            }
        }
        #[cfg(windows)]
        {
            unreachable!();
        }
    } else {
        // Managed service
        if let Err(err) = start_service() {
            error_eprintln!("无法启动服务：{}", err);
            return SERVICE_FAILURE;
        }
    }

    let now = Instant::now();
    while now.elapsed() < std::time::Duration::from_secs(5) {
        let lock_file = acquire_worker_lock(&paths.runtime);
        if lock_file.is_none() {
            info_println!("Espanso 启动成功！");
            return SERVICE_SUCCESS;
        }
        drop(lock_file);

        std::thread::sleep(std::time::Duration::from_millis(200));
    }

    error_eprintln!("无法启动服务：超时");

    error_eprintln!("提示：有时这是因为仍有残留的 Espanso 进程在后台运行。");
    error_eprintln!("      请尝试运行 'espanso restart' 或手动结束所有 Espanso 进程后重试。");

    SERVICE_TIMED_OUT
}

fn stop_main(paths: &Paths) -> i32 {
    let lock_file = acquire_worker_lock(&paths.runtime);
    if lock_file.is_some() {
        error_eprintln!("Espanso 未在运行！");
        return SERVICE_NOT_RUNNING;
    }
    drop(lock_file);

    if let Err(err) = stop::terminate_worker(&paths.runtime) {
        error_eprintln!("无法停止 Espanso：{}", err);
        return SERVICE_FAILURE;
    }

    SERVICE_SUCCESS
}

fn status_main(paths: &Paths) -> i32 {
    let lock_file = acquire_worker_lock(&paths.runtime);
    if lock_file.is_some() {
        error_eprintln!("Espanso 未在运行");
        return SERVICE_NOT_RUNNING;
    }
    drop(lock_file);

    info_println!("Espanso 正在运行");
    SERVICE_SUCCESS
}
