<h1 align="center">AI Coding Rules</h1>

<p align="center">
  <strong>简体中文</strong> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.es.md">Español</a> · <a href="README.ja.md">日本語</a>
</p>

<p align="center"><strong>让AI少走弯路，让开发不再失控</strong></p>

<p align="center">
  <a href="https://github.com/TaoJinGe/AI-Coding-Rules/releases"><code>v2.5</code></a> &nbsp;
  <a href="LICENSE"><code>MIT License</code></a> &nbsp;
  <code>AI Coding</code> &nbsp;
  <code>Vibe Coding</code> &nbsp;
  <code>GitHub Template</code>
</p>

---

v2.5 保留原有弹性代码行数、模块化及按需读取策略；新增阶段进度保存、独立的提交/推送/发布授权、可选推送联动发版、版本递增和失败恢复，强化索引同步验收。默认不自动授权提交、推送或发布；规则升级仍仅更新两份规则。

## 立即开始

这是一个免费的通用AI开发模板，不是需要安装的软件。你可以直接用它创建自己的项目。

1. 在本仓库的 GitHub 页面点击 **Use this template → Create a new repository**（使用此模板创建新仓库）。
2. 填写你自己的项目名称，选择公开或私有，创建独立仓库，而不是 Fork。
3. 通过新仓库的 **Code** 按钮获取克隆地址，克隆到电脑，用 AI 编程工具打开项目。
4. 向拥有项目读写权限的 AI Agent 发送下面一句话：

```text
读取 AGENTS.md，使用简体中文初始化本项目。
```

AI 自动安装所选规则、清理未修改的模板文件及空语言目录、生成真实索引、转换README、设置适用的GitHub仓库简介、归档初始化任务、提交并推送到自己的仓库，核验远程与本地一致后汇报并停止。上述初始化指令即授予本次限定操作权限，无需重复确认；不授权后续开发推送或发布。权限不足或用户限制时如实报告未完成事项。GitHub本身不会执行初始化；不自动读取AGENTS.md的工具也可直接使用上述指令。

初始化时，AI 会将未修改的模板 README.md 替换为你自己的项目简介；仅使用已确认的信息，已有自定义 README 保留。

## 已初始化项目如何升级

规则升级与首次初始化完全独立，不会重建项目。默认不自动联网或升级。用户可在 [Releases](https://github.com/TaoJinGe/AI-Coding-Rules/releases) 查看正式版本、更新日志，或订阅发布通知。

```text
检查 AI Coding Rules 的最新正式版本（https://github.com/TaoJinGe/AI-Coding-Rules/releases），如有新版，读取新版对应语言规则的升级流程，安全合并至本项目 AGENTS.md 与 docs/RULES.md，保留全部项目属性和自定义要求，不重新初始化、不修改其他文件、不自动提交推送；冲突先报告。
```

已有旧版项目也可使用上述指令。仅检查时不修改文件；升级前核对旧版可信基线和新版正式标签对应提交，遇到冲突先报告。新用户仍按上方初始化方式使用，无需安装 Skill 或额外工具。

## 为什么使用它？

- 通过索引导航减少无意义源码读取和上下文消耗。
- 修改前追踪功能依赖，保护既有功能。
- 跨会话、跨 Agent 保存设计思想与开发进度。
- 确定性检查交给程序，异常交给 AI 判断。

## 核心工作原理

- **Rules** (`RULES.md`) — AI必须遵守什么？
- **code-map** — 代码在哪里，负责什么？
- **flow-map** — 修改会影响哪些功能及依赖？
- **design/product** — 做什么，为什么做？
- **design/technical** — 如何实现，为什么这样实现？
- **todo** — 还要做什么，哪些已验证？
- **自动化检查** — 机械规则及引用是否一致？

读规则 → 查相关索引与设计 → 分析影响 → 建立todo → 开发测试 → 同步索引设计 → 必要检查 → 归档。

## 初始化后的项目目录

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

两类地图都从 `INDEX.md` 开始，AI根据真实目录和功能逐级创建子索引；每份最多300行，可以不断拆分，无需一次读取全部索引。

模板在 `languages/` 中保存五种语言规则，并提供五份 README。这个目录仅用于分发多语言模板，不是你的业务代码目录。首次初始化时，AI 会将 `languages/zh-CN/AGENTS.md` 和 `languages/zh-CN/RULES.md` 安装到根目录 `AGENTS.md` 与 `docs/RULES.md`，只清理未修改的模板语言副本。清理完毕且没有用户自建文件时，`languages/` 目录也会消失。此操作仅在你新建的项目中执行，不影响本模板仓库。模板中的地图、todo和设计目录仅预置占位文件；初始化后生成地图总入口；具体业务模块按真实需求生成。实际项目的对外README和界面可独立决定是否多语言。

需要页面原型时按需创建 `docs/design/prototypes/`；一次性临时文件使用工具临时位置或 `.tmp/`，完成后安全清理。正式源码与设计参考分离，根目录仅保留必要文件。新任务、上下文压缩或任务恢复时复核规则，连续执行不机械重读全文。

## 兼容性与使用边界

不绑定技术栈，适用于网站、桌面、移动端、后端、库、命令行等长期维护项目。支持具有项目读写能力的 Agent（如 Codex、Cursor、Claude Code，必要时明确要求读取 AGENTS.md）。不强制运行环境或检查脚本，优先复用现有工具，有收益才创建长期检查。规则能引导AI，但不能保证绝对遵守、Token必然下降或无Bug。一次性小Demo可简化使用。

[阅读完整简体中文规则](languages/zh-CN/RULES.md)

## 许可证

[MIT](LICENSE)
