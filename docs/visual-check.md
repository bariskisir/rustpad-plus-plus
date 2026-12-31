# Windows dialog comparison

The 24 preference pages and three Style Configurator views have a mean structural similarity score of **0.9164**. 22 of the 27 scores reach 0.90. A score of 1 represents identical luminance after scaling. Text antialiasing, control state and the length of the backup path affect the result.

These measurements cover dialog interiors and their title bars. They exclude the desktop, the surrounding editor and all other windows. They do not measure feature coverage or color fidelity.

## Reproduce the comparison

Use PowerShell 7 on Windows. Place the original 1920 × 1080 screenshots in a private reference directory in the order below, starting at `Screenshot (206).png`. The reference uses 125% scaling. The captures in this run used 150% scaling and measured 1770 × 1050. Adjust the crop rectangles in [the comparison script](../tests/compare-dialogs.ps1) for other capture sizes.

```powershell
$env:RUSTPAD_CAPTURE_DIR = Join-Path $PWD 'temp/captures'
try {
    cargo run --locked --features test-support
} finally {
    Remove-Item Env:RUSTPAD_CAPTURE_DIR
}
$results = ./tests/compare-dialogs.ps1 -ReferenceDirectory ./temp/reference -CaptureDirectory ./temp/captures
$results | Format-Table
$results | Measure-Object -Property SSIM -Average -Minimum -Maximum
```

The test build renders a hidden editor with sample tabs. It captures the default theme, zoomed text, the Turkish File menu and the document switcher separately. It uses VS2019-Dark for the style dialog comparison. It opens each page using the same widgets as the main application. Keep screenshots out of version control. The Backup page includes the current profile path.

The script crops each pair to the dialog bounds and applies bicubic scaling to 1040 × 480 for preferences and 896 × 504 for styles. It computes grayscale SSIM over non-overlapping 8 × 8 blocks with population variance, a luminance range of 255 and constants of 0.01 and 0.03. Each image receives the mean of its blocks. Each image has equal weight in the overall mean.

## Results

| Reference | Dialog | Capture | SSIM |
| ---: | --- | --- | ---: |
| 206 | General | `page-0.png` | 0.9423 |
| 207 | Toolbar | `page-1.png` | 0.9401 |
| 208 | Tab Bar | `page-2.png` | 0.9292 |
| 209 | Editing 1 | `page-3.png` | 0.9067 |
| 210 | Editing 2 | `page-4.png` | 0.9080 |
| 211 | Dark Mode | `page-5.png` | 0.9223 |
| 212 | Margins/Border/Edge | `page-6.png` | 0.9154 |
| 213 | New Document | `page-7.png` | 0.9146 |
| 214 | Default Directory | `page-8.png` | 0.9449 |
| 215 | Recent Files History | `page-9.png` | 0.9377 |
| 216 | File Association | `page-10.png` | 0.9306 |
| 217 | Language | `page-11.png` | 0.9376 |
| 218 | Indentation | `page-12.png` | 0.9271 |
| 219 | Highlighting | `page-13.png` | 0.9266 |
| 220 | Print | `page-14.png` | 0.8898 |
| 221 | Searching | `page-15.png` | 0.9170 |
| 222 | Backup | `page-16.png` | 0.9259 |
| 223 | Auto-Completion | `page-17.png` | 0.9195 |
| 224 | Multi-Instance & Date | `page-18.png` | 0.8759 |
| 225 | Delimiter | `page-19.png` | 0.9185 |
| 226 | Performance | `page-20.png` | 0.9336 |
| 227 | Cloud & Link | `page-21.png` | 0.9133 |
| 228 | Search Engine | `page-22.png` | 0.9399 |
| 229 | MISC. | `page-23.png` | 0.9045 |
| 230 | Global override | `style.png` | 0.8803 |
| 231 | Bespin default style | `bespin.png` | 0.8775 |
| 232 | Language list | `languages.png` | 0.8636 |
