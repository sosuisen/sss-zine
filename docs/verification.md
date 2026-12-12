# 検証の方法

この文書は、sss-zineが採用している検証の方法を書く。

文書中では次の言葉を使う。定義は、[ADR 002](adr/adr-002-crates-and-workspaces.md)にある。

| 言葉 | 意味 | クレート |
| --- | --- | --- |
| コア | 純粋な関数と、状態の型。イベントを受け取り、状態を変え、エフェクトを返す。 | `crates/sss-zine-core` |
| シェル | コアの外の全部。外の世界に触れる。エフェクトを実行する。 | 下の4つ |
| UI | シェルのうち、Freyaに依存する部分。描き手の操作をイベントにしてディスパッチャーに渡し、コアの状態を描く。 | `crates/sss-zine-ui` |
| ディスパッチャー | シェルのうち、イベントとエフェクトを振り分ける部分。イベントをコアに渡し、コアが返したエフェクトをインフラに渡す。 | `crates/sss-zine-dispatcher` |
| インフラ | シェルのうち、ファイルを読み書きする部分。Freyaに依存しない。 | `crates/sss-zine-infra` |
| エントリーポイント | シェルのうち、アプリを組み立てる部分。インフラ、コアの状態、ディスパッチャーを作り、UIに渡して、ウィンドウを開く。 | `crates/sss-zine` |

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

ディスパッチャーは、イベントをコアに渡し、コアが返したエフェクトをインフラに渡す。

インフラは、ファイルを読み書きする。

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
- コアは、ファイルを自分では読まない。ファイルの中身が要るときは`Effect::ReadFile`を返す。インフラがファイルを読み、中身を`Event::FileRead`で返す。
- コアは、ファイルに自分では書かない。書く中身を作って`Effect::WriteSettings`に入れて返す。インフラがそれをファイルに書く。
- 起動のとき、エントリーポイントはインフラから`Store`と`Dispatcher`を作る。`Store`は、インフラから設定のファイルの中身を受け取り、`Model::new`に渡す。できた`Store`と`Dispatcher`をUIに渡す。
- UIは、すべてのイベントを`Dispatcher`に渡す。UIは、インフラに依存しない。
- `Store`は、`Model`を読むためにだけ貸す。`Model`を書き換えられるのは、同じクレートの`Dispatcher`だけである。`Store`は、インフラからしか作れない。そのため、UIは、`Dispatcher`を通っていない`Model`を、`Store`に入れられない。
- `Dispatcher::dispatch`は、`Store`を借り、イベントをコアの`Model::handle`に渡し、コアが返したファイルの読み書きのエフェクトを`Infra::run`に渡す。`Infra::run`がイベントを返したら、それも`Model::handle`に渡す。
- `Dispatcher`は、状態を持たない。
- UIは、判断をコアに任せる。表示倍率は`Model::scale`で、画面の点から台紙の点への変換は`Model::sheet_point`で、選択されているオブジェクトは`Model::selected_object`で、並べ替えたオブジェクトが相手のどちら側に来るかは`Sheet::drop_side`で読む。

### テスト

| クレート | 場所 | 方法 |
| --- | --- | --- |
| コア | `crates/sss-zine-core/tests/it/` | `Model`にイベントを渡し、状態と、返したエフェクトを見る。ファイルは使わない。画像のファイルの中身は、テストの中でメモリーの上に作る。 |
| インフラ | `crates/sss-zine-infra/tests/it/` | エフェクトを実行し、一時フォルダーのファイルと、返したイベントを見る。Freyaは要らない。 |
| ディスパッチャー | `crates/sss-zine-dispatcher/tests/it/` | イベントを渡し、コアの状態と、一時フォルダーのファイルを見る。コア、ディスパッチャー、インフラのつながりを確かめる。Freyaは要らない。 |
| UI | `crates/sss-zine-ui/tests/it/` | `freya-testing`で、ウィンドウを開かずに画面を動かす。操作がイベントになること、コアの状態が画面に出ることを確かめる。 |

たとえば、コアのテスト`dropping_one_file_returns_the_effect_that_reads_it`は、`Event::FilesDropped`を渡し、`Effect::ReadFile`が返ることを確かめる。
インフラのテスト`file_is_read_and_answered_with_its_content`は、`Effect::ReadFile`を実行し、ファイルの中身が`Event::FileRead`で返ることを確かめる。
ディスパッチャーのテスト`answer_of_the_infra_goes_back_to_the_model`は、`Event::FilesDropped`を渡し、インフラが読んだ中身から、画像が台紙に載ることを確かめる。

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
状態とイベントの表はADR 003にある。

- 状態は列挙型`Selection`である。列挙子は`NoSelection`、`ImageSelected`、`TextSelected`の3つである。
- `ImageSelected`と`TextSelected`は、選択されているオブジェクトの`ObjectId`を持つ。選択中なのにIDがない、という値は作れない。
- イベントの型は送ってよい状態の組ごとに分ける。
  - どの状態でも送ってよいイベントは`Event`である。
  - オブジェクトを選択しているときだけ送ってよいイベントは`SelectedEvent`である。
  - テキストを選択しているときだけ送ってよいイベントは`TextSelectedEvent`である。
- 今の状態は`Model::selection`で取得できる。

### 型で防ぐ入力

`SelectedEvent`は`SelectedObject::handle`にだけ渡せる。
`SelectedObject`は`Model::selected_mut`が返す。
何も選択されていないとき`Model::selected_mut`は`None`を返す。
このため、例えば`NoSelection`の状態で`SelectedEvent`を送るコードは書けない。

`TextSelectedEvent`は`SelectedText::handle`にだけ渡せる。
`SelectedText`は`Model::selected_text_mut`が返す。
テキストが選択されていないとき`Model::selected_text_mut`は`None`を返す。
このため、例えば`NoSelection`と`ImageSelected`の状態で`TextSelectedEvent`を送るコードは書けない。

`None`が返ることはテスト`no_selected_object_is_handed_out_while_nothing_is_selected`と`selected_text_is_handed_out_only_while_a_text_is_selected`で確かめる。

UIは、`Dispatcher::selected`と`Dispatcher::selected_text`を通して、この2つを使う。選択がないときは、どちらも`None`を返す。

UIがコアにイベントを直接渡すことも、型で防ぐ。
コアの状態は`Store`の中にあり、`Store`は、読むための参照しか外に貸さない。
新しい`Store`は、インフラからしか作れず、UIはインフラに依存しない。
そのため、UIのコードは、`Store`の中の`Model`に`Model::handle`を呼べない。呼ぶコードは、コンパイルが通らない。
UIは、読んだ`Model`を複製して、複製に`Model::handle`を呼ぶことはできる。しかし、複製を`Store`に戻せないので、画面が描く状態は変わらない。

### 実行のときに確かめる入力

型で防いでいない契約の違反はコアが事前条件として確かめて、違反ならpanicする。
事前条件は次の3つである。

- 台紙がすでにあるときに`Event::SheetSizeChosen`が届かない。
- 台紙が作られる前に`Event::FilesDropped`、`Event::FileRead`、`Event::AddTextPressed`、`Event::ObjectClicked`、`Event::ObjectReordered`、`Event::ViewResized`が届かない。
- `Event::ObjectClicked`と`Event::ObjectReordered`が台紙の上にあるオブジェクトのIDを持つ。

違反1つにつき`#[should_panic]`のテストを1つ書く。
たとえば、`sheet_size_chosen_event_panics_when_a_sheet_exists`と、`object_clicked_event_panics_for_an_object_that_is_not_on_the_sheet`である。

### 遷移のテスト

遷移のテストは`crates/sss-zine-core/tests/it/`の`selection.rs`、`images.rs`、`text.rs`、`typing.rs`、`moving.rs`、`reordering.rs`にある。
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

次の道具を、プルリクエストの前に手元で回す。
CIはない。
回し方は、[BUILD.md](../BUILD.md)にある。

| 道具 | コマンド | 見張るもの | 設定 |
| --- | --- | --- | --- |
| rustfmt | `cargo fmt --all --check` | コードの整形。 | なし（既定） |
| Clippy、rustc | `cargo clippy --workspace --all-targets` | docコメントの形。`Result`を返す公開の関数に`# Errors`がなければ、エラーになる。panicしうる公開の関数に`# Panics`がなければ、エラーになる。Clippyとrustcが既定で出す警告も、直す。 | `Cargo.toml`の`[workspace.lints]` |
| rustdoc | `cargo doc --no-deps --workspace` | docコメントの中のリンクと書式。警告を0件にする。 | `Cargo.toml`の`[workspace.lints.rustdoc]` |
| テスト | `cargo test --workspace` | 振る舞い。上の2つの節の方法で書いたテストである。 | なし |
| cargo-llvm-cov | `cargo cov` | テストが実行した行の割合。行の9割を下回ると、失敗する。 | `.cargo/config.toml` |
| cargo-mutants | `cargo mutants` | テストが、コードの結果を確かめているか。コードをわざと変え、テストが落ちることを確かめる。 | `.cargo/mutants.toml` |

カバレッジは、その行をテストが実行したかだけを見る。
ミューテーションテストは、その行の結果をテストが確かめているかまで見る。
そのため、両方を回す。

`crates/sss-zine/src/main.rs`は、カバレッジとミューテーションテストから外している。
ウィンドウを開くエントリーポイントで、ふつうのテストでは動かせないためである。

### 道具が見ていないもの

次のものは、道具が見ていない。
人とエージェントが、レビューで見る。

- 関数の行数。Clippyの`too_many_lines`で見張れるが、有効にしていない。
- ファイルの行数。見張るlintは、Clippyにない。
- 非公開のアイテムにdocコメントがないこと。拒否できるlintはない。
- 理由や注意を書いたコメントがないこと。
- クレートの間の依存の向き（[ADR 002](adr/adr-002-crates-and-workspaces.md)）。`Cargo.toml`の`[dependencies]`に書いていないクレートは使えないので、コンパイラーが止める。ただし、`Cargo.toml`に依存を足すことは、道具では止められない。
- 実機での動き。自動テストは、実際のウィンドウとOSのダイアログを開かない。

## 関連する文書

- [アーキテクチャ](architecture.md)
- [ADR 002: Crates and Workspaces](adr/adr-002-crates-and-workspaces.md)
- [ADR 003: Selection State Machine](adr/adr-003-selection-state-machine.md)
- [ADR 006: Core Decodes Images](adr/adr-006-core-decodes-images.md)
