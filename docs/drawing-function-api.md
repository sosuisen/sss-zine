# 描画関数のAPI

この文書は、描画関数のプラグインと、それを使うアプリの間の約束を書く。
名前は、`sosuisha:drawing-function`である。

この約束は、特定のアプリに依らない。
プラグインを読み込んで実行するアプリを、ホストと呼ぶ。
同じプラグインは、この約束を守るどのホストでも、同じ引数と同じ枠の大きさから同じSVGを返す。
そのため、ホストごとの画面や保存の決まりは、ここには書かない。
APIの原則と、その理由は、[ADR 011](adr/adr-011-drawing-function-api.md)にある。

APIを変えたら、同じ変更の中で、この文書も直す。

## 言葉

- プラグインは、1つのwasmのファイルである。1つのプラグインが、1つの描画関数を持つ。
- 描画関数は、引数を受け取って、図形をSVGの文字列で返す関数である。
- 作者は、プラグインを作る人である。
- ホストは、プラグインを読み込んで実行するアプリである。
- 入力欄は、ホストが、引数の値を人に入れてもらうために出す部品である。
- フィールドは、`usage`が返す、引数1つの説明である。
- コンポーネントは、Component Modelの形のwasmである。インスタンスは、コンポーネントから作る、メモリーと変数を持つ実行の単位である。
- カスタムセクションは、wasmのファイルの中の、名前つきのデータの領域である。
- ケースは、WITのvariantが取りうる選択肢の1つである。
- 描き方は、引数からSVGを作る手順である。

## APIバージョン

今のAPIバージョンは、1である。
WIT、メタデータの項目、値の決まり、SVGの決まり、上限の値のどれかを変えたら、APIバージョンを上げる。
上限の値は、緩めるときも、厳しくするときも、上げる。
wasmtimeの版を上げてfuelの数え方が変わるときも、上限の値を変えたときと同じに扱う。
APIバージョンは、WITのパッケージの版（`@1.0.0`）とは別の、整数である。

## WIT

```wit
package sosuisha:drawing-function@1.0.0;

world drawing-function {
    record localized    { language: string, text: string }
    record integer-spec { min: s32, max: s32, default: s32 }
    record float-spec   { min: f64, max: f64, default: f64 }
    record choice-item  { value: string, label: list<localized> }
    record choice-spec  { items: list<choice-item>, default: string }
    record color-spec   { default: string }
    record seed-spec    { default: option<u32> }

    variant field-type {
        integer(integer-spec),
        float(float-spec),
        choice(choice-spec),
        color(color-spec),
        seed(seed-spec),
    }

    record field {
        name: string,
        label: list<localized>,
        %type: field-type,
    }

    variant value {
        integer(s32),
        float(f64),
        choice(string),
        color(string),
        seed(u32),
    }

    record argument { name: string, value: value }
    record validation-error { name: string, message: list<localized> }
    record frame-size { width: f64, height: f64 }

    record usage-info {
        plugin-version: u32,
        fields: list<field>,
    }

    variant usage-error {
        incompatible-plugin-version,
    }

    variant draw-error {
        incompatible-plugin-version,
        invalid(list<validation-error>),
    }

    export usage: func(plugin-version: option<u32>) -> result<usage-info, usage-error>;
    export draw: func(plugin-version: u32, args: list<argument>, frame: option<frame-size>) -> result<string, draw-error>;
}
```

- worldは、何もimportしない。WASI（OSの機能の標準のインターフェース）をimportするwasmは、このworldに合わない。
- 型は、worldの中に書く。importを0件にするためである。この形でimportが0件になるかは、最初の実装で確かめる。ならないときは、ホストの確かめを、「関数を1つもimportしない」に替える。
- ホストは、コンポーネントのimportが0件であることと、`usage`と`draw`が上のWITと同じ名前と型でexportされていることを確かめる。合わないプラグインは、実行しない。
- ホストは、`usage`と`draw`を呼ぶたびに、インスタンスを作り直す。プラグインは、呼び出しをまたいで状態を持てない。
- 列挙の型の名前は、`choice`である。`enum`は、WITの予約語のためである。
- 自由な文字列を受け取る型は、ない。

## メタデータ

プラグインは、`sosuisha:drawing-function`という名前のカスタムセクションを持つ。
このカスタムセクションは、コンポーネントの中のコアモジュールにある。コンポーネントの最上位には、ない。
Rustの`#[link_section]`で書いたデータは、ここに入る。ホストは、中のコアモジュールを探す。
中身は、UTF-8のJSONである。
ホストは、プラグインを実行せずに、これを読める。

```json
{ "api_version": 1,
  "namespace": "sosuisen",
  "name": [{ "language": "en", "text": "Star" }, { "language": "ja", "text": "星" }],
  "description": [{ "language": "en", "text": "Draws a star." }, { "language": "ja", "text": "星を描きます。" }] }
```

| 項目 | 値 | 意味 |
| --- | --- | --- |
| `api_version` | 整数 | APIバージョン。 |
| `namespace` | 文字列 | 名前空間。作者が、自分のプラグインをほかの作者のプラグインと分けるために書く文字である（[ADR 024](adr/adr-024-plugin-namespace.md)）。 |
| `name` | 言語ごとの文字のリスト。空でない | 人に見せる、描画関数の名前。 |
| `description` | 言語ごとの文字のリスト。空でもよい | 描画関数の解説。空なら、アプリは解説を出さない。 |

言語ごとの文字は、`language`（言語のタグ）と`text`（文字）を持つオブジェクトである。`label`と`message`の`localized`と同じ形である。
アプリは、`label`と同じ規則で、出す文字を選ぶ。今の言語の文字、英語の文字、リストの最初の文字の順である。
`name`と`description`の`text`は、どの言語でも空でない。

`namespace`は、次の決まりに合う文字である。

- 使える文字は、ASCIIの小文字（`a`から`z`）、数字（`0`から`9`）、`-`である。
- 長さは、1文字から39文字である。
- `-`で始まらない。`-`で終わらない。

GitHubで配るプラグインの作者は、プラグインのリポジトリの持ち主の名前を、小文字で書く。
プラグインのファイルの名前は、`<名前空間>.<パッケージの名前>.wasm`である。`cargo wasm`が、この名前で`dist`に書く。
ホストは、ファイルの名前の名前空間と、メタデータの`namespace`を比べない。

ホストは、次のどれかに当たるプラグインを、実行しない。

- この名前のカスタムセクションがない。または、2つ以上ある。
- 中身を、JSONのオブジェクトとして読めない。
- 項目が、上の表に合わない。
- `namespace`が、上の決まりに合わない。
- `name`のリストが空である。または、`name`か`description`のどれかの言語の`text`が空である。
- `name`か`description`が、上限の表の言語の数か長さを超える。
- `api_version`が、ホストの知らない値である。

ホストは、上の表にない項目を、無視する。

## プラグインバージョン

- プラグインバージョンは、1以上の整数である。作者が決める。APIバージョンとは、別のものである。
- 作者は、`usage`が返す`fields`か、同じ引数から`draw`が返すSVGを変えたら、プラグインバージョンを上げる。`fields`は、数、順、`name`、`label`、型、制約、初期値のどれを変えたときも含む。`draw`が`invalid`を返す条件を変えたときも、上げる。
- プラグインのファイルは、今のプラグインバージョンを1つ持つ。それより古いプラグインバージョンの描き方も、持ち続けられる。
- `usage`の`plugin-version`が`none`のときは、今のプラグインバージョンを使う。このとき、`incompatible-plugin-version`を返してはならない。返したプラグインを、ホストは使わない。
- `draw`の`plugin-version`は、省略できない。ホストは、`usage`で知ったプラグインバージョンか、前に覚えたプラグインバージョンを渡す。
- 互換性のないプラグインバージョンを受け取ったら、`incompatible-plugin-version`を返す。0と、今のプラグインバージョンより大きい値は、互換性がない。作者が描き方を残さなかった古いプラグインバージョンも、互換性がない。
- `usage-info`の`plugin-version`は、使ったプラグインバージョンである。`some`で呼ばれたときは、その値と同じである。
- プラグインのファイルを替えても、同じプラグインバージョンと同じ引数からは、同じフィールドの並びと、同じSVGを返す。
- 絵を後から同じ描き方で作り直したいホストは、絵と一緒に、プラグインバージョンと引数を覚える。その後は、覚えたプラグインバージョンを、`usage`には`some`で、`draw`にはそのまま渡す。
- 覚えた引数が、同じプラグインバージョンの`usage`の`fields`と合わなくなっていたときの扱いは、ホストが決める。ただし、`draw`には、下の「draw」の節の決まりに合う引数だけを渡す。

## フィールドの型と値の型の対応

`field-type`と`value`は、WITの上では、別の2つの型である。
2つを結びつける決まりは、型では表せない。
次の表が、その決まりである。

| `field-type`のケース | `draw`に渡す`value`のケース | wasm側の型 | 値の決まり | 入力欄 |
| --- | --- | --- | --- | --- |
| `integer` | `integer` | `s32` | `min`以上、`max`以下。 | 整数の欄 |
| `float` | `float` | `f64` | `min`以上、`max`以下。有限の値。 | 小数の欄 |
| `choice` | `choice` | `string` | `items`のどれかの`value`と、同じ文字列。大文字と小文字を区別する。 | `items`から1つを選ぶ部品。`label`を出す |
| `color` | `color` | `string` | 16進数の6桁。赤、緑、青の順に2桁ずつ。`#`は付けない。大文字と小文字を区別しない。不透明度は持たない（[ADR 020](adr/adr-020-color-without-opacity.md)）。 | 色を選ぶ部品 |
| `seed` | `seed` | `u32` | `u32`のすべての値。 | 整数の欄と、ランダムな値を入れる部品 |

- ホストは、`field-type`のケースと同じ名前のケースの`value`を渡す。
- ホストは、値の決まりに合う値だけを渡す。
- プラグインは、違うケースの`value`や、値の決まりに合わない値を受け取ったら、`invalid`を返す。
- プラグインは、colorの文字列を、大文字でも小文字でも読む。
- 入力欄の列は、ホストが出す部品の目安である。見た目は、ホストが決める。

## usage

- `fields`の順が、入力欄の順である。
- `name`は、引数を見分けるキーである。1つの描画関数の中で、重ならない。
- `label`は、入力欄に添えて、人に見せる文字である。
- `label`と`message`は、言語のタグと文字の組（`localized`）のリストである。プラグインは、すべての言語の文字を一度に返す（ADR 021）。
  - `language`は、`en`や`ja-JP`のような言語のタグである。
  - ホストは、リストから、人が選んでいる言語の文字を出す。その言語の文字がなければ英語の文字を、英語もなければリストの最初の文字を出す。
  - タグは、`-`より前の部分で比べる。`en-US`は`en`と、`ja-JP`は`ja`と同じに扱う。同じ言語の組が2つ以上あるときは、リストの前のほうを使う。
  - ホストは、言語を変えても、`usage`も`draw`も呼び直さない。
- `default`は、その型の値の決まりに合う。
- `seed-spec`の`default`が`none`のときは、ホストが、初期値の代わりにランダムな値を入れる。
- 引数のない描画関数は、空の`fields`を返す。

ホストは、`usage`を呼ぶたびに、返った中身について、次を確かめる。
1つでも合わないプラグインは、使わない。

- `plugin-version`が、1以上である。`some`で呼んだときは、渡した値と同じである。
- `name`が空でなく、重なっていない。
- `label`のリストが空でなく、どの言語の文字も空でない。
- `integer`と`float`の`min`が、`max`以下である。
- `float`の`min`、`max`、`default`が、有限の値である。
- `choice`の`items`が、空でない。
- `choice`の`items`の`value`が、空でなく、重なっていない。
- `choice`の`items`の`label`のリストが空でなく、どの言語の文字も空でない。
- `default`が、上の表の値の決まりに合う。
- 数と長さが、「上限」の節の値を超えない。

## draw

- ホストは、同じプラグインバージョンの`usage`が返したすべてのフィールドを、ちょうど1回ずつ、`usage`と同じ順で渡す。
- 値を見分けるキーは、`name`である。
- 成功したときは、SVGの文字列を返す。
- 引数が合わないときは、`invalid`で、1件以上の`validation-error`の並びを返す。ホストは、空の並びも、失敗として扱う。`name`は、`field`の`name`である。フィールドに結びつかないエラーは、`name`を空の文字列にする。`message`は、人に見せる文で、言語ごとの文字のリストである。リストが空のときは、ホストは文を出さない。
- ホストは値の決まりに合う値だけを渡すので、ホストとの間で`invalid`を返すのは、`usage`の制約で表せない条件に合わないときである。たとえば、2つの引数の組み合わせに条件があるときである。
- 同じプラグインバージョン、同じ引数、同じ`frame`（`frame`がないことを含む）からは、いつも同じSVGを返す。乱数は、seedの引数から作る。
- `frame`は、枠の大きさである（[ADR 018](adr/adr-018-frame-size-for-drawing-functions.md)）。枠は、ホストが返ったSVGを描く長方形で、`width`と`height`は、その幅と高さである。どちらも、「上限」の節の範囲の数で、小数を持てる（ADR 019）。
  - `frame`があるとき、プラグインは、その枠に合わせて描いてよい。`frame`がないとき、プラグインは、自分の決めた大きさと形（初期の形）で描く。
  - 返すSVGの大きさは、枠の大きさと違ってよい。枠と同じ比のSVGを返せば、枠いっぱいに伸び縮みさせて描いても、丸は丸のまま描かれる。枠と同じ大きさのSVGを返せば、SVGの中の長さ1が、枠の長さ1になる。
  - プラグインは、範囲の中のどの枠の大きさでも、枠の大きさを理由に失敗してはならない。描く量が枠の大きさで増えるプラグインは、描く量の上限を超えないように、自分で量を抑える。
  - 枠の大きさを使わないプラグインは、`frame`を読まずに、いつも同じSVGを返してよい。

## SVGの決まり

SVGの読み方と描き方は、描画ライブラリのSkiaに従う。
このAPIは、使える要素と属性を定めず、ホストは、SVGの中身を検証しない。
例外は、描く量である（「描く量」の節、[ADR 014](adr/adr-014-svg-drawing-amount.md)）。
Skiaが扱わない要素や属性は、描かれないだけで、`draw`の失敗にはならない。
作者は、ホストで描いて、見え方を確かめる。

### プラグインが守ること

- ルートの要素（`svg`）に、`width`と`height`を書く。単位のない、0より大きい10進数である。これが、絵のもとの大きさである。
- ルートの要素に、`viewBox`を書く。`viewBox`がないと、描く大きさを変えても、中の図形が伸び縮みしない。
- 文字は、パスの図形として出す。`text`は、描かれない。

外のファイルやURLへの参照は、読まれない。

### ホストが守ること

- SkiaのSVGの機能で描く。
- Skiaに、フォントを渡さない。
- Skiaに、外のファイルやURLを読む手段を渡さない。`data:`で埋め込んだ画像は、描かれる。
- ルートの要素の`width`と`height`を読む。読めないSVGは、`draw`の失敗として扱う。ホストがSVGについて確かめるのは、これと、長さの上限と、入れ子の深さの上限と、描く量の上限だけである。
- `viewBox`の範囲を、描く先の四角いっぱいに伸び縮みさせて描く。縦横の比は、保たない。`preserveAspectRatio`は、何が書いてあっても、`none`として扱う。
- 長さの上限か、要素の入れ子の深さの上限を超えたSVGは、`draw`の失敗として扱う。入れ子の深いSVGを描くと、Skiaのスタックがあふれて、ホストが落ちるためである。
- 描く量の上限を超えたSVGも、`draw`の失敗として扱う。描くのに長い時間がかかり、その間ホストが止まるためである。
- Skiaが読めないSVGは、描かない。そのときに何を見せるかは、ホストが決める。

### 描く量

描く量は、SVGを描く時間の見積もりで、線や塗りを持つ普通の要素1つを1とする。
SVGの文字列だけから決まり、`drawing-function-api`のクレートが数える。

- 定義をする要素は、`<defs>`、`<clipPath>`、`<mask>`、`<pattern>`、`<filter>`、`<linearGradient>`、`<radialGradient>`である。
- 参照は、どの属性の値の中でも、`#`と`id`の組である（`xlink:href="#a"`、`href="#a"`、`fill="url(#a)"`、`style`の中の`clip-path:url(#a)`）。
  `fill`と`stroke`による参照（`style`の中の宣言も含む）を、塗りの参照という。
  `#`のあとの`id`は、`)`、引用符、`;`、`,`、空白、`#`の前までと、`)`か値の終わりまでの、2通りに読む。2つが違えば、両方を探す。
  `fill="#fff"`のような色も、`id`が`fff`の要素への参照として数える。そのような`id`の要素を、色の値と同じ名前で置かない。
- 要素の土台の量は、自分の1、子の描く量（定義をする要素である子は0）、塗りの参照でない参照の先の描く量、埋め込みの値の画像の量の和である。
  参照の先が`<clipPath>`なら、先の描く量にクリップパスの重みを掛ける。`<mask>`ならマスクの重みを、`<filter>`ならフィルターの重みを足す。
- 要素の描く量は、土台の量に、塗りの参照ごとの「先の描く量×土台の量」を足したものである。
- SVGの描く量は、ルートの要素の描く量である。
- 同じ`id`が2つ以上あるときは、後に書かれた要素が参照の先である。SVGの中にない`id`への参照は、何も足さない。
- 循環する参照と、100回より深くたどる参照は、描く量の上限を超えたものとして扱う。
- 足し算と掛け算は、上限に1を足した数で頭打ちにする。

フィルターかマスクを使えるのは、SVGの全体で99回までである。

埋め込まれた画像は、描くたびに画素に広げ直されるので、画素の数で数える（[ADR 016](adr/adr-016-image-drawing-amount.md)）。

- 埋め込みの値は、どの属性の値の中でも、`data:`で始まる部分である（`style`の中の`url(data:...)`も含む）。`data:`の大文字と小文字は、区別しない。1つの値に2つあれば、それぞれを数える。
- 画像の量は、画像の幅と高さの積を、画像の重みで割り、端数を切り上げた数である。
- 幅と高さは、Base64のデータの先頭の見出しから読む。読む形式は、PNG、JPEG、WebP、GIF、BMPで、データの先頭のバイトで見分ける。`data:`のあとに書いた種類は、見ない。
  データの中の空白は除き、`%xx`は戻してから読む。
  GIFは、論理画面と1枚目の画像の両方が収まる幅と高さを読む。幅はmax(論理画面の幅, 左+幅)、高さはmax(論理画面の高さ, 上+高さ)である。1枚目の画像までたどれないGIFは、読めないものとして扱う。
  JPEGの区切りの間に、区切りでないバイトか`FF 00`があれば、読めないものとして扱う。
- 次の値は、4096×4096の画像（量は41944）として数える。5つの形式でないもの（SVGの画像も含む）、見出しを読めないもの、幅か高さが0のもの、`;base64`のないもの、4096×4096を超えるもの、`data:`から`,`までが256バイトを超えるもの。

4096×4096の画像なら2つ、1024×1024なら38個、256×256なら約600個まで、1つのSVGで描ける。

## 上限

上限の値は、どのホストでも同じである。
同じプラグインが、あるホストでは動き、別のホストでは失敗することを、防ぐためである。

| 対象 | 上限 | 超えたとき |
| --- | --- | --- |
| `usage`と`draw`の1回の呼び出しのfuel | 100,000,000 | 呼び出しの失敗 |
| `usage`と`draw`の1回の呼び出しのメモリー | 64MiB | 呼び出しの失敗 |
| `draw`が返すSVGの長さ（UTF-8のバイト数） | 1MiB | `draw`の失敗 |
| `draw`が返すSVGの、要素の入れ子の深さ | 100 | `draw`の失敗 |
| `draw`が返すSVGの描く量 | 100,000 | `draw`の失敗 |
| `fields`の数 | 64 | そのプラグインを使わない |
| `choice`の`items`の数 | 256 | そのプラグインを使わない |
| `draw`が返すバリデーションエラーの数 | 64 | `draw`の失敗 |
| `name`、`value`、`label`と`message`と、メタデータの`name`と`description`の、言語のタグと文字の長さ（UTF-8のバイト数） | 1024 | そのプラグインを使わない。`message`は、`draw`の失敗 |
| 1つの`label`か`message`か、メタデータの`name`か`description`の、言語の数（リストの長さ） | 16 | そのプラグインを使わない。`message`は、`draw`の失敗 |
| メタデータの`namespace`の長さ（UTF-8のバイト数） | 39 | そのプラグインを使わない |
| `draw`に渡す`frame`の`width`と`height` | 1から16384（小数を持てる） | ホストは、範囲の外の値と、数でない値（無限大、NaN）を渡さない |

- fuelは、wasmtimeが数える、実行した命令の量である。数え方がwasmtimeのものなので、ホストは、`drawing-function-host`のクレートでプラグインを実行する。これは、このAPIと一緒に配る、wasmtimeでプラグインを実行するRustのクレートである。
- 入れ子の深さは、ルートの要素を1と数える。
- 描く量の重みは、クリップパスが40（掛ける）、マスクが1000（足す）、フィルターが1000（足す）、画像が400（画素の数を割る）である。
- 描く量の上限と重みは、APIバージョン1のまま加えた（ADR 014、ADR 016）。
- `draw`の`frame`と、その範囲は、APIバージョン1のまま加えた（ADR 018）。`frame`の`width`と`height`を整数から小数を持てる数に変えたときも、APIバージョン1のままにした（ADR 019）。アプリをまだリリースしておらず、古い形のプラグインを受け取った人がいないためである。古い形でビルドしたプラグインは、`draw`の型が合わないので、ホストが読み込まない。
- `color`の値を8桁から6桁に変えたときも、APIバージョン1のままにした（ADR 020）。理由は同じである。8桁の初期値を持つプラグインは、定義が誤りなので、ホストが読み込まない。
- `label`と`message`を、文字から言語ごとの文字のリストに変えたときも、APIバージョン1と、WITのパッケージの版（`@1.0.0`）のままにした（ADR 021）。理由は同じである。古い形でビルドしたプラグインは、型が合わないので、ホストが読み込まない。
- メタデータに`namespace`を加えたときも、APIバージョン1のままにした（ADR 024）。理由は同じである。`namespace`を持たないプラグインは、メタデータが決まりに合わないので、ホストが読み込まない。

## 例

星を描く描画関数の例である。

今のプラグインバージョンは、2である。

`usage(none)`が返す値:

```
ok({
  plugin-version: 2,
  fields: [
    { name: "points", label: [{ language: "en", text: "Points" }, { language: "ja", text: "頂点の数" }],
      type: integer({ min: 3, max: 20, default: 5 }) },
    { name: "inner",  label: [{ language: "en", text: "Inner ratio" }, { language: "ja", text: "内側の比率" }],
      type: float({ min: 0.1, max: 0.9, default: 0.4 }) },
    { name: "fill",   label: [{ language: "en", text: "Fill" }, { language: "ja", text: "塗りの色" }],
      type: color({ default: "FFD700" }) },
    { name: "corner", label: [{ language: "en", text: "Corners" }, { language: "ja", text: "角の形" }],
      type: choice({ items: [
        { value: "sharp", label: [{ language: "en", text: "Sharp" }, { language: "ja", text: "とがる" }] },
        { value: "round", label: [{ language: "en", text: "Round" }, { language: "ja", text: "丸い" }] },
      ], default: "sharp" }) },
    { name: "seed",   label: [{ language: "en", text: "Seed" }, { language: "ja", text: "ゆらぎ" }],
      type: seed({ default: some(12345) }) },
  ],
})
```

`draw`の呼び出しと、成功の戻り値:

```
draw(2, [
  { name: "points", value: integer(7) },
  { name: "inner",  value: float(0.4) },
  { name: "fill",   value: color("FFD700") },
  { name: "corner", value: choice("sharp") },
  { name: "seed",   value: seed(12345) },
], some({ width: 200, height: 200 }))

ok("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"200\" viewBox=\"0 0 200 200\"><path d=\"...\" fill=\"#FFD700\"/></svg>")
```

引数の組み合わせが合わないときの戻り値:

```
err(invalid([ { name: "corner", message: [
  { language: "en", text: "Round corners need 12 points or fewer." },
  { language: "ja", text: "丸い角は、頂点が12個までです。" },
] } ]))
```

互換性のないプラグインバージョンで呼ばれたときの戻り値（`usage(some(9))`、`draw(9, ...)`）:

```
err(incompatible-plugin-version)
```
