---
title: "浏览器框架重构技术路线（摆脱 TouchDesigner）"
category: "roadmap"
status: "draft"
updated: "2026-12-31"
sources:
  - "docs/02-td-pipeline-spec.md"
  - "docs/03-shader-audit.md"
---

# 浏览器框架重构技术路线（摆脱 TouchDesigner）

> **核心目标**：完全脱离 TouchDesigner 商业授权与单机 Windows/NVIDIA Maxine 绑定，在现代浏览器中以 **60fps 实时运行、跨平台零安装访问、代码模块化可维护** 的形式重构 FishSpace，并补齐视觉光影质感与程序化声景。

---

## 1. TouchDesigner → 浏览器技术栈映射

| 原 TouchDesigner 模块 | 浏览器框架替代方案 | 说明 |
| :--- | :--- | :--- |
| `GLSL TOP` + `Feedback TOP` (`N×4`) | **WebGL2 MRT Ping-Pong FBO**（或 **WebGPU Compute Shader**） | 首版优先 WebGL2（兼容全平台桌面/移动浏览器），用 4 张 `RGBA32F` 纹理 + MRT 单 Pass 更新全部状态 |
| `cal_r` Python 正交矩阵 + `GEO Instancing` | **Three.js `InstancedMesh` + 自定义 Vertex Shader** | 旋转矩阵与正弦摆尾全在 GPU Vertex Shader 完成，零 CPU 回读 |
| `bodytrack1` (NVIDIA Maxine) | **双输入感知层**：鼠标/触控（默认） + **摄像头光流 / MediaPipe Pose（可选开启）** | 无需 NVIDIA 专有 SDK；光流像素运动量对“坐姿微动/呼吸”比骨架框更灵敏 |
| `slope1 + script1 + lag1(0.2s/5s)` | **TypeScript `StillnessTracker` 模块** | 精确复现非对称指数阻尼（惊散快、平复慢），额外输出 `stillnessDuration` 供视听渐进奖励 |
| `depth1 + level1 + matte1` | **Fragment Shader 指数深度雾 + 鳞片菲涅耳高光 + 水下焦散光斑** | 呼应作品标题「流れる光と鱗のきらめき」，显著提升美学完成度 |
| *(原工程缺失)* 声音冥想反馈 | **Web Audio API 程序化声景引擎** | 动时水流扰动与低频涟漪增强；静时渐变为 5–6 次/分钟呼吸律动环境音 |

---

## 2. 推荐前端工程结构（下一步实现时启用）

采用 **Vite + TypeScript + Three.js**（无重型 UI 框架依赖，首屏轻量）：

```text
FishSpace/
├── docs/                           # 统一知识库与规格文档（本阶段已完成）
├── reference/td-legacy/            # 原 TD 参考着色器（只读留档）
├── src/
│   ├── main.ts                     # 应用入口、循环调度与 Debug HUD
│   ├── simulation/
│   │   ├── FishSimulation.ts       # WebGL2 MRT Ping-Pong 仿真器
│   │   └── shaders/
│   │       ├── init.frag           # 初始状态生成
│   │       └── step.frag           # 修复全部 4 个 Bug 后的鱼群物理着色器
│   ├── rendering/
│   │   ├── FishRenderer.ts         # InstancedMesh + 鱼体几何 + 自定义材质
│   │   ├── Environment.ts          # 深海雾效、水下焦散、可选抽象人影/光环
│   │   └── shaders/
│   │       ├── fish.vert           # GPU 正交朝向 + 速度驱动摆尾动画
│   │       └── fish.frag           # 鳞片光感、景深衰减、受惊微光
│   ├── interaction/
│   │   ├── StillnessTracker.ts     # 动散静聚非对称阻尼状态机
│   │   ├── PointerInput.ts         # 鼠标/触控射线求交（零权限默认可用）
│   │   └── CameraMotionInput.ts    # 摄像头帧差/光流静止检测（可选开启）
│   └── audio/
│       └── AmbientAudio.ts         # Web Audio 呼吸节律与水流环境音
└── index.html
```

---

## 3. 分阶段里程碑

1. **Milestone 0（当前）**：工作区清理 + 谷歌云端 6 篇笔记拉取归档 + 统一 Markdown 知识库落地。
2. **Milestone 1（核心仿真闭环）**：搭建 Vite + Three.js 骨架，跑通 WebGL2 MRT 鱼群仿真（修复 NaN 避障、冻结速度、随机种子不同步、`uMass` 纹理化），实现鼠标驱动的「动散静聚」60fps Demo。
3. **Milestone 2（视觉与光影升级）**：替换高饱和占位鱼体，加入 GPU 摆尾、鳞片菲涅耳高光、深海景深雾效与水下光斑，匹配「流れる光と鱗のきらめき」气质。
4. **Milestone 3（真实静止交互 + 声景）**：接入浏览器摄像头无穿戴静止检测（兼容坐姿微动）与 Web Audio 动态冥想声景；提供全屏展陈模式与参数调试面板。
