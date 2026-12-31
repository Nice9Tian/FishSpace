---
title: "鱼群运动逻辑与 GLSL 初版状态机草稿"
category: "glsl-draft"
status: "archived-from-google-docs"
created: "2025-12-28"
migrated: "2026-12-31"
original_google_doc_id: "1mMzcekPAJD41BRSSJIVlPq8NWbpNyptENu5u86yUcdc"
original_google_doc_title: "我打算设计一个鱼的运动逻辑请帮我完成GLSL的编写，尤其要注..."
---

# 鱼群运动逻辑与 GLSL 初版状态机草稿

> 本文档由原 Google Docs（`我打算设计一个鱼的运动逻辑请帮我完成GLSL的编写，尤其要注...`，创建于 `2025-12-28`）完整迁移归档至 `FishSpace` 仓库，保持单一真相源。

这是一段非常详细的鱼群行为模拟逻辑。根据你的需求，我为你编写了完整的 GLSL 代码。这个 GLSL Shader 的核心在于通过判断当前像素所在的行（Row）来决定执行哪一部分逻辑。同时，我实现了一个专门的随机函数子程序，以及你要求的“表盘向量 + 偏移”的碰撞反弹算法。

### 1. GLSL 代码编写 (Text DAT)

将以下代码复制到你的 GLSL TOP 中。

```glsl
// 设置输出
layout(location = 0) out vec4 fragColor;

// ----------------------------------------------------------------
// Uniforms (超参数与输入)
// ----------------------------------------------------------------
uniform float uTime;        // 对应 abs.utime (单位:秒)
uniform float uDelta;       // 对应 abs.timeStep 或 1/60 (帧间隔)
uniform vec4 uFishActor;    // 对应 Fish_Actor (力场中心/玩家位置)
uniform float uL;           // 对应 Chop-Constant 的阈值 L (判定距离)
uniform float uTurnSpeed;   // 转向平滑度 (建议值 1.0 - 5.0)
uniform vec2 uSpeedRange;   // 速度随机范围 (例如: x=0.5, y=2.0)
uniform float uFleeDist;    // 碰撞后的反弹距离 (例如: 5.0)
uniform vec4 uWorldSize;    // 世界边界 (可选，用于生成随机目标)

// ----------------------------------------------------------------
// 随机数提取亮相子程序 (Random Number Generator)
// ----------------------------------------------------------------
// 基于坐标和时间的哈希函数
float rand(vec2 co) {
   return fract(sin(dot(co.xy, vec2(12.9898, 78.233))) * 43758.5453);
}

// ----------------------------------------------------------------
// 向量旋转子程序
// ----------------------------------------------------------------
// 围绕任意轴旋转向量
vec3 rotateVector(vec3 v, vec3 axis, float angle) {
   // Rodriguez rotation formula
   return mix(dot(axis, v) * axis, v, cos(angle)) + cross(axis, v) * sin(angle);
}

// ----------------------------------------------------------------
// 主程序
// ----------------------------------------------------------------
void main() {
   // 获取分辨率信息
   vec2 res = uTD2DInfos[0].res.xy;
   // 获取当前像素的整数坐标
   ivec2 iUV = ivec2(gl_FragCoord.xy);
   
   // 确定当前是第几行 (0:Target, 1:Speed, 2:Vec, 3:Loc)
   // 假设输入纹理高度为4像素，每一行代表一个属性
   int row = iUV.y;
   int fishID = iUV.x;

   // 获取上一帧的所有属性 (通过 texelFetch 精确获取该 ID 对应的四行数据)
   vec4 prevTarget = texelFetch(sTD2DInputs[0], ivec2(fishID, 0), 0);
   vec4 prevSpeed  = texelFetch(sTD2DInputs[0], ivec2(fishID, 1), 0);
   vec4 prevVec    = texelFetch(sTD2DInputs[0], ivec2(fishID, 2), 0);
   vec4 prevLoc    = texelFetch(sTD2DInputs[0], ivec2(fishID, 3), 0);

   // 提取向量数据
   vec3 pTarget = prevTarget.rgb;
   float pSpeed = prevSpeed.r;
   vec3 pVec    = prevVec.rgb;
   vec3 pLoc    = prevLoc.rgb;
   vec3 actor   = uFishActor.rgb;

   // 计算距离
   float distToTarget = distance(pLoc, pTarget);
   float distToActor  = distance(pLoc, actor);

   // 准备随机数种子 (随时间和鱼ID变化)
   vec2 seed = vec2(float(fishID), uTime * 100.0);

   // ------------------------------------------------------------
   // 第一行: Fish_Target (更新目标)
   // ------------------------------------------------------------
   if (row == 0) {
       vec3 newTarget = pTarget;

       // 1. 碰撞检测 (Actor 接近)
       if (distToActor < uL) {
           // 计算力场中心到碰撞点的方向 (反弹基准向量)
           vec3 fleeDir = normalize(pLoc - actor + 0.0001); // 防止除零

           // --- 碰撞部分的旋转向量逻辑 ---
           // 随机一个表盘向量 (0, 360) -> 这里理解为绕基准向量的滚转角 (Roll)
           float angleDial = rand(seed + 1.0) * 360.0; // 0 ~ 360
           
           // 随机一个 +-45 的范围 -> 这里理解为偏离基准向量的开合角 (Spread)
           float angleOffset = (rand(seed + 2.0) * 90.0) - 45.0; // -45 ~ 45

           // 将角度转换为弧度
           float radDial = radians(angleDial);
           float radOffset = radians(angleOffset);

           // 构建反弹向量:
           // 1. 找一个辅助轴 (Up)
           vec3 up = vec3(0.0, 1.0, 0.0);
           if (abs(dot(up, fleeDir)) > 0.9) up = vec3(1.0, 0.0, 0.0);
           vec3 right = normalize(cross(fleeDir, up));
           vec3 finalUp = cross(right, fleeDir);

           // 2. 先让 fleeDir 偏移 angleOffset (Pitch/Spread)
           vec3 spreadVec = rotateVector(fleeDir, right, radOffset);

           // 3. 再绕原 fleeDir 旋转 angleDial (Roll/Dial)
           vec3 reboundVec = rotateVector(spreadVec, fleeDir, radDial);

           // 4. 随机反弹距离
           float distRnd = uFleeDist * (0.8 + 0.4 * rand(seed + 3.0));
           
           newTarget = pLoc + normalize(reboundVec) * distRnd;
       }
       // 2. 到达目标检测
       else if (distToTarget < uL) {
           // 使用随机数更新一个新的 Target
           vec3 randomDir = normalize(vec3(rand(seed)-0.5, rand(seed+4.0)-0.5, rand(seed+5.0)-0.5));
           newTarget = pLoc + randomDir * uFleeDist; // 或者在世界范围内随机
       }

       fragColor = vec4(newTarget, 1.0);
   }

   // ------------------------------------------------------------
   // 第二行: Fish_Speed (更新速度)
   // ------------------------------------------------------------
   else if (row == 1) {
       float newSpeed = pSpeed;

       // 无论接近 Actor 还是接近 Target，都更新速度
       if (distToTarget < uL || distToActor < uL) {
           // 使用随机数更新速度
           float t = rand(seed + 10.0);
           newSpeed = mix(uSpeedRange.x, uSpeedRange.y, t);
       }

       fragColor = vec4(newSpeed, 0.0, 0.0, 1.0);
   }

   // ------------------------------------------------------------
   // 第三行: Fish_Vec (更新方向向量)
   // ------------------------------------------------------------
   else if (row == 2) {
       // 根据 Fish_Vec, Fish_Loc, Target 组成向量
       vec3 desiredVec = normalize(pTarget - pLoc + 0.00001);
       
       // 借助 abs.utime (此处体现为 uTime 驱动的连续计算) 进行平滑
       // 公式: NewVec = normalize(mix(OldVec, DesiredVec, TurnSpeed * DeltaTime))
       vec3 newVec = normalize(mix(pVec, desiredVec, uTurnSpeed * uDelta));

       fragColor = vec4(newVec, 1.0);
   }

   // ------------------------------------------------------------
   // 第四行: Fish_Loc (更新位置)
   // ------------------------------------------------------------
   else if (row == 3) {
       // 根据速度（重复第三行逻辑计算本次瞬时方向）
       // 注意：在并行计算中，无法直接读取刚计算好的“第三行”，必须重新计算一次方向
       vec3 desiredVec = normalize(pTarget - pLoc + 0.00001);
       vec3 currentVec = normalize(mix(pVec, desiredVec, uTurnSpeed * uDelta));
       
       // 计算本次应该处于的位置
       // NewLoc = OldLoc + Dir * Speed * Time
       vec3 newLoc = pLoc + currentVec * pSpeed * uDelta;

       fragColor = vec4(newLoc, 1.0);
   }
   
   // ------------------------------------------------------------
   // 异常处理
   // ------------------------------------------------------------
   else {
       fragColor = vec4(0.0);
   }
}
```

### 2. TouchDesigner 设置要点

为了让这段代码正常工作，请确保以下设置：

1. GLSL TOP 设置:Pixel Format: 必须设为 32-bit float (RGBA)，以保证坐标精度。Resolution: N x 4 (N 是鱼的数量，高度固定为 4)。

2. Vectors Page (Uniforms):Uniform Name: uFishActor -> Value: 绑定你的 Actor 位置 (tx, ty, tz, 1)。Uniform Name: uSpeedRange -> Value: (最小速度, 最大速度, 0, 0)。Uniform Name: uWorldSize -> Value: (世界范围X, Y, Z, 0)。

3. Vectors Page / Common Page:Uniform Name: uTime -> Value: absTime.seconds。Uniform Name: uDelta -> Value: absTime.stepSeconds (通常约 0.016)。Uniform Name: uL -> Value: 引用你的 Constant CHOP 中的阈值。Uniform Name: uTurnSpeed -> Value: 2.0 (转向灵敏度)。Uniform Name: uFleeDist -> Value: 5.0 (反弹/巡游半径)。

4. Feedback 循环:确保 GLSL TOP 输出 -> Null TOP -> Feedback TOP -> Switch TOP (Input 1)。Switch TOP 的 Input 0 连接 Noise TOP (初始位置)。Switch TOP 连接到 GLSL TOP 的 Input 0。

### 3. 代码逻辑解析

- 碰撞反弹算法 (Logic 2):
我并没有简单地让鱼 180 度掉头，而是实现了你要求的“双重随机”：

1. 首先计算逃离方向 fleeDir (鱼 - Actor)。

2. rand(0, 360)：决定反弹的“滚转角”（即在逃离方向的哪个侧面反弹）。

3. rand(-45, 45)：决定反弹的“开合角”（即反弹的离散程度）。
这会产生一个自然的圆锥形散射效果，非常适合模拟受惊的鱼群。

- 行处理:
使用了 if(row == 0) ... else if(row == 3) 结构，严格对应你定义的四行数据结构。

- 位置更新:
在计算第四行（位置）时，代码重复了一次第三行的向量插值计算。这是 GPU 编程的常见技巧，因为在同一帧内，第四行无法直接读取第三行刚刚算好的结果（它们是并行计算的），所以必须“重算一遍”以保证物理运动的精确性。
