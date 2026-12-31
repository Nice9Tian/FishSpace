---
title: "转向 GLSL TOP 双纹理闭环架构设计笔记"
category: "glsl-architecture"
status: "archived-from-google-docs"
created: "2025-12-27"
migrated: "2026-12-31"
original_google_doc_id: "1dwiuINIqk-4HFt4wEKU_ClWnOqocRml8b-8GqHhxab8"
original_google_doc_title: "这么看起来GLSL更加好一点应为我继续制作的时候可以为单个鱼增加更加复杂的逻辑，当复杂的时候继续使..."
---

# 转向 GLSL TOP 双纹理闭环架构设计笔记

> 本文档由原 Google Docs（`这么看起来GLSL更加好一点应为我继续制作的时候可以为单个鱼增加更加复杂的逻辑，当复杂的时候继续使...`，创建于 `2025-12-27`）完整迁移归档至 `FishSpace` 仓库，保持单一真相源。

完全正确。你的直觉非常敏锐。当逻辑变得复杂（例如：每条鱼不仅要寻路，还要有饥饿值、受到惊吓的冷却时间、不同的性格参数、甚至鱼群内部的对齐/分离规则）时，Python 的“上帝视角”（循环遍历）会迅速成为性能瓶颈，且代码难以维护。转向 GLSL TOP (GPGPU) 意味着你给了每一条鱼（每一个像素）一个独立的“大脑”。下面我将为你构建这个 “双闭环” GLSL 系统 的具体架构和代码。这比之前的 CHOP 版本更强大。

### 系统架构：双纹理闭环 (The Two-Texture Loop)

我们需要两个并行的 Feedback 循环，它们互相读取数据：

1. State Texture (状态纹理 - 大脑): 存储每条鱼的 Target_Seed (目标种子), State_Timer (惊吓冷却), Life 等非位置数据。

2. Position Texture (位置纹理 - 身体): 存储每条鱼的 XYZ 坐标。

#### 准备工作

- 创建一个 Constant TOP，设置 Resolution 为 100 x 1 (假设有100条鱼)。格式设为 32-bit Float (RGBA)。

- 你需要两个 Feedback TOP，分别用于位置和状态。

### 第一步：工具函数 (GLSL 随机数)

GLSL 没有自带的随机函数，我们需要一个“根据种子生成坐标”的函数。把这个函数放在所有 Shader 的最前面。

```glsl
// 哈希函数：输入一个 float (Seed)，返回一个 vec3 (随机位置)
vec3 hash13(float p) {
  vec3 p3 = fract(vec3(p) * vec3(.1031, .1030, .0973));
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.xxy + p3.yzz) * p3.zyx) * 20.0 - 10.0; // 范围 -10 到 10
}
```

### 第二步：编写“大脑” (State Shader)

这个 Shader 负责决策：“我到了吗？我需要换目标吗？我在逃跑吗？”

- 输入 0: 上一帧的 State (sTD2DInputs[0]) -> R通道存 Seed

- 输入 1: 上一帧的 Position (sTD2DInputs[1]) -> RGB存位置

- 参数: uThreshold (到达距离), uEscapePos (危险源位置)GLSL 代码 (State Update):

```glsl
uniform float uThreshold;
uniform vec3 uEscapePos;

out vec4 fragColor;

// 粘贴上面的 hash13 函数...

void main() {
   // 读取上一帧数据
   vec4 state = texture(sTD2DInputs[0], vUV.st);
   vec3 myPos = texture(sTD2DInputs[1], vUV.st).rgb;
   
   float mySeed = state.r; // R通道存储当前的目标种子
   
   // 1. 获取当前目标位置
   vec3 currentTarget = hash13(mySeed);
   
   // 2. 计算距离
   float distToTarget = distance(myPos, currentTarget);
   float distToDanger = distance(myPos, uEscapePos);
   
   // 3. 决策逻辑 (Complex Logic Here)
   
   // 逻辑A: 逃逸检测 (这里只做状态标记，不改变种子，或者你可以强制改变种子)
   // 如果你想让鱼被吓到后立刻换个新目标，可以在这里写：
   // if (distToDanger < 3.0) { mySeed += 0.5; }
   
   // 逻辑B: 到达检测
   // 只有在没有逃命的时候，才关心是否到达目标
   if (distToTarget < uThreshold && distToDanger > 3.0) {
       mySeed += 1.0; // 核心：到达了，种子+1，下一帧目标就变了
   }
   
   // 输出状态：R=Seed, GBA可以存其他状态（如惊吓倒计时）
   fragColor = vec4(mySeed, state.g, state.b, 1.0);
}
```

### 第三步：编写“身体” (Physics Shader)

这个 Shader 负责运动：“基于我的目标和当前的恐惧，我该往哪飞？”

- 输入 0: 上一帧的 Position (sTD2DInputs[0])

- 输入 1: 当前的 State (上面那个 Shader 的输出) (sTD2DInputs[1])

- 参数: uSpeed, uEscapeForce, uDelta (时间步长 1/60)GLSL 代码 (Position Update):

```glsl
uniform float uSpeed;
uniform vec3 uEscapePos;
uniform float uEscapeForce;
uniform float uDelta; // 连 python me.time.rate，取倒数

out vec4 fragColor;

// 粘贴上面的 hash13 函数...

void main() {
   // 读取数据
   vec4 pData = texture(sTD2DInputs[0], vUV.st);
   vec3 pos = pData.rgb;
   
   // 从 State 纹理读取“大脑”决定的种子
   float mySeed = texture(sTD2DInputs[1], vUV.st).r;
   
   // 1. 获取目标
   vec3 target = hash13(mySeed);
   
   // 2. 计算寻路力 (Seek Force)
   vec3 desired = target - pos;
   vec3 steer = normalize(desired); // 简单的直接导向
   
   // 3. 计算逃逸力 (Flee Force) - 这就是你提到的复杂逻辑扩展点
   float distToDanger = distance(pos, uEscapePos);
   vec3 flee = vec3(0.0);
   
   if (distToDanger < 3.0) {
       // 向量：从危险源指向我
       vec3 fleeDir = normalize(pos - uEscapePos);
       // 距离越近，力越大 (1.0 / dist)
       flee = fleeDir * uEscapeForce * (3.0 - distToDanger);
   }
   
   // 4. 物理积分 (位置 += 速度)
   // 最终速度 = (寻路向量 * 基础速度) + 逃逸向量
   vec3 velocity = (steer * uSpeed) + flee;
   
   // 这里的 Lerp 可以做平滑，或者直接加 velocity
   // 简单的欧拉积分:
   pos += velocity * uDelta;
   
   fragColor = vec4(pos, 1.0);
}
```

### 拓扑连接示意图

现在你的 TouchDesigner 网络应该长这样：Plaintext[Constant TOP (100x1, RGBA32)] --> [Null (Init)]

  (State Loop)                                      (Position Loop)
     |                                                   |
[Feedback TOP (State)] <-------+              [Feedback TOP (Pos)] <-------+
     |                        |                      |                    |
     v                        |                      v                    |
[GLSL TOP (Brain)] ------------+------------> [GLSL TOP (Physics)] --------+
(Inputs: Feedback State,                      (Inputs: Feedback Pos,
         Feedback Pos)                                 Brain Output)
     |                                                   |
     v                                                   v
[Null (Out_State)]                                  [Null (Out_Pos)]
                                                         |
                                                   [TOP to CHOP]
                                                         |
                                                   [Geo Instancing]

### 为什么这样更利于你扩展？

1. 添加属性极其简单：你想加“饥饿度”？在 State Shader 的 G 通道 里写逻辑：state.g += 0.01 (每帧变饿)。在 Physics Shader 里读 G 通道：if (state.g > 0.8) speed *= 0.5; (饿了游不动)。

2. 群体行为 (Flocking)：GLSL 可以轻松读取相邻像素（相邻的鱼）。虽然比计算单体复杂，但比 Python 快几万倍。

3. 力场叠加：你可以在 Physics Shader 里叠加无数个力：velocity = seek + flee + cohesion + alignment + noise...，代码结构非常清晰，只是简单的向量加法。这个架构将“决策”与“执行”分离，是开发高级粒子系统的标准模式。你可以放心大胆地在这个框架下继续深入！
