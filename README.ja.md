<h1><img src="images/icon.png" alt="" width="48" height="48" align="absmiddle"> sss-zine</h1>

[English](README.md)

sss-zineは、絵を描く人のための、シンプルなレイアウトツールです。

- 台紙の上に画像や文章、図形を置いて、1つの構図を作れます。
- できた構図は1枚のPNG画像、または1ページのPDFとして書き出せます。
- 図形は描画関数を用いて作り出せます。

私は構図のなかに幾何学的なアートワークを置くことを好んでいます。
このため、ツールには独自の描画関数を自由に追加できるようにしました。描画関数は[こちらのテンプレート](https://github.com/sosuisen/drawing-function-template/)から作成できます。

描画関数は、半径や角度、繰り返し回数などの値を受け取って、それに従って図形を描くプログラムです。
パラメーターから図形を生成するこの手法は、1960年代以降、コンピューターグラフィックスを用いた作品づくりに活かされてきました。
sss-zineもそうした系譜の端っこに連なっていると思います。

主に個人制作の小冊子（ZINE）のページを作るために開発しましたが、一般的なレイアウト作業にも役立つと思います。

<a href="images/sss-zine.png"><img src="images/sss-zine.png" alt="sss-zineの画面" width="360"></a>

## 実装済みの機能と開発予定

![sss-zineのストーリーマップ](docs/sss-zine.png)

チェックのついた機能は実装済みです。

## 既定の描画関数

入れたばかりのsss-zineには、描画関数がありません。既定の描画関数は、リリースごとの`drawing-functions.zip`にあります。

1. [Releases](https://github.com/sosuisen/sss-zine/releases)から、`drawing-functions.zip`をダウンロードします。
2. sss-zineで「アプリの設定...」を開き、「描画関数フォルダーを開く」を押します。開くのは、ホームフォルダーの`.sss-zine/drawing-functions`です。
3. zipファイルを、このフォルダーの中に展開します。
4. sss-zineを起動し直します。

zipファイルの`LICENSES`フォルダーには、それぞれの描画関数のライセンスがあります。sss-zineは、このフォルダーを読みません。

## sss-zineがしないこと

- 複数のページのPDFは書き出しません。面付けはしません。複数のページや、その並び順を管理しません。
  - 別のツール[sss-fold](https://github.com/sosuisen/sss-fold)で行うことができます。
- 画像の編集はしません。画像に描いたり、切り抜いたりはできません。

## 動作環境

- Windows
- macOS
- Linux

## 開発

ビルド、テスト、コードの検査の方法は、[BUILD.md](BUILD.md)にあります（英語）。

## ライセンス

[MIT](LICENSE)
