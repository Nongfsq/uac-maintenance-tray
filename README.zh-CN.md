<p align="center">
  <img src="assets/uac-maintenance-tray.svg" width="144" alt="UAC Maintenance Tray 盾牌图标">
</p>

<h1 align="center">UAC Maintenance Tray</h1>

<p align="center">安装时确认一次，之后 Windows 不再弹窗。</p>

<p align="center"><a href="README.md">English README</a></p>

> [!WARNING]
> 开启静默提升后，**你运行的任何程序都能不经提示获得管理员权限**，恶意软件也一样。只在完全由你自己掌控的电脑上使用。

## 它做什么

- 关闭 UAC 管理员同意提示（`ConsentPromptBehaviorAdmin = 0`）并保持关闭。`EnableLUA` 保持开启。
- 通过计划任务随 Windows 启动，直接以管理员身份运行：登录时不弹窗。
- 在通知区域显示一个盾牌。点击打开一个控件：盾形开关本身就是当前状态。悬停任意控件可看到说明；设置（开机启动、主题、语言、卸载）一键可达。
- 别人改了设置就让路。组策略、管理员或其他工具写入了不同的值时，托盘关闭自己的开关并提示你，不会改回去。

一个用 Rust 编写的小型原生 exe（Win32、Direct2D）。没有 .NET、没有服务、没有遥测、不会自动更新。

## 安装

1. 从最新的 [GitHub Release](https://github.com/Nongfsq/uac-maintenance-tray/releases) 下载 `uac-maintenance-tray.exe` 和 `uac-maintenance-tray.exe.sha256`。
2. 核对哈希：

   ```powershell
   (Get-FileHash .\uac-maintenance-tray.exe -Algorithm SHA256).Hash.ToLower()
   ```

3. 运行 exe，打开安装窗口；“静默”卡片（关闭 UAC 提示）默认开启。
4. 点 **安装** 轨道，在 Windows 唯一的一次提示中确认。完成后安装窗口会自己关闭；按 **Esc** 取消。

安装会把 exe 复制到 `C:\Program Files\UAC Maintenance Tray\` 并注册登录任务。下载的文件之后可以删除。运行更新的版本时会显示 **更新**。

exe 未签名，SmartScreen 可能会先发出警告。

## 使用

| 盾牌 | 含义 |
|---|---|
| 实心、闪电 | UAC 提示已关闭 |
| 空心、圆点 | UAC 提示已开启 |
| 空心、`!` | 已被外部更改 |
| 空心、斜线 | UAC 已禁用（`EnableLUA = 0`），不做任何更改 |

左键打开面板，右键打开简短菜单。**Esc** 先从设置返回，再关闭面板。

## 卸载

打开面板进入设置，点虚线盾牌，再点 **卸载**。托盘会恢复它替换掉的值（如果当前值仍由它写入），删除登录任务和设置，安装文件夹在下次重启时删除。

托盘已不在时如何手动恢复：见 [安全模型](docs/SECURITY-MODEL.md#manual-recovery)（英文）。

## 构建

Windows 上的 Rust stable（发布构建用 MSVC 工具链）：

```powershell
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

测试从不改动本机 UAC 策略。安装和卸载只在 Windows 沙盒或一次性虚拟机中试。发布版只由带注释标签触发的 `Release` 工作流生成。

## 文档

- [安全模型](docs/SECURITY-MODEL.md)
- [托盘体验：布局与动效](docs/ux/tray-experience.md)
- [决策 0001：Rust 重写](docs/decisions/0001-rust-rewrite-silent-elevation.md)
- [贡献指南](CONTRIBUTING.md) · [安全策略](SECURITY.md)

## 支持

如果这个项目对你有用，可以请我喝杯咖啡。

<a href="https://buymeacoffee.com/frankmenger"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="44"></a>

## 许可

[MIT](LICENSE)。UAC Maintenance Tray 是独立项目，与 Microsoft 无关联，也未获其认可。Windows 是 Microsoft 集团公司的商标。
