#!/usr/bin/env pwsh

# Stop on any error
$ErrorActionPreference = "Stop"

# Enable verbose output
# Set-PSDebug -Strict -Trace 1

$TARGET_DIR = "target/windows/portable"
$RESOURCE_DIR = "target/windows/resources"

# Check if the resources were previously built
if (-not (Test-Path $RESOURCE_DIR)) {
    Write-Error "You need to build the windows resources first.`nPlease run scripts/build_windows_resources.ps1"
    exit 1
}

function Main {
    # Clean the target directory
    if (Test-Path $TARGET_DIR) {
        Remove-Item $TARGET_DIR -Recurse -Force
    }

    # Remove the portable folder if found
    if (Test-Path "target/windows/espanso-portable") {
        Remove-Item "target/windows/espanso-portable" -Recurse -Force
    }

    # Copy the resources directory
    Copy-Item -Path $RESOURCE_DIR -Destination $TARGET_DIR -Recurse -Force

    # Create the launcher script
    $launcherContent = 'start espansod.exe launcher'
    $launcherContent | Out-File "$TARGET_DIR/START_ESPANSO.bat" -Encoding ASCII

    New-Item -Path "$TARGET_DIR/.espanso" -ItemType Directory -Force | Out-Null
    New-Item -Path "$TARGET_DIR/.espanso-runtime" -ItemType Directory -Force | Out-Null

    $readmeContent = @"
欢迎使用 Espanso 简体中文版（绿色便携版）！

双击 "START_ESPANSO.bat" 即可启动 Espanso。

首次运行后，同目录下的 ".espanso" 文件夹中会自动生成配置文件，
你可以在其中的 match/base.yml 和 config/default.yml 中编写自己的快捷词条与配置。

更多详细用法请访问官方文档：
https://espanso.org/docs/

重要提示：请勿随意删除本目录中的任何文件或文件夹，否则 Espanso 可能无法正常运行。


进阶用户说明：

Espanso 同时提供丰富的命令行（CLI）工具。你可以打开终端进入当前目录并运行 "espanso start"，
也可以运行 "espanso --help" 查看全部命令说明。

你可能注意到目录中同时存在 "espansod.exe" 和 "espanso.cmd" 两个文件。
在终端中使用时，请尽量通过 "espanso.cmd"（直接输入 espanso）调用，不要直接运行 "espansod.exe"，
以确保 Windows 终端的标准输入输出句柄能被正确管理。
"@
    $readmeContent | Out-File "$TARGET_DIR/README.txt" -Encoding UTF8

    Rename-Item -Path $TARGET_DIR -NewName espanso-portable
    Compress-Archive target/windows/espanso-portable target/windows/Espanso-Win-Portable-x86_64.zip -Force

    Write-Output "Espanso Portable created!"
}

Main @PSBoundParameters
