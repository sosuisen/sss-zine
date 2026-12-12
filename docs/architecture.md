# アーキテクチャ

この文書は、sss-zineの今の設計を書く。
決めた理由は書かない。理由は、末尾のADRにある。

## アプリの全体像

sss-zineは、描き手がzineのページを作るためのデスクトップアプリである。
台紙の上に画像とテキストを置き、1枚のPNG画像として書き出す。
対応するOSは、Windowsである。

画面は、次の2つである。

| 画面 | 表示されるとき |
| --- | --- |
| 台紙サイズのダイアログ | 起動してから、台紙が作られるまで。 |
| 台紙の画面 | 台紙が作られた後。 |

## クレート

ワークスペースは、2つある。
ルートのワークスペースが、アプリである。
`tools/`のワークスペースは、開発の道具である。

| クレート | 役割 | 依存 |
| --- | --- | --- |
| `crates/sss-zine-core` | モデル。アプリの状態と、状態を変えるイベントを持つ。Freyaに依存しない。 | `serde`、`serde_json`、`image` |
| `crates/sss-zine` | 画面。描き手の操作をイベントにして、モデルに渡す。モデルの状態を描く。 | `sss-zine-core`、`freya` |
| `tools/storymap-image` | `docs/storymap.md`から`docs/sss-zine.png`を作る。 | `storymap` |

依存の向きは、`sss-zine`から`sss-zine-core`への一方向である。

### sss-zine-core

| モジュール | 主な型 | 役割 |
| --- | --- | --- |
| `sheet_size` | `SheetSize`、`SheetSizeError`、`SheetSizePreset`、`SHEET_SIZE_PRESETS` | 台紙のサイズ。各辺は1pxから16384pxで、範囲の外の値は作れない。文字列から作る`parse`を持つ。`fit_scale`は、表示の領域に台紙の全体が収まる倍率を返す。`side_input`は、入力欄の文字列を半角の数字に直し、数字でない文字があれば断る。`SHEET_SIZE_PRESETS`は、ダイアログのメニューに出す3つの規定値である。`SheetSizePreset::matching`は、サイズから規定値を探す。 |
| `model` | `Model`、`Event`、`Sheet`、`Selection` | アプリの状態。台紙、台紙の上のオブジェクトの1つのリスト（ADR 005）、選択の状態（ADR 003）、表示領域の大きさを持つ。表示倍率（`scale`）を返し、画面の点を台紙の点に直す（`sheet_point`）。`Model::handle`が`Event`を受けて、状態を変える。契約に違反するイベントが届くと、panicする。 |
| `settings` | （公開しない） | 設定のファイルを読み書きする。 |
| `image_object` | `ImageObject`、`ObjectId` | 台紙の上の画像。ファイルのパス、ピクセルの大きさ、台紙の上の位置を持つ。PNGとJPEGのファイルをデコードして、画素を持つ。 |
| `text_object` | `TextObject` | 台紙の上のテキスト。文字、フォントサイズ、幅、高さ、台紙の上の位置を持つ。文字は幅で折り返し、すべて表示する。高さは、画面が文字を組んで決め、`Event::TextMeasured`で伝える。伝わるまでは、0pxである。 |
| `object` | `Object` | 台紙の上のオブジェクト。画像（`Image`）か、テキスト（`Text`）である。ID、位置、大きさを返す。点がオブジェクトの四角の中にあるかを返す。 |

イベントの型は、送ってよい状態の組ごとに分ける（ADR 003）。

| 型 | 送ってよいとき | 今あるイベント | 送り方 |
| --- | --- | --- | --- |
| `Event` | どの状態でも | `SheetSizeChosen(SheetSize)`、`FilesDropped { paths, at }`、`AddTextPressed`、`TextMeasured { id, height }`、`ObjectClicked(ObjectId)`、`ViewResized { width, height }` | `Model::handle` |
| `SelectedEvent` | オブジェクトを選択しているとき | `Dragged { x, y }` | `SelectedObject::handle` |

`SelectedObject`は、`Model::selected_mut`が返す。何も選択されていないときは、`None`が返る。そのため、`SelectedEvent`を、何も選択されていないときに送る手段はない。
テキストを選択しているときだけ送ってよいイベントの型は、文字の入力を実装するときに足す。
`Selection`の列挙子は、`NoSelection`、`ImageSelected`、`TextSelected`の3つである。
新しいテキストの中身は、`Model`が決める。文字は「テキスト」、フォントサイズは32px、幅は400pxである。横は、幅の中心を、台紙の中心に合わせる。縦は、上端を、台紙の中心からフォントサイズの半分だけ上に置く。高さが、まだ分からないためである。
`Event::TextMeasured`が運ぶ高さは、画面の上の長さである。`Model`が、表示倍率で割って、台紙のピクセルに直す（`Model::sheet_length`）。表示倍率が決まっていないときは、何もしない。
エフェクトは、まだない。
画像のファイルを読む処理は、Freyaに依存しないので、エフェクトにせず、`sss-zine-core`が自分で行う（ADR 002）。

### sss-zine

| ファイル | 役割 |
| --- | --- |
| `src/lib.rs` | 画面の根の`root`。台紙がなければ台紙サイズのダイアログ（コンポーネント`SheetSizeDialog`）を、あれば台紙の画面を描く。 |
| `src/main.rs` | エントリーポイント。設定のフォルダーを決めて、ウィンドウを開く。ウィンドウに、アプリのアイコンを付ける。 |
| `build.rs` | ビルドスクリプト。アイコンのファイル`images/icon.ico`を、exeファイルにリソースとして埋め込む。 |

`root`は、`Model`をFreyaの`State`に入れて持つ。
横と縦の入力欄の文字列は、`SheetSizeDialog`が自分の状態として持つ。
台紙の画面は、コンポーネント`SheetView`である。左に、上の帯（台紙のサイズと表示倍率）と、その下の台紙を描く。右に、オブジェクトパネルを描く。
オブジェクトパネルは、幅が240pxで、ウィンドウの上端から下端までを使う。上端に、「テキストを追加」のボタンを置く。押されると、`Event::AddTextPressed`を`Model::handle`に渡す。その下に、台紙の上のオブジェクトを、上に重なっているものから順に並べる。画像の項目には、サムネイルとファイル名を出す。テキストの項目には、テキストの文字を出す。項目がクリックされると、`Event::ObjectClicked`を`Model::handle`に渡す。選択されているオブジェクトの項目は、背景の色を変える。
`SheetView`は、帯の下の領域の大きさをFreyaから受け取り、`Event::ViewResized`で`Model`に伝える。大きさが前と同じときは、伝えない。
表示倍率は、`Model`が持つ。`Model::scale`は、台紙の全体が、領域から周りの余白16pxずつを除いた所に収まる倍率を返す。領域の大きさが伝わるまでは、`None`を返す。
`SheetView`は、倍率を自分では計算しない。`Model::scale`を読んで描く。画面の点を台紙の点に直すときは、`Model::sheet_point`を使う。
画像のファイルは、落とされたときに、`sss-zine-core`が読み込んでデコードする。`sss-zine-core`は、デコードした画素を、画像のオブジェクトと一緒に持つ。
`SheetView`は、`sss-zine-core`が持つ画素から、Freyaの`ImageHandle`を、オブジェクト1つにつき一度だけ作る。作った`ImageHandle`は、`SheetView`が、オブジェクトのIDごとに持つ。画素はコピーしない。
台紙の上の画像も、オブジェクトパネルのサムネイルも、同じ`ImageHandle`を、要素`image()`で描く。台紙の上の画像は、台紙と同じ倍率で描く。台紙からはみ出した部分は、描かない。
Freyaは、要素をレイヤーの番号の順に描く。同じ番号の要素どうしを描く順は、決まっていない。
そのため、台紙の上のオブジェクトは、1つにつき1つの要素で描き、その要素を台紙の要素の直接の子にする。下から`n`番目（0から数える）のオブジェクトの要素に、`.layer(n)`を指定する。これは台紙から見た相対の値で、実際の番号は、台紙の番号に`n + 1`を足した値になる。
選択の枠とハンドルは、オブジェクトの要素には付けない。すべてのオブジェクトより上のレイヤーに、1つだけ置く。
テキストは、1つの`label`で描く。幅には、テキストの幅に倍率を掛けた値を指定する。高さは指定しない。Freyaが、文字を幅で折り返し、高さを決める。フォントサイズにも、倍率を掛ける。
Freyaが`label`の高さを決めると、`SheetView`は、その高さを`Event::TextMeasured`で`Model`に伝える。`Model`が持つ高さと同じときは、伝えない。同じかどうかは、`Model::sheet_length`で台紙の長さに直して比べる。
`SheetView`は、選択されているオブジェクトを`Model::selected_object`で読む。`Selection`の中身を自分では調べない。
選択の枠は、台紙の要素の直接の子で、選択されているオブジェクトと同じ位置と大きさを持つ。オブジェクトが`N`個のとき、`.layer(N)`を指定する。
Freyaのメニューやツールチップは、それを出す要素の番号に2047を足したレイヤーに描かれる。オブジェクトが約2000個を超えると、上のほうのオブジェクトが、それらより上に描かれる。
ファイルがウィンドウの上にドラッグされている間、`SheetView`は、台紙に枠を付ける。この状態は、`SheetView`が自分で持つ。

## 外部とのやり取り

| 相手 | 場所 | 形式 |
| --- | --- | --- |
| 設定のファイル | `~/.sss-zine/settings.json` | JSON。`sheet_width`と`sheet_height`に、前回作った台紙のサイズをpxで持つ。 |
| 画像のファイル | 描き手が落としたファイルの場所 | PNGとJPEG。`sss-zine-core`がピクセルの大きさを読み、`sss-zine`がFreyaで描く。ファイルは写さず、パスで持つ。 |

設定のファイルは、`sss-zine-core`が読み書きする。
フォルダーの場所は、`sss-zine`の`main.rs`が決めて、`Model::new`に渡す。
ファイルがない、または壊れているときは、既定のサイズを使う。既定のサイズは、最初の規定値（A4(144dpi)の1192px×1684px）である。
保存に失敗しても、アプリは止まらない。

アプリのアイコンは、`images/icon.ico`である。16px、32px、48px、64px、128px、256pxの絵が入っている。
ビルドのとき、`build.rs`が、このファイルを番号1のリソースとしてexeファイルに埋め込む。エクスプローラーは、このリソースを表示する。
ウィンドウのアイコンは、`main.rs`が、同じリソースから読んで付ける。タイトルバー用の小さいアイコンと、タスクバー用の大きいアイコンの2つである。
読む大きさは、小さいアイコンが16px、大きいアイコンが32pxに、主モニターの拡大率を掛けた値である。
リソースを読めないときは、アイコンを付けずにウィンドウを開く。
`images/icon.png`は、元の絵（1024px）である。アプリは使わない。

## 主な処理の流れ

### 起動

1. `main`が、設定のフォルダー（`~/.sss-zine`）を決めて、ウィンドウを開く。ウィンドウのアイコンは、exeファイルに埋め込んだリソースから読む。
2. `root`が、`Model::new`を呼ぶ。`Model::new`は、設定のファイルから前回の台紙のサイズを読む。
3. `root`が、台紙サイズのダイアログを描く。横と縦の入力欄には、前回のサイズが入っている。

### 台紙を作る

1. 描き手が、横と縦をpxで入力する。入力欄は、打たれるたびに`SheetSize::side_input`を呼ぶ。数字でない文字は入れず、全角の数字は半角に直す。プルダウンメニューで規定値を選ぶと、その値が横と縦の入力欄に入る。
2. ダイアログは、入力のたびに`SheetSize::parse`を呼ぶ。台紙のサイズとして正しくない間は、理由を表示して、「作成」を無効にする。メニューには、入力欄の値と同じサイズの規定値を、選ばれたものとして表示する。規定値は、`SheetSizePreset::matching`で探す。
3. 描き手が「作成」を押す。ダイアログは、`Event::SheetSizeChosen`を`Model::handle`に渡す。
4. `Model`は、台紙を作り、そのサイズを設定のファイルに保存する。
5. `root`が、台紙の画面を描く。

### 画像を落とす

1. 描き手が、ファイルをウィンドウの上にドラッグする。`SheetView`は、台紙に枠を付ける。
2. 描き手が、ファイルを落とす。Freyaは、落とされたファイルのパスと、カーソルの位置を`SheetView`に渡す。カーソルの位置は、物理ピクセルである。
3. `SheetView`は、カーソルの位置を画面の拡大率で割って論理ピクセルに直す。台紙の位置と大きさが、論理ピクセルで届くためである。それを`Model::sheet_point`で台紙の点に直し、`Event::FilesDropped`を`Model::handle`に渡す。
4. `Model`は、ファイルが1つで、PNGかJPEGのときだけ、画像を台紙に追加して選択する。画像の中心を、落とした点に合わせる。点が台紙の外のときは、台紙の中央に置く。
5. `SheetView`が、台紙の上の画像を描く。

Freyaがファイルのドロップを渡すのは、落とした後に最初にマウスが動いたときである。カーソルの位置は、そのときの位置である。
ドラッグの間のカーソルの位置は、アプリに届かない。そのため、枠を付けるのは、ファイルがウィンドウの中にある間である。

### テキストを足す

1. 描き手が、オブジェクトパネルの「テキストを追加」を押す。パネルは、`Event::AddTextPressed`を`Model::handle`に渡す。
2. `Model`は、テキストのオブジェクトを、リストの末尾に足して選択する。選択の状態は、`TextSelected`になる。
3. `SheetView`が、台紙の上のテキストと、パネルの項目と、選択の枠を描く。
4. Freyaが、文字を組んで、`label`の高さを決める。`SheetView`は、その高さを`Event::TextMeasured`で`Model`に伝える。
5. `Model`は、テキストの高さを覚える。`SheetView`が、選択の枠を、その高さで描き直す。

### オブジェクトをドラッグで動かす

1. 描き手が、台紙の上でマウスのボタンを押す。`SheetView`は、カーソルの位置を`Model::sheet_point`で台紙の点に直す。
2. `SheetView`は、選択されているオブジェクトを`Model::selected_object`で読む。押した点がオブジェクトの中にあるか（`Object::contains`）を確かめる。中にあれば、押した点とオブジェクトの左上の差を覚える。
3. カーソルが動くたびに、`SheetView`は、カーソルの点からその差を引く。`Model::selected_mut`で`SelectedObject`を取り出し、`SelectedEvent::Dragged`を渡す。
4. `SelectedObject`は、選択されているオブジェクトの左上を、その点に動かす。画像でもテキストでも、同じである。点は、整数のピクセルに丸める。
5. ボタンが離されると、`SheetView`は、覚えた差を捨てる。

オブジェクトの位置は、`Model`だけが持つ。`SheetView`が覚えるのは、ボタンを押してから離すまでの、押した点とオブジェクトの左上の差だけである。
上に別の画像が重なった所を押しても、選択されている画像が動く。選択は、オブジェクトパネルでしか替えられないためである（ADR 003）。

## テスト

| クレート | 場所 | 方法 |
| --- | --- | --- |
| `sss-zine-core` | `tests/it/` | モデルにイベントを渡して、状態を見る。設定のフォルダーは、一時フォルダーを使う。 |
| `sss-zine` | `tests/it/` | `freya-testing`で、ウィンドウを開かずに画面を動かす。ラベルを探してクリックし、表示されたラベルを確かめる。 |

カバレッジは`cargo cov`で、ミューテーションテストは`cargo mutants`で測る。
使い方は、`BUILD.md`にある。

## 関連する文書

- [ADR 001: Freya for GUI](adr/adr-001-freya-for-gui.md)
- [ADR 002: Crates and Workspaces](adr/adr-002-crates-and-workspaces.md)
- [ADR 003: Selection State Machine](adr/adr-003-selection-state-machine.md)
- [ADR 004: One Layer per Object](adr/adr-004-one-layer-per-object.md)
- [ADR 005: Single Ordered Object List](adr/adr-005-single-ordered-object-list.md)
- [ADR 006: Core Decodes Images](adr/adr-006-core-decodes-images.md)
- [ストーリーマップ](storymap.md)
