<h1 align="center">AI Coding Rules</h1>

<p align="center">
  <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.es.md">Español</a> · <strong>日本語</strong>
</p>

<p align="center"><strong>AIの遠回りを減らし、開発をコントロールする</strong></p>

<p align="center">
  <a href="https://github.com/TaoJinGe/AI-Coding-Rules/releases"><code>v2.5</code></a> &nbsp;
  <a href="LICENSE"><code>MIT License</code></a> &nbsp;
  <code>AI Coding</code> &nbsp;
  <code>Vibe Coding</code> &nbsp;
  <code>GitHub Template</code>
</p>

---

v2.5は柔軟な行数、モジュール化、必要範囲読込を維持。検証済進捗、個別commit/push/公開承認、任意push連動公開、版増分、失敗復旧を追加し索引同期検証を強化。既定でcommit/push/公開を承認しない。ルール更新は2ファイルのみ。

## すぐ始める

AI開発エージェント向けの無料GitHubテンプレートです。正確なコード探索、知識の継承、変更検証の仕組みを備えた自分のプロジェクトを作成できます。ソフトのインストールは不要です。

1. このGitHubリポジトリで **Use this template → Create a new repository** をクリック。
2. 自分のプロジェクト名を入力し、公開/非公開を選択して作成します。Forkではなく独立したリポジトリです。
3. 新しいリポジトリの **Code** ボタンからclone用URLを取得し、PCにcloneしてAI開発ツールで開きます。
4. ファイルを読み書きできるAIエージェントに次の指示を送ります。

```text
AGENTS.md を読み、日本語でこのプロジェクトを初期化してください。
```

AIは選択ルール設置、未変更テンプレート副本と空言語ディレクトリ整理、実マップ作成、README変換、該当GitHub説明設定、導入記録保管、自己リポジトリへのcommit/push、リモート・ローカル一致確認を行い報告して停止します。上記指示はこの限定操作のみ承認し再承認不要、後続開発pushやリリースは対象外。権限不足や利用者制限は正直に報告します。GitHub自体は初期化しません。AGENTS.mdを自動読込しないツールにも上記指示を使用できます。

初期化時に未変更のテンプレート README.md を自分のプロジェクト紹介に置き換えます。確認済みの情報のみを使い、カスタマイズ済み README は保持します。

## 初期化済みプロジェクトの更新

ルール更新は初期化と独立しプロジェクトを再構築しません。既定で自動通信確認・更新なし。[Releases](https://github.com/TaoJinGe/AI-Coding-Rules/releases) で正式版、変更履歴を確認し通知を購読できます。

```text
AI Coding Rules の最新正式版（https://github.com/TaoJinGe/AI-Coding-Rules/releases）を確認し、新版があれば対応言語の更新手順を読み、このプロジェクトの AGENTS.md と docs/RULES.md に安全に統合してください。全属性・カスタム要求を保持し、再初期化、他ファイル変更、自動commit/pushは禁止。競合は先に報告してください。
```

旧版プロジェクトでも上記指示を使えます。確認のみでは変更せず、更新前に信頼旧基準と新正式タグのcommitを確認し、競合を報告します。新規利用者は上記初期化のみ、Skillや追加ツール導入不要です。

## なぜ使うのか？

- 索引で不要なソース読み込みとコンテキスト消費を減らす。
- 変更前に機能依存を追跡し既存機能を保護する。
- セッションやAIを越えて設計判断と進捗を保存する。
- 機械的検査はツールに、異常の判断はAIに任せる。

## 仕組み

- **Rules** (`RULES.md`) — AIが守るルールは？
- **code-map** — コードの場所と役割は？
- **flow-map** — 変更が影響する機能・依存は？
- **design/product** — 何を、なぜ作る？
- **design/technical** — どう、なぜ実装する？
- **todo** — 残作業と検証済項目は？
- **自動チェック** — 機械的ルールと参照は整合しているか？

ルール → 関連索引・設計 → 影響分析 → todo → 実装・テスト → 同期 → 必要な検査 → 保管。

## 初期化後の構造

```text
AGENTS.md
README.md
LICENSE
docs/
├── RULES.md
├── code-map/
│   └── INDEX.md
├── flow-map/
│   └── INDEX.md
├── todo/
│   └── completed/
└── design/
    ├── product/
    └── technical/
```

両マップは `INDEX.md` から始まり、実ディレクトリ・機能領域に応じ下位索引を作成します。各300行以下、固定上限なく分割し関連索引のみ読みます。

テンプレートには languages/ の5言語ルールと5つのREADMEがあります。選んだ作業言語だけを AGENTS.md と docs/RULES.md に導入し、未変更の他言語コピーは一度だけ整理します。テンプレートのマップ・todo・設計はプレースホルダーのみで、初期化時に入口を作成し、実要求に従い機能を作成。公開READMEとUIの多言語化は別途選択できます。

ページ原型は必要時 `docs/design/prototypes/` を作成。使い捨てはツール一時位置または `.tmp/` で安全整理。本番コードと参考設計を分離しルートに必要ファイルのみ置きます。新タスク、コンテキスト圧縮、復旧時にルール再確認し継続中は機械的全文再読しません。

## 互換性と限界

技術スタック非依存：Web、デスクトップ、モバイル、バックエンド、ライブラリ、CLI等の保守プロジェクト。ファイルを読書きできるCodex、Cursor、Claude Code等で利用可（必要ならAGENTS.mdを明示的に読む）。実行環境や検査スクリプトは強制せず、既存ツールを優先し有益な検査のみ追加。ルールはAIを導くもので、遵守・トークン削減・バグなしを保証しません。小さなデモは簡略化できます。

[日本語の全ルールを読む](languages/ja/RULES.md)

## ライセンス

[MIT](LICENSE)
