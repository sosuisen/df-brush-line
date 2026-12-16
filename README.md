# Brush line

[日本語](README.ja.md)

A **drawing function** for [sss-zine](https://github.com/sosuisen/sss-zine).
It draws one horizontal line that looks drawn with a brush. The thickness of the line changes at random.

The name in the menu of the app is 「筆の横線」. The labels are in Japanese.

## Fields

| Label | Field | Range | Default | Meaning |
| --- | --- | --- | --- | --- |
| 太さ | `thickness` | 5 to 100 | 50 | The largest thickness, in percent of the height of the figure. |
| 太さの変化 | `variation` | 0 to 100 | 50 | How much thinner the line can become. With 0, the thickness does not change. |
| 変化の細かさ | `waves` | 2 to 50 | 8 | How many times the thickness changes from end to end. |
| 入り抜き | `taper` | `start`, `end`, `both`, `none` | `both` | The ends that become thin. The other ends are round. |
| 色 | `color` | a color | `000000ff` | The color and the opacity. |
| 乱数の種 | `seed` | a whole number | 1 | The same seed gives the same line. |

The app stretches the figure to its frame. A wide frame makes the changes of the thickness longer. A tall frame makes the line thicker.

## Build and install

You need [Rust](https://rustup.rs/), installed with rustup.

```
cargo preview           # open a window that draws the line
cargo test              # run the tests
cargo wasm              # build and check dist/df-brush-line.wasm
./install.sh            # macOS and Linux: copy the plugin file into the app
.\install.ps1           # Windows: copy the plugin file into the app
```

Start sss-zine again after you copy the file.

The rules of a drawing function are in [docs/rules.md](docs/rules.md).

## License

MIT. See [LICENSE](LICENSE).
