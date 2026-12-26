# アーキテクチャ

この文書は、sss-zineの今の設計の地図である。
新しく加わった開発者が、コードを読む前に全体をつかむために読む。
関数ごとの動きは書かない。
それは、コードとテストにある。
決めた理由は書かない。
それは、末尾のADRにある。

## アプリの全体像

sss-zineは、描き手がzineのページを作るためのデスクトップアプリである。
台紙の上に、画像とテキストオブジェクトを置く。
対応するOSは、Windows、macOS、Linuxである。
GUIは、Freyaで作る（ADR 001）。

画面は、次の13個である。

| 画面 | 表示されるとき |
| --- | --- |
| スタートアップダイアログ | 起動してから、「新規作成」が押されるか、保存のファイルが開かれるまで。設定（`Model::shows_start_screen`）がオフのときは、出さない。 |
| 台紙のない画面 | 設定がオフのときに、スタートアップダイアログの代わりに出す（`EmptyView`）。メニューの行とツールバーだけがある。画像のファイルのドロップを受けて、台紙を作る。どちらを出すかは、起動したときの設定の値で決め、アプリのルートが持つ。 |
| 台紙サイズのダイアログ | 「新規作成」が押されてから、台紙が作られるまで。 |
| 台紙の設定のダイアログ | 台紙の画面で「設定」が押されてから、「閉じる」が押されるまで。台紙の画面の上に重ねて出す。背景色の欄と、背景画像の欄と、台紙サイズの欄があり、変えた値は、変えたときに台紙に入る。背景画像の欄は、「選択」と「外す」のボタンを持つ。 |
| 書式のダイアログ | テキストオブジェクトが選択されてから、タイトルバーの「×」か、オブジェクトパネルのいちばん上の行の「オプション」が押されるか、選択が外れるまで。Escでは閉じない。閉じたあとは、選択しても出ず、「オプション」だけで開く。台紙の画面の上に浮かべ、タイトルバーのドラッグで動かす。台紙の操作を止めない。選択されているテキストオブジェクトのフォント、フォントサイズ、文字の色、太字、斜体、揃え、文字の間隔、行の高さ、影を示し、欄を押すか打つと、その場で`TextSelectedEvent`を送る。位置と開閉は、アプリのルートが持つ。ウィンドウの中に収まるように描く。モーダルなダイアログの背景より下の層に描く。 |
| 描画オプションのダイアログ | 描画オブジェクトが選択されてから、タイトルバーの「×」か、オブジェクトパネルのいちばん上の行の「オプション」が押されるか、選択が外れるまで。Escでは閉じない。閉じたあとは、選択しても出ず、「オプション」だけで開く。書式のダイアログと同じ浮かぶ枠（`floating_dialog`）に載り、場所はダイアログごとに別に持つ。描画関数の入力欄を、その場で`DrawingSelectedEvent`にする。窓の高さに収まらない中身は、ホイールで送る。 |
| アプリの設定のダイアログ | ファイルメニューの「アプリの設定...」か、macOSのメニューバーの「設定...」が押されてから、「閉じる」かEscが押されるまで。台紙を作る前の画面にも、台紙の画面にも重ねて出す。保存を確かめるダイアログは、この上に出る。出しているかは、アプリのルートが持つ。言語の欄の「English」「日本語」を押すと、`LanguageChosen`を送る。「起動時に開始画面を開く」を押すと、`ShowsStartScreenChosen`を送る。 |
| 「このアプリについて」のダイアログ | ファイルメニューの「このアプリについて」か、macOSのメニューバーの「sss-zineについて」が押されてから、「OK」かEscが押されるまで。台紙を作る前の画面にも、台紙の画面にも重ねて出す。出しているかは、アプリのルートが持つ。アイコン、名前とバージョン、リポジトリのURL、著作権を出す。URLを押すと、`Browser`で既定のブラウザーに開かせる。 |
| 背景画像の置き方のダイアログ | 背景画像のファイルが読めて、置き方が選ばれるまで。台紙の画面の上に、台紙の設定のダイアログより上に重ねて出す。台紙の設定のダイアログを閉じても、出たままになる。出しているかは、コアの状態（`Model::pending_background_image`）で決まる。 |
| 保存を確かめるダイアログ | 保存していない変更があるときに、「開く」「新規作成」「終了」か、ウィンドウの×ボタンが押されてから、答えるまで。台紙の画面の上に重ねて出す。出しているかは、コアの状態（`Model::confirming_leave`）で決まる。 |
| フォントがないことを知らせるダイアログ | 開いた保存のファイルに、機械にないフォントのテキストオブジェクトがあるときに、閉じるまで。台紙の画面の上に重ねて出す。出しているかは、コアの状態（`Model::missing_fonts`）で決まる。 |
| 描画オブジェクトを加えられなかったエラーのダイアログ | 選んだ描画関数で描画オブジェクトを加えられなかったときに、閉じるまで。台紙の画面の上に重ねて出す。 |
| 台紙の画面 | 台紙が作られた後と、保存のファイルが開かれた後。左に台紙、右にオブジェクトパネルがある。 |

スタートアップダイアログ、台紙のない画面、台紙サイズのダイアログの、どれを出しているかは、UIが持つ。コアの状態は、どれでも「台紙がない」である。台紙の画面で台紙の設定のダイアログを出しているかも、UIが持つ。

描き手から見た機能の一覧は、[機能](features.md)にある。

## クレート

設計は、Functional Core, Imperative Shellである（ADR 002）。
コアは純粋な関数で、外の世界に触れない。
コアは、`sss-zine-document`と`sss-zine-core`の2つのクレートである（ADR 022）。
コアの外の全部を、シェルと呼ぶ。

sss-zineのアプリのクレートは`crates/`に、描画関数のAPIに関わるクレートは`drawing-function/`に置く（ADR 013）。
`drawing-function/`の下のクレートは、`crates/`の下のクレートに依存しない。

| クレート | 呼び名 | 役割 | 依存するクレート |
| --- | --- | --- | --- |
| `drawing-function/drawing-function-api` | 描画関数のAPI | 描画関数のAPI（ADR 011）の型と、純粋な確かめを持つ。sss-zineのクレートに依存しない。 | なし |
| `drawing-function/drawing-function-host` | 描画関数のホスト | 描画関数のプラグイン（wasm）を確かめ、wasmtimeで実行する（ADR 011）。sss-zineのクレートに依存しない。 | `drawing-function-api` |
| `drawing-function/drawing-function-sdk` | 描画関数のSDK | 描画関数のプラグインの作者が使う、トレイトと型を持つ（ADR 013）。プラグインのファイルにするときだけ、WITとつなぐ部分を作る。 | `drawing-function-api`、`drawing-function-sdk-macros` |
| `drawing-function/drawing-function-sdk-macros` | SDKの手続きマクロ | 引数の構造体と選択の列挙型の`derive`。属性がAPIの決まりに合わないとき、コンパイルを止める（ADR 013）。作者は、SDKを通して使う。 | `drawing-function-api` |
| `drawing-function/drawing-function-build` | 描画関数のビルド | 描画関数のプラグインをビルドし、できたファイルを描画関数のホストで確かめてから書き出す（ADR 013）。 | `drawing-function-api`、`drawing-function-host` |
| `drawing-function/drawing-function-preview` | 描画関数のプレビュー | 描画関数を、wasmにせずRustの関数として呼び、入力欄と絵を窓に出す（ADR 013）。画面はFreyaで作る。`sss-zine-ui`には依存しない。色の欄は、色を選ぶパネル（`color-picker`）を開く。色の履歴は、窓を閉じると消える。「Free size」では、枠の右と下と右下のハンドルで、枠の大きさを変えられる。 | `drawing-function-api`、`drawing-function-sdk`、`color-picker` |
| `drawing-function/drawing-function-bundle` | 既定の描画関数のまとめ | `default-drawing-functions.json`を読み、取ってきたプラグインを描画関数のホストで確かめて、`drawing-functions.zip`の中身を並べる（ADR 024）。`scripts/package-drawing-functions.sh`が呼ぶ。アプリからは使わない。 | `drawing-function-api`、`drawing-function-host` |
| `drawing-function/color-picker` | 色を選ぶパネル | 色の見本と、それを押すと開く色を選ぶパネルを持つ。アプリとプレビューの両方が使う。プレビューが頼れるように、`drawing-function/`に置く。色の履歴の置き場所は、使う側が文脈で渡す。ポインターを重ねたときの見た目と指先のカーソルの決まり、絵のカーソルを窓に置く部品も持つ。 | なし |
| `drawing-function/number-slider` | 数の欄のスライダー | 数の入力欄に▼を付け、押すと欄の下にスライダーを開く。アプリとプレビューの両方が使う。開いているか、フォーカスを持つかは、使う側が文脈に置く`SliderHost`に伝える。文言は使う側が渡す。入力欄は、`color-picker`の`TextField`で包む。 | `color-picker` |
| `crates/sss-zine-document` | ドキュメント | 台紙とオブジェクトの値の型を定義する。`.zine`のファイルの中身を読み書きする（ADR 022）。値の型のメソッドは、PNGを描くのに要るものと、ファイルの読み書きに要るものを持つ。型の決まりを守って値を作る関数（入力欄の文字列からの`parse`、台紙の大きさのプリセットなど）と、値を入れるだけのセッターも、型と一緒にここに置く。 | `drawing-function-api` |
| `crates/sss-zine-render` | 描画 | 台紙とオブジェクトを、Skiaのキャンバスに描く（ADR 022）。オブジェクトを1つ描く関数と、台紙を丸ごと描く関数を持つ。画面とPNGとPDF（`render_sheet_pdf`、ADR 025）は、同じ関数で描く。横書きと縦書きの文字の配置（折り返し、行の高さ、揃え、字間）も、ここで行う。シェーピングだけを、Skiaの段落の部品に任せる。字の箱、キャレットの位置、選択の四角、点から字の番号への変換も、横書きと縦書きで1つの型（`Geometry`）が返す。UIは、編集中の文字も、このレイアウトで描く。`.zine`のファイルを読んでPNGを返す関数（`render_png`）と、1ページのPDFを返す関数（`render_pdf`）も持つ。ほかのアプリは、これらの関数を呼ぶ（#458、#626）。Skia（`freya-skia-safe`）に依存し、Freyaのほかのクレートには依存しない。 | `sss-zine-document` |
| `crates/sss-zine-core` | コア | アプリの状態の型と、状態を変えるロジックを定義する。イベントを受け取り、エフェクトを返す。台紙とオブジェクトの値は、ドキュメントのものを持つ。リサイズや移動など、描き手の操作のためだけのロジックも、ここに置く。描画関数の値の型と確かめは、描画関数のAPIのものを使う（ADR 012）。 | `sss-zine-document`、`drawing-function-api` |
| `crates/sss-zine-infra` | インフラ | ファイルを読み書きする。コアが返したファイルのエフェクトを実行する。描画関数のフォルダーを読み、プラグインを`drawing-function-host`で呼ぶ。コンパイルしたプラグインを、アプリが終わるまで持つ（ADR 012）。 | `sss-zine-core`、`drawing-function-api`、`drawing-function-host` |
| `crates/sss-zine-dispatcher` | ディスパッチャー | イベントをコアに渡す。コアが返したファイルのエフェクトをインフラに渡し、画面のエフェクトをUIに返す。状態の値を所有する`Store`を持つ。 | `sss-zine-infra`、`sss-zine-core` |
| `crates/sss-zine-ui` | UI | 描き手の操作をイベントにして、ディスパッチャーに渡す。コアの状態を描く。画面のエフェクトを実行し、結果をイベントで返す。 | `sss-zine-dispatcher`、`sss-zine-core`、`sss-zine-document`、`sss-zine-render`、`drawing-function-api`、`color-picker`、`number-slider` |
| `crates/sss-zine` | エントリーポイント | アプリを組み立てて、ウィンドウを開く。コマンドラインから、開くファイルを読む（`lib.rs`の`file_to_open`）。設定が覚えた大きさを、画面に収めて、窓を開く（`lib.rs`の`window_size`）。IMEに伝える、フォーカスのある要素の四角を求める（`lib.rs`の`ime_cursor_area`）。IMEを切る欄を決める（`lib.rs`の`is_ime_refused`）。回転のカーソルの絵と指す点を決める（`lib.rs`の`rotate_cursor_picture`）。macOSでは、OSのメニューバーを作る（`mac_menu.rs`、muda）。 | `sss-zine-ui`、`sss-zine-dispatcher`、`sss-zine-infra`、`sss-zine-render`、`sss-zine-core`、`color-picker` |

クレートは、次の図で自分より右にあるクレートにだけ依存する。

```
sss-zine ──→ sss-zine-ui ──→ sss-zine-dispatcher ──→ sss-zine-infra ──→ sss-zine-core ──→ sss-zine-document ──→ drawing-function-api
                                                           └──→ drawing-function-host ──→ drawing-function-api
                 └──→ sss-zine-render ──→ sss-zine-document
```

`sss-zine-ui`は、`sss-zine-infra`に依存しない。
`sss-zine-document`は、`drawing-function-api`のほかのどのクレートにも、FreyaにもSkiaにも依存しない。`sss-zine-core`にも依存しない。
`sss-zine-render`は、`sss-zine-document`とSkia（`freya-skia-safe`）のほかのどのクレートにも依存しない。`sss-zine-core`にも、Freyaのほかのクレートにも依存しない。
`sss-zine-core`は、`sss-zine-document`と`drawing-function-api`のほかのどのクレートにも、Freyaにも依存しない。`drawing-function-host`（wasmtime）にも依存しない。
台紙とオブジェクトの型を使うクレートは、`sss-zine-document`から直接読み込む。`sss-zine-core`は、これらの型を公開し直さない。
アプリのクレートで、Freyaに依存するのは、`sss-zine-ui`と`sss-zine`だけである。Skiaに依存するのは、この2つと`sss-zine-render`である。
表の「依存するクレート」は、テスト用の依存を除く。

`tools/`は、別のワークスペースである。
開発の道具（`docs/storymap.md`から画像を作る`storymap-image`）を置く。

## 守る決まり

コードを足すときに、次の決まりを守る。

| 決まり | ADR |
| --- | --- |
| 状態の型と、状態を変えるロジックは、コアだけが定義する。状態の値は、`Store`が所有する。UIとディスパッチャーは、借りるだけである。 | 002 |
| 外の世界に触れる処理は、コアに書かない。コアは、頼みたいことをエフェクトで返す。ファイルのエフェクトはインフラが、画面のエフェクト（OSのファイルのダイアログと、PNGの描画）はUIが実行する。PNGは、UIが`sss-zine-render`の台紙を描く関数を呼んで描く。 | 002 |
| UIは、すべてのイベントをディスパッチャーに渡す。コアを直接は書き換えない。 | 002 |
| UIが描画のためだけに持つ値（ViewModel）は、UIの中に置く。ドメインの判断は、コアに聞く。 | 002 |
| 選択の状態は、コアのステートマシンである。イベントの型は、送ってよい状態ごとに分ける。契約に違反するイベントは、panicする。 | 003 |
| 台紙の上のオブジェクトは、1つにつき1つの要素で描き、重ね順をレイヤーの番号で表す。背景画像は、オブジェクトの下の0番に描き、オブジェクトは1番から並べる。 | 004 |
| オブジェクトの順序は、コアの1つのリストだけが持つ。UIは、順序の写しを持たない。 | 005 |
| 画像のファイルは、インフラが読み、コアがデコードする。 | 006 |
| テキストオブジェクトの文字は、枠の幅で折り返し、枠の高さを超えてもすべて描く。 | 007 |
| 保存のファイルは、zipである。中身は、コアが作り、読み解く。 | 008 |
| オブジェクトの要素は、いつも自作の要素で包む。包む要素は、描くときだけ、不透明度と合成方法を指定したレイヤーを開く。100%で通常のときは、レイヤーを開かない。 | 017 |
| 画面の言語（英語か日本語）は、コアが持つ。コアは画面の文字を持たない。UIは、`crates/sss-zine-ui/i18n/`の`en.ftl`と`ja.ftl`から文字を引く。macOSのメニューバーも、同じファイルから作る。 | 021 |
| 台紙に書き込むイベントを足したら、取り消しの対象と、1回か続くかを決める。`state.md`の「取り消しとやり直し」の表にも足す。 | 023 |

## 1つの操作の流れ

どの操作も、同じ道を通る。
画像のファイルをドロップしたときを、例にする。

1. UIが、ドロップをイベントにして、ディスパッチャーに渡す。
2. ディスパッチャーが、イベントをコアに渡す。
3. コアが、「このファイルを読んでほしい」というエフェクトを返す。
4. ディスパッチャーが、エフェクトをインフラに渡す。インフラが、ファイルを読み、中身をイベントで返す。
5. ディスパッチャーが、そのイベントをコアに渡す。コアが、中身をデコードして、画像を台紙に追加する。
6. UIが、コアの状態を読んで、画面を描き直す。

背景画像のファイルを選ぶ操作も、同じ道を通る。コアが「背景画像のファイルを尋ねてほしい」という画面のエフェクトを返し、UIがOSのダイアログを出す。選ばれた場所は、「このファイルを読んでほしい」というファイルのエフェクトになり、インフラが読んだ中身を、コアがデコードする。コアは、デコードした画像を、置き方が選ばれるまで台紙に入れずに持つ。

画面のエフェクトがあるときは、道が1つ増える。
保存のときは、開いているファイルがなければ、コアが「保存先を尋ねてほしい」というエフェクトを返す。「別名で保存...」は、開いているファイルがあっても、保存先を尋ねてほしいというエフェクトを返す。保存先が決まったあとと、開いているファイルに上書きするときは、コアが「台紙のサムネイルを描いてほしい」というエフェクトを返す。UIが描いた絵をイベントで返すと、コアは、それを入れたファイルを書くファイルのエフェクトを返す。保存は、上書きでも、画面を通る。
ディスパッチャーが、それをUIに返す。
UIが、OSのダイアログを出し、選ばれた場所をイベントにして、ディスパッチャーに渡す。

台紙を置き換える操作（「開く」「新規作成」）と「終了」は、保存していない変更があるとき、確かめる流れを通る。コアが、元の操作を覚え、「確かめてほしい」状態になる。UIは、その状態を読んで、ダイアログを描く。
描き手が「保存」を押すと、コアは、保存のエフェクトを返す。保存が書けた結果がコアに戻ったときに、コアは、覚えた操作を画面のエフェクトにして返す。台紙サイズを尋ねる（`AskNewSheetSize`）、開くファイルを尋ねる（`AskOpenPath`）、アプリを終える（`Exit`）のどれかである。
コアはアプリを終えられないので、`Exit`はUIが実行する。UIは、`root`に渡された`AppExit`を呼ぶ。テストは、呼ばれた回数を数える`AppExit`を渡す。
macOSのメニューバーの項目は、エントリーポイントが`MenuBar`に渡す。`MenuBar`は、項目をチャンネルで`root`に届け、`root`が始めた非同期の処理が、項目をイベントにしてディスパッチャーに渡す。ウィンドウの「ファイル」のメニューと同じ関数（`press_menu_item`）を使う。ただし、ウィンドウの「新規...」は、古い台紙の画面からの押下を捨てる`NewSheet`を通る。メニューバーは、ダイアログが出ている間の項目を、自分で捨てる。`root`に`MenuBar`が渡されたときは、ウィンドウにメニューの行を出さない。Windowsでは渡さない。
ウィンドウの×ボタンは、コンポーネントの木の外のフック（`WindowConfig::with_on_close`）が受ける。エントリーポイントは、フックから`AppExit::on_close`を呼ぶ。`root`が、`AppExit`の中に、この問いへの答えを返す関数を預けておく。関数は、`Store`を読み、保存していない変更があれば、「終了」と同じ確かめる流れを始める。

窓の大きさは、`root`が、Freyaの`root_size`が変わり終えてから、`WindowFrame`に聞いて`WindowResized`を送る。最大化、最小化、全画面の窓は、大きさを答えない。窓の状態と大きさは、winitの窓にしか聞けないので、エントリーポイントが`WindowFrame`を作り、窓のルートのコンテキスト（`WindowConfig::with_root_context`）として渡す。状態と大きさは、同じときに聞く。`WindowFrame`がなければ、`root`は大きさを送らない。

窓のタイトルは、コアの`Model::window_title`が決める。`root`は、起動したときと、タイトルが変わったときに、`WindowTitle`に渡す。エントリーポイントが、Freyaの`set_window_title`を呼ぶ`WindowTitle`を作り、`WindowFrame`と同じく、窓のルートのコンテキストとして渡す。`WindowTitle`がなければ、`root`は何もしない。

選択されているテキストオブジェクトへのイベントも、ファイルのエフェクトを返すことがある。フォント、文字の色、太字、斜体、揃え、文字の間隔、行の高さ、影を選んだときに、設定のファイルを書くエフェクトである。ほかのエフェクトは返さない。返したときは、契約の違反として、ディスパッチャーが止まる。
ディスパッチャーは、それをインフラに渡す。このエフェクトに、答えのイベントはない。

起動のときは、エントリーポイントが、インフラ、ディスパッチャーの順に作る。ディスパッチャーの`start`が、`Store`を作り、起動を知らせるイベント（`Started`）を送る。コマンドラインがファイルを名指すときは、`start_with`が、続けて「開く」と同じイベント（`OpenPathChosen`）を送る。エントリーポイントは、`Store`とディスパッチャーをUIに渡す。
描画関数の一覧は、コアが持つ。`Started`に、コアは`drawing-functions`のフォルダーを読むエフェクトを返し、読んだ結果を一覧として持つ（ADR 012）。コアは、一覧にないプラグインを呼ばない。
インフラは、一覧を作るときにはプラグインをコンパイルしない。最初の`usage`か`draw`のときにコンパイルし、その結果を持つ。インフラの複製は、同じ結果を使う。
プラグインの呼び出しも、ほかのファイルのエフェクトと同じく、ディスパッチャーの中で同期に実行する。呼び出しの長さは、ホストのfuelの上限で限られる。

## 外部とのやり取り

| 相手 | 場所 | 形式 |
| --- | --- | --- |
| 設定のファイル | `~/.sss-zine/settings.json` | JSON。前回作った台紙のサイズと、最後にフォントのメニューで選んだフォントと、最後に選んだ台紙の背景色と、最後に選んだ文字の色と、最後に変えたフォントサイズと、最後に選んだ太字、斜体、揃え、文字の間隔、行の高さ、影と、縦横比固定と、色の履歴と、窓の大きさと、動かせるダイアログの場所と、画面の言語と、起動時に開始画面を開くかを持つ。項目は1つずつ読む。台紙のサイズの項目がない、または読めないときは、既定のサイズとして読む。フォントの項目がない、文字列でない、または空の文字列のときは、既定のフォントとして読む。背景色の項目（`background`、`#rrggbb`の文字列）がない、または読めないときは、白として読む。文字の色の項目（`text_color`、`#rrggbb`の文字列）がない、または読めないときは、黒として読む。フォントサイズの項目（`font_size`、1から10000までの整数）がない、または読めないときは、32として読む。太字と斜体の項目（`text_bold`、`text_italic`、真偽値）がない、または読めないときは、オフとして読み、揃えの項目（`text_align`、`left`、`center`、`right`、`justify`、`justify-all`の文字列）がない、または読めないときは、左として読む。文字の間隔の項目（`text_letter_spacing`、-50から200までの整数）がない、または読めないときは、0として読み、行の高さの項目（`text_line_height`、50から500までの整数か`null`）がない、または読めないときは、「自動」として読む。縦横比固定の項目（`keeps_ratio`、真偽値）がない、または読めないときは、`true`（比を保つ）として読む。影の項目（`text_shadow`は真偽値、`text_shadow_x`と`text_shadow_y`は-100から100まで、`text_shadow_blur`は0から100までの整数、`text_shadow_color`は`#rrggbb`の文字列）は、ない、読めない、または範囲の外のときは、その項目だけを既定の値（オフ、5、5、5、`#999999`）として読む。色の履歴の項目（`color_history`、`#rrggbb`の文字列のリスト、新しい順、16個まで）がない、またはリストでないときは、空の履歴として読む。リストの中の、色のコードでない要素は飛ばし、同じ色は新しい側の1つだけを読み、16個を超えた分は読まない。窓の大きさの項目（`window_width`と`window_height`、論理ピクセルの数）は、起動のあとに窓の大きさが変わるまで書かない。どちらかがない、数でない、または0以下のときは、覚えた大きさがないとして読む。動かせるダイアログの場所の項目（「文字の書式」は`format_dialog_left`と`format_dialog_top`、「描画オプション」は`drawing_options_dialog_left`と`drawing_options_dialog_top`、ウィンドウの左上からの論理ピクセルの数）は、描き手がそのダイアログを動かすまで書かない。どちらかがない、数でない、または負の数のときは、覚えた場所がないとして読む。言語の項目（`language`、`en`か`ja`の文字列）がない、または読めないときは、OSの言語から決め、すぐに書く。OSの言語が`ja`で始まれば日本語、ほかは英語である。起動時に開始画面を開くかの項目（`shows_start_screen`、真偽値）がない、または読めないときは、`true`（開く）として読む。 |
| 描画関数のプラグイン | `~/.sss-zine/drawing-functions/`の中の`.wasm`。サブフォルダーも読む | WebAssemblyのコンポーネント（ADR 011）。場所は、フォルダーからの`/`区切りの相対パスで持つ。描画オブジェクトと保存のファイルは、プラグインのファイル名だけを持ち、コアが、同じファイル名の最初のプラグインの場所を探す（#604）。なければ、名前空間を外すと同じファイル名になる最初のプラグインを使い、描画オブジェクトのファイル名をその名前に変える（#615）。インフラは、フォルダーの外を読まない。`..`、`.`、空の区切り、`\`を含む場所と、シンボリックリンクを通る場所は、読まない。一覧にも、シンボリックリンクと、名前に`\`を含むものは入れない。`drawing-functions`のフォルダーそのものと、設定のフォルダーがシンボリックリンクのときは、たどる。 |
| 画像のファイル | 描き手がドロップしたファイルの場所と、背景画像として選んだファイルの場所 | PNG、JPEG、BMP、GIF、WebP。背景画像のファイルは、台紙の設定のダイアログの「選択」で、OSのダイアログから選ぶ。オブジェクトパネルの「台紙」の行にドロップしても選べる。 |
| 保存のファイル | 描き手がOSのダイアログで選んだ場所 | 拡張子は`.zine`。形式は、[保存の形式](zine-format.md)にある。開くときに読むのは、512MBまでである。 |
| 書き出したPNGのファイル | 「PNGで書き出す」のあと、描き手がOSのダイアログで選んだ場所 | PNG。大きさは、台紙のピクセル数と同じである。 |
| 書き出したPDFのファイル | 「PDFで書き出す」のあと、描き手がOSのダイアログで選んだ場所 | 1ページのPDF（ADR 025）。 |
| アプリのアイコン | Windowsは`images/icon.ico`、macOSは`images/icon.icns`、Linuxは`images/icon.png` | Windowsでは、ビルドのときにexeファイルに埋め込む。macOSでは、`.app`の束の`Contents/Resources`に置き、`Info.plist`で指す（`scripts/bundle-macos.sh`）。FinderとDockは、macOSの角の丸い枠に入れて出す。`cargo run`のときは、Dockに汎用のアイコン（Unixの実行ファイルのアイコン）が出る。コードからDockのアイコンを設定すると、角の丸い枠に入らないため、設定しない（#206）。Linuxでは、`.deb`のパッケージが`/usr/share/pixmaps/sss-zine.png`に置き、`packaging/linux/sss-zine.desktop`が名前で指す。パッケージの作り方は、`BUILD.md`の「Packages」にある。 |
| 既定のブラウザー | リポジトリのURL（`https://github.com/sosuisen/sss-zine/`） | 「このアプリについて」のダイアログのリンクを押すと、Freyaの`Platform::open_url`で開く。Freyaは、`open`のクレートでOSに頼む。 |
| OSのフォント | Freyaが使うSkiaのフォントの仕組み（`FontMgr`） | フォントのファミリーの名前の一覧。起動のときに、エントリーポイントが1回だけ読む。 |

## Freyaの性質

次の性質は、コードからは読み取れない。
UIを直すときに、知っておく。

- ファイルのドロップは、ドロップした後に最初にマウスが動いたときに届く。カーソルの位置は、物理ピクセルである。ほかの位置は、論理ピクセルで届く。
- ドラッグの間のカーソルの位置は、アプリに届かない。
- 1フレームの間の入力は、まとめて配られる。そのため、選択が外れた直後のキーが、描き直す前の要素に届くことがある。
  - 書式のダイアログの欄は、押された時点の選択を読み、描いたときのテキストオブジェクトが今も選択されているときだけイベントを送る（`TextTarget`）。マウスの押下と離す操作を、描き直す前にまとめて送っても、Freyaは押下として扱わない。また、ダイアログの外の押下は、欄のフォーカスを外す。そのため、遅れて届く入力は、押下だけを先に届け、離す操作と、欄への補助技術の押下（AccessKitのClick）を、1回にまとめて送って確かめる。保存を確かめるダイアログなどが出ている間は、欄が押せない形になるので、この確かめ方は使えない。
  - 書式のダイアログの文字の間隔、行の高さ、影のずれ、ぼかし、色のコードの欄は、入力欄（`Input`）である。同じ`TextTarget`を使うので、打鍵を、選択が変わった後に届けても、新しく選んだテキストオブジェクトの値は変わらない。確かめるには、入力欄にフォーカスがある間に、別のテキストオブジェクトを選ぶ押下の離す操作と、打鍵を、1回にまとめて送る。入力欄は、`AccessibilityId`を持つ。ダイアログの子の数と順序を変えると、AccessKitが同じ子を2回出して止まる（#147）。入力欄は、ダイアログの中の同じ位置に、いつも出す。
  - 台紙の設定のダイアログでは、欄を空にする打鍵の後に、Enterや「閉じる」の押下が、描き直す前に届くことがある。ハンドラーは、押された時点の欄の値を読み、台紙のサイズにならない値は捨てる。
- キーと日本語入力のイベントは、フォーカスのある要素だけに届く。日本語入力は、その要素が文字の入力欄の役割（`TextInput`や`MultilineTextInput`など）を持つときだけ、Freyaが有効にする。
  - 1行の入力欄（`TextInput`）では、`crates/sss-zine/src/main.rs`のプラグインが、Freyaの直後にIMEを切る（`lib.rs`の`is_ime_refused`）。アプリの1行の入力欄が、数値と色のコードの欄だけだからである。日本語を打つ1行の入力欄を足すときは、この決まりを見直す。そのときは、`TextField`が選んだ範囲を消す変換の始まりのイベントが、欄の外に届かないことにも気を付ける。`sss-zine-ui`は、欄が変換中であることを、このイベントで知る。
- テキストオブジェクトを選んでいる間、`SheetView`は、書式の欄にフォーカスがなければ、テキストオブジェクトにフォーカスを戻す（`use_selected_text_focus`）。新しい入力欄は、その`AccessibilityId`を、この確かめに足す。足さないと、欄を押しても、打った文字はテキストオブジェクトに入る。色を選ぶパネルの欄は、`SheetView`が文脈で渡す`ColorFocuses`の`AccessibilityId`を使う。
- 1つのマウスの動きは、先に全体のハンドラー（`on_global_pointer_move`）に、次にカーソルの下の要素に届く。オブジェクトパネルのドラッグは、この順に頼っている。
- 押す操作（`on_press`）と、ボタンを押し下げた操作（`on_pointer_down`）は、カーソルの下の要素から親の要素へ順に届く。止めるには、ハンドラーの中で`stop_propagation`を呼ぶ。オブジェクトパネルの項目の削除ボタンは、両方を止める。止めないと、項目が選ばれ、項目のドラッグも始まる。
- `stop_propagation`は、親の要素へ届くのを止めるだけである。全体のハンドラー（`on_global_pointer_down`、`on_global_pointer_up`）には、そのまま届く。全体のハンドラーへの配達まで止めるのは、`prevent_default`である。そのため、削除ボタンを押しても、フォントのメニューは閉じ、フォントサイズの入力欄からはフォーカスが外れる。
- ウィンドウの×ボタンのフック（`with_on_close`）は、コンポーネントの木の外で、同じスレッドで呼ばれる。`State`は、木の外からも読み書きできる。`State`を書くと、その`State`を読んだコンポーネントが、描き直される。そのため、`root`が`State`を使う関数を、フックに預ける。
- winitの既定のmacOSのメニューの「Quit」（Cmd+Q）は、`terminate:`でアプリを終え、×ボタンのフックを通らない。そのため、既定のメニューを消し（`with_default_menu(false)`）、自前のメニューバーの「終了」を使う。Dockの「終了」、ログアウトなどは、終了のApple event（`aevt`/`quit`）で届く。AppKitの既定のハンドラーは、確かめずに終える。winit 0.30のアプリのデリゲートは`applicationShouldTerminate:`を持たず、替えられない。そのため、起動のあと（最初のウィンドウを作るとき）に、`NSAppleEventManager`で自前のハンドラーを置き、メニューバーの「終了」を押す（#190）。起動の前に置くと、AppKitに上書きされる。
- Freya 0.5.4の要素に指定できるカーソルは、OSに決まった形（`CursorIcon`）だけである。Freyaは、カーソルの下の要素の形が変わったときにだけ、窓のカーソルを替える（`freya-winit`の`window.rs`の`update_cursor_icon`）。イベントハンドラーの後に形を決めるので、ハンドラーから`post_callback`で頼んだ窓の処理は、そのあとに動く。そのため、回転のハンドルの絵のカーソル（#408）は、ポインターがハンドルに入ったときに、`RotateCursor`を通して窓に置く。ハンドルの`CursorIcon`は、ほかのどこでも使わない`AllScroll`にする。ハンドルを離れると形が変わるので、Freyaが元のカーソルに戻す。ほかで使う形（パンのGrabなど）にすると、形が変わらず、絵のカーソルが残る。窓とイベントループは、エントリーポイントにしかないので、エントリーポイントが`RotateCursor`を作り、窓のルートのコンテキストとして渡す。
- スポイトの絵のカーソル（#571）も、同じ仕組みで、`EyedropperCursor`を通して窓に置く。要素の`CursorIcon`は、ほかのどこでも使わない`Crosshair`にする。`EyedropperCursor`がないホストでは、十字がそのまま出る。アプリとプレビューの両方が使うので、`color-picker`に置く。絵のカーソルを窓に置く`WindowCursor`は、回転のカーソルも使う。
- Freyaは、ポインターが一度入った要素を、上に重なったパネルやダイアログの上でも、ポインターの下にあるものとして扱う。そのため、色を選ぶパネル、ダイアログとその暗い背景、メニュー、一覧、スライダーの箱には、`Default`のカーソルを指定する。指定しないと、下の層の十字や指先が残る。台紙の設定から色を取る間だけは、暗い背景に指定せず、下の層に任せる。
- 画面をふさぐダイアログが出ると、開いているメニューは閉じる（`focus_trap.rs`の`use_modal_coming_up`）。サブメニューの層は、フォルダーが深いほど上がり、ダイアログの層を超えるためである。
- ポインターを重ねたときの見た目と、指先のカーソルは、`color-picker`の`hover.rs`が決める。自前のボタンは`Hoverable::button`で、ほかの押せる要素は`Hoverable::new`で包む。Freyaの`Button`は、`pointed_button`で作る。メニューの行の見出しだけは、指先にしないので、`Button::new`のままである。Freyaの`Button`は、押せないとき、OSの禁止の形のカーソルを頼む。
- 回転のドラッグの間は、パンの手と同じ層に、透明な`AllScroll`の要素を窓いっぱいに置く。Freyaは、ポインターの下で一番上の層の要素のカーソルを使うので、ドラッグ中にリサイズのハンドルやテキストの枠の上を通っても、形が変わらず、絵のカーソルが残る。スペースキーを押している間は、パンの手の要素が上にあり、形は`Grab`のままなので、ハンドルに入っても絵のカーソルを置かない。
- Freya 0.5.4のTabとShift+Tabは、窓のいちばん外の要素の全体のハンドラー（`freya-components`の`integration.rs`）が受け、フォーカスできる要素を木の順に回る。重なりや層は見ない。アプリはこのハンドラーを外せず、全体のハンドラーどうしの順も決まっていない。止められるのは、フォーカスのある要素の`on_key_down`だけである。そこで`prevent_default`を呼ぶと、そのキーの全体のハンドラーはすべて取り消される。
- モーダルのダイアログは、`overlay`、`top_overlay`、`backdrop`の中で、`FocusTrap`に包まれる（#520）。`FocusTrap`は、ダイアログの前と後ろに、見えない番の要素を置く。後ろの番にフォーカスが来たら前の番へ戻して1つ進め、前の番にShift+Tabで来たら後ろの番へ移して1つ戻す。前の番でのShift+Tabは、番の`on_key_down`で止める。Freyaは1回の更新でフォーカスの頼みを1つしか受けないので、番への移動と、その先への移動は、2回の更新に分ける。実際の窓（freya-winit）は、要素への頼みを受けた時点で`focused_accessibility_id`を変え、木のフォーカスは次の描画で移す。そのため、`FocusTrap`は`focused_accessibility_node`の変わり目を待ってから、次の頼みを出す。番どうしの見分けが付くよう、番の`author_id`には自分のidを入れる。テストでは、`focus_like_a_window`が、窓のこの振る舞いをまねる。重なったダイアログは、出た順に`ModalStack`に積み、いちばん上だけが動く。OSのファイルのダイアログ（`asking_path`）の間は、中身のない`FocusTrap`を置く。
- `spawn_in_window`で始めた処理の中では、`root`が置いたコンテキストを読めない（`consume_context`が失敗する）。OSのダイアログの答えの後に、台紙サイズのダイアログを出す`State`と、`AppExit`は、`Shell`にまとめる。`root`が`use_provide_context`で置き、イベントハンドラーの中の`send`が先に読む。非同期の処理には、読んだ`Shell`を渡す（`dispatch_event`）。
- 子の並びは、キーを付けない要素を、種類（`rect`か`label`か）を問わず、前から位置で照らし合わせる。
- `Input`は、`a11y_id`を最初の1回しか読まない。そのため、`Input`を含む要素の前に子を足すと、位置がずれて、2つの`Input`が同じ`a11y_id`を持つ。実際のアプリでは、AccessKitが「duplicate child」でpanicする。
- `freya-testing`は、AccessKitのこの確かめを通さない。テストで確かめるときは、`sync_and_update`が返す`TreeUpdate`に、同じ子が2回出ないかを見る（`tests/it/accessibility.rs`）。
- 前に子が足されたり消えたりする所の`Input`には、`key`を付ける（`side_field`）。
- ホイールのイベント（`WheelEventData`）は、修飾キーを持たない（Freya 0.5.4）。`sss-zine-ui`は、Ctrl+ホイールとShift+ホイールのために、キーを押したことと離したことから、ショートカットのキーとShiftが押されているかを覚える。画像と描画オブジェクトの四隅のハンドルと辺の中央のハンドルのドラッグも、覚えたShiftを使う。マウスのイベントも、修飾キーを持たないためである。ウィンドウがフォーカスを失うと、Freyaは押されているキーを離したことにする。フォーカスを得たときは、すでに押されているキーの押下を届けない。そのため、ほかのアプリでShiftを押したままウィンドウに戻ると、Shiftを押し直すまで、押されていないものとして扱う。
- `freya-edit`のカーソルの位置と、`sss-zine-render`の`Geometry`の字の番号は、UTF-16の単位で数える。
- `freya-edit`の`use_editable`は、最初の文字を一度しか読まない。選択されているテキストオブジェクトが変わったときと、`sss-zine-core`の文字が、エディターの確定した文字と違うときは、`sss-zine-ui`が、エディターの文字を入れ直す（`crates/sss-zine-ui/src/text_editor.rs`）。
- `freya-edit`の取り消しの履歴は、アプリでは使わない。テキストオブジェクトでも、入力欄でも、同じである。使うのは、描画関数のプレビューの入力欄だけである。10ms以内に続いた変更を、1つにまとめる。
- 入力欄の部品（`TextField`、`NumberField`、`ColorPanel`）は、`own_undo`で、取り消しとやり直しのキーを自分で使うかどうかを選ぶ。初めは使う。アプリの入力欄は、すべて`crates/sss-zine-ui/src/fields.rs`で作り、使わないほうを選ぶ。ほかの場所で部品を直接作ると、`crates/sss-zine-ui/clippy.toml`の決まりで、Clippyが警告し、CIが失敗する。
- Freyaの`Input`は、日本語入力の変換が始まっても、選んだ範囲を消さない（Freya 0.5.4）。`TextField`が、変換の始まりに、空の文字のキーを`Input`に渡して消す。
  - 選んだ範囲があるかは、`Input`が描く段落の`highlights`で見る。`Input`が、エディターの状態を外に見せないためである。
  - Freyaのイベントは、作ることも複製することもできない。キーと変換の2つのイベントが要るので、`TextField`は`Input`を枠で包み、枠にも届く同じイベントを使う。
  - `highlights`は、最後に描いたときの値である。画面が止まっている間に、範囲を選ぶキーと変換の始まりが続けて届くと、選んだ範囲は消えない。
- `freya-edit`は、ダブルクリックを、自分で数える（`EventsCombos`）。500ms以内に、5px以内で押すと、2回目になる。数えるのはアプリごとなので、テストのウィンドウどうしでは混ざらない。
- 選択されているテキストオブジェクトは、横書きも縦書きも、`sss-zine-ui`の要素（`crates/sss-zine-ui/src/edited_text.rs`）が、`sss-zine-render`のレイアウトで描く。キャレット、選択の四角、変換中の字の線も、この要素が`Geometry`から描く。文字の中身、キー、IMEは、`freya-edit`の`use_editable`に任せる。Freyaの`paragraph`と`ParagraphHolder`は、テキストオブジェクトには使わない。
- クリックとドラッグの位置は、`sss-zine-ui`が`Geometry`で字の番号に直し、`freya-edit`の選択を直接書き換える（`crates/sss-zine-ui/src/caret_moves.rs`）。行（縦書きでは列）を移るキーと、HomeとEndも、ここで動かす。ダブルクリックとトリプルクリックは、`freya-edit`の`EventsCombos`で数える。
- マウスのイベントには、修飾キーが含まれない（Freya 0.5.4）。そこで`sss-zine-ui`は、Shiftを押したことと離したことを覚え、押されている間のクリックを、範囲の選択にする。キーを離したことは、フォーカスがどこにあっても受け取る（`on_global_key_up`）。入力欄でShiftを離しても、範囲の選択が続かないためである。
- クリックの位置は、テキストオブジェクトの枠の左上からの、論理ピクセルである。`sss-zine-ui`は、台紙の上の点から、テキストオブジェクトの左上を引き、台紙の倍率を掛ける（`crates/sss-zine-ui/src/sheet_view.rs`）。
- キーとクリックが同じ回に届くと、前回のレイアウトは、キーで変わる前の文字のままである。そこで`sss-zine-ui`は、レイアウトしたときのテキストオブジェクトと文字を覚えておき、今の文字と違うときは、クリックとドラッグを捨てる（`crates/sss-zine-ui/src/text_editor.rs`）。
- フォーカスとIMEは、キャレットの位置に置いた幅1pxの要素が受ける。Freyaは、フォーカスのある要素の場所に、IMEの候補の窓を出すためである。
- Freya 0.5.4は、その場所に画面の倍率を2回掛けてIMEに伝える。`crates/sss-zine/src/main.rs`のFreyaのプラグイン（`ImeOfFocus`、`freya-winit`）が、Freyaの直後に、正しい場所を物理ピクセルで伝え直す。フォーカスのある、すべての要素で行う。
- 選択されている横書きのテキストオブジェクトの高さを、`on_sized`で受け取る。枠の高さと比べて高いほうを、つかめる所の位置と、クリックを受ける範囲に使う。非表示のときは、受け取った高さを使わず、つかめる所を枠に合わせる。枠の中で文字のない所の、文字の入力の形のカーソルとフォーカスは、選択の枠の要素が受け持つ。
- つかめる所は、台紙の要素の外に置く。台紙は、はみ出した部分を切る（`Overflow::Clip`）ので、中に置くと、台紙の外では押せないためである。台紙と同じ大きさの要素で台紙を包み、その中に、台紙と同じ座標で置く。
- `freya-edit`は、Ctrlを押しながらの文字のうち、A、C、X、V、Z、Y以外を、文字として入れる。そのため、`sss-zine-ui`は、ほかの文字を、エディターに渡す前に捨てる。
- 同じレイヤーの番号の要素どうしを描く順は、決まっていない（ADR 004）。そのため、背景画像は0番、オブジェクトは1番から、台紙の選択の枠とハンドルはその上に並べる。
- `spawn`で始めた処理は、その部品が画面から消えると、止まる。OSのダイアログの答えを待つ処理は、台紙の設定のダイアログのように、答えを待つ間に消える部品から始めることがある。そのため、`spawn_in_window`で始める。止まると、コアは「尋ねている間」のまま戻らない。
- OSのダイアログは、止まらない版（`rfd::AsyncFileDialog`）で出す。Freyaのイベントの処理の中で、止まるダイアログを出さないためである。

## どこから読むか

| 知りたいこと | 読む所 |
| --- | --- |
| アプリができること | [機能](features.md) |
| 描画関数のプレビューができること | [プレビューの機能](features-preview.md) |
| どの状態で、どのイベントを送ってよいか | [状態とイベント](state.md) |
| 状態と、イベントの型 | 状態は`crates/sss-zine-core/src/model.rs`と`crates/sss-zine-document/src/sheet.rs`、イベントは`crates/sss-zine-core/src/event.rs` |
| イベントごとの動き | `crates/sss-zine-core/tests/it/`のテスト |
| 画面の組み立て | `crates/sss-zine-ui/src/lib.rs`の`root` |
| 画面の色 | `crates/sss-zine-ui/src/theme.rs`。ダイアログ、メニュー、一覧、入力欄の色は、ここだけで決める。Freyaの`dark_theme()`から作った1つの暗いテーマで、`root`が置く。部品は、色をテーマから読む。ツールバー、オブジェクトパネル、台紙のまわりの背景の色は、それぞれの部品が持つ。色を選ぶパネル（`color-picker`）も、使う側のテーマから読む。台紙、オブジェクト、書き出すPNGの色は、作品のものなので、テーマの外にある。 |
| ボタンのアイコン | `crates/sss-zine-ui/src/icon_button.rs`。`IconButton`が、`Button`の中にアイコン（`SvgViewer`）を描き、名前を`TooltipContainer`に出す。名前は、アイコンの`a11y_alt`と、アイコンのノードの値に入れる。Freyaは、ボタンの下の子の値を、ボタンの名前にするためである。SVGは`crates/sss-zine-ui/assets/icons/`にあり、`include_bytes!`で埋め込む。 |
| OSのダイアログ | `crates/sss-zine-ui/src/os_dialog.rs`。本物のダイアログを出すのは、ここだけである。テストは、`FileDialogs`を差し替える。 |
| OSのファイル管理のアプリ | `crates/sss-zine-infra/src/file_manager.rs`。本物のアプリを起こすのは、ここだけである。テストは、`Infra::with_folder_opener`（`testing`のfeature）で、フォルダーを開く関数を差し替える。 |
| 既定のブラウザー | `crates/sss-zine-ui/src/browser.rs`の`Browser`。本物のブラウザーを開かせるのは、ここだけである。テストは、開くように頼まれたURLを記録する`Browser`を、窓のルートのコンテキストとして渡す。渡されていなければ、画面は`Browser::platform`を使うので、エントリーポイントは何も渡さない。 |
| 時刻 | `crates/sss-zine-ui/src/clock.rs`の`Clock`。エントリーポイントは、OSの時計を渡す。テストは、手で進める時計を渡す。 |
| OSのフォントの一覧 | `crates/sss-zine/src/main.rs`。本物の一覧を読むのは、ここだけである。テストは、決まった名前の`FontFamilies`を渡す。 |
| テストの方法と、道具 | [検証の方法](verification.md) |
| ビルド、テスト、カバレッジの回し方 | [BUILD.md](../BUILD.md) |

## 関連する文書

- [組版の決まり](typesetting.md)
- [ADR 001: Freya for GUI](adr/adr-001-freya-for-gui.md)
- [ADR 002: Crates and Workspaces](adr/adr-002-crates-and-workspaces.md)
- [ADR 003: Selection State Machine](adr/adr-003-selection-state-machine.md)
- [ADR 004: One Layer per Object](adr/adr-004-one-layer-per-object.md)
- [ADR 005: Single Ordered Object List](adr/adr-005-single-ordered-object-list.md)
- [ADR 006: Core Decodes Images](adr/adr-006-core-decodes-images.md)
- [ADR 007: Text Drawn Regardless of Height](adr/adr-007-text-drawn-regardless-of-height.md)
- [ADR 008: Save Format](adr/adr-008-save-format.md)
- [ADR 009: Text Editing State in the UI](adr/adr-009-text-editing-state-in-the-ui.md)
- [ADR 010: PNG Drawn with freya-testing](adr/adr-010-png-drawn-with-freya-testing.md)
- [ADR 011: Drawing Function API](adr/adr-011-drawing-function-api.md)
- [ADR 012: Drawing Objects](adr/adr-012-drawing-objects.md)
- [ADR 013: Drawing Function Template](adr/adr-013-drawing-function-template.md)
- [ADR 014: SVG Drawing Amount Limit](adr/adr-014-svg-drawing-amount.md)
- [ADR 015: Drawing the SVG of a Drawing Object on Screen](adr/adr-015-drawing-on-screen.md)
- [ADR 016: Drawing Amount of an Embedded Image](adr/adr-016-image-drawing-amount.md)
- [ADR 017: Opacity and Blend Mode of an Object](adr/adr-017-opacity-and-blend-mode.md)
- [ADR 018: Frame Size for Drawing Functions](adr/adr-018-frame-size-for-drawing-functions.md)
- [ADR 019: Rotation of an Object and Frames in Hundredths of a Pixel](adr/adr-019-rotation-and-frames-in-hundredths-of-a-pixel.md)
- [ADR 020: Color Without Opacity](adr/adr-020-color-without-opacity.md)
- [ADR 021: English and Japanese User Interface](adr/adr-021-english-and-japanese.md)
- [ADR 022: Own Text Layout and Direct Skia Drawing](adr/adr-022-own-text-layout-and-direct-skia-drawing.md)
- [ADR 023: Undo by Sheet Snapshots](adr/adr-023-undo-by-sheet-snapshots.md)
- [ADR 024: Namespace and Releases of a Drawing Function Plugin](adr/adr-024-plugin-namespace.md)
- [ADR 025: One-Page PDF Export with the PDF Backend of Skia](adr/adr-025-pdf-export-with-skia.md)
- [状態とイベント](state.md)
- [ストーリーマップ](storymap.md)
