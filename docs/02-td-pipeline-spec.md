---
title: "TouchDesigner 终版管线规格说明（迁移基准）"
category: "architecture"
status: "active"
updated: "2026-12-31"
sources:
  - "/opt/fish-archive/TOE_EVOLUTION_HISTORY.md"
  - "docs/archive-notes/2025-12-27-why-glsl-two-texture-loop.md"
  - "docs/archive-notes/2025-12-28-fish-motion-glsl-draft.md"
  - "reference/td-legacy/glsl1_pixel.frag"
---

# TouchDesigner 终版管线规格说明（迁移基准）

> 本文档从原始 7 个月、200 个 `.toe` 工程的演进中提炼出**需要迁移到浏览器框架的核心算法与数据流规格**，不再保留 TD 节点的琐碎操作细节。

---

## 1. 核心数据架构：`N × 4` 浮点状态纹理

原 TouchDesigner 工程采用单张 `N × 4` 的 `RGBA32F` 浮点纹理（宽度 `N = fish_count`，高度 `4` 行）配合 Feedback 乒乓缓冲实现 GPU 状态机：

| 行号 (`row`) | 语义 | 通道定义 (`R, G, B, A`) | 浏览器重构对应物 |
| :--- | :--- | :--- | :--- |
| `Row 0` | 目标位置 (`Fish_Target`) | `xyz` = 当前巡游/逃逸目标坐标，`w` = `1.0` | Simulation Buffer / Texture `target` |
| `Row 1` | 标量状态 (`Fish_Speed`) | `r` = 当前速度 `pSpeed`，`g` = 目标速度 `tSpeed`，`b` = 惊吓度 `panic ∈ [0,1]`，`a` = `1.0` | Simulation Buffer / Texture `state` |
| `Row 2` | 运动向量 (`Fish_Vec`) | `xyz` = 当前速度向量（含方向与速率），`w` = `1.0` | Simulation Buffer / Texture `velocity` |
| `Row 3` | 世界坐标 (`Fish_Loc`) | `xyz` = 当前三维位置，`w` = `1.0` | Simulation Buffer / Texture `position` |

> **初始化约定**：首帧输入 `N × 2` 纹理（Row 0 为初始目标，Row 1 为初始位置），由 `setupData()` 展开为完整的 `N × 4` 初始状态。

---

## 2. 四个必须保留并移植的关键模块

### 2.1 三维空间坐标映射（原 `script3_callbacks` / `cal_space_loc`）
- 将 2D 交互输入（摄像头人体质心或鼠标/触控 NDC 坐标 `[-1, 1]`）通过相机的 `worldTransform * projectionInverse` 转为世界空间射线 `ray_origin + t * ray_direction`。
- 与水平交互平面 `y = -0.8` 求交，得到世界空间交互中心 `Actor.xyz`（`uActor.rgb`）。
- **Web 对应**：Three.js `Raycaster.setFromCamera(ndc, camera)` 与 `THREE.Plane(new THREE.Vector3(0, 1, 0), 0.8)` 求交。

### 2.2 「动散静聚」非对称阻尼管线（原 B 线 `前后.toe` / `白色小人.toe`）
原始 TD 信号链：
1. `bodytrack1` 提取人物 `bbox:u, v` 位置。
2. `slope1` 计算瞬时速度/加速度 → `abs(dx) + abs(dy)` → `filter1` 低通平滑，得到动作烈度 `motion`。
3. `script1_callbacks` 将动作烈度分档映射为目标斥力半径 `targetR`：
   - 静止（`motion ≤ 300`）：`targetR = 0.0`
   - 移动（`300 ~ 3000+`）：阶梯映射至 `0.2 ~ 1.0`
4. **`lag1(attack = 0.2s, release = 5.0s)`**：
   - 半径增大（人开始动）：时间常数 `0.2s`，鱼群立刻惊散。
   - 半径减小（人停下静止）：时间常数 `5.0s`，斥力缓慢退去，约 5~30 秒后鱼群自然回流环绕。
5. 低于 `0.05` 截断归零，写入 `uActor.w`（`actorR`）。

- **Web 对应**：纯 TypeScript 一阶非对称指数滤波器：
  ```ts
  const tau = targetR > currentR ? 0.2 : 5.0;
  const alpha = 1 - Math.exp(-dt / tau);
  currentR += (targetR - currentR) * alpha;
  if (currentR < 0.05 && targetR === 0) currentR = 0;
  ```

### 2.3 无死锁鱼体朝向解算（原 `cal_r` v2）
- 早期四元数插值存在万向节/翻转抖动；终版改为由前方向量 `forward = normalize(velocity)` 与世界 `globalUp = (0, 1, 0)` 叉乘构造正交基 `[forward, realUp, side]`，并在 `length(side) < 0.001` 时做垂直奇异点兜底保护。
- **Web 对应**：直接放进 **Vertex Shader** 里用实例速度向量实时构造 3×3 正交旋转矩阵，完全省去 CPU 端逐条鱼算欧拉角的开销，同时叠加程序化鱼尾正弦摆动（频率随 `pSpeed` 变化）。

### 2.4 水下景深衰减（原 `depth1 + level1 + matte1`）
- 按相机空间深度将鱼体亮度与透明度平滑融合进深海蓝背景（`RGB(0, 0.182, 0.351)`），近处清晰、远处朦胧。
- **Web 对应**：Fragment Shader 内置指数/线性雾效（`FogExp2`）+ 菲涅耳鳞片边缘高光，零额外 RenderPass 开销。

---

## 3. 原工程 A/B 线历史分叉对照（合流原则）

原 TouchDesigner 归档存在 2026-01-01 微信外发导致的双线分叉，**浏览器重构直接取两者精华合流**：

| 特性 | A 线 (`鱼躲避.toe`) | B 线 (`白色小人.toe`) | 浏览器重构取舍 |
| :--- | :--- | :--- | :--- |
| 物理 Shader | 最新 `999d6ca`（无 `uL` 依赖、按质量算动态到达阈值） | 旧版 `bebeb3a`（依赖外部 `uL`） | **采用 A 线逻辑并修复全部 4 个 Bug** |
| 鱼群规模 | 6,000 条 | 1,500 条 | **通过空间哈希/Compute 稳定支持 3,000–10,000 条 60fps** |
| 静止交互管线 | 无（静态 `Actor.r = 0`） | 完整 `bodytrack1 + lag1(0.2s/5s)` | **完整迁移 B 线非对称阻尼，并支持摄像头/鼠标双模式** |
| 视觉与景深 | 单层浅蓝背景 | 深海蓝景深衰减 + `man.obj` | **升级深海光影、鳞片着色与可选抽象人影** |
