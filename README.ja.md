# Murasame Code

[简体中文](README.md) · [English](README.en.md)

Rust 製のビジュアルノベル風コーディング支援ツールです。安定版 Rust で `cargo build --release --locked` を実行し、作業ディレクトリから `target/release/murasame` を起動します。Linux では X11 または XWayland、OpenGL、CJK フォントが必要です。フォントは MURASAME_FONT で指定できます。

「设置」で Claude または OpenAI 互換サービスを設定してください。API キーと会話履歴は ~/.murasame/native に保存されます。画面をクリックして台詞を進め、「文本模式」で全文を確認できます。端末では `murasame --repl` または `murasame -p "質問"` が使えます。

承認したコマンドは現在のユーザー権限で実行され、作業ディレクトリ外にもアクセスできます。現在の画面は中国語です。デスクトップマスコット、トレイ、Office プレビュー、ストリーミング、自動ロールバックは未対応です。詳しくは[中国語ガイド](README.md)をご覧ください。
