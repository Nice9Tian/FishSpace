---
title: "FishGLSL 着色器审计与缺陷清单"
category: "engineering-audit"
status: "active"
updated: "2026-12-31"
sources:
  - "reference/td-legacy/glsl1_pixel.frag"
---

# FishGLSL 着色器审计与缺陷清单

> 审计对象：[reference/td-legacy/glsl1_pixel.frag](../reference/td-legacy/glsl1_pixel.frag)（原 `FishGLSL` 仓库最新提交 `999d6ca`，657 行）。  
> 本文档列出原 Shader 中已确认的代码缺陷与性能瓶颈，作为浏览器框架重构时的**必修验收项**。

---

## 1. 已确认的 4 个核心缺陷

### 缺陷 1：鱼群互避逻辑产生 `NaN`（严重）
- **位置**：`glsl1_pixel.frag` 第 479–527 行。
- **现象**：`bestAvoidanceForce` 初始化为 `vec3(0.0)`，遍历邻居检测到对向接近（`cosAngle < -0.94`）时仅更新了 `bestAvoidanceDistance` 和 `foundAvoidanceTarget = true`，**从未给 `bestAvoidanceForce` 赋值**。
- **后果**：第 525 行执行 `normalize(bestAvoidanceForce)` 等价于 `normalize(vec3(0.0))`，输出 `NaN` 并污染 `newTarget`，导致触发迎面避障的鱼位置异常或消失。
- **修复方案**：计算侧向/排斥偏转向量（如基于 `cross(myMoveDir, up)` 或 `-normalize(toOtherFish)` 叠加距离权重），且在归一化前做 `length(force) > 1e-5` 保护。

### 缺陷 2：当前速度 `pSpeed` 永远冻结在初始值（严重）
- **位置**：`glsl1_pixel.frag` 第 139–140 行、第 534 行、第 621 行。
- **现象**：Row 1 写回的是 `currentSpeed`（即未修改的 `pSpeed`），而速度插值 `currentFrameSpeed = mix(pSpeed, tSpeed, 0.1)` 只在 Row 2/3 内局部计算、**从未写回 Row 1**。
- **后果**：`prevInf.r`（`pSpeed`）自初始化后永久停留在 `(minSpeed + maxSpeed) * 0.5`，所有依赖 `pSpeed` 的机制（动态感知区 `speedFactor`、转向率 `speedNorm`、跟随速度分化、受惊冲刺与减速恢复）均未能真实生效。
- **修复方案**：在更新状态缓冲区时显式写出插值后的 `currentSpeed = mix(pSpeed, targetSpeed, 1.0 - exp(-speedLerp * uDelta))`（帧率无关）。

### 缺陷 3：多行状态更新的随机种子不同步（中等）
- **位置**：`glsl1_pixel.frag` 第 84 行（`seedUV = vec2(float(row)*1.121, float(fishID)*3.323)`）及第 579 行（`uTime + float(row)`）。
- **现象**：由于把 `row` 混入了随机种子，同一帧同一条鱼在 Row 0 与 Row 1 计算 `rand(seedUV, timeSeed)` 会得到不同结果。
- **后果**：Row 0 可能触发 `safetyInterrupt` 切换局部目标，但 Row 1 未触发而保留高 `panic`；边界处 Row 2（速度）和 Row 3（位置）也可能生成不同方向的随机反弹向量。
- **修复方案**：
  1. 随机种子只依赖 `fishID` 与 `uTime`（移除 `row` 分量）；
  2. 在浏览器重构中使用 **MRT（WebGL2 Multiple Render Targets）** 或 **WebGPU Compute Shader**，每条鱼每帧只执行一次完整计算，同时写出 `target / state / velocity / position`，彻底根除多行重复计算与状态脱节。

### 缺陷 4：帧率依赖与硬编码 `uMass[10000]` Uniform 数组（中等）
- **位置**：第 12 行 `uniform float uMass[10000];`、第 601 行 `turnRate * uDelta * 60.0`、第 621 行固定 `0.1` 插值。
- **问题**：WebGL2 规范对 Fragment Shader 的 Uniform 向量数量有严格上限（常见设备为 1024–4096 `vec4`），`float uMass[10000]` 在浏览器端会直接编译失败。
- **修复方案**：将每条鱼的静态属性（质量 `mass`、体型 `scale`、个性/色相 `hue`、摆尾相位 `phase`）打包进一张静态 `RGBA32F` 属性纹理（`N × 1`）或 Storage Buffer，并用 `1 - exp(-rate * dt)` 替换固定帧步长插值。

---

## 2. 性能瓶颈：$4N^2$ 全量邻居遍历

- **现状**：原 Shader 在 Row 0 和 Row 1 各跑了 2 遍 `for (int otherFishID = 0; otherFishID < maxFish; otherFishID++)`（1 遍跟随 + 1 遍避障），每帧总计 **$4N^2$** 次纹理读取。`N = 6000` 时每帧达 `1.44 × 10^8` 次采样。
- **重构优化路径**：
  1. **首要提速（4×）**：合并为单 Pass（MRT / Compute）且跟随与避障共用同一次邻居遍历。
  2. **算法降维（$O(N^2) \to O(N \cdot k)$）**：
     - **WebGPU 方案**：用 Uniform 3D Grid + Prefix Sum / 原子计数构建空间哈希网格，每条鱼只查周围 `3×3×3` 邻格。
     - **WebGL2 方案**：对 `N ≤ 2500` 可用单 Pass 采样或固定预算随机抽样（每帧每条鱼随机抽查 `K = 64` 个邻居，实测群聚视觉效果几乎无损且帧耗恒定 $O(N \cdot K)$）。
