# icesweep

使用 Rust + [iced](https://iced.rs) 0.14 实现的 Windows 7 风格扫雷。

## 功能

- **难度**：初级（9×9 / 10 雷）、中级（16×16 / 40 雷）、高级（30×16 / 99 雷）以及自定义难度（宽 9–30、高 9–24、雷数 10–(宽×高−9)）。
- **操作**：
  - 左键翻开方块；第一下点击总是安全的，并会打开一片空地。
  - 右键插旗，再次右键切换为问号（可在选项中关闭）或取消标记。
  - 在已翻开的数字上同时按左右键，或按鼠标中键进行“和弦”翻开：周围旗帜数等于数字时，翻开其余相邻方块。
  - 点击笑脸按钮或按 `F2` 开始新游戏；按 `Esc` 关闭菜单或对话框。
- **界面**：仿 Win7 的蓝色玻璃风格、七段数码计时器 / 雷数计数器、笑脸状态（普通 / 惊讶 / 胜利墨镜 / 失败叉眼）、问号与旗帜、错误旗帜红叉、爆炸格红色高亮。
- **动画**：翻开方块时按 BFS 深度由内向外渐显（可在选项中关闭）。
- **统计**：按初级 / 中级 / 高级分别记录游戏局数、获胜局数、获胜百分比、最佳时间、当前连胜与最高连胜，可重置。
- **选项**：使用问号标记、显示动画、显示提示；统计、选项与自定义难度会保存到用户数据目录（Linux: `~/.local/share/icesweep/state.txt`）。
- **自适应窗口**：切换难度或确认自定义难度时窗口自动调整大小；对话框宽度会适应当前窗口宽度。

## 运行

```bash
cargo run --release
```

需要 Rust 1.85+（edition 2024，实际使用 1.99.1 构建验证）。

## 打包与安装

### Debian / Ubuntu / LoongArch (.deb)

`dist/` 目录中提供三个架构的安装包：

| 文件 | 架构 | 最低 glibc |
| --- | --- | --- |
| `dist/icesweep_0.1.0_amd64.deb` | x86_64 (`amd64`) | 2.28 |
| `dist/icesweep_0.1.0_arm64.deb` | aarch64 (`arm64`) | 2.28 |
| `dist/icesweep_0.1.0_loong64.deb` | LoongArch64 ABI 2.0 (`loong64`) | 2.36 |

```bash
sudo apt install ./dist/icesweep_0.1.0_amd64.deb
# 或
sudo dpkg -i dist/icesweep_0.1.0_amd64.deb && sudo apt-get -f install
```

安装后可在应用菜单中找到“扫雷 / icesweep”，或直接运行 `icesweep`。
安装包包含 `/usr/bin/icesweep`、桌面入口文件与 hicolor 图标，依赖的 Wayland/X11 运行库在 `Depends` 中声明；Vulkan/EGL 与中文字体作为 `Recommends`。

`loong64` 采用 LoongArch ABI 2.0（LP64D），目标三元组为 `loongarch64-unknown-linux-gnu`。

### Nix

提供 flake 与兼容 `nix-build` 的 `default.nix`：

```bash
nix build .#            # 或 nix-build default.nix
./result/bin/icesweep
# 或
nix run .
```

若本目录中的文件还没有加入 git，flake 源不会包含未跟踪文件，此时请使用 `nix-build default.nix`，或先 `git add` 后再执行 `nix build .#`。

作为 NixOS 模块 / flake 使用时可通过 overlay 或直接引用包：

```nix
# flake.nix
environment.systemPackages = [ inputs.icesweep.packages.${pkgs.system}.default ];
# 或使用 overlay
nixpkgs.overlays = [ inputs.icesweep.overlays.default ];
environment.systemPackages = [ pkgs.icesweep ];
```

Nix 包会通过 `wrapProgram` 自动补全运行时的 Wayland/X11、EGL/Vulkan 动态库搜索路径，无需手动设置 `LD_LIBRARY_PATH`。支持 `x86_64-linux` 与 `aarch64-linux`。

### 重新生成 .deb

`packaging/build-debs.sh` 会从以下三个 release 二进制生成 `.deb`：

- `target/x86_64-unknown-linux-gnu/release/icesweep`
- `target/aarch64-unknown-linux-gnu/release/icesweep`
- `target/loongarch64-unknown-linux-gnu/release/icesweep`

本次产物使用官方 Rust 1.99.1 的 `aarch64-unknown-linux-gnu` / `loongarch64-unknown-linux-gnu` 标准库交叉编译，并通过 Zig 的 glibc 桩以 `x86_64-linux-gnu.2.28`、`aarch64-linux-gnu.2.28`、`loongarch64-linux-gnu.2.36` 作为链接器，从而写入标准动态加载器路径和较低的 glibc 符号版本要求。

```bash
# 以实际路径替换 STRIP_* 与 DPKG_DEB
STRIP_AMD64=strip \
STRIP_ARM64=aarch64-linux-gnu-strip \
STRIP_LOONG64=loongarch64-unknown-linux-gnu-strip \
DPKG_DEB=dpkg-deb \
./packaging/build-debs.sh
```

## 测试

```bash
cargo test
```

包含 19 个单元测试：首点安全与开区、布雷与相邻计数、洪泛翻开、标记循环、和弦翻开 / 失手、胜负判定、自定义范围钳制、统计计算、持久化读写等。

## 代码结构

| 文件 | 说明 |
| --- | --- |
| `src/main.rs` | 应用状态、消息、更新逻辑、菜单与对话框界面、订阅（计时器 / 动画 / 快捷键） |
| `src/game.rs` | 纯游戏逻辑：棋盘、布雷、翻开、标记、和弦、胜负判定与单元测试 |
| `src/board.rs` | 画布渲染与鼠标交互：标题栏计数器、笑脸、方块、旗帜、地雷、数字、动画叠加层 |
| `src/anim.rs` | 翻开动画时间表 |
| `src/stats.rs` | 统计记录与胜率计算 |
| `src/store.rs` | 统计 / 选项 / 自定义配置的持久化 |
| `src/rng.rs` | 内置 SplitMix64 随机数生成器（无额外依赖） |
| `src/ui.rs` | 配色、控件样式与程序图标生成 |

> 注：`src/app.rs` 是工作区中已有的未参与编译的备用文件，当前实现不使用它。
