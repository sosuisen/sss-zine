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
| `crates/sss-zine-core` | コア。アプリの状態の型と、状態を変えるロジックを定義する。イベントを受け取り、エフェクトを返す。純粋な関数で、ファイルにもFreyaにも触れない。 | `serde`、`serde_json`、`image` |
| `crates/sss-zine-infra` | インフラ。ファイルを読み書きする。コアが返したエフェクトを実行する。Freyaに依存しない。 | `sss-zine-core` |
| `crates/sss-zine-dispatcher` | ディスパッチャー。イベントをコアに渡し、コアが返したエフェクトをインフラに渡す。状態の値を所有する`Store`も、ここにある。ドメインのロジックは持たない。Freyaに依存しない。 | `sss-zine-core`、`sss-zine-infra` |
| `crates/sss-zine-ui` | UI。描き手の操作をイベントにして、ディスパッチャーに渡す。コアの状態を描く。 | `sss-zine-core`、`sss-zine-dispatcher`、`freya` |
| `crates/sss-zine` | エントリーポイント。アプリを組み立てて、ウィンドウを開く。 | `sss-zine-infra`、`sss-zine-dispatcher`、`sss-zine-ui`、`freya` |
| `tools/storymap-image` | `docs/storymap.md`から`docs/sss-zine.png`を作る。 | `storymap` |

UI、ディスパッチャー、インフラ、エントリーポイントを合わせて、シェルと呼ぶ。シェルは、コアの外の全部である（ADR 002）。
依存の向きは、一方向である（ADR 002）。

```
sss-zine ──→ sss-zine-ui ──→ sss-zine-dispatcher ──→ sss-zine-infra ──→ sss-zine-core
```

図は、クレートの並びの順を表す。クレートは、自分より右にあるクレートにだけ依存する。上の表の「依存」が、実際の依存である。`sss-zine-ui`は、`sss-zine-infra`に依存しない。`sss-zine-core`は、ほかのどのクレートにも依存しない。
状態の型と、状態を変えるロジックは、コアだけが定義する。状態の値は、`Store`が所有する。UIが描画のためだけに持つ値は、ViewModelと呼ぶ（ADR 002）。

### sss-zine-core

| モジュール | 主な型 | 役割 |
| --- | --- | --- |
| `sheet_size` | `SheetSize`、`SheetSizeError`、`SheetSizePreset`、`SHEET_SIZE_PRESETS` | 台紙のサイズ。各辺は1pxから16384pxで、範囲の外の値は作れない。文字列から作る`parse`を持つ。`fit_scale`は、表示の領域に台紙の全体が収まる倍率を返す。`side_input`は、入力欄の文字列を半角の数字に直し、数字でない文字があれば断る。`SHEET_SIZE_PRESETS`は、ダイアログのメニューに出す3つの規定値である。`SheetSizePreset::matching`は、サイズから規定値を探す。 |
| `model` | `Model`、`Event`、`Sheet`、`Selection`、`DropSide` | アプリの状態。台紙、台紙の上のオブジェクトの1つのリスト（ADR 005）、選択の状態（ADR 003）、表示領域の大きさを持つ。表示倍率（`scale`）を返し、画面の点を台紙の点に直す（`sheet_point`）。`Model::handle`が`Event`を受けて、状態を変え、`Effect`の並びを返す。契約に違反するイベントが届くと、panicする。 |
| `effect` | `Effect` | コアが外に頼むこと。`WriteSettings(String)`は、設定のファイルに中身を書く。`ReadFile { path, at }`は、ファイルを読み、`Event::FileRead`で答える。 |
| `settings` | （公開しない） | 設定のファイルの中身（JSON）を作り、読み解く。ファイルには触れない。 |
| `image_object` | `ImageObject`、`ObjectId` | 台紙の上の画像。ファイルのパス、ピクセルの大きさ、台紙の上の位置を持つ。PNGとJPEGのファイルの中身をデコードして、画素を持つ。 |
| `text_object` | `TextObject` | 台紙の上のテキスト。文字、フォントサイズ、枠の幅と高さ、台紙の上の位置を持つ。文字は、枠の幅で折り返し、すべて表示する。枠の高さは、文字の表示を変えない。 |
| `object` | `Object` | 台紙の上のオブジェクト。画像（`Image`）か、テキスト（`Text`）である。ID、位置、大きさを返す。点がオブジェクトの四角の中にあるかを返す。 |

イベントの型は、送ってよい状態の組ごとに分ける（ADR 003）。

| 型 | 送ってよいとき | 今あるイベント | 送り方 |
| --- | --- | --- | --- |
| `Event` | どの状態でも | `SheetSizeChosen(SheetSize)`、`FilesDropped { paths, at }`、`FileRead { path, at, bytes }`、`AddTextPressed`、`ObjectClicked(ObjectId)`、`ObjectReordered { id, to }`、`ViewResized { width, height }` | `Model::handle` |
| `SelectedEvent` | オブジェクトを選択しているとき | `Dragged { x, y }` | `SelectedObject::handle` |
| `TextSelectedEvent` | テキストを選択しているとき | `CharactersTyped(String)`、`BackspacePressed`、`EnterPressed`、`CompositionChanged(String)` | `SelectedText::handle` |

`SelectedObject`は、`Model::selected_mut`が返す。何も選択されていないときは、`None`が返る。そのため、`SelectedEvent`を、何も選択されていないときに送る手段はない。
`SelectedText`は、`Model::selected_text_mut`が返す。テキストが選択されていないときは、`None`が返る。そのため、`TextSelectedEvent`を、テキストを選択していないときに送る手段はない。
文字は、テキストの末尾にだけ足せる。`CharactersTyped`は末尾に文字を足し、`BackspacePressed`は末尾の1文字（Unicodeのスカラー値1つ）を消し、`EnterPressed`は末尾に改行を足す。
日本語入力の変換中の文字は、`Model`が、テキストの文字とは別に持つ（`Model::composition`）。`CompositionChanged`で変わる。選択が別のオブジェクトに移ると、変換中の文字は捨てる。
`ObjectReordered`は、重ね順を変える。どの状態でも送ってよい（ADR 003）。`id`のオブジェクトを、リストの中で、`to`のオブジェクトがある位置へ動かす（ADR 005）。間にあるオブジェクトは、1つずつずれる。選択と、変換中の文字は変わらない。`id`と`to`が同じときは、何も変わらない。
動かす先は、番号ではなく、オブジェクトのIDで表す。リストの外の位置は、渡せない。`id`か`to`が台紙の上にないときは、panicする。
`Sheet::drop_side`は、`id`のオブジェクトが、動いた後に`to`のオブジェクトのどちら側に来るかを返す。読むだけの関数で、リストは変えない。すぐ上に来るなら`DropSide::Above`、すぐ下に来るなら`DropSide::Below`である。`id`と`to`が同じとき、または、どちらかが台紙の上にないときは、`None`を返す。並べ替えの決まりは、`Event::ObjectReordered`の処理と、この関数の2つだけが知っている。2つは、同じファイルの中で隣にある（ADR 005）。
`Selection`の列挙子は、`NoSelection`、`ImageSelected`、`TextSelected`の3つである。
新しいテキストの中身は、`Model`が決める。文字はなく、フォントサイズは32px、枠は幅400px、高さ100pxである。枠の中心を、台紙の中心に合わせる。
`Model::new`は、設定のファイルの中身を受け取る。ファイルがないときは、`None`を受け取る。
外の世界に触れる処理は、エフェクトにする（ADR 002）。`SelectedObject::handle`と`SelectedText::handle`は、エフェクトを返さない。

### sss-zine-infra

| 型 | 役割 |
| --- | --- |
| `Infra` | 設定のフォルダーを持つ。`read_settings`は、設定のファイルの中身を返す。`run`は、エフェクトを1つ実行し、答えのイベントがあれば返す。 |

`Effect::WriteSettings`では、設定のフォルダーがなければ作り、`settings.json`に中身を書く。書けなくても、何も起きない。答えのイベントはない。
`Effect::ReadFile`では、ファイルを読み、`Event::FileRead`を返す。読めないときは、`bytes`が`None`になる。

### sss-zine-dispatcher

| 型 | 役割 |
| --- | --- |
| `Store` | `Model`を包む入れ物。`new`は、`Infra`を受け取り、設定のファイルの中身から`Model`を作る。`model`は、`Model`を読むために貸す。`Model`を書き換えられるのは、同じクレートの`Dispatcher`だけである。 |
| `Dispatcher` | インフラを持つ。状態は持たない。`dispatch`は、`Store`を借り、`Event`を中の`Model::handle`に渡し、返ったエフェクトを`Infra::run`に渡す。`Infra::run`がイベントを返したら、それも`Model::handle`に渡す。エフェクトがなくなるまで、これを繰り返す。 |

`Dispatcher::selected`は、オブジェクトが選択されているときだけ、`SelectedDispatcher`を返す。その`dispatch`が、`SelectedEvent`を`SelectedObject::handle`に渡す。
`Dispatcher::selected_text`は、テキストが選択されているときだけ、`SelectedTextDispatcher`を返す。その`dispatch`が、`TextSelectedEvent`を`SelectedText::handle`に渡す。
選択がないときは、`None`が返るので、イベントを渡せない（ADR 003）。

### sss-zine

| ファイル | 役割 |
| --- | --- |
| `src/main.rs` | エントリーポイント。アプリを組み立てる。設定のフォルダーを決めて`Infra`を作り、`Infra`から`Store`と`Dispatcher`を作る。`Store`と`Dispatcher`を`root`に渡して、ウィンドウを開く。ウィンドウに、アプリのアイコンを付ける。 |
| `build.rs` | ビルドスクリプト。アイコンのファイル`images/icon.ico`を、exeファイルにリソースとして埋め込む。 |

`images/icon.png`は、元の絵（1024px）である。アプリは使わない。

### sss-zine-ui

`root`は、`Store`と`Dispatcher`を受け取り、Freyaの`State`に入れる。自分では作らない。Freyaは、`State`の中身が変わると、画面を描き直す。
UIは、`Store::model`で`Model`を読むだけである。すべてのイベントを、`Dispatcher`に渡す。UIは、`Dispatcher`を通っていない`Model`を、`Store`に入れられない。`Model`を書き換えるための参照を手にできず、`Store`を作ることもできないためである。`Store`を作るには`Infra`が要り、UIは`sss-zine-infra`に依存しない。

| ファイル | 役割 |
| --- | --- |
| `src/lib.rs` | 画面の根の`root`。台紙がなければ台紙サイズのダイアログ（コンポーネント`SheetSizeDialog`）を、あれば台紙の画面を描く。 |

横と縦の入力欄の文字列は、`SheetSizeDialog`がViewModelとして持つ。
台紙の画面は、コンポーネント`SheetView`である。左に、上のツールバー（台紙のサイズと表示倍率）と、その下の台紙を描く。右に、オブジェクトパネルを描く。
オブジェクトパネルは、幅が240pxで、ウィンドウの上端から下端までを使う。上端に、「テキストを追加」のボタンを置く。押されると、`Event::AddTextPressed`を`Dispatcher`に渡す。その下に、台紙の上のオブジェクトを、上に重なっているものから順に並べる。画像の項目には、サムネイルとファイル名を出す。テキストの項目には、テキストの文字を出す。項目がクリックされると、`Event::ObjectClicked`を`Dispatcher`に渡す。選択されているオブジェクトの項目は、背景の色を変える。
パネルの項目のドラッグは、`SheetView`が、ViewModelの`PanelDrag`として持つ。中身は、ドラッグしているオブジェクトのID、ボタンを押した点、ドラッグが始まったか、カーソルの下の項目のIDである。ボタンを押してから離すまでの間だけ持つ。
ドラッグは、カーソルが、押した点から4px動くと始まる。
項目は、上の辺と下の辺に、高さ2pxの帯を持つ。ドロップの位置の線は、この帯に色を付けて描く。線を出しても、項目の位置と大きさは変わらない。
線を出す辺は、`SheetView`が決めない。`Sheet::drop_side`に聞く。`DropSide::Above`なら上の辺、`DropSide::Below`なら下の辺に出す。`None`なら、出さない。`SheetView`は、リストの中の位置を比べない（ADR 005）。
`SheetView`は、ツールバーの下の領域の大きさをFreyaから受け取り、`Event::ViewResized`で`Model`に伝える。大きさが前と同じときは、伝えない。
表示倍率は、`Model`が持つ。`Model::scale`は、台紙の全体が、領域から周りの余白16pxずつを除いた所に収まる倍率を返す。領域の大きさが伝わるまでは、`None`を返す。
`SheetView`は、倍率を自分では計算しない。`Model::scale`を読んで描く。画面の点を台紙の点に直すときは、`Model::sheet_point`を使う。
画像のファイルは、ドロップされたときに、`sss-zine-infra`が読み込み、`sss-zine-core`がデコードする。`sss-zine-core`は、デコードした画素を、画像のオブジェクトと一緒に持つ。
`SheetView`は、`sss-zine-core`が持つ画素から、Freyaの`ImageHandle`を、オブジェクト1つにつき一度だけ作る。作った`ImageHandle`は、`SheetView`が、ViewModelとして、オブジェクトのIDごとに持つ。画素はコピーしない。
台紙の上の画像も、オブジェクトパネルのサムネイルも、同じ`ImageHandle`を、要素`image()`で描く。台紙の上の画像は、台紙と同じ倍率で描く。台紙からはみ出した部分は、描かない。
Freyaは、要素をレイヤーの番号の順に描く。同じ番号の要素どうしを描く順は、決まっていない。
そのため、台紙の上のオブジェクトは、1つにつき1つの要素で描き、その要素を台紙の要素の直接の子にする。下から`n`番目（0から数える）のオブジェクトの要素に、`.layer(n)`を指定する。これは台紙から見た相対の値で、実際の番号は、台紙の番号に`n + 1`を足した値になる。
選択の枠とハンドルは、オブジェクトの要素には付けない。すべてのオブジェクトより上のレイヤーに、1つだけ置く。
テキストは、1つの`paragraph`で描く（ADR 004）。位置は、枠の左上である。幅には、枠の幅に倍率を掛けた値を指定する。高さは指定しない。Freyaが、文字を幅で折り返して、すべて描く。フォントサイズにも、倍率を掛ける。
枠の高さは、文字の描き方に使わない。文字が枠より下まで続いても、切らない。実際に描かれた文字の高さは、`Model`も`SheetView`も持たない。選択の枠と当たり判定は、`Model`が持つ枠の幅と高さを使う。
選択されているテキストの`paragraph`には、次のものを足す。

- 変換中の文字。テキストの文字の後ろに、下線つきで描く。
- カーソル。文字と変換中の文字の後ろに描く。位置は、UTF-16の単位で数えて`paragraph`に渡す。
- フォーカスのID。テキストごとに1つ作る。選択されていないテキストの`paragraph`にも、同じIDを付ける。選択されていないテキストは、フォーカスを受けない設定にする。選択が外れると、Freyaが、フォーカスをいったんウィンドウに戻す。別のテキストが選択されたときは、続けてそのテキストに移る。テキストが選択されている間、`SheetView`は、フォーカスをそのテキストに置く。選択がテキストに移ったときと、フォーカスがほかの要素に移ったときに、そのIDへフォーカスを要求する。Freyaは、キーと日本語入力のイベントを、フォーカスのある要素だけに渡す。
- 文字の入力欄の役割（`MultilineTextInput`）。Freyaは、フォーカスのある要素がこの役割を持つときだけ、日本語入力を有効にする。
- キーと、変換中の文字のイベントの受け口。
`SheetView`は、選択されているオブジェクトを`Model::selected_object`で読む。`Selection`の中身を自分では調べない。
選択の枠は、台紙の要素の直接の子で、選択されているオブジェクトと同じ位置と大きさを持つ。オブジェクトが`N`個のとき、`.layer(N)`を指定する。
Freyaのメニューやツールチップは、それを出す要素の番号に2047を足したレイヤーに描かれる。オブジェクトが約2000個を超えると、上のほうのオブジェクトが、それらより上に描かれる。
ファイルがウィンドウの上にドラッグされている間、`SheetView`は、台紙に枠を付ける。この値は、`SheetView`がViewModelとして持つ。

## 外部とのやり取り

| 相手 | 場所 | 形式 |
| --- | --- | --- |
| 設定のファイル | `~/.sss-zine/settings.json` | JSON。`sheet_width`と`sheet_height`に、前回作った台紙のサイズをpxで持つ。 |
| 画像のファイル | 描き手がドロップしたファイルの場所 | PNGとJPEG。`sss-zine-infra`が読み、`sss-zine-core`がデコードし、`sss-zine-ui`がFreyaで描く。ファイルは写さず、パスで持つ。 |

設定のファイルは、`sss-zine-infra`が読み書きする。中身は、`sss-zine-core`が作り、読み解く。
フォルダーの場所は、`sss-zine`の`main.rs`が決めて、`Infra::new`に渡す。
ファイルがない、または壊れているときは、既定のサイズを使う。既定のサイズは、最初の規定値（A4(144dpi)の1192px×1684px）である。
保存に失敗しても、アプリは止まらない。

アプリのアイコンは、`images/icon.ico`である。16px、32px、48px、64px、128px、256pxの絵が入っている。
ビルドのとき、`build.rs`が、このファイルを番号1のリソースとしてexeファイルに埋め込む。エクスプローラーは、このリソースを表示する。
ウィンドウのアイコンは、`main.rs`が、同じリソースから読んで付ける。タイトルバー用の小さいアイコンと、タスクバー用の大きいアイコンの2つである。
読む大きさは、小さいアイコンが16px、大きいアイコンが32pxに、主モニターの拡大率を掛けた値である。
リソースを読めないときは、アイコンを付けずにウィンドウを開く。

## 主な処理の流れ

### 起動

1. `main`が、設定のフォルダー（`~/.sss-zine`）を決めて、`Infra`を作る。
2. `main`が、`Store::new`に`Infra`を渡す。`Store::new`は、`Infra::read_settings`で設定のファイルの中身を読み、`Model::new`に渡す。`Model::new`は、中身から前回の台紙のサイズを読み解く。
3. `main`が、`Infra`から`Dispatcher`を作る。`Store`と`Dispatcher`を`root`に渡して、ウィンドウを開く。ウィンドウのアイコンは、exeファイルに埋め込んだリソースから読む。
4. `root`が、台紙サイズのダイアログを描く。横と縦の入力欄には、前回のサイズが入っている。

### 台紙を作る

1. 描き手が、横と縦をpxで入力する。入力欄は、打たれるたびに`SheetSize::side_input`を呼ぶ。数字でない文字は入れず、全角の数字は半角に直す。プルダウンメニューで規定値を選ぶと、その値が横と縦の入力欄に入る。
2. ダイアログは、入力のたびに`SheetSize::parse`を呼ぶ。台紙のサイズとして正しくない間は、理由を表示して、「作成」を無効にする。メニューには、入力欄の値と同じサイズの規定値を、選ばれたものとして表示する。規定値は、`SheetSizePreset::matching`で探す。
3. 描き手が「作成」を押す。ダイアログは、`Event::SheetSizeChosen`を`Dispatcher`に渡す。
4. `Model`は、台紙を作り、`Effect::WriteSettings`を返す。`Dispatcher`が、それを`Infra`に渡す。`Infra`が、その中身を設定のファイルに書く。
5. `root`が、台紙の画面を描く。

### 画像をドロップする

1. 描き手が、ファイルをウィンドウの上にドラッグする。`SheetView`は、台紙に枠を付ける。
2. 描き手が、ファイルをドロップする。Freyaは、ドロップされたファイルのパスと、カーソルの位置を`SheetView`に渡す。カーソルの位置は、物理ピクセルである。
3. `SheetView`は、カーソルの位置を画面の拡大率で割って論理ピクセルに直す。台紙の位置と大きさが、論理ピクセルで届くためである。それを`Model::sheet_point`で台紙の点に直し、`Event::FilesDropped`を送る。
4. `Model`は、ファイルが1つのときだけ、`Effect::ReadFile`を返す。`Dispatcher`が、それを`Infra`に渡す。`Infra`が、ファイルを読み、中身を`Event::FileRead`で返す。`Dispatcher`が、それを`Model`に渡す。
5. `Model`は、中身がPNGかJPEGのときだけ、デコードして、画像を台紙に追加して選択する。画像の中心を、ドロップした点に合わせる。点が台紙の外のときは、台紙の中央に置く。
6. `SheetView`が、台紙の上の画像を描く。

Freyaがファイルのドロップを渡すのは、ドロップした後に最初にマウスが動いたときである。カーソルの位置は、そのときの位置である。
ドラッグの間のカーソルの位置は、アプリに届かない。そのため、枠を付けるのは、ファイルがウィンドウの中にある間である。

### テキストを足す

1. 描き手が、オブジェクトパネルの「テキストを追加」を押す。パネルは、`Event::AddTextPressed`を`Dispatcher`に渡す。
2. `Model`は、テキストのオブジェクトを、リストの末尾に足して選択する。選択の状態は、`TextSelected`になる。
3. `SheetView`が、台紙の上のテキストと、パネルの項目と、選択の枠を描く。

### 文字を打つ

1. 選択がテキストに移ると、`SheetView`は、そのテキストの`paragraph`へフォーカスを要求する。フォーカスがほかの要素に移ったときも、要求し直す。
2. 描き手が、キーを打つ。Freyaは、キーのイベントを、フォーカスのある`paragraph`に渡す。日本語入力で確定した文字も、キーのイベントとして届く。
3. `paragraph`は、`Dispatcher::selected_text`で`SelectedTextDispatcher`を取り出し、キーに合う`TextSelectedEvent`を渡す。文字のキーは`CharactersTyped`、Backspaceは`BackspacePressed`、Enterは`EnterPressed`である。CtrlかWindowsキーを押しながら打った文字と、ほかのキーは、渡さない。`SelectedTextDispatcher`を取り出せないときも、渡さない。Freyaは、1フレームの間の入力をまとめて配るので、パネルのクリックで選択がテキストから外れた直後のキーが、描き直す前の`paragraph`に届くことがあるためである。
4. 日本語入力が変換中の文字を変えると、Freyaは、変換中の文字のイベントを渡す。`paragraph`は、`CompositionChanged`を渡す。
5. `SelectedText`は、選択されているテキストの文字か、`Model`の変換中の文字を変える。
6. `SheetView`が、台紙の上のテキストと、パネルの項目を描き直す。

### オブジェクトをドラッグで動かす

1. 描き手が、台紙の上でマウスのボタンを押す。`SheetView`は、カーソルの位置を`Model::sheet_point`で台紙の点に直す。
2. `SheetView`は、選択されているオブジェクトを`Model::selected_object`で読む。押した点がオブジェクトの中にあるか（`Object::contains`）を確かめる。中にあれば、押した点とオブジェクトの左上の差を覚える。
3. カーソルが動くたびに、`SheetView`は、カーソルの点からその差を引く。`Dispatcher::selected`で`SelectedDispatcher`を取り出し、`SelectedEvent::Dragged`を渡す。
4. `SelectedObject`は、選択されているオブジェクトの左上を、その点に動かす。画像でもテキストでも、同じである。点は、整数のピクセルに丸める。
5. ボタンが離されると、`SheetView`は、覚えた差を捨てる。

オブジェクトの位置は、`Model`だけが持つ。`SheetView`が覚えるのは、ボタンを押してから離すまでの、押した点とオブジェクトの左上の差だけである。
上に別の画像が重なった所を押しても、選択されている画像が動く。選択は、オブジェクトパネルでしか替えられないためである（ADR 003）。

### パネルのドラッグで重ね順を変える

1. 描き手が、オブジェクトパネルの項目の上で、マウスのボタンを押す。項目は、`PanelDrag`を作る。オブジェクトのIDと、押した点を入れる。
2. カーソルが動くたびに、`SheetView`は、押した点からの距離を確かめる。4px以上なら、ドラッグが始まったことを`PanelDrag`に入れる。同時に、カーソルの下の項目のIDを消す。
3. 続けて、カーソルの下の項目が、自分のIDを`PanelDrag`に入れる。ドラッグが始まっているときだけである。Freyaは、1つのマウスの動きを、先に`SheetView`に、次に項目に渡す。そのため、カーソルが項目の外にあるときは、IDは消えたままになる。
4. `SheetView`は、`PanelDrag`を読んで、カーソルの下の項目に、ドロップの位置の線を描く。線を出す辺は、`Sheet::drop_side`に聞く。
5. ボタンが離されると、`SheetView`は、`PanelDrag`を捨てる。カーソルの下の項目のIDがあれば、`Event::ObjectReordered`を`Dispatcher`に渡す。`id`はドラッグしたオブジェクトで、`to`はカーソルの下の項目のオブジェクトである。元の項目の上で離したときも、渡す。
6. `Model`は、リストを並べ替える。`id`と`to`が同じなら、何もしない。
7. `SheetView`が、同じリストから、台紙の上のオブジェクトと、パネルの項目を描き直す。

重ね順は、`Model`だけが持つ。`SheetView`は、順序の写しを持たない（ADR 005）。
ドラッグが始まった後は、項目の上でボタンを離しても、`Event::ObjectClicked`を渡さない。そのため、ドラッグでは選択は変わらない。
ドラッグの間、パネルは自動ではスクロールしない。

## テスト

| クレート | 場所 | 方法 |
| --- | --- | --- |
| `sss-zine-core` | `tests/it/` | モデルにイベントを渡して、状態と、返ったエフェクトを見る。ファイルは使わない。画像のファイルの中身は、テストの中で作る。 |
| `sss-zine-infra` | `tests/it/` | エフェクトを実行して、一時フォルダーのファイルと、返ったイベントを見る。 |
| `sss-zine-dispatcher` | `tests/it/` | イベントを渡して、モデルの状態と、一時フォルダーのファイルを見る。 |
| `sss-zine-ui` | `tests/it/` | `freya-testing`で、ウィンドウを開かずに画面を動かす。ラベルを探してクリックし、表示されたラベルを確かめる。 |

カバレッジは`cargo cov`で、ミューテーションテストは`cargo mutants`で測る。
使い方は、`BUILD.md`にある。

## 関連する文書

- [ADR 001: Freya for GUI](adr/adr-001-freya-for-gui.md)
- [ADR 002: Crates and Workspaces](adr/adr-002-crates-and-workspaces.md)
- [ADR 003: Selection State Machine](adr/adr-003-selection-state-machine.md)
- [ADR 004: One Layer per Object](adr/adr-004-one-layer-per-object.md)
- [ADR 005: Single Ordered Object List](adr/adr-005-single-ordered-object-list.md)
- [ADR 006: Core Decodes Images](adr/adr-006-core-decodes-images.md)
- [ADR 007: Text Drawn Regardless of Height](adr/adr-007-text-drawn-regardless-of-height.md)
- [ストーリーマップ](storymap.md)
