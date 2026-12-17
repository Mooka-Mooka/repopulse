# RepoPulse

**这个开源项目还活着吗——还是正在悄悄死去？**

[English](README.md) | [العربية](README.ar.md) | [简体中文](README.zh-CN.md) | [한국어](README.ko.md)

[![Rust](https://img.shields.io/badge/Rust-stable-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/Axum-0.8-blue)](https://github.com/tokio-rs/axum)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-4-38bdf8?logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

RepoPulse 是一个用 **Rust** 编写的完整 Web 应用，用于测量任何公开 GitHub
仓库的"脉搏"。粘贴仓库链接（或只输入 `owner/repo`），RepoPulse 就会从
GitHub REST API 获取实时数据，并将其转化为一个 **0 到 100 的脉搏分数**、
一句直白的结论、六项加权子分数，以及一份基于真实数据得出的优势与风险
清单——全部呈现在一张 MOOKA 品牌风格的结果卡片上，可一键复制或分享到 X。

Web 界面本身完整支持**四种语言**——英文、阿拉伯文、简体中文和韩文——
页眉设有语言切换器。阿拉伯语为从右到左（RTL），其余三种为从左到右
（LTR）。所选语言保存在 cookie 中并随链接与表单传递；首次访问时根据
浏览器的 `Accept-Language` 检测，无法匹配时回退到阿拉伯语。本文档也
提供相同的四种语言版本。

## 为什么需要 RepoPulse？

星标数并不能告诉你一个项目是否值得依赖。一个仓库可能有 40,000 颗星，却
只有一个精疲力竭的维护者；也可能只有 300 颗星，却有一个健康、分布合理、
每周发版的团队。在把某个依赖引入你的产品之前——或者在投入时间参与一个
项目之前——你真正想知道的是：

- 还有人在推送代码吗？
- 社区真的在参与（fork、watch），还是只有星标？
- 未关闭的 issue 是否在以项目无法承受的速度堆积？
- 如果头号贡献者明天消失，会发生什么？（这就是**巴士因子 Bus Factor**）
- 发版是否规律且近期？
- 是否有许可证和基本文档，让你能合法使用它？

RepoPulse 在一个页面内回答这六个问题，并公开其评分方法与局限（见
[评分方法](#评分方法)）。

## 功能

- **一个输入框，完整分析**——接受 `owner/repo`、完整的 GitHub URL、带额外
  路径的 URL（如 `/issues`），以及 SSH 形式的 `git@github.com:owner/repo`。
- **0–100 脉搏分数**，配发光的环形仪表和结论：*强劲跳动*（80+）、*存活*
  （60–79）、*正在放缓*（40–59）、*奄奄一息*（40 以下）。已归档的仓库
  无论过去多辉煌，总分上限为 25。
- **六项加权子分数**：活跃度、社区、维护、巴士因子、发版、文档与许可证
  ——每项都有进度条、公开权重和基于数据的说明。
- **通俗易懂的优势与风险**，由透明规则根据抓取到的数据生成（已归档？
  单一贡献者主导？没有许可证？issue 积压？）。
- **可分享的结果卡片**，采用 MOOKA 视觉风格，可一键复制现成的分享文本，
  也可通过按钮分享到 X。
- **最近分析记录**保存在 SQLite 中并显示在首页，结果缓存一小时，重复
  查询不会消耗 GitHub API 配额。
- **四语言界面**（英文、阿拉伯语 RTL、简体中文、韩文）：每个页面、结论、
  子分数、优势/风险、错误与分享文本均已翻译；选择保存在 cookie 中。
- **JSON API**，供程序调用（`/api/analyze`，支持 `?lang=`）。
- **友好的错误处理**：输入无效、仓库不存在/为私有、GitHub 速率限制。
- **单个小巧的二进制文件**（release 构建约 7 MB），服务端渲染 HTML，
  无 JavaScript 框架，无需托管外部静态资源。

## 0.3.1 新功能

- **专业粘性页眉** — 每个页面现在都有一个固定高度的玻璃质感应用页眉，
  位于内容列内（无论 RTL 还是 LTR 都不会遮挡侧边栏）：起始侧为页面图标、
  标题和一行副标题，末尾侧为版本徽章、GitHub 链接和语言选择器，全部在
  一条对齐线上，360px 宽度下仍有安全间距。
- **语言选择下拉菜单** — 原来的语言链接行变成了真正的下拉选择：带地球
  图标的按钮显示当前语言，点击打开玻璃菜单，包含 English、العربية、
  简体中文、한국어，当前语言带对勾，并完整支持键盘（方向键、Home/End、
  Escape、点击外部关闭）。切换语言会保留当前页面和参数，并像以前一样
  保存到 cookie。

## 0.3.0 新功能

- **Tailwind CSS v4 界面** — 界面已从手写 CSS 迁移到 Tailwind：
  `@theme` 设计令牌（MOOKA 配色、字号阶梯、圆角、辉光阴影、命名断点）、
  `@layer components` 可复用组件（玻璃卡片、按钮、图标块、导航、输入框），
  模板中用工具类组合布局/间距/排版，并以逻辑属性实现完整 RTL/LTR。
  自定义强调色仍通过 CSS 变量实时生效（`@theme inline`）。生成的
  `assets/tailwind.css` 已提交并嵌入二进制，`cargo run` 无需 Node；
  修改模板后运行 `npm install && npm run build:css`。已用 92 种组合的
  浏览器矩阵验证（页面 × 1440/1024/768/420/360px × 语言）：零溢出、零重叠。

## 0.2.1 新功能

- **设计系统重构** —— 整个界面现在源自一套数字网格（8px 间距标尺、统一的卡片
  内边距、固定的行高），记录在 [docs/DESIGN-CHECKLIST.md](docs/DESIGN-CHECKLIST.md)。
  卡片行共享边缘与高度，表格在移动端永不溢出，侧边栏标签不再换行，
  每个页面都在四种语言下以 1440/1024/768/420/360px 宽度审计，零横向滚动。
- **修复** —— 样式化 404 页面、网站图标、无效导出格式返回 400、
  `/healthz` 报告真实的包版本。

## v2 (0.2.0) 新功能

- **专业侧边栏**——固定导航（分析面板、对比两个项目、关注列表、历史记录、
  设置与品牌定制、方法论、API），带线条图标和清晰的当前状态。阿拉伯语 RTL
  时在右侧，LTR 语言时自动在左侧，小屏幕上收起为菜单按钮。
- **打造你的品牌（品牌定制）**——在**设置与品牌定制**中，任何运行实例的人
  都可以上传自己的标志（PNG/JPG/WebP/SVG，最大 1MB，按文件签名验证类型）、
  修改应用名称和副标题，并用实时预览挑选主色与辅色。品牌保存在 SQLite 中，
  立即应用到所有页面，也可一键重置为默认 MOOKA 品牌。注意：定制仅限本地
  实例——目前还没有用户账户。
- **对比两个项目**：总脉搏与六项子分数在一张表中，每项标准标出胜者，显示
  分差并给出简短结论。
- **关注列表**——关注仓库（从结果页或手动添加），保留上次分数与检查日期，
  一键重新分析，可移除。
- **完整历史页**，支持搜索、排序（最新/分数/名称）、逐条删除与全部清空。
- **导出**任意分析为可下载的 **JSON** 或 **CSV** 文件，此外还有复制分享
  文本与分享到 X。
- **方法论与 API 页面**，记录评分权重、结论区间、诚实的局限，以及每个
  接口和示例。
- **面板统计**：已保存分析数、平均脉搏、最高项目、最近活动。
- 以上全部完整翻译为四种语言，语言切换器会保留当前页面。

## 真实示例

以下为 RepoPulse 基于 GitHub 实时数据生成的真实分析（2026 年 12 月）：

| 仓库 | 脉搏分数 | 结论 | 要点 |
|---|---|---|---|
| [`gofiber/fiber`](https://github.com/gofiber/fiber) | **95/100** | 强劲跳动 | 活跃度 100、社区 88、维护 100、巴士因子 85（头号贡献者约占抽样贡献的 30%）、发版 100（分析时最新版为 `v3.8.0`）、文档与许可证 100（MIT）。无明显风险。 |
| [`Zaneris/passenger`](https://github.com/Zaneris/passenger) | **76/100** | 存活 | 一个年轻而活跃的项目——但 RepoPulse 明确提示风险：**一位贡献者占抽样贡献的约 98%**（巴士因子子分数仅 8）。今天健康，但那个人一旦停下就很脆弱。 |

第二行正是 RepoPulse 的意义所在：一个项目在星标和活跃度上看起来很棒，
却可能带着结构性风险，只有当你去看*是谁*在做这些工作时才会发现。

## 评分方法

该分数是**仅基于 GitHub 公开数据的估计**，不是对代码质量、安全性或是否
适合你的场景的判断。权重固定且公开：

| 维度 | 权重 | 计算方式 |
|---|---|---|
| **活跃度** | 25% | 最近一次 `push` 的时间：今天 = 100，≤7 天 = 95，≤30 = 85，≤90 = 70，≤180 = 50，≤365 = 30，更久 = 12。已归档 = 5。 |
| **社区** | 20% | 对星标（最高 70 分）、fork（20）、watcher/订阅者（10）取对数刻度——从 10 → 100 星的跃升比 10,000 → 10,090 更重要。 |
| **维护** | 15% | 未关闭 issue 相对社区规模（星标）：`100 − (open_issues / (stars + 50)) × 220`，钳制在 0–100。 |
| **巴士因子** | 15% | 前 100 位贡献者中头号贡献者的贡献占比：≤20% = 100，≤35% = 85，≤50% = 65，≤70% = 40，≤90% = 20，更高 = 8。"巴士因子"指多少人消失后项目就会停滞；单一主导贡献者意味着因子为 1。 |
| **发版** | 15% | 最近 30 个版本中已发布版本的数量（最高 45 分，20 个时饱和）+ 最新版本的时近性（最高 55）。无版本 = 15。 |
| **文档与许可证** | 10% | 有许可证 35、描述清晰 20、topics 最高 20、主页/文档链接 15、检测到语言 10。 |

结论：**80+ 强劲跳动**，**60–79 存活**，**40–59 正在放缓**，**40 以下
奄奄一息**。已归档仓库总分上限为 25。

### 诚实的局限

- 巴士因子基于 GitHub 返回的**前 100 位贡献者**计算，贡献数为 GitHub
  自身的数据。
- GitHub 的 `open_issues_count` **包含 pull request**，因此"维护"是积压
  压力信号，而非纯粹的 bug 计数。
- 发版评分仅查看**最近 30 个版本**。
- 新但优秀的项目在社区分上会偏低；有名但被放弃的项目会被活跃度和归档
  上限拉低。请看子分数，而不只是总分。

## 快速开始

要求：通过 [rustup](https://rustup.rs) 安装的 stable 版 Rust。

```bash
git clone <this-repository>
cd repopulse
cargo run --release
# 然后打开 http://localhost:8080
```

或先构建再运行二进制文件：

```bash
cargo build --release
./target/release/repopulse
```

可以立即用首页内置示例试用（`gofiber/fiber`、`Zaneris/passenger`），或
粘贴任意公开仓库。

### 配置

| 环境变量 | 默认值 | 说明 |
|---|---|---|
| `PORT` | `8080` | 服务器监听端口 |
| `DATABASE_PATH` | `repopulse.db` | 保存分析历史与缓存的 SQLite 文件 |
| `GITHUB_TOKEN` | —（可选） | GitHub token，可将 API 速率限制从 60 次/小时提升到 5,000 次/小时。访问公开数据无需特殊权限 |
| `GITHUB_API_BASE` | `https://api.github.com` | API 基础 URL（如用于 GitHub Enterprise） |

```bash
PORT=3000 GITHUB_TOKEN=ghp_xxx ./target/release/repopulse
```

**速率限制：** 无 token 时，GitHub 允许每个 IP 每小时 60 次请求。每次
新分析消耗 3 次请求（仓库、贡献者、版本）；结果缓存一小时，重复查询
免费。超出个人使用的场景请设置 `GITHUB_TOKEN`。

## Docker

```bash
docker build -t repopulse .
docker run -p 8080:8080 -v repopulse-data:/data -e GITHUB_TOKEN=ghp_xxx repopulse
```

镜像为多阶段构建：用 Rust 构建，在 Debian slim 上以非 root 用户运行，
SQLite 数据库位于 `/data` 卷，并带有 `/healthz` 健康检查。

## API

### `GET /api/analyze?repo=owner/repo&lang=zh`

以 JSON 返回完整分析。可选参数 `lang`（`en`、`ar`、`zh`、`ko`）会本地化
所有文本字段（结论、子分数标题/详情、优势、风险、分享文本、错误）；
不提供时根据 cookie / `Accept-Language` 解析，回退到阿拉伯语。请求示例：

```bash
curl "http://localhost:8080/api/analyze?repo=gofiber/fiber"
```

`lang=ar` 的简化响应示例（字段名与结构准确；文本值随所请求的语言）：

```json
{
  "repo": {
    "full_name": "gofiber/fiber",
    "html_url": "https://github.com/gofiber/fiber",
    "description": "⚡️ Express inspired web framework written in Go",
    "language": "Go",
    "stargazers_count": 40771,
    "forks_count": 2240,
    "subscribers_count": 298,
    "open_issues_count": 27,
    "archived": false,
    "license": { "name": "MIT License", "spdx_id": "MIT" },
    "topics": ["go", "fiber", "framework"]
  },
  "score": 95,
  "verdict": "نابض بقوة",
  "verdict_detail": "…",
  "subscores": [
    { "key": "activity",    "title": "النشاط",            "score": 100, "weight": 25, "detail": "…" },
    { "key": "community",   "title": "المجتمع",           "score": 88,  "weight": 20, "detail": "…" },
    { "key": "maintenance", "title": "الصيانة",           "score": 100, "weight": 15, "detail": "…" },
    { "key": "bus",         "title": "عامل الحافلة",      "score": 85,  "weight": 15, "detail": "…" },
    { "key": "releases",    "title": "الإصدارات",         "score": 100, "weight": 15, "detail": "…" },
    { "key": "docs",        "title": "التوثيق والرخصة",   "score": 100, "weight": 10, "detail": "…" }
  ],
  "strengths": ["…"],
  "risks": [],
  "top_contributor": "ReneWerner87",
  "top_contributor_share": 0.30,
  "contributors_sampled": 100,
  "releases_count": 30,
  "latest_release": "v3.8.0",
  "share_text": "…",
  "analyzed_at": 1797480000,
  "cached": false
}
```

错误时返回 `{"error": "…"}` 及相应 HTTP 状态码（400 输入无效、404 仓库
不存在/为私有、429/403 达到速率限制）。

### 路由

| 路由 | 说明 |
|---|---|
| `GET /` | 首页：分析表单、示例、最近分析 |
| `GET /analyze?repo=owner/repo` | 分析结果页 |
| `POST /analyze` | 通过表单字段 `repo` 获取相同结果 |
| `GET /api/analyze?repo=owner/repo` | 以 JSON 返回完整分析 |
| `GET /healthz` | `{"status":"ok","service":"repopulse"}` |
| `GET /assets/logo.png` | MOOKA 标志（内嵌于二进制文件） |
| `GET /compare?a=owner/repo&b=owner/repo` | 双项目并排对比页 |
| `GET /watchlist` · `POST /watchlist/add` · `POST /watchlist/remove` | 关注列表 |
| `GET /history?q=&sort=` · `POST /history/delete` · `POST /history/clear` | 完整历史：搜索/排序/删除 |
| `GET /settings` · `POST /settings` (multipart) | 品牌定制：上传标志、应用名称、副标题、强调色 |
| `POST /settings/reset` · `POST /settings/logo/reset` | 重置品牌 / 恢复默认标志 |
| `GET /methodology` · `GET /api-docs` | 方法论与 API 文档页 |
| `GET /export?repo=owner/repo&format=json\|csv` | 将分析下载为 JSON/CSV 文件 |
| `GET /assets/custom-logo` | 上传的自定义标志（无则为默认标志） |

## 技术栈

- **[Rust](https://www.rust-lang.org/)**（stable，edition 2021）——从界面
  到服务器的整个应用。
- **[Axum](https://github.com/tokio-rs/axum) 0.8** + **[Tokio](https://tokio.rs/)**
  ——HTTP 服务器与路由。
- **[reqwest](https://github.com/seanmonstar/reqwest)**（rustls）——GitHub
  REST API 客户端，支持系统代理与原生根证书。
- **[rusqlite](https://github.com/rusqlite/rusqlite)**（内嵌 SQLite）——
  分析历史与一小时结果缓存；无需运行数据库服务器。
- **[Tailwind CSS](https://tailwindcss.com/) v4** — 设计令牌、组件与
  工具类模板；生成的 CSS 已嵌入，运行时无需 Node。
- **serde / serde_json / chrono**——数据建模与时间处理。
- 服务端渲染 HTML，配手绘的内联 SVG 线条图标；MOOKA 标志以字节数组形式
  内嵌于二进制文件（`src/logo.rs`），仓库与部署均不含二进制资源。

## 项目结构

```
repopulse/
├── Cargo.toml
├── Dockerfile
├── LICENSE
├── CONTRIBUTING.md
├── README.md            # English
├── README.ar.md         # العربية
├── README.zh-CN.md      # 简体中文（本文件）
├── README.ko.md         # 한국어
├── assets/
│   ├── input.css        # Tailwind v4 源码：@theme 令牌与组件
│   └── tailwind.css     # 生成的 CSS（已提交并嵌入二进制）
├── package.json         # Tailwind CLI 工具（build:css）
└── src/
    ├── main.rs          # 服务器与路由（Axum + Tokio）
    ├── github.rs        # GitHub REST API 客户端与错误映射
    ├── scoring.rs       # 评分逻辑、结论、规则 + 单元测试
    ├── i18n.rs          # 英文/阿拉伯文/中文/韩文全部文本
    ├── db.rs            # SQLite：历史与缓存
    ├── models.rs        # 数据模型
    ├── views.rs         # 服务端渲染 HTML + 内联 SVG 图标
    └── logo.rs          # 以字节数组内嵌的 MOOKA 标志
```

## 测试

```bash
cargo test
```

单元测试覆盖：仓库输入解析（所有接受的格式与无效输入）、结论区间、健康
仓库得高分、已归档仓库得低分、单一贡献者的巴士因子风险。

## 贡献

欢迎提交 issue 和 pull request——见 [CONTRIBUTING.md](CONTRIBUTING.md)。
英文、阿拉伯文、中文或韩文的贡献都可以。尤其欢迎：新的健康信号、有证据
支持的评分方法改进、界面本地化。

## 许可证

[MIT](LICENSE) © 2026 Mooka-Mooka。

---

以 **MOOKA · Web Developer** 品牌打造——源自一个阿拉伯语开源项目推介
系列，该系列每次介绍一个开源项目。RepoPulse 正是这个系列每天所问问题
背后的工具：*这个项目还活着吗？你能信任它吗？*
