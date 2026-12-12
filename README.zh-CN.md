<p align="center">
  <img src="assets/uac-maintenance-tray.svg" width="128" alt="UAC Maintenance Tray 盾牌图标">
</p>

<h1 align="center">UAC Maintenance Tray</h1>

<p align="center">安装时确认一次，之后 Windows 不再弹窗。</p>

<p align="center"><a href="README.md">English</a></p>

<p align="center">
  <img src="docs/design/screenshots/panel-silent-zh-CN.png" width="360" alt="托盘面板：一个处于开启状态、标着“静默”的盾形开关，旁边是设置方块">
</p>

> [!WARNING]
> 开启静默提权后，**你运行的任何程序都能不经提示获得管理员权限**，恶意软件也一样。只在完全由你自己掌控的电脑上使用。

## 会有什么不同

- **只确认一次。** 安装时 Windows 问你一次。之后管理员的提权请求不再弹出同意对话框（`ConsentPromptBehaviorAdmin = 0`）。`EnableLUA` 保持开启，程序仍以普通权限启动，仍需申请提权。
- **登录时已经在运行。** 计划任务在登录时以管理员身份启动托盘，不弹窗。再次打开程序只会唤出正在运行的托盘，不会再问。
- **一个开关就是全部界面。** 点通知区域的盾牌：开关的位置、颜色和标记就是当前状态。悬停任意控件会出现一句话气泡；其余内容都在设置页。
- **其他工具说了算。** 组策略、管理员或其他程序写入了不同的值时，托盘不会改回去，而是关闭自己的开关并提示你。

## 盾牌

| | 状态 |
|---|---|
| <img src="docs/design/screenshots/panel-silent-zh-CN.png" width="300" alt="静默"> | **静默。** 提示已关闭，托盘保持关闭。 |
| <img src="docs/design/screenshots/panel-ask-zh-CN.png" width="300" alt="询问"> | **询问。** 提示已开启。按下开关即可静默。 |
| <img src="docs/design/screenshots/panel-changed-zh-CN.png" width="300" alt="被改回"> | **被改回。** 别的东西改了这个值，托盘已让路；按下开关可以重新接管。 |
| <img src="docs/design/screenshots/panel-uac-off-zh-CN.png" width="300" alt="UAC 已禁用"> | **UAC 已禁用。** `EnableLUA = 0`，无事可做，托盘不做任何更改。 |

托盘图标带有同样的标记。左键打开面板，右键打开简短菜单。**Esc** 先从设置返回，再关闭面板。

<img src="docs/design/screenshots/panel-settings-zh-CN.png" width="360" alt="设置：开机启动、主题、语言、四种状态的图例，以及卸载和退出">

设置页：开机启动、主题、语言（跟随 Windows、English、中文）、四种状态的图例，底部是卸载和退出。

## 安装

1. 从最新的 [Release](https://github.com/Nongfsq/uac-maintenance-tray/releases/latest) 下载 `uac-maintenance-tray.exe` 和 `uac-maintenance-tray.exe.sha256`。
2. 核对哈希与 `.sha256` 文件一致：

   ```powershell
   (Get-FileHash .\uac-maintenance-tray.exe -Algorithm SHA256).Hash.ToLower()
   ```

3. 运行 exe。默认选中 **静默**；点那张卡片可改为 **询问**。
4. 点 **安装**，在 Windows 提示中确认。

<img src="docs/design/screenshots/setup-form-zh-CN.png" width="440" alt="安装窗口：Program Files、开机、静默三张卡片，下方是安装轨道">

安装会把 exe 复制到 `C:\Program Files\UAC Maintenance Tray\`，注册登录任务，然后自己关闭。下载的文件之后可以删除；运行更新的版本时会显示 **更新**。按 **Esc** 取消。exe 未签名，SmartScreen 可能会先发出警告。

### 从 1.x 升级

1.x 是另一个 .NET 程序，带定时维护模式。安装 2.0 前先退出 1.x（如果维护模式正在运行，先结束它），然后删除它的文件夹。如果 1.x 的恢复任务（`UacMaintenanceTray-AutoRestore`）之后又把提示恢复了，2.0 会显示 **被改回**；按一下开关即可重新接管。

## 卸载

打开面板进入设置，点虚线盾牌，再确认 **卸载**。托盘会恢复它替换掉的值（如果当前值仍由它写入），删除登录任务和设置，安装文件夹在下次重启时删除。

托盘已不在、提示仍然关闭时，见 [手动恢复](docs/security-model.md#manual-recovery)（英文）。

## 它会动什么、不会动什么

- 只写一个 Windows 策略值：`ConsentPromptBehaviorAdmin`。从不改 `EnableLUA`、Defender、防火墙或 SmartScreen。
- 只有两条提权路径：安装时的那次提示，以及安装注册的登录任务。没有服务、驱动、Run 键启动项，也不会自动更新。
- 提权运行的托盘只从普通用户无法写入的位置读取代码和设置：`Program Files`、`HKLM\SOFTWARE\UacMaintenanceTray`，以及编译进 exe 的字符串。
- 不向任何地方发送数据，只在 exe 旁边保留一份简短的事件日志。

详见 [安全模型](docs/security-model.md)（英文）。

## 构建

一个基于 `windows` crate 的 Rust 项目：Win32、Direct2D、DirectWrite，不依赖运行时。

```powershell
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

测试从不改动本机 UAC 策略，还会把每个界面渲染到 `target/ui-shots/`。安装和卸载只在 Windows 沙盒或一次性虚拟机中试。发布版由 `Release` 工作流根据带注释的标签构建。

## 文档

- [安全模型](docs/security-model.md)：对 Windows 做了什么，以及如何恢复
- [体验规范](docs/design/experience.md)：布局、图标与动效
- [决策 0001](docs/decisions/0001-rust-rewrite-silent-elevation.md)：为什么 2.0 用 Rust 重写
- [全部文档](docs/README.md) · [贡献指南](CONTRIBUTING.md) · [安全策略](SECURITY.md)

## 支持

如果这个项目对你有用，可以请我喝杯咖啡。

<a href="https://buymeacoffee.com/frankmenger"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="44"></a>

## 许可

[MIT](LICENSE)。UAC Maintenance Tray 是独立项目，与 Microsoft 无关联，也未获其认可。Windows 是 Microsoft 集团公司的商标。
