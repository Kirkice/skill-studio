<p align="center"><img src="gpui/assets/icon.png" width="104" alt="Skill Studio 图标"></p>

<h1 align="center">Skill Studio</h1>

<p align="center">围绕 <code>Pi</code> 构建的 Agent-in-the-Loop Skill 上下文工程与回归验证工作台</p>

Skill Studio 是一个使用 Rust 与 GPUI 构建的高性能桌面工作台，专为以 `SKILL.md` 为核心的 AI Agent 技能工程打造。它不是用死板的规则脚本去替代大模型，而是作为 **`Pi` 编码智能体的可视化指挥中心（上下文预算热力图 + 多 Skill 路由沙盒 + 静态/契约探针 + 隔离黄金评测 + 多轮冷热覆盖率画像）**，解决纯编辑器与终端看不见、管不住的上下文膨胀与重构漏读回归痛点。

![Skill Studio 全景工作台：多 Skill 路由沙盒、上下文预算热力图、Problems 契约审计、Markdown 源码与内置终端联动](docs/screenshots/workbench.png)

*最大化实测全景：展示多 Skill 工作区（28 个 Skill）的全局 L0 预算汇总、上下文预算热力图（Context Budget Map）、Problems 面板、源码编辑器与内置终端联动。*

> `SkillRider` 是仓库检出目录名；桌面应用名称为 **Skill Studio**。

---

## 为什么需要 Skill Studio？（核心工程价值）

维护复杂、多文件的 Skill 库时，单靠代码编辑器 + 终端存在四个典型盲区：

1. **上下文账本不可见**：500 行 `SKILL.md` 里哪个章节吃掉了 60% 的 Token？把大段表格拆到 `references/*.md` 后到底省了多少 L1 预算？
2. **多 Skill 路由边界模糊**：当工作区有二三十个 Skill 时，用户的自然语言请求会命中哪个 Skill？哪些 YAML `description` 存在触发词冲突或缺少负向排除（`不负责` / `Do not use for`）？
3. **瘦身重构后的「漏读回归」**：为了省 Token 把正文拆成按需引用后，模型在真实对话中还会主动调用 `read` 去读它吗？
4. **冷/热引用缺乏跨轮次证据**：哪些小引用文件几乎每轮必读（应当内联回 `SKILL.md` 以省去一次工具调用 RTT）？哪些引用长期 0 命中（路由条件过于隐晦或属于僵尸文档）？

Skill Studio 通过 **「图谱洞察 → 一键派发 `Pi` 修改 → 隔离回归评测与基线验收益」** 的闭环解决上述问题。

---

## 核心功能与实测界面

### 1. 上下文预算热力图（Context Budget Map）

将传统的「启发式流程图」全面升级为 **L0 / L1 / L2 渐进式披露（Progressive Disclosure）上下文账本**：

- **L0（Frontmatter 常驻预算）**：统计注入系统提示词的 YAML 元数据开销（>250 tok 自动告警）；多 Skill 工作区顶部自动汇总 `∑N skills · L0 X.Xk tok`，并支持一键 **`📋 <skills> XML`** 导出真实 `<available_skills>` 载荷。
- **L1（Body & Sections 章节热力）**：完整保留全部 `## H2` 章节，内置全圆角胶囊进度条、章节占比（`%`）与代码块开销（`code tok`），按 `Light` / `Normal` / `Heavy` / `Bloated` 四级热力着色。
- **L2（References & CLI Tools 懒加载池）**：两侧级联展示按需引用的子文档与脚本，统计延迟加载比（`% lazy`）；对代码块或 `cli:` 工具自动探测本机 `PATH` 并标注 **`✓ PATH`** 或 **`⚠ Missing PATH`**。
- **一键 `✦ Slim` 派发 `Pi`**：在重型章节或入口卡片上点击 **`✦ Slim`** / **`✦ Slim Skill`**，自动将带精确文件路径、行号和 Token 占比的重构指令填入内置 `Pi` 终端。

![上下文预算热力图与源码联动：展示 L0/L1/L2 预算胶囊、四级热力卡片、CLI PATH 探针与右侧源码定位](docs/screenshots/context-budget-map.png)

### 2. 多 Skill 触发路由沙盒（Trigger Router Sandbox）与静态/契约诊断

打开多 Skill 目录时，顶部自动展开 **`🎯 Router`（路由沙盒）**：

- **正/负向触发仿真**：输入任意真实用户请求，实时计算各入口 Skill 的正向命中词（`+term`）与负向排除子句惩罚（`−term`，自动识别 `不负责`、`不要用于`、`do not use` 等），展示 Top 3 得分与歧义告警（`⚠ Ambiguous top-2`）。
- **一键 `✦ Tune with Pi`**：发现路由撞车或未命中时，一键派发 `Pi` 优化候选 Skill 的 YAML `description` 边界。
- **Problems 全量静态与契约检查**：涵盖断链（`SR001`）、孤立文档（`SR101`）、循环引用（`SR201`）、缺失触发条件（`SR301`）、L0/L1/章节超重（`SR401`–`SR403`）、多 Skill 触发词冲突（`SR404`）、**CLI 命令缺失系统 PATH（`SR501`）** 以及 **`<available_skills>` YAML 契约缺失（`SR502`）**，每项均支持 **`✦ Fix with Pi`**。

![多 Skill 触发路由沙盒与 Problems 诊断面板：模拟用户请求路由得分、展示 SR001-SR502 诊断与一键修复](docs/screenshots/router-and-problems.png)

### 3. 隔离黄金断言评测（`▶ Eval with Pi`）、会话基线（`BASE`）与多轮冷热画像

无需重启应用、不向模型泄露必读文件名，点击右上角 **`▶ Eval with Pi`** 即可启动独立的 `Pi` 回归验证：

- **三态可信判定（`✓ PASS` / `× FAIL` / `◌ INCONCLUSIVE`）**：
  - 自动读取或生成 `.skillrider-eval.json` 黄金断言用例，通过 `--no-session` 与独立单次运行隔离历史上下文；
  - 仅将成功执行完毕的 `read` 工具调用计入必读证据（`must_read`）；若运行被取消、连接异常或未产生轨迹，标记为琥珀色 **`◌ INCONCLUSIVE`（未判定）**，绝不污染统计或误报通过。
- **跨轮次命中率画像（`.skillrider-profile.json`）**：
  - 顶部显示有效运行轮数 **`📊 N runs ×`**，并在每张 `REFERENCE` 卡片底部标注真实命中率 `Hit H/R (P%)`；
  - 对高频必读的小文件自动提示 **`🔥 H/R · ✦ Inline`**（一键内联回主文档省去工具 RTT），对长期 0 命中的引用提示 **`❄ 0/R · ✦ Prune`**（一键强化路由条件或清理归档）。
- **双基线收益对比（Session `BASE` + Git `HEAD`）**：
  - 打开工作区或首次派发 `Pi` 时自动拍摄内存快照（`📷 Base` / `📷 Reset Base*`），即使在非 Git 目录下也能实时显示本轮瘦身净收益（如 `BASE -517 -65%`）与诊断消除数（`BASE -N issues`）。

![隔离黄金评测与多轮冷热画像：展示 BASE 瘦身净差值、▶ Eval with Pi ✓ PASS 判定、🔥 4/4 · ✦ Inline 高频引用建议与内置 Pi 终端实测](docs/screenshots/eval-and-pi-trace.png)

### 4. 引用关系图（Reference Graph）与 Markdown 渲染预览

切换到 **Reference Graph** 可从全局视角审视 Skill、参考文档、脚本与缺失引用之间的拓扑结构：

- 支持按 **Direct（直接依赖）**、**Recursive（递归依赖）**、**All（全部文件）** 过滤，或聚焦选中节点及其邻域。
- 支持框选、多选拖拽、自动布局重置、`Ctrl/Cmd+Z` 撤销移动，以及布局 JSON 的导入导出。
- 右侧编辑器支持 `Ctrl/Cmd+Shift+V` 一键在 Markdown 源码与渲染预览之间切换。

![引用关系图与 Markdown 渲染预览：展示多 Skill 引用拓扑与右侧 Markdown 实时渲染预览](docs/screenshots/reference-graph.png)

---

## 快速开始

### 环境要求与构建

项目通过 [`rust-toolchain.toml`](rust-toolchain.toml) 固定 Rust **1.95.0**。Windows 需 MSVC C++ 生成工具与 Windows SDK；macOS 需 Xcode Command Line Tools。

```sh
# 运行全部单元测试（115 项测试）
cargo test --locked

# 构建 Release 版本
cargo build --release --locked
```

Windows 下若需使用内置终端与 `Pi Trace`，请在运行前准备 ConPTY 运行时（将 `conpty.dll` 与 `OpenConsole.exe` 置于可执行文件同目录）：

```sh
python tools/prepare_conpty.py --profile debug
python tools/prepare_conpty.py --profile release
```

### 启动并打开工作区

```sh
# 直接启动，或通过 --workspace 指定 Skill 目录
cargo run --release --locked -- --workspace examples/skillrider-smoke
```

也可以直接打开本机多 Skill 目录（例如 `~/.agents/skills`）以体验多 Skill L0 汇总与路由沙盒。需要指定自定义 `Pi` 启动脚本时，可设置环境变量 `SKILLRIDER_PI_LAUNCHER`。

---

## 诊断规则速查表（`SR001` – `SR502`）

| 规则代码 | 级别 | 检查内容 | 一键动作 |
| --- | --- | --- | --- |
| `SR001` | Error | Markdown 链接或引用指向不存在的本地文件（断链） | `✦ Fix with Pi` |
| `SR002` | Warning | 工作区扫描警告（如超大文件或非 UTF-8 跳过） | 定位查看 |
| `SR101` | Hint | 工作区内未被任何入口 Skill 直接或间接引用的孤立文档 | `✦ Fix with Pi` |
| `SR201` | Warning | 文档引用链存在循环依赖 | `✦ Fix with Pi` |
| `SR301` | Warning | 入口 `SKILL.md` 缺少明确的触发条件描述 | `✦ Fix with Pi` |
| `SR401` | Warning | L0 YAML Frontmatter 超过 250 tokens，挤占常驻系统提示词 | `✦ Fix with Pi` |
| `SR402` | Warning | L1 `SKILL.md` 正文超过 2,500 tokens，建议渐进式披露拆分 | `✦ Fix with Pi` |
| `SR403` | Hint | 单个内联 `## H2` 章节超过 600 tokens 且未拆分外部 `references/*.md` | `✦ Slim` / `✦ Fix` |
| `SR404` | Warning | 多个入口 Skill 的触发关键词高度重合，存在路由歧义风险 | `✦ Fix with Pi` |
| `SR501` | Warning | 代码块或 `cli:` 标记调用的外部 CLI 可执行文件不在系统 `PATH` 中 | `✦ Fix with Pi` |
| `SR502` | Error | 入口 `SKILL.md` 缺少 `<available_skills>` 必需的 YAML `name` 或 `description` | `✦ Fix with Pi` |

---

## 快捷键

| 操作 | Windows | macOS |
| --- | --- | --- |
| 命令面板 | `Ctrl+Shift+P` | `Cmd+Shift+P` |
| 保存文档 | `Ctrl+S` | `Cmd+S` |
| 文档内查找 / 替换 | `Ctrl+F` | `Cmd+F` |
| 关闭当前标签 | `Ctrl+W` | `Cmd+W` |
| 切换 Markdown 渲染预览 | `Ctrl+Shift+V` | `Cmd+Shift+V` |
| 显示 / 隐藏内置终端 | `` Ctrl+` `` | `` Ctrl+` `` |
| 撤销依赖图节点移动 | `Ctrl+Z` | `Cmd+Z` |

---

## 项目目录结构

- [`gpui/src/`](gpui/src/)：GPUI 桌面端核心源码
  - `core.rs` / `flow.rs` / `meaning.rs`：工作区扫描、Token 估算、L0/L1/L2 预算建模与章节语义提取
  - `baseline.rs`：会话快照基线（`Baseline`）、多 Skill 路由评分器、`<available_skills>` XML 生成器、黄金断言（`EvalCase`）与多轮命中画像（`TraceProfile`）
  - `diagnostics.rs`：`SR001`–`SR502` 静态架构审计与 CLI `PATH` / YAML 契约探针
  - `ui/graph/flow.rs` & `ui/graph.rs`：上下文预算热力图、引用关系图与顶部沙盒/评测控制栏
  - `ui/pi_trace.rs` & `ui/pi_trace_bridge.ts`：UDP 实时事件桥接、工具调用追踪与运行结算器
- [`gpui/vendor/portable-pty/`](gpui/vendor/portable-pty/)：内置终端使用的本地 PTY 依赖
- [`examples/`](examples/)：用于冒烟验证与功能体验的示例 Skill 工作区
- [`tools/`](tools/)：Windows ConPTY 运行时准备与打包辅助脚本
