# sss-zine

[English](README.md)

sss-zineは、絵を描く人のための、シンプルなレイアウトアプリです。
zineのページを作るために使います。

台紙の上に、画像とテキストを置いて1つの構図を作ります。
できた構図は、1枚のPNG画像として書き出します。
zineは、このPNG画像を集めたフォルダです。

## なぜ作るのか

この小さな作業に、Illustratorは大げさです。
PowerPointでもできますが、機能が多すぎます。
仕事のスライドを作っているような気分にもなります。
sss-zineは、1枚の構図を作ることだけをします。

## 状況

開発を始めたばかりです。
今できることは、サイズを指定して台紙を作ることだけです。

## 予定している機能

![sss-zineのストーリーマップ](docs/sss-zine.png)

## sss-zineがしないこと

- 面付けはしません。別のツールを使ってください。
- PDFは書き出しません。
- 複数のページや、その並び順は管理しません。1つの構図が1つのファイルです。
- 画像の編集はしません。画像に描いたり、切り抜いたりはできません。

## 動作環境

Windowsで動く予定です。
macOSとLinuxへの対応は、その後に考えます。
GitHub Releasesで配布します。

## 開発

Rustのツールチェーンが必要です。

アプリをビルドして起動します。

```
cargo run -p sss-zine
```

リポジトリには、Cargoのワークスペースが2つあります。

- ルートのワークスペースには、アプリがあります。
  - `crates/sss-zine-core`は、モデルです。GUIのライブラリに依存しません。
  - `crates/sss-zine`は、GUIです。[Freya](https://freyaui.dev/)を使います。
- `tools`のワークスペースには、開発用の道具があります。

### ストーリーマップの画像

`docs/sss-zine.png`は、`docs/storymap.md`から作ります。
ストーリーマップを変えたら、画像を作り直します。
`tools`フォルダーで、次のコマンドを実行します。

```
cargo run -p storymap-image
```

### テスト

```
cargo test --workspace
```

### ドキュメントのlint

Clippy、rustc、rustdocのlintが、docコメントを検査します。
プルリクエストを作る前に、次の2つのコマンドを実行します。

```
cargo clippy --workspace --all-targets
cargo doc --no-deps --workspace
```

`Result`を返す公開の関数には、`# Errors`の節が必要です。
panicすることがある公開の関数には、`# Panics`の節が必要です。
節がないと、エラーになります。ほかのlintは、警告を出します。
警告も直します。

設定は、`Cargo.toml`の`[workspace.lints]`の表にあります。

注意: `# Errors`と`# Panics`の節のlintが検査するのは、公開の関数だけです。
`# Panics`のlintが見つけるのは、その関数の本体にあるpanicだけです。
本体が呼ぶ関数の中のpanicは、見つけません。
その場合は、`# Panics`の節を手で書きます。

次の決まりを検査するlintは、ありません。手で守ります。

- 値を返す関数の要約は、「Returns the」で始めます。
  自分の型の値を作る関数の要約は、「Makes」などの動詞で始めます。
- docコメントに、`# Examples`の節は書きません。
- 非公開のアイテムには、docコメント（`///`と`//!`）を書きません。
- 理由や注意のコメントと、コードが何をするかのコメントは、書きません。
  理由は、GitHubのissueかADRに書きます。
  テストの上の日本語の1行は残します。テストの仕様だからです。
  クレートの先頭の`//!`のコメントは残します。`main.rs`とテストのクレートも同じです。

### カバレッジとミューテーションテスト

カバレッジは、[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)で測ります。
ミューテーションテストは、[cargo-mutants](https://mutants.rs/)で行います。
道具は、一度だけ入れます。

```
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --locked
cargo install cargo-mutants --locked
```

カバレッジを測ります。

```
cargo cov            # ファイルごとの表
cargo cov --html     # target/llvm-cov/html/index.htmlに行ごとの報告
```

行カバレッジが90%未満のとき、`cargo cov`は失敗します。
設定は、`.cargo/config.toml`にあります。

ミューテーションテストは、プルリクエストを作る前に実行します。

```
cargo mutants
```

設定は、`.cargo/mutants.toml`にあります。

次のファイルは、カバレッジとミューテーションテストの対象から外しています。
普通のテストでは実行できないためです。

- `crates/sss-zine/src/main.rs`: エントリーポイントです。ウィンドウを開きます。

## ライセンス

[MIT](LICENSE)
