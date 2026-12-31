---
title: "前期调研笔记（Miro 清洗整合版）"
category: "research"
status: "active"
updated: "2026-12-31"
sources:
  - "/opt/fish-archive/04_Spatial_Design/Station_Concept_Early/miro记录.txt"
  - "docs/archive-notes/2026-01-14-stillness-meditation-interaction.md"
---

# 前期调研笔记（Miro 清洗整合版）

> 本文档整理并清洗自早期 `miro记录.txt`（原始文本含大量网页抓取碎片与重复引文，此处仅保留对本项目概念与实现有直接价值的脉络）。

---

## 1. 冥想流派与可转译的设计要素

| 流派 | 核心机制 | 可转译为交互设计的要素 |
| :--- | :--- | :--- |
| **正念冥想（Mindfulness）** | 对当下呼吸、身体感受与念头做不评判觉察 | 实时反馈身体静止度与呼吸节律，不设“失败/得分”评价 |
| **禅修（Zen / 座禅）** | 端坐不动、数息观息、只管打坐 | 强调“保持静止”本身即交互输入（Stillness-based Interaction） |
| **引导可视化（Guided Visualization）** | 借助自然意象（海面、森林、水流）诱发放松反应 | 以深海鱼群与流动光影作为自然意象载体，而非抽象几何图表 |
| **声音冥想（Sound Meditation）** | 颂钵谐振、自然环境音、双耳节拍 | 动态音景随静止时长由嘈杂过渡到缓慢平稳的呼吸律动 |
| **气功 / 动中冥想（Qigong / Tai Chi）** | 缓慢连贯动作与呼吸协同 | 区分“缓慢微动”与“急促扰动”，避免过度敏感的误惊吓 |

## 2. 交互艺术与冥想游戏先例参考

### 沉浸式空间装置
- **Refik Anadol — *Melting Memories***：脑电数据驱动大规模流体视觉，将内在神经状态外化。
- ***You Are the Ocean***：EEG 脑波实时控制数字海洋，专注/紧张时波涛汹涌，平静时海面平缓。
- ***Sonic Cradle***：以呼吸传感器驱动纯声音反馈闭环，证明声音本身即可构建深度沉浸与情绪调节。
- **Random International — *Rain Room***：传感器追踪人体位置，在人周围形成无雨干燥区，反向塑造“环境避让/包围人”的空间感知。
- **TeamLab — *Forest of Resonating Lamps* / *Resonating Microcosms* / 《花与人的森林》**：人静立时花开聚集、走动时凋谢散开，是“动散静聚”的经典空间表达。

### 静止交互独立游戏
- ***Playne: The Meditation Game***：静坐越久，荒岛越繁茂，小鸟与狐狸逐步回归。
- ***DEEP (VR)***：腹式呼吸驱动海底探索，呼吸平稳时海底明亮而富有生机。
- ***Viridi***：拒绝高频操作，只能安静观察多肉植物生长。
- ***Mountain* (David OReilly)**：旁观者禅意，长时间不干扰时生态自主演化。
- ***The Longing***：以等待与时间流逝为核心体验。

## 3. 早期技术路线探索结论

Miro 阶段曾调研过以下技术栈并作出取舍：
- **视觉与引擎**：对比了 Blender 植物生长、UE5 点云交互、Houdini 与 TouchDesigner；最终原型期选择了 TouchDesigner + GLSL TOP，但受限于闭源授权、跨平台分发困难与单机硬件依赖，**下一阶段决定重构为浏览器原生框架（WebGL2 / WebGPU）**。
- **传感方案**：从眼动、EEG 脑波、心率硬件逐步收敛到**零穿戴计算机视觉（摄像头姿态/位移/光流）**，降低公共空间接入成本；后续浏览器版可直接利用 `getUserMedia` 实现零安装体验，并保留接入心率/呼吸传感器的扩展接口。
- **音频生成**：早期调研过 MusicGen / AudioCraft / Ableton Live 生物数据映射；在浏览器框架下更适合采用 **Web Audio API 程序化环境音合成 + 分层自然采样混音**，实现零延迟、连续平滑的动静过渡。
