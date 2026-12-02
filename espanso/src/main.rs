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

// This is needed to avoid showing a console window when starting espanso on Windows
#![windows_subsystem = "windows"]

use std::path::PathBuf;

#[cfg(target_os = "linux")]
#[allow(unused_imports)] // only used when wayland feature is enabled
use std::process::Command;

use clap::{App, AppSettings, Arg, ArgMatches, ErrorKind, SubCommand};
use cli::{CliModule, CliModuleArgs};
use log::{error, info, warn};
use logging::FileProxy;
use simplelog::{
    CombinedLogger, ConfigBuilder, LevelFilter, SharedLogger, TermLogger, TerminalMode, WriteLogger,
};
use std::sync::LazyLock;

use crate::{
    cli::{LogMode, PathsOverrides},
    config::load_config,
    util::log_system_info,
};

mod capabilities;
mod cli;
mod common_flags;
mod config;
mod exit_code;
mod gui;
mod icon;
mod ipc;
mod lock;
#[macro_use]
mod logging;
mod patch;
mod path;
mod preferences;
mod util;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const LOG_FILE_NAME: &str = "espanso.log";

static CLI_HANDLERS: LazyLock<Vec<CliModule>> = LazyLock::new(|| {
    vec![
        cli::path::new(),
        cli::edit::new(),
        cli::launcher::new(),
        cli::log::new(),
        cli::stats::new(),
        cli::worker::new(),
        cli::daemon::new(),
        cli::modulo::new(),
        cli::env_path::new(),
        cli::service::new(),
        cli::workaround::new(),
        cli::package::new(),
        cli::match_cli::new(),
        cli::cmd::new(),
    ]
});

fn main() {
    match util::attach_console() {
        Ok(()) => info!("Console attached"),
        Err(e) => warn!("Could not attach console! {e}"),
    }

    let args: Vec<String> = std::env::args().collect();
    let processed_args = preprocess_aliases(args);

    let mut clap_instance = App::new("espanso")
    .version(VERSION)
    .long_version(VERSION)
    .author("Federico Terzi and the espanso contributors")
    .about("隐私优先的跨平台文本扩展工具（简体中文版）")
    .arg(
      Arg::with_name("v")
        .short('v')
        .action(clap::ArgAction::Count)
        .help("设置日志详细程度"),
    )
    .arg(
      Arg::with_name("config_dir")
        .long("config_dir")
        .takes_value(true)
        .hidden(true)
        .help("指定 Espanso 读取配置的自定义目录路径"),
    )
    .arg(
      Arg::with_name("package_dir")
        .long("package_dir")
        .takes_value(true)
        .hidden(true)
        .help("指定 Espanso 扩展包目录的自定义路径"),
    )
    .arg(
      Arg::with_name("runtime_dir")
        .long("runtime_dir")
        .takes_value(true)
        .hidden(true)
        .help("指定 Espanso 运行时目录的自定义路径"),
    )
    .subcommand(
      SubCommand::with_name("env-path")
        .arg(
          Arg::with_name("prompt")
            .long("prompt")
            .required(false)
            .takes_value(false)
            .help("仅 macOS：需要提权操作时弹出权限提示。"),
        )
        .subcommand(SubCommand::with_name("register").about("将 'espanso' 命令添加到 PATH"))
        .subcommand(SubCommand::with_name("unregister").about("从 PATH 中移除 'espanso' 命令"))
        .about("向 PATH 添加或移除 'espanso' 命令"),
    )
    .subcommand(SubCommand::with_name("cmd")
        .about("向 Espanso 守护进程发送控制命令。")
        .subcommand(SubCommand::with_name("enable")
            .about("启用文本扩展。"))
        .subcommand(SubCommand::with_name("disable")
            .about("禁用文本扩展。"))
        .subcommand(SubCommand::with_name("toggle")
            .about("切换启用/禁用文本扩展。"))
        .subcommand(SubCommand::with_name("search")
            .about("打开 Espanso 搜索栏。"))
    )
    .subcommand(SubCommand::with_name("edit")
        .about("快捷调用默认文本编辑器打开配置文件")
        .arg(Arg::with_name("target_file")
            .help(r#"默认为 "match/base.yml"，支持填写相对路径，
例如 'config/default.yml' 或 'match/base.yml'。
也可以直接填写名称，Espanso 会自动定位路径，
例如填写 'email' 等同于 'match/email.yml'。"#))
    )
    .subcommand(
      SubCommand::with_name("daemon")
        .setting(AppSettings::Hidden)
        .about("直接启动守护进程，不创建新进程。"),
    )
    .subcommand(SubCommand::with_name("launcher").setting(AppSettings::Hidden))
    .subcommand(SubCommand::with_name("log").about("输出守护进程日志。"))
    .subcommand(
      SubCommand::with_name("stats")
        .about("查看文本扩展使用统计")
        .arg(
          Arg::with_name("period")
            .long("period")
            .takes_value(true)
            .help("统计周期：today|week|month|year|all（默认 all）")
        )
        .arg(
          Arg::with_name("count")
            .long("count")
            .takes_value(true)
            .help("显示前 N 个常用触发词（默认 10）")
        )
        .arg(
          Arg::with_name("json")
            .long("json")
            .takes_value(false)
            .help("以 JSON 格式输出")
        )
        .arg(
          Arg::with_name("grep")
            .long("grep")
            .takes_value(true)
            .help("按 SQL LIKE 模式筛选触发词，例如 :td%")
        )
        .subcommand(
          SubCommand::with_name("clear")
            .about("清空统计数据库")
        )
        .subcommand(
          SubCommand::with_name("prune")
            .about("删除超过 N 天的历史记录")
            .arg(
              Arg::with_name("days")
                .long("days")
                .takes_value(true)
                .help("保留天数（默认 180）")
            )
        )
    )
    .subcommand(
      SubCommand::with_name("modulo")
        .setting(AppSettings::Hidden)
        .subcommand(
          SubCommand::with_name("form")
            .about("显示自定义表单窗口")
            .arg(
              Arg::with_name("input_file")
                .short('i')
                .takes_value(true)
                .help("输入文件路径，或使用 - 从标准输入读取"),
            )
            .arg(
              Arg::with_name("json")
                .short('j')
                .required(false)
                .takes_value(false)
                .help("将输入数据解析为 JSON"),
            ),
        )
        .subcommand(
          SubCommand::with_name("search")
            .about("显示搜索框")
            .arg(
              Arg::with_name("input_file")
                .short('i')
                .takes_value(true)
                .help("输入文件路径，或使用 - 从标准输入读取"),
            )
            .arg(
              Arg::with_name("json")
                .short('j')
                .required(false)
                .takes_value(false)
                .help("将输入数据解析为 JSON"),
            ),
        )
        .subcommand(
          SubCommand::with_name("textview")
            .about("显示文本查看器")
            .arg(
              Arg::with_name("input_file")
                .short('i')
                .takes_value(true)
                .help("输入文件路径，或使用 - 从标准输入读取"),
            )
            .arg(
              Arg::with_name("title")
              .long("title")
                .required(true)
                .takes_value(true)
                .help("窗口显示的标题"),
            ),
        )
        .subcommand(SubCommand::with_name("troubleshoot").about("显示故障排查界面"))
        .subcommand(
          SubCommand::with_name("welcome")
            .about("显示欢迎窗口")
            .arg(
              Arg::with_name("already-running")
                .long("already-running")
                .takes_value(false),
            ),
        ),
    )
    .subcommand(
      SubCommand::with_name("path")
        .about("打印所有 Espanso 目录路径，便于定位配置文件和匹配规则。")
        .subcommand(SubCommand::with_name("config").about("打印当前配置文件夹路径。"))
        .subcommand(
          SubCommand::with_name("packages").about("打印当前扩展包文件夹路径。"),
        )
        .subcommand(
          SubCommand::with_name("data")
            .about("打印当前数据文件夹路径。")
            .setting(AppSettings::Hidden),
        ) // Legacy path
        .subcommand(
          SubCommand::with_name("runtime").about("打印当前运行时文件夹路径。"),
        )
        .subcommand(
          SubCommand::with_name("default").about("打印默认配置文件路径。"),
        )
        .subcommand(SubCommand::with_name("base").about("打印默认匹配规则文件路径。")),
    )
    .subcommand(
      SubCommand::with_name("service")
        .subcommand(SubCommand::with_name("register").about("将 Espanso 注册为系统服务"))
        .subcommand(
          SubCommand::with_name("unregister").about("从系统服务中取消注册 Espanso"),
        )
        .subcommand(
          SubCommand::with_name("check")
            .about("检查 Espanso 是否已注册为系统服务"),
        )
        .subcommand(SubCommand::with_name("start")
        .about("以服务方式启动 Espanso")
        .arg(
            Arg::with_name("unmanaged")
                .long("unmanaged")
                .required(false)
                .takes_value(false)
                .help("以非托管模式运行 Espanso（不依赖系统服务管理器）"),
        ))
        .subcommand(SubCommand::with_name("restart")
        .about("重启 Espanso 服务")
        .arg(
            Arg::with_name("unmanaged")
                .long("unmanaged")
                .required(false)
                .takes_value(false)
        ))
        .subcommand(SubCommand::with_name("stop").about("停止 Espanso 服务"))
        .subcommand(
        SubCommand::with_name("status").about("检查 Espanso 守护进程是否正在运行。"))
        .about("管理 Espanso 服务的命令集合（例如配置开机自启）。"),
    )
    .subcommand(SubCommand::with_name("match")
        .about("通过命令行列出和执行匹配规则")
        .subcommand(SubCommand::with_name("list")
            .about("将匹配规则输出到标准输出")
            .arg(Arg::with_name("json")
                .short('j')
                .long("json")
                .help("以 JSON 格式输出匹配规则")
                .required(false)
                .takes_value(false)
            )
            .arg(Arg::with_name("onlytriggers")
                .short('t')
                .long("only-triggers")
                .help("仅输出触发词，不输出替换内容")
                .required(false)
                .takes_value(false)
            )
            .arg(Arg::with_name("preservenewlines")
                .short('n')
                .long("preserve-newlines")
                .help("输出替换内容时保留换行符（JSON 格式下无效）。")
                .required(false)
                .takes_value(false)
            )
            .arg(Arg::with_name("class")
                .long("class")
                .help("仅返回在指定窗口 class 下生效的匹配规则（适用于按应用配置）。")
                .required(false)
                .takes_value(true)
            )
            .arg(Arg::with_name("title")
                .long("title")
                .help("仅返回在指定窗口 title 下生效的匹配规则（适用于按应用配置）。")
                .required(false)
                .takes_value(true)
            )
            .arg(Arg::with_name("exec")
                .long("exec")
                .help("仅返回在指定可执行文件 exec 下生效的匹配规则（适用于按应用配置）。")
                .required(false)
                .takes_value(true)
            )
        )
        .subcommand(SubCommand::with_name("exec")
            .about("手动触发指定匹配规则的展开")
            .arg(Arg::with_name("trigger")
                .short('t')
                .long("trigger")
                .help("要展开的匹配规则触发词")
                .required(false)
                .takes_value(true)
            )
            .arg(Arg::with_name("arg")
                .long("arg")
                .help("为展开传递参数，格式为 --arg 'name=value'，可多次指定。")
                .required(false)
                .takes_value(true)
                .multiple(true)
                .number_of_values(1)
            )
        )
    )
    .subcommand(
      SubCommand::with_name("package")
        .about("扩展包管理命令")
        .subcommand(
SubCommand::with_name("install")
    .about("安装扩展包")
    .arg(
      Arg::with_name("external")
        .short('e')
        .long("external")
        .required(false)
        .takes_value(false)
        .help("允许从未经官方验证的外部仓库安装扩展包。"),
    )
    .arg(Arg::with_name("package_name").help("扩展包名称"))
    .arg(
      Arg::with_name("version")
        .long("version")
        .required(false)
        .takes_value(true)
        .help("强制安装指定版本，而不是最新版本。"),
    )
    .arg(
      Arg::with_name("git")
        .long("git")
        .required(false)
        .takes_value(true)
        .help("指定安装扩展包的 Git 仓库地址。"),
    )
    .arg(
      Arg::with_name("git-branch")
        .long("git-branch")
        .required(false)
        .takes_value(true)
        .help("强制 Espanso 在指定的 Git 分支中查找扩展包"),
    )
    .arg(
      Arg::with_name("force")
        .long("force")
        .required(false)
        .takes_value(false)
        .help("如果扩展包已安装，强制覆盖"),
    )
    .arg(
      Arg::with_name("refresh-index")
        .long("refresh-index")
        .required(false)
        .takes_value(false)
        .help("重新拉取最新的 Espanso Hub 扩展包索引，而非使用本地缓存。")
    )
    .arg(
      Arg::with_name("use-native-git")
        .long("use-native-git")
        .required(false)
        .takes_value(false)
        .help("强制使用系统 'git' 命令拉取扩展包。"),
    ))
        .subcommand(
          SubCommand::with_name("uninstall")
        .about("卸载扩展包")
        .arg(Arg::with_name("package_name").help("扩展包名称")))
        .subcommand(SubCommand::with_name("update").about(
          "更新扩展包。传入 'all' 可尝试更新全部已安装的扩展包。",
        ).arg(Arg::with_name("package_name").help("扩展包名称")))
        .subcommand(
          SubCommand::with_name("list").about("列出所有已安装的扩展包"),
        ),
    )
    .subcommand(
      SubCommand::with_name("workaround")
        .subcommand(
          SubCommand::with_name("secure-input")
            .about("自动执行常见步骤以尝试关闭安全输入（Secure Input）。"),
        )
        .about("用于解决常见问题的辅助修复工具集合。"),
    )
    .subcommand(
      SubCommand::with_name("worker")
        .setting(AppSettings::Hidden)
        .arg(
          Arg::with_name("start-reason")
            .long("start-reason")
            .required(false)
            .takes_value(true),
        )
        .arg(
          Arg::with_name("monitor-daemon")
            .long("monitor-daemon")
            .required(false)
            .takes_value(false),
        ),
    );

    // TODO: explain that the register and unregister commands are only meaningful
    // when using the system daemon manager on macOS and Linux

    // TODO: set the LSEnvironment variable as described here: https://stackoverflow.com/questions/12203377/combined-gui-and-command-line-os-x-app?rq=1
    // to detect if the executable was launched inside an AppBundle, and if so, launch the "launcher" handler
    // This should only apply when on macOS.

    let matches = match clap_instance
        .clone()
        .try_get_matches_from(processed_args.clone())
    {
        Ok(matches) => matches,
        Err(err) => match err.kind {
            ErrorKind::DisplayHelp => {
                err.exit();
            }
            ErrorKind::DisplayVersion => {
                println!(
                    "{}",
                    clap_instance
                        .get_long_version()
                        .expect("Unable to print the long version")
                );
                std::process::exit(0);
            }
            _ => {
                println!(
                    "错误：未知或无效的参数 {processed_args:?}。错误类型：{:#?}",
                    err.kind
                );
                clap_instance.print_help().expect("unable to print help");
                std::process::exit(1);
            }
        },
    };

    let log_level = match matches.get_count("v") {
        0 | 1 => LevelFilter::Info,

        // Trace mode is only available in debug mode for security reasons
        #[cfg(debug_assertions)]
        3 => LevelFilter::Trace,

        _ => LevelFilter::Debug,
    };

    let mut handler = CLI_HANDLERS
        .iter()
        .find(|cli| matches.subcommand_matches(&cli.subcommand).is_some());

    if handler.is_none() {
        // When started from the macOS App Bundle, override the default
        // handler with "launcher" if not present, otherwise the GUI could not be started.
        if let Some(context) = std::env::var_os("MAC_LAUNCH_CONTEXT") {
            if context == "bundle" {
                handler = CLI_HANDLERS.iter().find(|cli| cli.subcommand == "launcher");
            }
        }

        // When started from a Linux app image, override the default handler with the launcher
        // to start espanso when launching it directly
        if std::env::var_os("APPIMAGE").is_some() {
            handler = CLI_HANDLERS.iter().find(|cli| cli.subcommand == "launcher");
        }
    }

    if let Some(handler) = handler {
        let log_proxy = FileProxy::new();
        if handler.enable_logs {
            let config = ConfigBuilder::new()
                .set_time_to_local(true)
                .set_time_format(format!(
                    "%H:%M:%S [{}({})]",
                    handler.subcommand,
                    std::process::id()
                ))
                .set_location_level(LevelFilter::Off)
                .add_filter_ignore_str("html5ever")
                .build();

            let mut outputs: Vec<Box<dyn SharedLogger>> = vec![WriteLogger::new(
                LevelFilter::Info,
                config.clone(),
                log_proxy.clone(),
            )];

            if !handler.disable_logs_terminal_output {
                outputs.insert(0, TermLogger::new(log_level, config, TerminalMode::Mixed));
            }

            CombinedLogger::init(outputs).expect("unable to initialize logs");

            // Activate logging for panics
            log_panics::init();
        }

        // If the process doesn't require linux capabilities, disable them
        if !handler.requires_linux_capabilities {
            if let Err(err) = crate::capabilities::clear_capabilities() {
                error!("unable to clear linux capabilities: {err}");
            }
        }

        // If explicitly requested, we show the Dock icon on macOS
        // We need to enable this selectively, otherwise we would end up with multiple
        // dock icons due to the multi-process nature of espanso.
        #[cfg(target_os = "macos")]
        if handler.show_in_dock {
            espanso_mac_utils::convert_to_foreground_app();
        }

        let mut cli_args: CliModuleArgs = CliModuleArgs::default();

        if handler.requires_paths || handler.requires_config {
            let force_config_path = get_path_override(&matches, "config_dir", "ESPANSO_CONFIG_DIR");
            let force_package_path =
                get_path_override(&matches, "package_dir", "ESPANSO_PACKAGE_DIR");
            let force_runtime_path =
                get_path_override(&matches, "runtime_dir", "ESPANSO_RUNTIME_DIR");

            let paths = crate::path::resolve_paths(
                force_config_path.as_deref(),
                force_package_path.as_deref(),
                force_runtime_path.as_deref(),
            );

            cli_args.paths_overrides = Some(PathsOverrides {
                config: force_config_path,
                packages: force_package_path,
                runtime: force_runtime_path,
            });

            info!("reading configs from: {:?}", paths.config.display());
            info!("reading packages from: {:?}", paths.packages.display());
            info!("using runtime dir: {:?}", paths.runtime.display());
            log_system_info();

            if handler.requires_config {
                let config_result = load_config(&paths.config).expect("unable to load config");

                cli_args.config_store = Some(config_result.config_store);
                cli_args.match_store = Some(config_result.match_store);
                cli_args.non_fatal_errors = config_result.non_fatal_errors;
            }

            if handler.enable_logs {
                log_proxy
                    .set_output_file(
                        &paths.runtime.join(LOG_FILE_NAME),
                        handler.log_mode == LogMode::Read,
                        handler.log_mode == LogMode::CleanAndAppend,
                    )
                    .expect("unable to set up log output file");
            }

            cli_args.paths = Some(paths);
        }

        // try to invoke `kdotool` to see if you have it or not.
        #[cfg(target_os = "linux")]
        #[cfg(feature = "wayland")]
        if Command::new("kdotool")
            .arg("getactivewindow")
            .arg("getwindowclassname")
            .output()
            .is_ok()
        {
        } else {
            info!("kdotool missing or not available for the current wayland DE.");
        }

        if let Some(args) = matches.subcommand_matches(&handler.subcommand) {
            cli_args.cli_args = Some(args.clone());
        }

        let exit_code = (handler.entry)(cli_args);

        std::process::exit(exit_code);
    } else {
        // No handler at this point means subcommand was not provided. Could also use clap's
        // `arg_required_else_help`, but that makes it more difficult to handle launching from app
        // bundle on macos, which will not have a subcommand specified.
        clap_instance.print_help().expect("unable to print help");
        std::process::exit(1);
    }
}

fn get_path_override(matches: &ArgMatches, argument: &str, env_var: &str) -> Option<PathBuf> {
    if let Some(path) = matches.value_of(argument) {
        let path = PathBuf::from(path.trim());
        if path.is_dir() {
            Some(path)
        } else {
            error_eprintln!(
                "已指定参数 {}，但它未指向有效的目录，请先创建该目录。",
                argument
            );
            std::process::exit(1);
        }
    } else if let Ok(path) = std::env::var(env_var) {
        let path = PathBuf::from(path.trim());
        if path.is_dir() {
            Some(path)
        } else {
            error_eprintln!(
                "已设置环境变量 {}，但它未指向有效的目录，请先创建该目录。",
                env_var
            );
            std::process::exit(1);
        }
    } else {
        None
    }
}

/// # Aliases pre-processing
///
/// Before clap gets to parse the arguments, we want to work with them. This is
/// because clap is unable to alias one subcommand to a different (upper) level
/// of the same command.
/// I found `App::visible_alias("alias")` but it only works on the same level,
/// like:
/// `espanso service start` for `espanso service st`
fn preprocess_aliases(mut args: Vec<String>) -> Vec<String> {
    // make sure the vec is not empty
    debug_assert!(
        !args.is_empty(),
        "Preprocess aliases got an empty vec! {args:#?}"
    );

    if args.len() >= 2 {
        // Find the first non-flag argument (the command)
        let mut command_index = None;
        for (i, arg) in args.iter().enumerate().skip(1) {
            if !arg.starts_with('-') {
                command_index = Some(i);
                break;
            }
        }

        if let Some(index) = command_index {
            // Clone the command string to avoid borrowing issues
            let command = args[index].clone();

            // Check if this is already a proper subcommand structure
            // (e.g., "espanso service start" should not be transformed)
            let is_already_expanded = if index + 1 < args.len() {
                matches!(command.as_str(), "service" | "package")
            } else {
                false
            };

            if !is_already_expanded {
                match command.as_str() {
                    "start" | "restart" | "stop" | "status" => {
                        args[index] = "service".to_string();
                        args.insert(index + 1, command);
                    }
                    "install" | "uninstall" => {
                        args[index] = "package".to_string();
                        args.insert(index + 1, command);
                    }
                    _ => {
                        // No transformation needed
                    }
                }
            }
        }
    }
    args
}

#[cfg(test)]
mod tests {
    use super::preprocess_aliases;

    #[test]
    fn test_preprocess_aliases_service_start() {
        let args = vec!["espanso".to_string(), "start".to_string()];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "service", "start"]);
    }

    #[test]
    fn test_preprocess_aliases_service_restart() {
        let args = vec!["espanso".to_string(), "restart".to_string()];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "service", "restart"]);
    }

    #[test]
    fn test_preprocess_aliases_service_stop() {
        let args = vec!["espanso".to_string(), "stop".to_string()];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "service", "stop"]);
    }

    #[test]
    fn test_preprocess_aliases_service_status() {
        let args = vec!["espanso".to_string(), "status".to_string()];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "service", "status"]);
    }

    #[test]
    fn test_preprocess_aliases_package_install() {
        let args = vec!["espanso".to_string(), "install".to_string()];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "package", "install"]);
    }

    #[test]
    fn test_preprocess_aliases_package_uninstall() {
        let args = vec!["espanso".to_string(), "uninstall".to_string()];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "package", "uninstall"]);
    }

    #[test]
    fn test_preprocess_aliases_with_additional_args() {
        let args = vec![
            "espanso".to_string(),
            "start".to_string(),
            "--unmanaged".to_string(),
        ];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "service", "start", "--unmanaged"]);
    }

    #[test]
    fn test_preprocess_aliases_no_alias_needed() {
        let args = vec![
            "espanso".to_string(),
            "service".to_string(),
            "start".to_string(),
        ];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "service", "start"]);
    }

    #[test]
    fn test_preprocess_aliases_unknown_command() {
        let args = vec!["espanso".to_string(), "unknown".to_string()];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "unknown"]);
    }

    #[test]
    fn test_preprocess_aliases_only_program_name() {
        let args = vec!["espanso".to_string()];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso"]);
    }

    #[test]
    fn test_preprocess_aliases_preserves_case() {
        let args = vec!["espanso".to_string(), "START".to_string()];
        let result = preprocess_aliases(args);
        // Should not match since we're checking exact string match
        assert_eq!(result, vec!["espanso", "START"]);
    }

    #[test]
    fn test_preprocess_aliases_install_with_package_name() {
        let args = vec![
            "espanso".to_string(),
            "install".to_string(),
            "my-package".to_string(),
        ];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "package", "install", "my-package"]);
    }

    #[test]
    fn test_preprocess_aliases_skips_vebose_argument() {
        let args = vec!["espanso".to_string(), "-v".to_string(), "start".to_string()];
        let result = preprocess_aliases(args);
        assert_eq!(result, vec!["espanso", "-v", "service", "start"]);
    }
}
