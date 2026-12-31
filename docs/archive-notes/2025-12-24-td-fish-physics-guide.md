---
title: "TouchDesigner 鱼类物理仿真系统指南"
category: "td-physics"
status: "archived-from-google-docs"
created: "2025-12-24"
migrated: "2026-12-31"
original_google_doc_id: "1vldMnphmh9FSjTExezo_dWUab6jpviwCJiXJixQxSuU"
original_google_doc_title: "TouchDesigner 鱼类物理仿真系统指南"
---

# TouchDesigner 鱼类物理仿真系统指南

> 本文档由原 Google Docs（`TouchDesigner 鱼类物理仿真系统指南`，创建于 `2025-12-24`）完整迁移归档至 `FishSpace` 仓库，保持单一真相源。

这种方案是完全可行的，而且非常符合 TouchDesigner 物理系统的设计逻辑。通过将 Actor COMP 作为鱼的物理主体，并配合多个 Force COMP 分别实现全局环境力和局部动力，可以模拟出非常自然的游泳行为。以下是根据资料整理的具体实现细节和可行性分析：

### 1. Actor COMP：作为鱼的物理主体与推进力载体

- 物理性质： 你需要将鱼的模型关联到 Actor COMP，并将其 Kinematic State（运动状态） 设置为 Dynamic（动态），这样它才能响应各种力的驱动并产生位移 1, 2。

- 添加“推力”： 你可以在 Actor COMP 的 Forces（力） 参数页中引用专门为其创建的 Force COMP 3。

- 持续动力： 如果你想模拟鱼持续摆尾前进，可以使用 Force COMP 的 Active Force（主动力）。这种力会随时间持续施加，产生加速度 4。

- 爆发动力： 如果你想模拟鱼突然受惊冲刺，可以利用 Force COMP 的 Impulse Force（冲力）。这种力是瞬间施加的（通常仅持续一帧），能让鱼产生即时的速度突变 5, 6。

### 2. Force COMP：控制吸引与逃逸（力场逻辑）

- 力场模拟（基于 Nvidia Flex）： 如果你使用 Nvidia Flex Solver，Force COMP 提供了专门的 Force Field（力场） 页面，非常适合处理这类交互 7, 8。

- 吸引（食饵/聚集）： 将力场的 Strength（强度） 设置为负值，它会产生向心的吸引力，模拟鱼群向食物或同伴聚集的行为 8。

- 逃逸（天敌/避障）： 将 Strength（强度） 设置为正值，它会产生离心的排斥力，模拟鱼类遇到障碍物或掠食者时的逃逸反应 8。

- 范围控制： 你可以通过 Radius（半径） 参数定义吸引或排斥的有效范围，并通过 Linear Falloff（线性衰减） 让受力程度随距离增加而自然减弱 9。

### 3. 系统集成建议

- 全局力与局部力的区分：

- 将控制“吸引和逃逸”的 Force COMP 引用在 Solver COMP（仿真器） 的 Global Forces（全局力） 列表中，这样力场会对仿真世界里的所有鱼生效 4, 10。

- 将控制“自身推力”的 Force COMP 仅引用在特定鱼的 Actor COMP 的 Forces 列表中，实现个体差异化的动力控制 3, 4。

- 必要的前置组件： 整个方案必须在一个 Bullet Solver COMP（用于刚体模拟）或 Nvidia Flex Solver COMP（用于粒子/流体模拟）的环境下运行，作为这些力和 Actor 交互的“物理世界” 1, 11, 12。总结：这种组合方式非常高效。Actor COMP 负责鱼的“身体”和“内部推力”，而 Force COMP 负责“外部环境交互”。比喻：这就像在给鱼装上内部引擎（Actor + 局部力）的同时，又在水里放了隐形的磁铁（全局力场）。引擎让鱼能主动向前游动，而磁铁则根据正负极性（强度正负）决定它们是被吸向某个目标，还是被迅速弹开。
