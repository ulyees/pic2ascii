use anyhow::{bail, Context, Result};
use clap::{Parser, ValueEnum};
use image::imageops::FilterType;
use image::{ImageReader, Rgb, RgbImage, RgbaImage};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CharsetPreset {
    /// 通用字符集，兼容性最好
    Standard,
    /// 高密度字符集，细节最多，适合照片
    Dense,
    /// 方块字符集，适合像素风、Logo、图标
    Blocks,
    /// 细线风格，适合轮廓图
    Lines,
}

impl CharsetPreset {
    fn chars(self) -> Vec<char> {
        match self {
            CharsetPreset::Standard => " .:-=+*#%@".chars().collect(),
            CharsetPreset::Dense => {
                " .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$"
                    .chars()
                    .collect()
            }
            CharsetPreset::Blocks => " ░▒▓█".chars().collect(),
            CharsetPreset::Lines => " ._-=+|/\\*#%@".chars().collect(),
        }
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "pic2ascii",
    version,
    author,
    about = "Lightweight image to ASCII art converter",
    long_about = "A lightweight, fast and practical image-to-ASCII-art converter. It supports plain text, ANSI truecolor terminal output, HTML export, transparent image blending, contrast/brightness adjustment, inversion, edge enhancement and custom character sets."
)]
struct Args {
    /// 输入图片路径，例如 input.jpg
    input: PathBuf,

    /// 输出文本文件路径。不指定则打印到终端
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// 输出 HTML 文件路径，适合保留彩色字符画
    #[arg(long)]
    html: Option<PathBuf>,

    /// 字符画宽度，单位为字符数量
    #[arg(short = 'w', long, default_value_t = 100)]
    width: u32,

    /// 字符画高度。不传则根据图片比例和 ratio 自动计算
    #[arg(long)]
    height: Option<u32>,

    /// 字符宽高修正系数。终端字符通常比像素更高，0.45 到 0.55 通常比较自然
    #[arg(long, default_value_t = 0.5)]
    ratio: f32,

    /// 预设字符集
    #[arg(long, value_enum, default_value_t = CharsetPreset::Dense)]
    charset: CharsetPreset,

    /// 自定义字符密度表，从浅到深，例如 " .:-=+*#%@"
    #[arg(long)]
    chars: Option<String>,

    /// 反色：让亮部使用更密字符，适合黑底终端或特殊艺术效果
    #[arg(long)]
    invert: bool,

    /// 对比度，1.0 为原图，推荐 1.1 到 1.6
    #[arg(long, default_value_t = 1.0)]
    contrast: f32,

    /// 亮度，推荐范围 -100 到 100
    #[arg(long, default_value_t = 0)]
    brightness: i32,

    /// 透明背景混合色，例如 255,255,255 或 0,0,0
    #[arg(long, default_value = "255,255,255", value_parser = parse_rgb)]
    bg: [u8; 3],

    /// 边缘增强，让轮廓更清楚
    #[arg(long)]
    edge: bool,

    /// 彩色终端输出，使用 ANSI 24-bit truecolor
    #[arg(long)]
    color: bool,

    /// 即使指定了 --color，也强制禁用终端颜色
    #[arg(long)]
    no_color: bool,

    /// 与 -o 同时使用时，把 ANSI 彩色转义码也写入文件
    #[arg(long)]
    ansi_output: bool,

    /// HTML 背景色
    #[arg(long, default_value = "#ffffff")]
    html_bg: String,

    /// HTML 字体颜色。彩色 HTML 模式下此项只影响非彩色字符
    #[arg(long, default_value = "#111111")]
    html_fg: String,

    /// HTML 字号，单位 px
    #[arg(long, default_value_t = 7)]
    html_font_size: u32,
}

#[derive(Debug, Clone)]
struct Cell {
    ch: char,
    rgb: [u8; 3],
}

fn main() -> Result<()> {
    let args = Args::parse();

    validate_args(&args)?;

    let cells = convert_image_to_ascii(&args)?;
    let plain = render_plain(&cells);
    let ansi = render_ansi(&cells);

    if let Some(path) = &args.output {
        if args.ansi_output {
            fs::write(path, &ansi).with_context(|| format!("写入 ANSI 文本失败：{}", path.display()))?;
        } else {
            fs::write(path, &plain).with_context(|| format!("写入文本失败：{}", path.display()))?;
        }
        println!("文本已保存：{}", path.display());
    }

    if let Some(path) = &args.html {
        let html = render_html(
            &cells,
            &args.html_bg,
            &args.html_fg,
            args.html_font_size,
            args.color && !args.no_color,
        );
        fs::write(path, html).with_context(|| format!("写入 HTML 失败：{}", path.display()))?;
        println!("HTML 已保存：{}", path.display());
    }

    if args.output.is_none() && args.html.is_none() {
        if args.color && !args.no_color {
            print!("{ansi}");
        } else {
            print!("{plain}");
        }
    }

    Ok(())
}

fn validate_args(args: &Args) -> Result<()> {
    if args.width == 0 {
        bail!("width 不能为 0");
    }

    if matches!(args.height, Some(0)) {
        bail!("height 不能为 0");
    }

    if args.ratio <= 0.0 {
        bail!("ratio 必须大于 0");
    }

    if args.contrast <= 0.0 {
        bail!("contrast 必须大于 0");
    }

    if let Some(chars) = &args.chars {
        if chars.chars().count() < 2 {
            bail!("自定义 chars 至少需要 2 个字符，并且应从浅到深排列");
        }
    }

    if args.html_font_size == 0 {
        bail!("html-font-size 不能为 0");
    }

    Ok(())
}

fn convert_image_to_ascii(args: &Args) -> Result<Vec<Vec<Cell>>> {
    let img = ImageReader::open(&args.input)
        .with_context(|| format!("无法打开图片：{}", args.input.display()))?
        .with_guessed_format()
        .context("无法识别图片格式")?
        .decode()
        .context("图片解码失败")?;

    let rgba = img.to_rgba8();
    let flattened = flatten_alpha(&rgba, args.bg);

    let original_w = flattened.width();
    let original_h = flattened.height();

    if original_w == 0 || original_h == 0 {
        bail!("图片尺寸无效");
    }

    let target_w = args.width;
    let target_h = match args.height {
        Some(h) => h,
        None => {
            let h = (original_h as f32 / original_w as f32) * target_w as f32 * args.ratio;
            h.round().max(1.0) as u32
        }
    };

    let resized = image::imageops::resize(&flattened, target_w, target_h, FilterType::Triangle);
    let luminance_map = build_luminance_map(&resized, args.contrast, args.brightness);

    let chars = match &args.chars {
        Some(custom) => custom.chars().collect::<Vec<char>>(),
        None => args.charset.chars(),
    };

    let mut rows = Vec::with_capacity(target_h as usize);

    for y in 0..target_h {
        let mut row = Vec::with_capacity(target_w as usize);

        for x in 0..target_w {
            let pixel = resized.get_pixel(x, y).0;
            let mut lum = luminance_map[y as usize][x as usize];

            if args.edge {
                let edge_value = edge_strength(&luminance_map, x as usize, y as usize);
                // 亮度降低会映射到更密的字符，所以边缘更明显。
                lum = (lum - edge_value * 0.65).clamp(0.0, 255.0);
            }

            let density = if args.invert { lum } else { 255.0 - lum };
            let idx = density_to_char_index(density, chars.len());

            row.push(Cell {
                ch: chars[idx],
                rgb: pixel,
            });
        }

        rows.push(row);
    }

    Ok(rows)
}

fn flatten_alpha(img: &RgbaImage, bg: [u8; 3]) -> RgbImage {
    let mut out = RgbImage::new(img.width(), img.height());

    for (x, y, pixel) in img.enumerate_pixels() {
        let [r, g, b, a] = pixel.0;
        let alpha = a as f32 / 255.0;

        let nr = blend_channel(r, bg[0], alpha);
        let ng = blend_channel(g, bg[1], alpha);
        let nb = blend_channel(b, bg[2], alpha);

        out.put_pixel(x, y, Rgb([nr, ng, nb]));
    }

    out
}

fn blend_channel(fg: u8, bg: u8, alpha: f32) -> u8 {
    ((fg as f32 * alpha) + (bg as f32 * (1.0 - alpha)))
        .round()
        .clamp(0.0, 255.0) as u8
}

fn build_luminance_map(img: &RgbImage, contrast: f32, brightness: i32) -> Vec<Vec<f32>> {
    let mut map = vec![vec![0.0; img.width() as usize]; img.height() as usize];

    for y in 0..img.height() {
        for x in 0..img.width() {
            let [r, g, b] = img.get_pixel(x, y).0;

            // Rec. 709 luminance，更符合人眼感知。
            let lum = 0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32;
            let adjusted = ((lum - 128.0) * contrast + 128.0 + brightness as f32)
                .clamp(0.0, 255.0);

            map[y as usize][x as usize] = adjusted;
        }
    }

    map
}

fn edge_strength(map: &[Vec<f32>], x: usize, y: usize) -> f32 {
    let h = map.len();
    let w = map[0].len();

    let left = if x > 0 { map[y][x - 1] } else { map[y][x] };
    let right = if x + 1 < w { map[y][x + 1] } else { map[y][x] };
    let up = if y > 0 { map[y - 1][x] } else { map[y][x] };
    let down = if y + 1 < h { map[y + 1][x] } else { map[y][x] };

    let dx = right - left;
    let dy = down - up;

    (dx * dx + dy * dy).sqrt().clamp(0.0, 255.0)
}

fn density_to_char_index(density: f32, char_count: usize) -> usize {
    if char_count <= 1 {
        return 0;
    }

    let max_idx = char_count - 1;
    let idx = (density.clamp(0.0, 255.0) / 255.0 * max_idx as f32).round() as usize;
    idx.min(max_idx)
}

fn render_plain(cells: &[Vec<Cell>]) -> String {
    let mut out = String::new();

    for row in cells {
        for cell in row {
            out.push(cell.ch);
        }
        out.push('\n');
    }

    out
}

fn render_ansi(cells: &[Vec<Cell>]) -> String {
    let mut out = String::new();

    for row in cells {
        for cell in row {
            let [r, g, b] = cell.rgb;
            out.push_str(&format!("\x1b[38;2;{r};{g};{b}m{}\x1b[0m", cell.ch));
        }
        out.push('\n');
    }

    out
}

fn render_html(cells: &[Vec<Cell>], bg: &str, fg: &str, font_size: u32, colored: bool) -> String {
    let line_height = font_size;
    let mut body = String::new();

    for row in cells {
        for cell in row {
            let ch = escape_html_char(cell.ch);

            if colored {
                let [r, g, b] = cell.rgb;
                body.push_str(&format!(
                    "<span style=\"color:rgb({r},{g},{b})\">{ch}</span>"
                ));
            } else {
                body.push_str(&ch);
            }
        }
        body.push('\n');
    }

    format!(
        r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Pic2Ascii Art</title>
<style>
:root {{
    color-scheme: light dark;
}}
* {{
    box-sizing: border-box;
}}
body {{
    margin: 0;
    min-height: 100vh;
    padding: 24px;
    background: {bg};
    color: {fg};
}}
.shell {{
    width: max-content;
    max-width: 100%;
    overflow: auto;
    padding: 20px;
    border-radius: 18px;
    box-shadow: 0 18px 60px rgba(0, 0, 0, 0.16);
    background: rgba(255, 255, 255, 0.72);
    backdrop-filter: blur(16px);
}}
pre {{
    margin: 0;
    font-family: Consolas, "Cascadia Mono", "JetBrains Mono", "SFMono-Regular", "Courier New", monospace;
    font-size: {font_size}px;
    line-height: {line_height}px;
    letter-spacing: 0;
    white-space: pre;
}}
@media (prefers-color-scheme: dark) {{
    .shell {{
        background: rgba(18, 18, 18, 0.72);
    }}
}}
</style>
</head>
<body>
<div class="shell">
<pre>{body}</pre>
</div>
</body>
</html>"#
    )
}

fn escape_html_char(ch: char) -> String {
    match ch {
        '&' => "&amp;".to_string(),
        '<' => "&lt;".to_string(),
        '>' => "&gt;".to_string(),
        '"' => "&quot;".to_string(),
        '\'' => "&#39;".to_string(),
        _ => ch.to_string(),
    }
}

fn parse_rgb(s: &str) -> std::result::Result<[u8; 3], String> {
    let parts: Vec<&str> = s.split(',').collect();

    if parts.len() != 3 {
        return Err("RGB 格式应为 r,g,b，例如 255,255,255".to_string());
    }

    let r = parts[0]
        .trim()
        .parse::<u8>()
        .map_err(|_| "r 必须是 0-255".to_string())?;

    let g = parts[1]
        .trim()
        .parse::<u8>()
        .map_err(|_| "g 必须是 0-255".to_string())?;

    let b = parts[2]
        .trim()
        .parse::<u8>()
        .map_err(|_| "b 必须是 0-255".to_string())?;

    Ok([r, g, b])
}
