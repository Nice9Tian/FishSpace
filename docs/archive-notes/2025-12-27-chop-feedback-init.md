---
title: "CHOP 反馈闭环初始化与鱼群寻路设计笔记"
category: "td-architecture"
status: "archived-from-google-docs"
created: "2025-12-27"
migrated: "2026-12-31"
original_google_doc_id: "1vQ1SuvLZIHULzhjojFqdCG0VPRlBv9chg8Ps8aaKEuc"
original_google_doc_title: "初始化阶段 首先我需要一个CHOP-Patten，把他命名为Random..."
---

# CHOP 反馈闭环初始化与鱼群寻路设计笔记

> 本文档由原 Google Docs（`初始化阶段 首先我需要一个CHOP-Patten，把他命名为Random...`，创建于 `2025-12-27`）完整迁移归档至 `FishSpace` 仓库，保持单一真相源。

这是一个非常棒的 TouchDesigner 粒子/Boid 行为逻辑设计。你清晰地定义了“初始化”和“运行”两个阶段，并且逻辑上包含了目标寻路 (Seek)、到达检测 (Arrival) 和 逃逸/避障 (Flee) 行为。为了实现你的需求，我们需要构建一个带有反馈循环 (Feedback Loop) 的 CHOP 系统。因为“当鱼到达目标点时更新目标”以及“当前位置基于上一帧位置”都意味着下一帧的状态依赖于上一帧。以下是具体的实现方案和 Python 代码建议：

### 1. 系统架构概览

为了让系统运行，我们需要两个核心的闭环（Feedback）：

1. 位置闭环：Fish_loc (计算出的新位置) -> Feedback -> 下一帧的输入。

2. 目标/种子闭环：Seed_Channel (当前每个鱼的目标种子) -> Script CHOP (判断到达后+1) -> Feedback -> Noise CHOP (生成 Target) -> 回到 Script CHOP。

### 2. 初始化阶段 (详细设置)

根据你的描述，我们需要稍作调整以支持“每条鱼独立更新目标”。标准的 Pattern CHOP 是生成静态数组的，要让每条鱼有不同的目标且能独立更新，使用 Noise CHOP 配合 Seed 通道 更合适。

- Fish_Count (Constant CHOP): 建立一个名为 count 的通道，值为鱼的数量（例如 10）。这将用于驱动所有 CHOP 的长度。

- Fish_Seeds (Feedback CHOP):这是存储每条鱼当前“目标种子”的地方。初始化为 0。连接逻辑：它的输入将来自 Fish_loc 脚本计算出的 next_seeds 通道。

- Fish_target (Noise CHOP):输入：连接 Fish_Seeds。设置：将 Type 设为 Random (GPU) 或 Random。逻辑：当某条鱼的 Seed 值（由脚本控制）改变时，Noise CHOP 会为该鱼索引位置生成新的 X, Y, Z 值。这将作为所有鱼的目标容器。

- Fish_Speed (Noise CHOP):生成随机的速度系数，用于每条鱼。

- Fish_Last (Feedback CHOP):用于存储上一帧鱼的位置。初始化为 Fish_Both (初始出生点)。

### 3. 运行阶段 (Fish_loc Script CHOP 核心)

这是整个系统的大脑。我们将使用 Python 来实现你描述的：移动、到达检测、更新 Seed、以及逃逸逻辑。Fish_loc Script CHOP 设置：

- Inputs:Input 0: Fish_Last (上一帧位置, 3个通道 tx, ty, tz)Input 1: Fish_target (当前目标位置, 3个通道 tx, ty, tz)Input 2: Fish_Seeds (当前种子值, 1个通道 seed)Input 3: Fish_Speed (速度系数, 1个通道)

- Parameters (自定义参数):Arrive Threshold: 到达判定距离 (例如 0.1)Escape Pos: 逃逸力场中心 (XYZ)Escape Radius: 逃逸触发半径Escape Force: 逃逸力度Max Speed: 基础移动速度Python 代码 (OnCook):

```python
import math

def onCook(scriptOp):
   scriptOp.clear()
   
   # 1. 获取输入数据
   in_pos = scriptOp.inputs[0]    # 上一帧位置
   in_target = scriptOp.inputs[1] # 当前目标
   in_seeds = scriptOp.inputs[2]  # 当前种子
   in_speed = scriptOp.inputs[3]  # 速度系数
   
   num_fish = in_pos.numSamples
   
   # 2. 准备输出通道
   # 位置输出 (tx, ty, tz)
   out_tx = scriptOp.appendChan('tx')
   out_ty = scriptOp.appendChan('ty')
   out_tz = scriptOp.appendChan('tz')
   
   # 种子输出 (next_seed) - 连接回 Feedback 来更新目标
   out_seed = scriptOp.appendChan('seed')
   
   # 3. 获取参数
   arrive_thresh = scriptOp.par.value0 if hasattr(scriptOp.par, 'value0') else 0.1
   escape_pos = tdu.Vector(0, 0, 0) # 假设力场在原点，或从参数读取
   escape_radius = 2.0
   dt = 1.0 / scriptOp.time.rate # 帧时间 delta
   
   # 4. 遍历每一条鱼进行计算
   for i in range(num_fish):
       # --- 读取当前状态 ---
       p = tdu.Vector(in_pos['tx'][i], in_pos['ty'][i], in_pos['tz'][i])
       t = tdu.Vector(in_target['tx'][i], in_target['ty'][i], in_target['tz'][i])
       current_seed = in_seeds['chan1'][i] # 假设种子通道名为 chan1
       speed_val = in_speed[0][i] * 2.0 # 基础速度乘数
       
       # --- 逃逸逻辑 (Escape Logic) ---
       # 计算到力场的距离
       dist_to_danger = (p - escape_pos).length()
       
       final_target = t # 默认目标是 Fish_target
       
       # 如果进入力场范围
       if dist_to_danger < escape_radius:
           # 强制刷新目标：设为反方向
           # 你的逻辑：反方向 + 随机扰动
           flee_vec = (p - escape_pos)
           flee_vec.normalize()
           
           # 这里我们不直接修改 Target CHOP (因为它是被动的),
           # 而是临时修改这一帧的“行进方向”
           # 或者，你可以选择在这里让 seed + 1 强制换个新目标，
           # 但为了体现“反方向”，直接计算一个临时的逃逸目标点更好。
           
           # 简单的逃逸：将目标设为当前位置沿反方向延伸远处
           final_target = p + flee_vec * 5.0 
           
           # 添加扰动 (借助 Target 的随机数值作为 noise)
           perturbation = tdu.Vector(t.x, t.y, t.z)
           perturbation.normalize()
           final_target += perturbation * 0.5 # 低权重扰动
           
       # --- 移动逻辑 (Movement) ---
       # 计算方向向量
       dir_vec = final_target - p
       dist_to_target = dir_vec.length()
       
       # --- 到达检测 (Arrival Check) ---
       # 只有在非逃逸状态下才检测是否到达“正常目标”
       # 你的逻辑：到达 -> Seed + 1
       new_seed = current_seed
       
       if dist_to_target < arrive_thresh and dist_to_danger >= escape_radius:
           new_seed += 1 # 增加种子，下一帧 Noise CHOP 会生成新坐标
           
       # 计算这一帧的位移
       if dist_to_target > 0.001:
           dir_vec.normalize()
           # 简单移动：位置 += 方向 * 速度 * 时间
           new_p = p + dir_vec * speed_val * dt
       else:
           new_p = p
           
       # --- 写入输出 ---
       out_tx[i] = new_p.x
       out_ty[i] = new_p.y
       out_tz[i] = new_p.z
       out_seed[i] = new_seed
```

### 4. 连接与平滑 (Filter)

1. 闭环连接：将 Script CHOP 的 tx, ty, tz 输出连入 Null (命名为 Computed_Pos)。将 Computed_Pos 连回 Fish_Last (Feedback CHOP)。将 Script CHOP 的 seed 输出连入 Null (命名为 Next_Seeds)。将 Next_Seeds 连回 Fish_Seeds (Feedback CHOP)。

2. 平滑 (Filter)：在 Computed_Pos 之后连接一个 Filter CHOP。Type: Box 或 Gaussian。Width: 调整此数值（例如 0.5 秒）来平滑鱼的转弯，避免脚本计算出的瞬时转向过于生硬。这将作为最终渲染用的坐标数据（例如给 Geometry Instance 使用）。

### 5. 关于逃逸逻辑的优化建议

- 强制刷新目标 vs 临时逃逸：在代码中，我实现了“临时逃逸向量”。如果你希望逃逸时确实改变那个“永久目标点”，你可以通过让脚本在逃逸触发时也执行 new_seed += 1 来实现。但我建议逃逸是一种“力”，一旦离开危险区，鱼还是应该去寻找它的 Target，除非你希望它每次被吓到就换个新家。

- Fish_loc 提速：正如你提到的，Script CHOP 在鱼数量很多（几千条）时会慢。后期可以使用 GLSL TOP 来处理这些位置计算（将数据存为像素 RGBA），也就是常说的 GPGPU 粒子系统。逻辑是一模一样的，只是写在 Pixel Shader 里。你可以先用这套 CHOP 逻辑跑通原型，几十到几百条鱼的规模下，Script CHOP 的性能是完全足够的。
