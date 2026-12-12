# 検証の方法

この文書は、sss-zineが採用している検証の方法を書く。
方法は、次の2つである。

- Functional Core, Imperative Shell
- GUIを、コアのステートマシンで表す

この文書では、`crates/sss-zine-core`をコア、`crates/sss-zine`をシェルと呼ぶ。
クレートの分け方は[ADR 002](adr/adr-002-crates-and-workspaces.md)に、今の設計の全体は[アーキテクチャ](architecture.md)にある。

## Functional Core, Imperative Shell

### 方法

アプリを、コアとシェルに分ける。
コアを厚くし、シェルを薄くする。
コアは、シェルからイベントを受け取り、エフェクトをシェルに返す。
エフェクトとは、「次にこれを実行してほしい」という頼みを表す値である。
シェルは、描き手の操作をイベントにしてコアに渡し、コアの状態を描き、返ったエフェクトを実行する。

### 使う理由

コアが純粋な関数になるためである。
純粋な関数は、同じ入力に同じ結果を返し、外の世界に触れない。
そのため、コアは、テストダブルなしでテストできる。
テストは、イベントを渡し、状態と、返ったエフェクトを見るだけでよい。
アプリのロジックがコアに集まるほど、この形のテストで確かめられる範囲が広がる。
シェルに残るのは、Freyaに依存する処理だけである。

### このプロジェクトでの形

- コアは、Freyaに依存しない。依存の向きは、シェルからコアへの一方向である（[ADR 002](adr/adr-002-crates-and-workspaces.md)）。
- コアの入口は、`Model::handle`である。`Event`を受け取る。
- シェルは、`Model`をFreyaの`State`に入れて持つ。操作のたびに、`Model::handle`を呼ぶ。たとえば、「テキストを追加」のボタンは、`Event::AddTextPressed`を渡す。
- シェルは、判断をコアに任せる。表示倍率は`Model::scale`で、画面の点から台紙の点への変換は`Model::sheet_point`で、選択されているオブジェクトは`Model::selected_object`で読む。
- コアのテストは、`crates/sss-zine-core/tests/it/`にある。`Model`にイベントを渡し、`Model::selection`や`Model::sheet`で状態を見る。テストダブルは使わない。
- シェルのテストは、`crates/sss-zine/tests/it/`にある。`freya-testing`で、ウィンドウを開かずに画面を動かす。確かめるのは、操作がイベントになることと、コアの状態が画面に出ることである。

### 今のコードとの違い

今のコードは、上の方法と次の点で違う。

- エフェクトの型は、ない。`Model::handle`は、値を返さない。
- `Model::handle`は、`&mut self`を受け取り、`Model`の状態を書き換える。テストは、戻り値ではなく、書き換えた後の状態を見る。
- コアは、ファイルを自分で読み書きする。`Model::new`は、設定のファイルを読む。`Event::SheetSizeChosen`を受けると、設定のファイルに書く。`Event::FilesDropped`を受けると、画像のファイルを読んでデコードする（[ADR 006](adr/adr-006-core-decodes-images.md)）。
- そのため、コアのテストは、一時フォルダー（`tempfile::TempDir`）に本物のファイルを作って使う。

[ADR 002](adr/adr-002-crates-and-workspaces.md)は、エフェクトにするのはFreyaに依存する処理だけ、と決めている。
ファイルの読み書きは、Freyaに依存しないので、コアが自分で行う。

## GUIを、コアのステートマシンで表す

### 方法

GUIの状態と、状態を変えるイベントを、コアのステートマシンとして書く。
状態ごとに、シェルが送ってよいイベントを決める。
すべての遷移を、コアのテストで確かめる。
あり得ない入力は、型で防げる所では、型で防ぐ。
型で防げない所は、コアが実行のときに確かめる。

### 使う理由

どの状態で何ができるかを、一か所で読めるためである。
状態とイベントが値なので、遷移を、画面なしで1つずつテストできる。
型で防いだ入力は、送るコードがコンパイルできない。
そのため、その入力のテストは要らず、シェルのバグにもならない。

### このプロジェクトでの形

台紙の上での操作を、選択の状態のステートマシンで表す（[ADR 003](adr/adr-003-selection-state-machine.md)）。
状態とイベントの表は、ADR 003にある。

- 状態は、列挙型`Selection`である。列挙子は、`NoSelection`、`ImageSelected`、`TextSelected`の3つである。
- `ImageSelected`と`TextSelected`は、選択されているオブジェクトの`ObjectId`を持つ。選択中なのにIDがない、という値は作れない。
- イベントの型は、送ってよい状態の組ごとに分ける。どの状態でも送ってよいイベントは、`Event`である。オブジェクトを選択しているときだけ送ってよいイベントは、`SelectedEvent`である。
- 今の状態は、`Model::selection`で読む。

### 型で防ぐ入力

`SelectedEvent`は、`SelectedObject::handle`にだけ渡せる。
`SelectedObject`は、`Model::selected_mut`が返す。
何も選択されていないとき、`Model::selected_mut`は`None`を返す。
そのため、`NoSelection`の状態で`SelectedEvent`を送るコードは、書けない。
`None`が返ることは、テスト`no_selected_object_is_handed_out_while_nothing_is_selected`で確かめる。

### 実行のときに確かめる入力

型で防いでいない契約の違反は、コアが事前条件として確かめ、違反ならpanicする。
今ある事前条件は、次の3つである。

- 台紙がすでにあるときに、`Event::SheetSizeChosen`が届かない。
- 台紙が作られる前に、`Event::FilesDropped`、`Event::AddTextPressed`、`Event::ObjectClicked`、`Event::ViewResized`が届かない。
- `Event::ObjectClicked`が、台紙の上にあるオブジェクトのIDを持つ。

違反1つにつき、`#[should_panic]`のテストを1つ書く。
たとえば、`sheet_size_chosen_event_panics_when_a_sheet_exists`と、`object_clicked_event_panics_for_an_object_that_is_not_on_the_sheet`である。

### 遷移のテスト

遷移のテストは、`crates/sss-zine-core/tests/it/`の`selection.rs`、`images.rs`、`text.rs`、`moving.rs`にある。
テストは、ある状態を作り、イベントを渡し、`Model::selection`の値を確かめる。
たとえば、`added_text_is_selected_from_any_state`は、3つの状態のそれぞれで`Event::AddTextPressed`を渡す。
届いてよいが何もしない場合も、テストで確かめる。
たとえば、`clicking_the_selected_image_changes_nothing`は、選択も台紙の上のオブジェクトも変わらないことを確かめる。

シェルが契約に違反するイベントを送らないことは、シェルのテストで確かめる。
たとえば、`crates/sss-zine/tests/it/dragging.rs`の`dragging_on_a_sheet_without_images_does_nothing`は、何も選択されていない台紙の上でドラッグしても、何も起きないことを確かめる。

## 関連する文書

- [アーキテクチャ](architecture.md)
- [ADR 002: Crates and Workspaces](adr/adr-002-crates-and-workspaces.md)
- [ADR 003: Selection State Machine](adr/adr-003-selection-state-machine.md)
- [ADR 006: Core Decodes Images](adr/adr-006-core-decodes-images.md)
