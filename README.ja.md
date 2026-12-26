# 筆の横線

[English](README.md)

[sss-zine](https://github.com/sosuisen/sss-zine)の**描画関数**です。
筆で書いたような横線を1本描きます。線の太さは、ランダムに変わります。

## フィールド

| ラベル | フィールド名 | 範囲 | 既定値 | 意味 |
| --- | --- | --- | --- | --- |
| 太さ | `thickness` | 5〜100 | 50 | 一番太いところの太さの上限。図の高さに対する%です。 |
| 太さの変化 | `variation` | 0〜100 | 50 | どこまで細くなるか。0なら、太さは変わりません。 |
| 変化の細かさ | `waves` | 2〜50 | 8 | 端から端までに、太さが変わる回数。 |
| 入り抜き | `taper` | 入り（`start`）、抜き（`end`）、両方（`both`）、なし（`none`） | `both` | 細くする端。細くしない端は、丸くなります。 |
| 色 | `color` | 色 | `000000` | 線の色。 |
| シード | `seed` | 整数 | 1 | 同じシードからは、同じ線ができます。 |

アプリは、図を枠に合わせて伸び縮みさせます。枠を横に広げると、太さの変化がゆるやかになります。縦に広げると、線が太くなります。

## ビルドとインストール

rustupで入れた[Rust](https://rustup.rs/)が要ります。

```
cargo preview           # 線を描く窓を開く
cargo test              # テストを実行する
cargo wasm              # dist/sosuisen.df-brush-line.wasmを作り、確かめる
./install.sh            # macOSとLinux: プラグインのファイルをアプリへ写す
.\install.ps1           # Windows: プラグインのファイルをアプリへ写す
```

ファイルを写したら、sss-zineを起動し直します。

描画関数の決まりは、[docs/rules.ja.md](docs/rules.ja.md)にあります。

## ライセンス

MITです。[LICENSE](LICENSE)を見てください。
