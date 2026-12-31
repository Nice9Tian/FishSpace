# FishSpace

> **流れる光と鱗のきらめき** —— 基于「静止交互（Stillness-based Interaction）」的沉浸式鱼群冥想空间。  
> 人动鱼惊散，人静鱼回流环绕。本项目正在从原 TouchDesigner + GLSL 原型全面重构为**浏览器原生实时框架（WebGL2 / Three.js / Web Audio）**。

---

## 文档与知识库索引

所有设计概念、前期调研、原 Google Docs 笔记、TouchDesigner 架构规格与重构方案已统一收拢至本仓库（单一真相源）：

### 核心文档（`docs/`）
1. [00-concept-and-space.md](docs/00-concept-and-space.md) — 项目概念、静止交互理论依据与沉浸式球舱空间设计
2. [01-research-notes.md](docs/01-research-notes.md) — 前期调研笔记（冥想流派、交互艺术与游戏先例、技术选型）
3. [02-td-pipeline-spec.md](docs/02-td-pipeline-spec.md) — 原 TouchDesigner 终版管线规格（`N×4` 状态纹理、射线求交、非对称 `Lag`、景深与 A/B 线合流原则）
4. [03-shader-audit.md](docs/03-shader-audit.md) — 原 `FishGLSL` 代码审计报告（4 个已确认 Bug 与 $O(N^2)$ 性能瓶颈清单）
5. [04-web-refactor-roadmap.md](docs/04-web-refactor-roadmap.md) — 摆脱 TouchDesigner 的浏览器框架重构技术路线与分阶段里程碑

### 原始迁移笔记归档（`docs/archive-notes/`）
完整迁移自原 Google Docs 的 6 篇过程设计文档（保留原始创作脉络，统一为 Markdown + YAML Frontmatter）：
- [2025-12-24-td-fish-physics-guide.md](docs/archive-notes/2025-12-24-td-fish-physics-guide.md) — TouchDesigner 鱼类物理仿真系统指南
- [2025-12-27-chop-feedback-init.md](docs/archive-notes/2025-12-27-chop-feedback-init.md) — CHOP 反馈闭环初始化与鱼群寻路设计笔记
- [2025-12-27-why-glsl-two-texture-loop.md](docs/archive-notes/2025-12-27-why-glsl-two-texture-loop.md) — 转向 GLSL TOP 双纹理闭环架构设计笔记
- [2025-12-28-fish-motion-glsl-draft.md](docs/archive-notes/2025-12-28-fish-motion-glsl-draft.md) — 鱼群运动逻辑与 GLSL 初版状态机草稿
- [2026-01-14-stillness-meditation-interaction.md](docs/archive-notes/2026-01-14-stillness-meditation-interaction.md) — 静止交互与冥想空间调研笔记
- [2026-02-18-research-proposal-immersive-space.md](docs/archive-notes/2026-02-18-research-proposal-immersive-space.md) — 研究计划书：多感官沉浸式空间设计与情绪调节机制的研究

### 旧版参考源码（`reference/td-legacy/`）
- [glsl1_pixel.frag](reference/td-legacy/glsl1_pixel.frag) — 原 `FishGLSL` 最新提交（`999d6ca`）只读参考副本，用于浏览器重构逐项对照与修复验证。
