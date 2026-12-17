<h1 align="center">AI Coding Rules</h1>

<p align="center">
  <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <strong>繁體中文</strong> · <a href="README.es.md">Español</a> · <a href="README.ja.md">日本語</a>
</p>

<p align="center"><strong>讓AI少走彎路，讓開發不再失控</strong></p>

<p align="center">
  <a href="https://github.com/TaoJinGe/AI-Coding-Rules/releases"><code>v2.5</code></a> &nbsp;
  <a href="LICENSE"><code>MIT License</code></a> &nbsp;
  <code>AI Coding</code> &nbsp;
  <code>Vibe Coding</code> &nbsp;
  <code>GitHub Template</code>
</p>

---

v2.5 保留彈性程式碼行數、模組化及按需讀取策略；新增階段進度保存、獨立提交/推送/發布授權、可選推送聯動發版、版本遞增及失敗恢復，強化索引同步驗收。預設不自動授權提交、推送或發布；規則升級仍只更新兩份規則。

## 立即開始

這是免費的 GitHub 範本儲存庫，不是需要安裝的軟體。直接用它建立自己的專案，取得精準定位、設計知識管理與開發驗證流程。

1. 在本儲存庫 GitHub 頁面點選 **Use this template → Create a new repository**（使用範本建立新儲存庫）。
2. 填入自己的專案名稱，選擇公開或私有，建立獨立儲存庫，而非 Fork。
3. 從新儲存庫的 **Code** 按鈕取得複製網址，clone 至電腦，以 AI 程式開發工具開啟。
4. 向具有專案讀寫權限的 AI Agent 傳送以下指令：

```text
讀取 AGENTS.md，使用繁體中文初始化本專案。
```

AI 自動安裝所選規則、清理未修改的範本檔案及空語言目錄、建立真實索引、轉換README、設定適用的GitHub儲存庫簡介、歸檔導入任務、提交並推送至自己的儲存庫，核驗遠端與本機一致後回報並停止。上述初始化指令授權本次限定操作，無須再確認，不授權後續開發推送或發布。權限不足或使用者限制時如實回報未完成事項。GitHub本身不會初始化；不自動讀取AGENTS.md的工具也可直接使用上述指令。

初始化時，AI 會將未修改的範本 README.md 替換為自己的專案簡介；僅使用已確認資訊，保留既有自訂 README。

## 已初始化專案如何升級

規則升級與首次初始化獨立，不會重建專案。預設不自動連網或升級。可至 [Releases](https://github.com/TaoJinGe/AI-Coding-Rules/releases) 查看正式版本、更新紀錄或訂閱發布通知。

```text
檢查 AI Coding Rules 最新正式版本（https://github.com/TaoJinGe/AI-Coding-Rules/releases），如有新版，讀取對應語言的升級流程，安全合併至本專案 AGENTS.md 與 docs/RULES.md，保留全部屬性和自訂要求；不重新初始化、不改其他檔案、不自動提交推送，衝突先回報。
```

既有舊版專案也可使用上述指令。僅檢查不修改檔案；升級前核實可信舊基準和新版正式標籤對應提交，衝突先回報。新使用者仍按上方初始化，無須安裝Skill或額外工具。

## 為何使用？

- 以索引導覽減少無必要的原始碼讀取與上下文消耗。
- 修改前追蹤功能相依，保護既有功能。
- 跨工作階段、跨 Agent 保存設計思想與開發進度。
- 確定性檢查交給程式，異常交給 AI 判斷。

## 核心工作原理

- **Rules** (`RULES.md`) — AI必須遵守什麼？
- **code-map** — 程式碼在哪裡、負責什麼？
- **flow-map** — 修改影響哪些功能及相依？
- **design/product** — 做什麼、為何做？
- **design/technical** — 如何實作、為何如此實作？
- **todo** — 還要做什麼、哪些已驗證？
- **自動化檢查** — 機械規則及引用是否一致？

讀規則 → 查相關索引及設計 → 分析影響 → 建立todo → 開發測試 → 同步索引設計 → 必要檢查 → 歸檔。

## 初始化後的專案結構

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

兩類地圖都從 `INDEX.md` 開始，AI依真實目錄及功能逐級建立子索引；每份最多300行，可持續拆分，無須一次讀取全部索引。

範本在 languages/ 保存五種語言規則，並提供五份README。只安裝所選工作語言到 AGENTS.md 與 docs/RULES.md，其他未修改的範本語言副本只清理一次。範本地圖、todo及設計目錄僅預置佔位檔；初始化後產生地圖入口；功能模組依真實需求產生。實際專案的對外README及介面可獨立決定多語言。

頁面原型按需建立 `docs/design/prototypes/`；一次性檔案使用工具暫存位置或 `.tmp/` 並安全清理。正式程式碼與參考設計分離，根目錄只保留必要檔案。新任務、上下文壓縮或恢復時複核規則，連續執行不機械重讀全文。

## 相容性與使用界線

不綁定技術堆疊，適用網站、桌面、行動端、後端、函式庫、命令列等長期維護專案。支援能讀寫專案的 Agent（如 Codex、Cursor、Claude Code，必要時明確要求讀取 AGENTS.md）。不強制執行環境或檢查指令碼，優先重用工具，有收益才建立長期檢查。規則可引導AI，但不保證絕對遵守、Token必然下降或無Bug。一次性小Demo可簡化。

[閱讀完整繁體中文規則](languages/zh-TW/RULES.md)

## 授權條款

[MIT](LICENSE)
