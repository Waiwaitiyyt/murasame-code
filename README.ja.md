# Murasame Code

[简体中文](README.md) · [English](README.en.md)

Rust 製のビジュアルノベル風コーディング支援ツールです。安定版 Rust で `cargo build --release --locked` を実行し、作業ディレクトリから `target/release/murasame` を起動します。Linux では X11 または XWayland、OpenGL、CJK フォントが必要です。フォントは MURASAME_FONT で指定できます。

「设置」で Claude または OpenAI 互換サービスを設定してください。API キーと会話履歴は ~/.murasame/native に保存されます。画面をクリックして台詞を進め、「文本模式」で全文を確認できます。端末では `murasame --repl` または `murasame -p "質問"` が使えます。

承認したコマンドは現在のユーザー権限で実行され、作業ディレクトリ外にもアクセスできます。Ctrl+G でテキスト表示とノベル表示を切り替えます。モデル設定は /config で開きます。ストリーミング、簡易デスクトップマスコット、タイマー、一部の文書プレビューに対応しています。翻訳とテーマには未対応部分があります。トレイと自動起動は未実装です。計測結果は[中国語ガイド](README.md)をご覧ください。
