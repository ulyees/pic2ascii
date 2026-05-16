# Pic2Ascii

<p align="center">
  <img src="assets/icon.svg" width="112" height="112" alt="Pic2Ascii logo">
</p>

<p align="center">
  <b>轻量、快速、强大的图片转字符画工具。</b><br>
  支持终端字符画、彩色 ANSI 输出、HTML 导出、透明背景处理、边缘增强、自定义字符集。
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2021-orange">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-blue">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-brightgreen">
</p>

---

## ✨ 功能特性

- 🖼️ 支持常见图片格式：PNG、JPG/JPEG、GIF、WebP、BMP、ICO、TIFF
- 🎨 支持 ANSI 24-bit 真彩色终端输出
- 🌐 支持彩色 HTML 导出，适合分享和保存
- 🧩 支持透明 PNG 背景自动混合
- 🧱 内置多种字符集：标准、高密度、方块、线条
- 🔤 支持自定义字符密度表
- 🌓 支持反色、亮度、对比度调整
- ✨ 支持边缘增强，让轮廓更明显
- 🪶 依赖少，打包体积小，绿色便携
- 🪟 Windows 下可自动嵌入 exe 图标

---

## 📦 项目结构

```txt
pic2ascii/
├─ Cargo.toml
├─ build.rs
├─ README.md
├─ LICENSE
├─ .gitignore
├─ assets/
│  ├─ icon.svg
│  ├─ icon.png
│  └─ icon.ico
└─ src/
   └─ main.rs
```

---

## 🚀 快速开始

### 1. 安装 Rust

如果你还没有安装 Rust：

```bash
winget install Rustlang.Rustup
```

或者前往 Rust 官网安装 Rustup。

安装完成后检查：

```bash
rustc --version
cargo --version
```

---

### 2. 克隆或下载项目

```bash
git clone https://github.com/your-name/pic2ascii.git
cd pic2ascii
```

如果你是直接下载 ZIP，解压后进入项目目录即可。

---

### 3. 编译

开发模式：

```bash
cargo build
```

发布模式：

```bash
cargo build --release
```

编译完成后，可执行文件位置：

```txt
target/release/pic2ascii.exe      # Windows
target/release/pic2ascii          # macOS / Linux
```

---

## 🧪 基础使用

### 在终端直接显示字符画

```bash
pic2ascii input.jpg
```

如果你没有把程序加入环境变量，可以使用：

```bash
./target/release/pic2ascii input.jpg
```

Windows PowerShell：

```powershell
.\target\release\pic2ascii.exe input.jpg
```

---

### 指定字符画宽度

```bash
pic2ascii input.jpg -w 160
```

宽度越大，细节越多，但终端显示会越宽。

---

### 保存为 txt

```bash
pic2ascii input.jpg -w 160 -o output.txt
```

---

### 彩色终端输出

```bash
pic2ascii input.jpg -w 120 --color
```

Windows Terminal、PowerShell 7、iTerm2、现代 Linux 终端通常都支持 ANSI 真彩色。

---

### 保存 ANSI 彩色文本

```bash
pic2ascii input.jpg -w 120 --color --ansi-output -o output.ansi
```

适合在支持 ANSI 的终端中重新播放：

```bash
cat output.ansi
```

Windows PowerShell：

```powershell
Get-Content .\output.ansi
```

---

### 导出 HTML

```bash
pic2ascii input.jpg -w 200 --html art.html --color
```

打开 `art.html` 就可以看到彩色字符画。

---

## 🎛️ 参数说明

| 参数 | 说明 | 示例 |
|---|---|---|
| `input` | 输入图片路径 | `pic2ascii photo.jpg` |
| `-o, --output` | 输出 txt / ansi 文件 | `-o out.txt` |
| `--html` | 输出 HTML 文件 | `--html art.html` |
| `-w, --width` | 字符画宽度 | `-w 160` |
| `--height` | 字符画高度，不填则自动计算 | `--height 80` |
| `--ratio` | 字符宽高修正，默认 `0.5` | `--ratio 0.48` |
| `--charset` | 字符集：`standard`、`dense`、`blocks`、`lines` | `--charset dense` |
| `--chars` | 自定义字符密度表，从浅到深 | `--chars " .:-=+*#%@"` |
| `--invert` | 反色 | `--invert` |
| `--contrast` | 对比度，默认 `1.0` | `--contrast 1.35` |
| `--brightness` | 亮度，默认 `0` | `--brightness 20` |
| `--bg` | 透明背景混合色 | `--bg 0,0,0` |
| `--edge` | 边缘增强 | `--edge` |
| `--color` | 彩色终端 / 彩色 HTML | `--color` |
| `--no-color` | 强制禁用颜色 | `--no-color` |
| `--ansi-output` | `-o` 写出 ANSI 彩色转义码 | `--ansi-output -o out.ansi` |
| `--html-bg` | HTML 背景色 | `--html-bg "#111827"` |
| `--html-fg` | HTML 默认文字色 | `--html-fg "#e5e7eb"` |
| `--html-font-size` | HTML 字号 | `--html-font-size 8` |

---

## 📸 推荐命令

### 人物头像

```bash
pic2ascii avatar.jpg -w 120 --contrast 1.25 --edge
```

### 风景照片

```bash
pic2ascii landscape.jpg -w 180 --contrast 1.15
```

### Logo / 图标

```bash
pic2ascii logo.png -w 100 --charset blocks --contrast 1.4
```

### 黑底终端彩色效果

```bash
pic2ascii photo.png -w 150 --color --invert --bg 0,0,0 --contrast 1.3
```

### 生成适合分享的彩色网页

```bash
pic2ascii photo.jpg -w 220 --html art.html --color --contrast 1.2 --html-bg "#0f172a"
```

### 使用自定义字符集

```bash
pic2ascii input.jpg -w 140 --chars " .,:;irsXA253hMHGS#9B&@"
```

注意：`--chars` 应该从“最浅”排到“最深”。

---

## 🪟 Windows 图标说明

项目内置：

```txt
assets/icon.svg
assets/icon.png
assets/icon.ico
```

`build.rs` 会在 Windows 编译时尝试把 `assets/icon.ico` 嵌入到最终的 `pic2ascii.exe`。

如果 Windows 编译时提示找不到资源编译器：

- 使用 MSVC 工具链时，请安装 Visual Studio Build Tools
- 使用 GNU 工具链时，请确保 MinGW / windres 可用

普通 CLI 使用不受影响；如果不需要 exe 图标，也可以删除 `build.rs` 和 `winresource` 依赖。

---

## 📤 发布 Release

### 1. 编译 Release

```bash
cargo build --release
```

### 2. 找到产物

Windows：

```txt
target/release/pic2ascii.exe
```

macOS / Linux：

```txt
target/release/pic2ascii
```

### 3. 压缩产物

Windows：

```powershell
Compress-Archive -Path .\target\release\pic2ascii.exe, .\README.md, .\LICENSE -DestinationPath pic2ascii-windows-x64.zip
```

macOS / Linux：

```bash
zip pic2ascii-linux-x64.zip target/release/pic2ascii README.md LICENSE
```

### 4. 上传到 GitHub Releases

在 GitHub 项目页面中：

1. 点击右侧 `Releases`
2. 点击 `Draft a new release`
3. 新建 tag，例如 `v0.1.0`
4. 填写标题：`Pic2Ascii v0.1.0`
5. 上传 zip 文件
6. 点击 `Publish release`

---

## 🧊 体积优化

`Cargo.toml` 已经开启了偏向小体积的 Release 配置：

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

进一步压缩可以使用 UPX：

```bash
upx --best --lzma target/release/pic2ascii.exe
```

注意：部分杀毒软件可能会对 UPX 压缩的 exe 误报。开源发布时，建议同时提供未压缩版本。

---

## 🧠 效果调优建议

### 字符画太暗

```bash
pic2ascii input.jpg -w 140 --brightness 20
```

### 字符画太灰，没有层次

```bash
pic2ascii input.jpg -w 140 --contrast 1.4
```

### 轮廓不明显

```bash
pic2ascii input.jpg -w 140 --edge
```

### 图片比例看起来被压扁

尝试调整 `ratio`：

```bash
pic2ascii input.jpg -w 140 --ratio 0.45
pic2ascii input.jpg -w 140 --ratio 0.55
```

### 终端显示乱码

优先使用现代等宽字体：

- Cascadia Mono
- JetBrains Mono
- Consolas
- Fira Code

并确保终端使用 UTF-8。

Windows PowerShell 可尝试：

```powershell
chcp 65001
```

---

## 🔧 开发命令

格式化：

```bash
cargo fmt
```

检查：

```bash
cargo check
```

运行：

```bash
cargo run -- input.jpg -w 120 --color
```

发布编译：

```bash
cargo build --release
```

---

## 🗺️ 后续可扩展功能

- 批量转换整个文件夹
- 输出 PNG 字符画图片
- 视频逐帧转字符动画
- 交互式 TUI 预览
- 支持 Braille 盲文字符高精度模式
- 自动读取终端宽度
- WebAssembly 在线版本

---

## 📄 License

MIT License.
