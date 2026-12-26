# 検証の方法

この文書は、sss-zineが採用している検証の方法を書く。

文書中では次の言葉を使う。定義は、[ADR 002](adr/adr-002-crates-and-workspaces.md)にある。

| 言葉 | 意味 | クレート |
| --- | --- | --- |
| コア | 純粋な関数と、状態の型。イベントを受け取り、状態を変え、エフェクトを返す。台紙とオブジェクトの値の型と、保存のファイルの中身の読み書きも含む。 | `crates/sss-zine-core`、`crates/sss-zine-document` |
| 描画 | 台紙とオブジェクトを、Skiaのキャンバスに描く関数。Freyaに依存しない。画面とPNGが、同じ関数を使う。 | `crates/sss-zine-render` |
| シェル | コアの外の全部。外の世界に触れる。エフェクトを実行する。 | 下の4つ |
| UI | シェルのうち、Freyaに依存する部分。描き手の操作をイベントにしてディスパッチャーに渡し、コアの状態を描く。画面に関わるエフェクト（OSのファイルのダイアログと、PNGの描画）を実行し、結果をイベントにして返す。 | `crates/sss-zine-ui` |
| ディスパッチャー | シェルのうち、イベントとエフェクトを振り分ける部分。イベントをコアに渡し、コアが返したファイルの読み書きのエフェクトをインフラに渡す。画面に関わるエフェクトは、UIに返す。 | `crates/sss-zine-dispatcher` |
| インフラ | シェルのうち、ファイルを読み書きする部分。Freyaに依存しない。 | `crates/sss-zine-infra` |
| エントリーポイント | シェルのうち、アプリを組み立てる部分。インフラ、コアの状態、ディスパッチャーを作り、UIに渡して、ウィンドウを開く。コマンドラインから、開くファイルを読む。 | `crates/sss-zine` |

状態とは、ドメインの知識とロジックが扱う値である。状態の型と、状態を変えるロジックは、コアだけが定義する。状態の値は、`Store`が所有する。
UIが描画のためだけに持つ値は、ViewModelと呼ぶ。

クレートの分け方は[ADR 002](adr/adr-002-crates-and-workspaces.md)に、今の設計の全体は[アーキテクチャ](architecture.md)にある。

## Functional Core, Imperative Shell

### 方法

アプリをコアとシェルに分け、コアを厚くし、シェルを薄くする。

- コアは、純粋な関数である。
  - 純粋な関数とは、結果が入力だけで決まり、外の世界に触れない関数である。
  - 外の世界とは、ファイル、時刻、ウィンドウ、画面など、コアの状態の外にあるものである。
  - 外の世界に触れる処理は、シェルに置く。
- シェルは、イベントをコアに渡す。
- コアは、シェルからイベントを受け取り、エフェクトをシェルに返す。
  - エフェクトとは「次にこれを実行してほしい」という頼みを表す値である。
- シェルは、コアが返したエフェクトを実行する。

シェルのうち、UIは描き手の操作をイベントにしてディスパッチャーに渡す。加えて、コアの状態を表示する。

ディスパッチャーは、イベントをコアに渡し、コアが返したエフェクトを、実行する相手に振り分ける。
ファイルの読み書きのエフェクトは、インフラに渡す。
画面に関わるエフェクトは、UIに返す。

インフラは、ファイルの読み書きのエフェクトを実行する。
UIは、画面に関わるエフェクトを実行する。
どちらも、結果があれば、イベントにして返す。

### 使う理由

コアを純粋な関数にするためである。
テストではイベントを渡し、状態と返ったエフェクトを見るだけでよい。
ファイルもウィンドウも要らない。
アプリのロジックがコアに集まるほど、この形のテストで確かめられる範囲が広がる。

また、モジュールの関係を明確なルールにすることで、エージェントに散漫なコーディングをさせないためである。

### このプロジェクトでの形

- コアは、Freyaにもシェルにも依存しない。コアは`std::fs`を使わない。
- コアの入口は`Model::handle`である。`Event`を受け取り、`Effect`の並びを返す。
- `Model::handle`は`&mut self`を受け取り、`Model`の状態を書き換える。書き換えた後の状態と返るエフェクトは、前の状態とイベントだけで決まる。
- エフェクトの型は、実行する相手で分かれている。`Effect::File`は、インフラが実行する`FileEffect`を持つ。`Effect::Screen`は、UIが実行する`ScreenEffect`を持つ。
- コアは、ファイルを自分では読まない。ファイルの中身が要るときは`FileEffect::ReadFile`を返す。インフラがファイルを読み、中身を`Event::FileRead`で返す。
- コアは、ファイルに自分では書かない。書く中身を`FileEffect::WriteSettings`、`FileEffect::WriteSaveFile`、`FileEffect::WriteExportFile`のどれかに入れて返す。インフラがそれをファイルに書く。
- 起動のとき、エントリーポイントはインフラから`Store`と`Dispatcher`を作る。`Store`は、インフラから設定のファイルの中身を受け取り、`Model::new`に渡す。できた`Store`と`Dispatcher`をUIに渡す。OSのダイアログを出す`FileDialogs`も、エントリーポイントがUIに渡す。
- UIは、すべてのイベントを`Dispatcher`に渡す。UIは、インフラに依存しない。
- `Store`は、`Model`を読むためにだけ貸す。`Model`を書き換えられるのは、同じクレートの`Dispatcher`だけである。`Store`は、インフラからしか作れない。そのため、UIは、`Dispatcher`を通っていない`Model`を、`Store`に入れられない。
- `Dispatcher::dispatch`は、`Store`を借り、イベントをコアの`Model::handle`に渡す。コアが返した`FileEffect`を`Infra::run`に渡す。`Infra::run`がイベントを返したら、それも`Model::handle`に渡す。コアが返した`ScreenEffect`は、集めて、戻り値として呼んだ側に返す。
- UIは、`Dispatcher::dispatch`が返した`ScreenEffect`を実行し、結果を新しいイベントにして、もう一度`Dispatcher::dispatch`に渡す。
- 選択されているオブジェクトへのイベントは`Dispatcher::selected`を、選択されているテキストオブジェクトへのイベントは`Dispatcher::selected_text`を通る。この2つは、エフェクトを返さない。
- 保存の流れは、次のとおりである。
  1. 描き手が「保存」を押す。UIが`Event::SavePressed`を渡す。
  2. コアが`ScreenEffect::AskSavePath`を返す。ディスパッチャーが、それをUIに返す。
  3. UIが、`FileDialogs`でOSの「名前を付けて保存」のダイアログを出す。場所が選ばれたら`Event::SavePathChosen`を、取り消されたら`Event::SaveCancelled`を渡す。
  4. コアが、`Event::SavePathChosen`に対して、`ScreenEffect::DrawThumbnail`を返す。UIは、台紙を、長い辺が256pxのPNGに描き、`Event::ThumbnailDrawn`で返す。コアは、保存のファイルの中身を作り、`FileEffect::WriteSaveFile`を返す。`Event::SaveCancelled`では、何も変えない。
  5. インフラが、ファイルに書き、成功でも失敗でも`Event::SaveFileWritten`を返す。ディスパッチャーが、それをコアに渡す。
  6. コアは、失敗を状態に持つ（`Model::has_save_failed`）。UIは、それを読んで、ツールバーに「保存できませんでした」と出す。
- 保存のファイルの中身を作る処理と、読み解く処理（`read_zine`）は、コアにある。どちらも、ファイルには触れない。
- 保存のファイルを開く流れも、同じ形である。イベントとエフェクトの名前は、[状態とイベント](state.md)にある。インフラは、上限より大きいファイルを読まない。コアは、zipの中身と、画像をデコードした画素を、上限まで数えながら読み解く。上限は、コアの`MAX_SAVE_FILE_SIZE`である。
- PNGまたはPDFで書き出す流れも、同じ形で、画面のエフェクトが1つ多い。コアは、PNGの書き出しの場所が選ばれると`ScreenEffect::DrawSheetPng`を返す。UIは、`sss-zine-render`の台紙を描く関数で、台紙をPNGに描き、`Event::ExportDrawn`で返す。画面のオブジェクトも、同じクレートの関数で描く。コアは、そのPNGを`FileEffect::WriteExportFile`に入れて返す。PDFの書き出しでは、`ScreenEffect::DrawSheetPdf`になり、UIは、同じクレートの関数でPDFを作る（ADR 025）。あとの流れは、同じである。イベントとエフェクトの名前は、[状態とイベント](state.md)にある。
- テストは、`FileDialogs`を、OSを使わずに答えるものに差し替える。OSのダイアログを呼ぶコードは、`crates/sss-zine-ui/src/os_dialog.rs`だけにある。
- `Dispatcher`は、状態を持たない。
- UIは、判断をコアに任せる。表示倍率は`Model::scale`で、台紙の位置は`Model::sheet_position`で、画面の点から台紙の点への変換は`Model::sheet_point`で、選択されているオブジェクトは`Model::selected_object`で、並べ替えたオブジェクトが相手のどちら側に来るかは`Sheet::drop_side`で読む。

### テスト

| クレート | 場所 | 方法 |
| --- | --- | --- |
| コア | `crates/sss-zine-core/tests/it/` | `Model`にイベントを渡し、状態と、返したエフェクトを見る。ファイルは使わない。画像のファイルの中身は、テストの中でメモリーの上に作る。保存のファイルは、エフェクトの中身を`read_zine`で読み解いて、元の台紙と比べる。 |
| ドキュメント | `crates/sss-zine-document/tests/it/` | 値の型を作る関数と、保存のファイルの中身を読む関数を呼び、返った値を見る。`Model`は使わない。保存のファイルの中身は、テストの中でメモリーの上に作る。 |
| 描画 | `crates/sss-zine-render/tests/it/` | 台紙やオブジェクトを、メモリーの上のSkiaのサーフェスに描き、ピクセルの色と、インクのある範囲を見る。フォントは機械のものを使うので、文字は、広めの範囲で確かめる。 |
| インフラ | `crates/sss-zine-infra/tests/it/` | エフェクトを実行し、一時フォルダーのファイルと、返したイベントを見る。Freyaは要らない。 |
| ディスパッチャー | `crates/sss-zine-dispatcher/tests/it/` | イベントを渡し、コアの状態と、一時フォルダーのファイルと、返った画面に関わるエフェクトを見る。コア、ディスパッチャー、インフラのつながりを確かめる。Freyaは要らない。 |
| UI | `crates/sss-zine-ui/tests/it/` | `freya-testing`で、ウィンドウを開かずに画面を動かす。操作がイベントになること、コアの状態が画面に出ること、画面に関わるエフェクトが実行されることを確かめる。OSのダイアログは、テストが差し替える。書き出したPNGは、テストの中でデコードして、大きさと画素を見る。 |

たとえば、コアのテスト`dropping_one_file_returns_the_effect_that_reads_its_head`は、`Event::FilesDropped`を渡し、`FileEffect::ReadFileHead`が返ることを確かめる。
インフラのテスト`file_is_read_and_answered_with_its_content`は、`FileEffect::ReadFile`を実行し、ファイルの中身が`Event::FileRead`で返ることを確かめる。
ディスパッチャーのテスト`answer_of_the_infra_goes_back_to_the_model`は、`Event::FilesDropped`を渡し、インフラが読んだ中身から、画像が台紙に載ることを確かめる。
ディスパッチャーのテスト`screen_effect_goes_back_to_the_caller`は、`Event::SavePressed`を渡し、`ScreenEffect::AskSavePath`が返り、ファイルが書かれないことを確かめる。
コアのテスト`saved_sheet_is_read_back_as_it_was`は、保存した中身を読み解くと、元の台紙に戻ることを確かめる。

## GUIを、コアのステートマシンで表す

### 方法

GUIの状態と状態を変えるイベントを、コアのステートマシンとして書く。

- 状態ごとにコアに送ってよいイベントを決める。
- すべての遷移をコアのテストで確かめる。
- あり得ない入力は、型で防げる所では、型で防ぐ。
- 型で防げない所は、契約でpanicとするため、テストで検証する。

### 使う理由

どの状態で何ができるかの記述と呼び出し規約を1つにまとめ、エージェントに散漫なコーディングをさせないためである。

状態とイベントが値なので、遷移を、画面なしで1つずつテストできる。
型で防いだ入力は、送るコードがコンパイルできない。
そのため、その入力のテストは要らず、シェルのバグにもならない。

### このプロジェクトでの形

台紙の上での操作を、選択の状態のステートマシンで表す（[ADR 003](adr/adr-003-selection-state-machine.md)）。
状態とイベントの表は[状態とイベント](state.md)にある。

- 状態は列挙型`Selection`である。列挙子は`NoSelection`、`ImageSelected`、`TextSelected`、`DrawingSelected`の4つである。
- `ImageSelected`、`TextSelected`、`DrawingSelected`は、選択されているオブジェクトの`ObjectId`を持つ。選択中なのにIDがない、という値は作れない。
- イベントの型は送ってよい状態の組ごとに分ける。
  - どの状態でも送ってよいイベントは`Event`である。
  - オブジェクトを選択しているときだけ送ってよいイベントは`SelectedEvent`である。
  - 画像を選択しているときだけ送ってよいイベントは`ImageSelectedEvent`である。
  - テキストオブジェクトを選択しているときだけ送ってよいイベントは`TextSelectedEvent`である。
  - 描画オブジェクトを選択しているときだけ送ってよいイベントは`DrawingSelectedEvent`である。
- 今の状態は`Model::selection`で取得できる。

### 型で防ぐ入力

`SelectedEvent`は`SelectedObject::handle`にだけ渡せる。
`SelectedObject`は`Model::selected_mut`が返す。
何も選択されていないとき`Model::selected_mut`は`None`を返す。
このため、例えば`NoSelection`の状態で`SelectedEvent`を送るコードは書けない。

`TextSelectedEvent`は`SelectedText::handle`にだけ渡せる。
`SelectedText`は`Model::selected_text_mut`が返す。
テキストオブジェクトが選択されていないとき`Model::selected_text_mut`は`None`を返す。
このため、例えば`NoSelection`と`ImageSelected`の状態で`TextSelectedEvent`を送るコードは書けない。

`ImageSelectedEvent`と`DrawingSelectedEvent`も、同じ形で防ぐ。`Model::selected_image_mut`と`Model::selected_drawing_mut`が返す値にだけ渡せる。

`None`が返ることはテスト`no_selected_object_is_handed_out_while_nothing_is_selected`と`selected_text_is_handed_out_only_while_a_text_is_selected`で確かめる。

UIは、`Dispatcher::selected`、`Dispatcher::selected_image`、`Dispatcher::selected_text`を通して、選択中のオブジェクトにイベントを送る。対象のオブジェクトが選択されていないときは、どれも`None`を返す。
`DrawingSelectedEvent`は、`Dispatcher::dispatch_to_drawing`で送る。描画オブジェクトが選択されていないときは、何もしない。

UIがコアにイベントを直接渡すことも、型で防ぐ。
コアの状態は`Store`の中にあり、`Store`は、読むための参照しか外に貸さない。
新しい`Store`は、インフラからしか作れず、UIはインフラに依存しない。
そのため、UIのコードは、`Store`の中の`Model`に`Model::handle`を呼べない。呼ぶコードは、コンパイルが通らない。
UIは、読んだ`Model`を複製して、複製に`Model::handle`を呼ぶことはできる。しかし、複製を`Store`に戻せないので、画面が描く状態は変わらない。

### 実行のときに確かめる入力

型で防いでいない契約の違反はコアが事前条件として確かめて、違反ならpanicする。
どのイベントが、いつ届くと違反になるかは、[状態とイベントの「届いてはいけない場合」](state.md#届いてはいけない場合)にある。
契約の違反でない入力には、panicしない。たとえば、台紙の上にないオブジェクトのIDを持つ`Event::ObjectClicked`は、何もしない。

違反1つにつき`#[should_panic]`のテストを1つ書く。
たとえば、`object_reordered_event_panics_for_an_object_that_is_not_on_the_sheet`である。

### 遷移のテスト

遷移のテストは`crates/sss-zine-core/tests/it/`の`selection.rs`、`images.rs`、`text.rs`、`typing.rs`、`moving.rs`、`reordering.rs`、`saving.rs`、`exporting.rs`にある。
テストでは、ある状態を作り、イベントを渡し、`Model::selection`の値を確かめる。
たとえば、`added_text_is_selected_from_any_state`は、3つの状態のそれぞれで`Event::AddTextPressed`を渡す。
届いてよいが何もしない場合もテストで確かめる。状態が変わらないこととエフェクトが返らないことを見る。
たとえば、`clicking_the_selected_image_changes_nothing`は、選択も台紙の上のオブジェクトも変わらず、エフェクトも返らないことを確かめる。

UIが契約に違反するイベントを送らないことは、UIのテストで確かめる。
たとえば、`crates/sss-zine-ui/tests/it/dragging.rs`の`dragging_on_a_sheet_without_images_does_nothing`は、何も選択されていない台紙の上でドラッグしても、何も起きないことを確かめる。

## 道具で見張る

### 方法

決まりを、人のレビューではなく、道具に確かめさせる。
道具が決まりの違反を見つけたら、プルリクエストを作らない。

### 使う理由

レビューは、足された差分しか見ないためである。
機能を足すたびに少しずつ崩れるものは、どの差分も小さいので、レビューでは見つからない。
道具は、毎回、ワークスペースのすべてのクレートを見る。

また、エージェントに、決まりを守ったかどうかを、自分の判断ではなく道具の結果で報告させるためである。

### このプロジェクトでの形

次の道具を、プルリクエストの前に手元で回す。手元で回すのは、自分のOSで回せる範囲だけでよい。
CI（GitHub Actions、`.github/workflows/ci.yml`）も、プルリクエストと`main`へのpushで、同じ道具を回す。CIは、WindowsとmacOSとLinuxで回す。整形、ドキュメント、カバレッジは、WindowsとLinuxだけで回す。
必須のチェックは、まとめのジョブ`ci`である。Windows、macOS、Linuxのジョブが、すべて通ったときだけ通る。
ただし、CIは、ミューテーションテストを回さない。時間がかかり、生き残りの多くは人が判断するためである。
CIは、`tools/`のワークスペースを見ない。
文書と`tools/`だけの変更では、CIは道具を回さずに通る。
Rustの版は、`rust-toolchain.toml`で固定する。手元とCIで、同じ版のClippyが動く。
回し方は、[BUILD.md](../BUILD.md)にある。

| 道具 | コマンド | 見張るもの | 設定 |
| --- | --- | --- | --- |
| rustfmt | `cargo fmt --all --check` | コードの整形。 | なし（既定） |
| Clippy、rustc | `cargo clippy --workspace --all-targets` | docコメントの形。`Result`を返す公開の関数に`# Errors`がなければ、エラーになる。panicしうる公開の関数に`# Panics`がなければ、エラーになる。100行を超える関数には、警告が出る。Clippyとrustcが既定で出す警告も、直す。 | `Cargo.toml`の`[workspace.lints]` |
| rustdoc | `cargo doc --no-deps --workspace` | docコメントの中のリンクと書式。警告を0件にする。 | `Cargo.toml`の`[workspace.lints.rustdoc]` |
| テスト | `cargo test --workspace` | 振る舞い。上の2つの節の方法で書いたテストである。 | なし |
| cargo-llvm-cov | `cargo cov` | テストが実行した行の割合。行の9割を下回ると、失敗する。 | `.cargo/config.toml` |
| cargo-mutants | `cargo mutants` | テストが、コードの結果を確かめているか。コードをわざと変え、テストが落ちることを確かめる。 | `.cargo/mutants.toml` |

カバレッジは、その行をテストが実行したかだけを見る。
ミューテーションテストは、その行の結果をテストが確かめているかまで見る。
そのため、両方を回す。

次のファイルは、カバレッジとミューテーションテストから外している。
ふつうのテストでは動かせないためである。

- `crates/sss-zine/src/main.rs`: ウィンドウを開くエントリーポイント。
- `crates/sss-zine-ui/src/os_dialog.rs`: OSのファイルのダイアログ。描き手の答えを待つ。
- `crates/sss-zine/src/mac_menu.rs`: macOSのメニューバー。OSが出し、描き手が選ぶ。開発者が2026-12-14に了解した（#181）。
- `crates/sss-zine-infra/src/file_manager.rs`: OSのファイル管理のアプリを起こす。ウィンドウが開く。テストは、フォルダーを開く関数を差し替える。開発者が2026-12-16に了解した（#294）。
- `drawing-function/color-picker/src/window_cursor.rs`: 独自の絵のカーソルを、本物の窓に置く。絵、指す点、どこで出すかは、ほかのファイルにあり、テストする。開発者が2026-12-24に了解した（#571）。

### 道具が見ていないもの

次のものは、道具が見ていない。
人とエージェントが、レビューで見る。

- ファイルの行数。見張るlintは、Clippyにない。
- 非公開のアイテムにdocコメントがないこと。拒否できるlintはない。
- 理由や注意を書いたコメントがないこと。
- クレートの間の依存の向き（[ADR 002](adr/adr-002-crates-and-workspaces.md)）。`Cargo.toml`の`[dependencies]`に書いていないクレートは使えないので、コンパイラーが止める。ただし、`Cargo.toml`に依存を足すことは、道具では止められない。
- 実機での動き。自動テストは、実際のウィンドウとOSのダイアログを開かない。

## 関連する文書

- [アーキテクチャ](architecture.md)
- [ADR 002: Crates and Workspaces](adr/adr-002-crates-and-workspaces.md)
- [ADR 003: Selection State Machine](adr/adr-003-selection-state-machine.md)
- [状態とイベント](state.md)
- [ADR 006: Core Decodes Images](adr/adr-006-core-decodes-images.md)
