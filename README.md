# ![Espanso Logo](images/espanso-dark.png#gh-dark-mode-only) ![Espanso Logo](images/espanso-light.png#gh-light-mode-only)

> **Espanso 全平台简体中文版** — 基于 Rust 编写的隐私优先、跨平台文本扩展工具

本项目基于上游 [espanso/espanso](https://github.com/espanso/espanso) 进行全平台（**Windows / macOS / Linux**）简体中文汉化与本地化适配，并通过 GitHub Actions 自动构建全平台安装包与绿色便携版。

---

## 本版汉化与改进内容

* **全平台图形界面（Modulo / wxWidgets）汉化**
  * 首次启动配置向导（欢迎页、开机自启、添加 PATH、macOS 辅助功能引导、应用目录提示、Linux X11/Wayland 检测提示、配置迁移页）
  * 欢迎窗口与“已在运行中”提示窗口
  * 搜索栏提示文案、内置命令名称
  * 自定义表单（Form）按钮与快捷键提示
  * 故障排查（Troubleshooting）配置错误诊断窗口
  * 文本查看器（TextView）及日志查看窗口
* **系统托盘与系统通知汉化**
  * 托盘右键菜单（启用/禁用、打开搜索栏、重载配置、打开配置文件夹、查看日志、退出、macOS 安全输入修复）
  * **修复 Windows 托盘菜单 UTF-8 编码问题**（原版 `mbstowcs` 在中文菜单下会出现乱码，已替换为 Win32 `MultiByteToWideChar(CP_UTF8)`）
  * 修复 Windows MSVC 下 C++ 界面源码 UTF-8 编译标志（`/utf-8` + `wxString::FromUTF8`）
  * Windows / macOS / Linux 系统通知与 macOS 安全输入修复弹窗
* **默认配置文件与便携版说明汉化**
  * 首次生成的 `config/default.yml` 与 `match/base.yml` 全面提供简体中文注释与示例
  * Windows 绿色便携版内附 `README.txt` 汉化
  * Linux `.desktop` 启动器添加中文注释（`Comment[zh_CN]`）
* **命令行（CLI）帮助与输出提示汉化**
  * 保留所有原生子命令与参数名称，完全兼容官方文档与现有脚本

---

## 快速配置示例

打开托盘右键菜单 → **打开配置文件夹**，编辑 `match/base.yml`（保存后自动热重载）：

```yaml
matches:
  # 单结果：输入 ;mail 自动直接替换为邮箱
  - trigger: ";mail"
    replace: "me@example.com"

  # 多结果：同一 trigger 配置多条，输入 @ 自动弹出候选框选择
  - trigger: "@"
    replace: "alice@example.com"
  - trigger: "@"
    replace: "bob@example.com"
```

---

## 全平台构建产物（Releases）

推送 `v*` 标签或手动触发 `Release All Platforms (zh-CN)` 工作流后，GitHub Actions 会自动编译并发布：

* **Windows (x86_64)**：`Espanso-Win-Installer-x86_64.exe`（安装版）、`Espanso-Win-Portable-x86_64.zip`（绿色便携版）
* **macOS (Universal)**：`Espanso-Mac-Universal.dmg`、`Espanso-Mac-Universal.zip`（同时支持 Apple Silicon 与 Intel）
* **Linux (x86_64)**：`Espanso-X11.AppImage`、`espanso-debian-x11-amd64.deb`、`espanso-debian-wayland-amd64.deb`

---

## 上游项目与开源协议

* 上游官方仓库：[espanso/espanso](https://github.com/espanso/espanso)
* 官方文档：[https://espanso.org/docs/](https://espanso.org/docs/)
* 开源协议：遵循原项目 [GPL-3.0 协议](/LICENSE)
