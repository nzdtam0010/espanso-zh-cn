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

use crate::path::Paths;
use anyhow::{anyhow, bail, Context, Result};
use clap::ArgMatches;
use espanso_package::{PackageSpecifier, ProviderOptions, SaveOptions};

use crate::{error_eprintln, info_println};

pub fn install_package(paths: &Paths, matches: &ArgMatches) -> Result<()> {
    let package_name = matches
        .value_of("package_name")
        .ok_or_else(|| anyhow!("missing package name"))?;
    let version = matches.value_of("version");
    let force = matches.is_present("force");
    let refresh_index = matches.is_present("refresh-index");
    let external = matches.is_present("external");

    info_println!(
        "正在安装扩展包：{} - 版本：{}",
        package_name,
        version.unwrap_or("latest")
    );

    let (package_specifier, requires_external) = if let Some(git_repo) = matches.value_of("git") {
        let git_branch = matches.value_of("git-branch");
        let use_native_git = matches.is_present("use-native-git");

        (
            PackageSpecifier {
                name: package_name.to_string(),
                version: version.map(String::from),
                git_repo_url: Some(git_repo.to_string()),
                git_branch: git_branch.map(String::from),
                use_native_git,
            },
            true,
        )
    } else {
        // Install from the hub

        (
            PackageSpecifier {
                name: package_name.to_string(),
                version: version.map(String::from),
                ..Default::default()
            },
            false,
        )
    };

    if requires_external && !external {
        error_eprintln!("错误：请求的扩展包托管在外部仓库中，");
        error_eprintln!("其内容可能未经 Espanso 团队验证。");
        error_eprintln!("");
        error_eprintln!("出于安全考虑，Espanso 默认禁止安装未经验证的扩展包。");
        error_eprintln!("如果你信任该来源或已自行核查内容，可附加 '--external' 参数继续安装。");
        error_eprintln!("");

        bail!("installing from external repository without --external flag");
    }

    let package_provider = espanso_package::get_provider(
        &package_specifier,
        &paths.runtime,
        &ProviderOptions {
            force_index_update: refresh_index,
        },
    )
    .context("unable to obtain compatible package provider")?;

    info_println!("使用扩展包源：{}", package_provider.name());

    let package = package_provider.download(&package_specifier)?;

    info_println!(
        "找到扩展包：{} - 版本：{}",
        package.name(),
        package.version()
    );

    let archiver =
        espanso_package::get_archiver(&paths.packages).context("unable to get package archiver")?;

    archiver
        .save(
            &*package,
            &package_specifier,
            &SaveOptions {
                overwrite_existing: force,
            },
        )
        .context("unable to save package")?;

    info_println!("扩展包安装完成！");

    Ok(())
}
