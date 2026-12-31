layout(location = 0) out vec4 fragColor;

// ----------------------------------------------------------------
// Uniforms
// ----------------------------------------------------------------
uniform float uTime;        
uniform float uDelta;       
uniform vec2 uSpeedRange;   
uniform vec3 uWorldAABB_max;    
uniform vec3 uWorldAABB_min;    
uniform vec4 uActor;        // xyz: center, w: radius
uniform float uMass[10000];      // Mass array for each fish, indexed by FishID
// Mass values: 小鱼(1-5), 中等鱼(5-15), 大鱼(15-30), 巨型鱼(30-50+)

// ----------------------------------------------------------------
// Random Functions
// ----------------------------------------------------------------
float rand(vec2 co, float t) { return fract(sin(dot(co.xy, vec2(12.9898, 78.233)) + t) * 43758.5453); }
vec3 rand3(vec2 p, float t) { vec3 q = vec3(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)), dot(p, vec2(419.2, 371.9))); return fract(sin(q + t) * 43758.5453); }
float randRange(vec2 co, float t, float minVal, float maxVal) { float r = rand(co, t); return mix(minVal, maxVal, r); }
vec3 rand3AABB(vec2 p, float t, vec3 rectMax, vec3 rectMin) { return rectMin + rand3(p, t) * (rectMax - rectMin); }

// ----------------------------------------------------------------
// Setup Data
// ----------------------------------------------------------------
vec4 setupData(ivec2 iUV, ivec2 inputRes) {
    if (inputRes.y != 2) return vec4(float(inputRes.y)*0.1, 0.0, 1.0, 1.0); 
    if (iUV.y == 0) return texelFetch(sTD2DInputs[0], ivec2(iUV.x, 0), 0);
    if (iUV.y == 1) { float uSpeed = (uSpeedRange.x + uSpeedRange.y) * 0.5; return vec4(uSpeed, 0.0, 0.0, 0.0); }
    if (iUV.y == 2) {
        vec3 nowTarget = texelFetch(sTD2DInputs[0], ivec2(iUV.x, 0), 0).xyz;
        vec3 nowLoc    = texelFetch(sTD2DInputs[0], ivec2(iUV.x, 1), 0).xyz;
        vec3 dir = nowTarget - nowLoc;
        if (length(dir) > 0.0001) return vec4(normalize(dir), 0.0);
        else return vec4(0.0, 1.0, 0.0, 0.0); 
    }
    if (iUV.y == 3) return texelFetch(sTD2DInputs[0], ivec2(iUV.x, 1), 0);
    if (iUV.y == 4) return vec4(1.0, 1.0, 1.0, 1.0);
    return vec4(1.0, 0.0, 1.0, 1.0);
}

// 计算滑动速度 - 从速度中去除法线方向的分量
vec3 slideVelocity(vec3 velocity, vec3 normal) {   
    float d = dot(velocity, normal);
    if (d < 0.0) {
        return velocity - normal * d;
    }
    return velocity;
}

float pointSegmentDistance(vec3 p, vec3 a, vec3 b) {
    vec3 ab = b - a;
    float denom = dot(ab, ab);
    if (denom < 1e-8) return distance(p, a);
    float t = dot(p - a, ab) / denom;
    t = clamp(t, 0.0, 1.0);
    vec3 c = a + ab * t;
    return distance(p, c);
}

vec2 pointSegmentDistanceAndT(vec3 p, vec3 a, vec3 b) {
    vec3 ab = b - a;
    float denom = dot(ab, ab);
    if (denom < 1e-8) return vec2(distance(p, a), 0.0);
    float t = dot(p - a, ab) / denom;
    t = clamp(t, 0.0, 1.0);
    vec3 c = a + ab * t;
    return vec2(distance(p, c), t);
}

// ----------------------------------------------------------------
// Main
// ----------------------------------------------------------------
void main() {
    ivec2 iUV = ivec2(gl_FragCoord.xy);
    int row = iUV.y;
    int fishID = iUV.x;
    
    ivec2 res = textureSize(sTD2DInputs[0], 0);
    if (res.y == 2){ fragColor = setupData(iUV, res); return; }
    
    float timeSeed = mod(uTime, 100.0);
    vec2 seedUV = vec2(float(row)*1.121, float(fishID)*3.323);

    // 获取上一帧数据
    vec4 prevTarget = texelFetch(sTD2DInputs[0], ivec2(fishID, 0), 0);
    vec4 prevInf    = texelFetch(sTD2DInputs[0], ivec2(fishID, 1), 0);
    vec4 prevVec    = texelFetch(sTD2DInputs[0], ivec2(fishID, 2), 0);
    vec4 prevLoc    = texelFetch(sTD2DInputs[0], ivec2(fishID, 3), 0);
   
    vec3 pTarget = prevTarget.rgb;
    float pSpeed = prevInf.r;
    float tSpeed = prevInf.g;
    float pPanic = prevInf.b;
    vec3 pVec    = prevVec.rgb;
    vec3 pLoc    = prevLoc.rgb;
    
    float maxSpeed = uSpeedRange.y;
    float minSpeed = uSpeedRange.x;
    
    vec3 actorCenterLoc = uActor.rgb;
    float actorR = uActor.a;

    // 获取当前鱼的质量 (Mass-based physics)
    float fishMass = uMass[fishID];
    float massFactor = clamp(fishMass / 10.0, 0.1, 5.0); // 标准化质量因子，范围0.1-2.0

    // 计算动态到达阈值：基于最大速度、帧时间和转向能力
    // l 表示鱼认为"已到达目标点"的距离阈值
    // 
    // 考虑因素：
    // 1. 速度×时间：一帧内能移动的距离
    // 2. 转向插值：最慢转向率 baseTurnRate=0.01（高速时）/ massFactor（最大5.0）= 0.002
    //    转向越慢，需要更大的到达阈值，否则会在目标点附近绕圈
    // 3. 质量影响：大鱼转向慢，需要更大的阈值
    float worstCaseTurnRate = 0.01 / massFactor; // 最慢转向率（高速非惊吓状态）
    float turnFactor = 1.0 / max(worstCaseTurnRate, 0.001); // 转向越慢，因子越大
    float l = maxSpeed * uDelta * (2.0 + turnFactor * 0.1); // 基础2倍 + 转向补偿

    // 距离计算
    vec3 vecActorCenterToLoc = pLoc - actorCenterLoc;        
    float distToActorCenter = length(vecActorCenterToLoc);
    float distToSurface = distToActorCenter - actorR; 
    
    // 动态感知区计算 (基于速度和质量，时间保底 + Actor半径相关上限)
    float speedFactor = clamp(pSpeed / maxSpeed, 0.0, 1.0); // 速度因子 0-1
    float timeBasedRadius = pSpeed * uDelta * 10.0; // 时间片时间×速度作为保底，防止低帧率穿透
    float maxPerceptionRadius = actorR * 5.0 + maxSpeed * uDelta * 10.0; // 基于Actor半径+速度时间的上限
    float baseRadius = actorR * (2.0 + speedFactor * 3.0) * massFactor;
    float dynamicRadius = min(max(baseRadius, timeBasedRadius), maxPerceptionRadius);
    float alertBuffer = dynamicRadius; // 使用动态感知区作为惊吓缓冲

    vec4 finalOutput = vec4(1.0, 0.0, 1.0, 1.0);

    // ============================================================
    // Row 0 & 1: 决策层 (Decision Layer)
    // ============================================================
    if (row == 0 || row == 1) {
        vec3 newTarget = pTarget;
        float currentSpeed = pSpeed;
        float targetSpeed  = tSpeed;
        float panic = pPanic;
        float distToTarget = distance(pLoc, pTarget);

        // --- 【关键修改逻辑 1：定义是否应该重新寻路】 ---
        
        // 条件A: 到达了既定目标 (原始逻辑)
        bool reachedTarget = (distToTarget <= l && l >= 0.0);
        
        // 条件B: 【新增】安全中断 (Safety Interrupt)
        float safeZone = alertBuffer * 2.0; // 定义一个比触发范围更大的“绝对安全区”
        // 如果处于惊吓余波中 (panic > 0)，但已经逃离了危险区 (distToSurface > alertBuffer * 2.0)
        bool safetyInterrupt = (pPanic > 0.0 && distToSurface > safeZone && rand(seedUV, timeSeed) > 0.95);
        
        // 只要满足 A 或 B，就开始寻找新目标
        bool shouldRetarget = reachedTarget || safetyInterrupt; 

        // 寻路逻辑
        if (shouldRetarget) {
            int maxRetries = 20;   
            float maxSlope = 1.0;       
            for (int i = 0; i < maxRetries; i++) {
                vec3 safeMargin = (uWorldAABB_max - uWorldAABB_min) * 0.1; 
                vec3 candidate = rand3AABB(seedUV, timeSeed + float(i)*0.1, uWorldAABB_max - safeMargin, uWorldAABB_min + safeMargin);
                
                // 如果是“安全中断”触发的寻路，我们希望新目标点在当前位置附近，而不是随机跳到盒子另一端
                // 这样看起来像是鱼累了减速徘徊，而不是瞬间瞬移意图
                if (safetyInterrupt) {
                    // 在当前位置周围随机找一个点，而不是全图随机
                    vec3 localRange = vec3(2.0); // 局部徘徊半径
                    candidate = pLoc + (rand3(seedUV, timeSeed + float(i)) - 0.5) * localRange;
                    candidate = clamp(candidate, uWorldAABB_min, uWorldAABB_max);
                }

                vec3 moveDir = candidate - pTarget; 
                float distY = abs(moveDir.y);        
                float distXZ = length(moveDir.xz);  
                bool isSteep = (distY > distXZ * maxSlope); 
                if (!isSteep) { newTarget = candidate; break; }
                if (i == (maxRetries - 1)) { candidate.y = pTarget.y; newTarget = candidate; break; }
            }
            
            // 速度处理：如果是安全中断，强制把 Panic 归零，并降低目标速度
            if (safetyInterrupt) {
                panic = 0.0;
                targetSpeed = minSpeed; // 恢复平静速度
            } else {
                float _min = min(minSpeed, maxSpeed);
                float _max = max(minSpeed, maxSpeed);
                targetSpeed = randRange(seedUV, timeSeed, _min, _max);
            }
        }

        // --- 【惊吓逻辑 - 动态感知区 + 随机采样】 ---
        if (distToSurface < alertBuffer) { 
            float targetDistToActor = distance(pTarget, actorCenterLoc);
            float targetDistToSurface = targetDistToActor - actorR;
            bool targetOutsideAlert = (targetDistToSurface > alertBuffer);

            float safetySurface = max(l, 0.1);
            float safetyRadius = actorR + safetySurface;
            vec2 segInfo = pointSegmentDistanceAndT(actorCenterLoc, pLoc, pTarget);
            float closestDistToCenter = segInfo.x;
            float closestT = segInfo.y;
            bool pathAvoidsSafety = (closestDistToCenter >= safetyRadius) || (closestT <= 0.001);

            bool keepExistingTarget = targetOutsideAlert && pathAvoidsSafety;

            // 随机采样寻找安全目标点
            vec3 bestCandidate = pLoc + normalize(vecActorCenterToLoc) * (actorR * 5.0); // 默认逃离点
            bool foundValidTarget = false;
            
            int maxSamples = 30; // 最大采样次数
            if (!keepExistingTarget) {
                for (int i = 0; i < maxSamples; i++) {
                    // 在世界盒内随机采样
                    vec3 candidate = rand3AABB(seedUV, timeSeed + float(i) * 0.1, uWorldAABB_max, uWorldAABB_min);
                    
                    // 计算向量
                    vec3 actorToFish = normalize(pLoc - actorCenterLoc);
                    vec3 actorToCandidate = normalize(candidate - actorCenterLoc);
                    
                    // 检查角度规则：夹角小于90度（即点积 > 0）
                    float dotProduct = dot(actorToFish, actorToCandidate);
                    
                    if (dotProduct > 0.0) { // 夹角小于90度，更合理的感应区
                        // 额外检查：候选点是否比当前位置更远离Actor，且在感知区之外
                        float candidateDistToActor = distance(candidate, actorCenterLoc);
                        float candidateDistToSurface = candidateDistToActor - actorR;

                        vec2 candSegInfo = pointSegmentDistanceAndT(actorCenterLoc, pLoc, candidate);
                        float candidateClosestDistToCenter = candSegInfo.x;
                        float candidateClosestT = candSegInfo.y;
                        bool candidatePathAvoidsSafety = (candidateClosestDistToCenter >= safetyRadius) || (candidateClosestT <= 0.001);
                        
                        // 确保候选点在感知区之外，并且明显更远离Actor（至少0.8倍距离），有效疏导鱼群
                        float minEscapeDistance = alertBuffer * 0.8; // 至少逃离到感知区0.8倍距离外
                        if (candidateDistToSurface > minEscapeDistance && candidateDistToActor > distToActorCenter && candidatePathAvoidsSafety) {
                            bestCandidate = candidate;
                            foundValidTarget = true;
                            break; // 找到合适的点就退出
                        }
                    }
                }
                
                newTarget = clamp(bestCandidate, uWorldAABB_min, uWorldAABB_max);
            } else {
                newTarget = pTarget;
            }
            
            float urgency = 1.0 - clamp(distToSurface / alertBuffer, 0.0, 1.0);
            // 质量影响惊吓强度：质量越小，惊吓反应越强烈；质量越大，反应越温和
            float panicIntensity = urgency * 0.5 * (2.0 - massFactor); // massFactor越小，panicIntensity越大
            panic = mix(panic, 1.0, panicIntensity); 
            if (distToSurface <= l * 0.5) panic = 1.0; 
            // 质量也影响逃跑速度：质量小的鱼逃跑更快
            float massSpeedBonus = 1.0 + (2.0 - massFactor) * 0.2; // 质量越小，速度加成越多
            targetSpeed = maxSpeed * massSpeedBonus;
        }

        panic = max(panic - uDelta * 0.5, 0.0);

        // --- 【跟随逻辑】鱼群跟随行为 ---
        if (!shouldRetarget && panic < 0.1) { // 只在非惊吓状态且不需要重新寻路时跟随
            float followBoxSize = 0.5; // 跟随盒子大小 - 增大以更容易找到跟随目标
            vec3 followBoxMin = pLoc - vec3(followBoxSize);
            vec3 followBoxMax = pLoc + vec3(followBoxSize);
            
            vec3 bestFollowTarget = pTarget;
            float bestFollowDistance = followBoxSize * 2.0; // 初始化为较大值
            float bestFollowSpeed = targetSpeed;
            bool foundFollowTarget = false;
            
            // 遍历所有其他鱼
            int maxFish = res.x; // 获取鱼的总数
            vec3 myMoveDir = normalize(pVec); // 提前计算当前鱼的运动方向
            
            // 【修改】优先寻找盒子内最快和最慢的鱼
            float fastestSpeed = -1.0;
            float slowestSpeed = 999999.0;
            vec3 fastestFishTarget = pTarget;
            vec3 slowestFishTarget = pTarget;
            vec3 fastestFishLoc = pLoc;
            vec3 slowestFishLoc = pLoc;
            bool foundFastest = false;
            bool foundSlowest = false;
            
            for (int otherFishID = 0; otherFishID < maxFish; otherFishID++) {
                if (otherFishID == fishID) continue; // 跳过自己
                
                // 获取其他鱼的数据
                vec4 otherTarget = texelFetch(sTD2DInputs[0], ivec2(otherFishID, 0), 0);
                vec4 otherInf = texelFetch(sTD2DInputs[0], ivec2(otherFishID, 1), 0);
                vec4 otherVec = texelFetch(sTD2DInputs[0], ivec2(otherFishID, 2), 0);
                vec4 otherLoc = texelFetch(sTD2DInputs[0], ivec2(otherFishID, 3), 0);
                
                vec3 otherFishLoc = otherLoc.rgb;
                vec3 otherFishVec = otherVec.rgb;
                vec3 otherFishTarget = otherTarget.rgb;
                float otherFishSpeed = otherInf.r; // 使用其他鱼的当前速度，不是目标速度
                
                // 检查是否在跟随盒子内
                bool inFollowBox = all(greaterThanEqual(otherFishLoc, followBoxMin)) && 
                                  all(lessThanEqual(otherFishLoc, followBoxMax));
                
                if (inFollowBox) {
                    // 严格检查运动方向：必须在45度锥形范围内
                    vec3 otherMoveDir = normalize(otherFishVec);
                    float cosAngle = dot(myMoveDir, otherMoveDir);
                    
                    // 严格角度检查：cos(45°) ≈ 0.707，必须大于此值
                    if (cosAngle > 0.707) {
                        // 检查目标鱼是否严格在当前鱼的前方锥形区域内
                        vec3 toOtherFish = otherFishLoc - pLoc;
                        float frontDot = dot(myMoveDir, toOtherFish);
                        
                        // 严格前方检查：必须在前方且在45度锥形内
                        if (frontDot > 0.0) {
                            // 记录最快和最慢的鱼
                            if (otherFishSpeed > fastestSpeed) {
                                fastestSpeed = otherFishSpeed;
                                fastestFishTarget = otherFishTarget;
                                fastestFishLoc = otherFishLoc;
                                foundFastest = true;
                            }
                            if (otherFishSpeed < slowestSpeed) {
                                slowestSpeed = otherFishSpeed;
                                slowestFishTarget = otherFishTarget;
                                slowestFishLoc = otherFishLoc;
                                foundSlowest = true;
                            }
                        }
                    }
                }
            }
            
            // 【关键修改】优先跟随极端速度的鱼，拉大速度差
            if (foundFastest || foundSlowest) {
                float speedRatio = pSpeed / max(fastestSpeed, slowestSpeed + 0.001); // 防止除零
                
                // 【新增】检查自己是否是最快的或最慢的
                bool isFastest = (pSpeed >= fastestSpeed - 0.001); // 允许小误差
                bool isSlowest = (pSpeed <= slowestSpeed + 0.001); // 允许小误差
                
                // 如果自己是最快的，目标速度设为最大值（追求更快）
                if (isFastest) {
                    targetSpeed = maxSpeed;
                    foundFollowTarget = true; // 标记为已处理，避免后续跟随逻辑
                }
                // 如果自己是最慢的，目标速度设为最小值（追求更慢）
                else if (isSlowest) {
                    targetSpeed = minSpeed;
                    foundFollowTarget = true; // 标记为已处理，避免后续跟随逻辑
                }
                // 否则执行正常的极端跟随逻辑
                else {
                    // 决定跟随目标：要么最快的，要么最慢的
                    bool shouldFollowFastest = false;
                    bool shouldFollowSlowest = false;
                    
                    // 【修正】最慢的鱼追最慢的，最快的追更快的
                    // 如果当前鱼很慢（速度比 < 0.4），追随最慢的，趋向最小速度
                    if (speedRatio < 0.4) {
                        shouldFollowSlowest = foundSlowest;
                    }
                    // 如果当前鱼很快（速度比 > 0.6），追随最快的，趋向最大速度
                    else if (speedRatio > 0.6) {
                        shouldFollowFastest = foundFastest;
                    }
                    // 中等速度的鱼：随机选择极端，增加分化
                    else {
                        // 随机选择追随最快或最慢的，促进分化
                        shouldFollowFastest = (rand(seedUV, timeSeed) > 0.5) && foundFastest;
                        shouldFollowSlowest = !shouldFollowFastest && foundSlowest;
                    }
                    
                    if (shouldFollowFastest && foundFastest) {
                        float distanceToFastest = length(fastestFishLoc - pLoc);
                        if (distanceToFastest < bestFollowDistance) {
                            bestFollowDistance = distanceToFastest;
                            bestFollowTarget = fastestFishTarget;
                            
                            // 跟随目标的当前速度，并使用速度减成
                            float distanceFactor = 1.0 - clamp(distanceToFastest / followBoxSize, 0.0, 1.0);
                            float baseFollowSpeed = fastestSpeed * 0.9; // 90%速度，减成
                            float distancePenalty = 1.0 - distanceFactor * 0.2; // 最多降低20%
                            
                            bestFollowSpeed = baseFollowSpeed * distancePenalty;
                            foundFollowTarget = true;
                        }
                    }
                    else if (shouldFollowSlowest && foundSlowest) {
                        float distanceToSlowest = length(slowestFishLoc - pLoc);
                        if (distanceToSlowest < bestFollowDistance) {
                            bestFollowDistance = distanceToSlowest;
                            bestFollowTarget = slowestFishTarget;
                            
                            // 跟随目标的当前速度，并使用速度减成
                            float distanceFactor = 1.0 - clamp(distanceToSlowest / followBoxSize, 0.0, 1.0);
                            float baseFollowSpeed = slowestSpeed * 0.9; // 90%速度，减成
                            float distancePenalty = 1.0 - distanceFactor * 0.2; // 最多降低20%
                            
                            bestFollowSpeed = max(baseFollowSpeed * distancePenalty, minSpeed); // 不低于最小速度
                            foundFollowTarget = true;
                        }
                    }
                }
            }
            
            // 如果找到跟随目标，替换当前目标和速度
            if (foundFollowTarget) {
                newTarget = bestFollowTarget;
                targetSpeed = bestFollowSpeed;
            }
        }

        // --- 【避障逻辑】动态避障盒子 ---
        if (!shouldRetarget && panic < 0.1) { // 只在非惊吓状态且不需要重新寻路时避障
            // 根据速度动态计算避障盒子大小
            float avoidanceBoxSize = pSpeed * uDelta * 3.0; // 速度×时间×系数
            avoidanceBoxSize = clamp(avoidanceBoxSize, 0.2, 1.5); // 限制在合理范围内
            vec3 avoidanceBoxMin = pLoc - vec3(avoidanceBoxSize);
            vec3 avoidanceBoxMax = pLoc + vec3(avoidanceBoxSize);
            
            vec3 bestAvoidanceForce = vec3(0.0); // 最佳避障力
            float bestAvoidanceDistance = avoidanceBoxSize; // 最佳避障距离
            bool foundAvoidanceTarget = false;
            
            // 遍历所有其他鱼
            int maxFish = res.x;
            vec3 myMoveDir = normalize(pVec);
            
            for (int otherFishID = 0; otherFishID < maxFish; otherFishID++) {
                if (otherFishID == fishID) continue; // 跳过自己
                
                // 获取其他鱼的数据
                vec4 otherLoc = texelFetch(sTD2DInputs[0], ivec2(otherFishID, 3), 0);
                vec4 otherVec = texelFetch(sTD2DInputs[0], ivec2(otherFishID, 2), 0);
                
                vec3 otherFishLoc = otherLoc.rgb;
                vec3 otherFishVec = otherVec.rgb;
                
                // 检查是否在避障盒子内
                bool inAvoidanceBox = all(greaterThanEqual(otherFishLoc, avoidanceBoxMin)) && 
                                    all(lessThanEqual(otherFishLoc, avoidanceBoxMax));
                
                if (inAvoidanceBox) {
                    // 计算运动向量夹角
                    vec3 otherMoveDir = normalize(otherFishVec);
                    float cosAngle = dot(myMoveDir, otherMoveDir);
                    
                    // 夹角很大（接近160度，cos(160°) ≈ -0.94）
                    if (cosAngle < -0.94) {
                        // 计算到其他鱼的向量和距离
                        vec3 toOtherFish = otherFishLoc - pLoc;
                        float distanceToOther = length(toOtherFish);
                        
                        // 只选择距离最近的避障目标
                        if (distanceToOther < bestAvoidanceDistance) {
                            // 距离越近，偏转力越大
                            float distanceFactor = 1.0 - clamp(distanceToOther / avoidanceBoxSize, 0.0, 1.0);
                            bestAvoidanceDistance = distanceToOther;
                            foundAvoidanceTarget = true;
                        }
                    }
                }
            }
            
            if (foundAvoidanceTarget) {
                // 计算避障力
                vec3 avoidanceForce = normalize(bestAvoidanceForce);
                float avoidanceStrength = 1.0 - clamp(bestAvoidanceDistance / avoidanceBoxSize, 0.0, 1.0);
                newTarget += avoidanceForce * avoidanceStrength;
            }
        }

        if (row == 0) {
            finalOutput = vec4(newTarget, 1.0);
        } else if (row == 1) {
            finalOutput = vec4(currentSpeed, targetSpeed, panic, 1.0);
        }
    }

    // ============================================================
    // Row 2 & 3: 执行层 (Execution Layer) - 随机漫反射 + 硬反射
    // ============================================================
    else if (row == 2 || row == 3) {
        vec3 diff = pTarget - pLoc;
        vec3 targetDir = pVec;
        if (length(diff) > 0.0001) targetDir = normalize(diff);
        
        // --- 【修改】混合边界反馈 (Hybrid Boundary Reaction) ---
        float outMargin = 2.0; // 缓冲带宽度
        
        vec3 wallNormal = vec3(0.0); // 记录墙面的法线方向
        float penetration = 0.0;     // 记录侵入缓冲带的深度 (0.0 = 刚进, 1.0 = 到底)

        // 检测 X 轴
        if (pLoc.x < uWorldAABB_min.x) {
            wallNormal.x = 1.0; 
            penetration = max(penetration, (uWorldAABB_min.x - pLoc.x) / outMargin);
        } else if (pLoc.x > uWorldAABB_max.x) {
            wallNormal.x = -1.0;
            penetration = max(penetration, (pLoc.x - uWorldAABB_max.x) / outMargin);
        }
        
        // 检测 Y 轴
        if (pLoc.y < uWorldAABB_min.y) {
            wallNormal.y = 1.0;
            penetration = max(penetration, (uWorldAABB_min.y - pLoc.y) / outMargin);
        } else if (pLoc.y > uWorldAABB_max.y) {
            wallNormal.y = -1.0;
            penetration = max(penetration, (pLoc.y - uWorldAABB_max.y) / outMargin);
        }
        
        // 检测 Z 轴
        if (pLoc.z < uWorldAABB_min.z) {
            wallNormal.z = 1.0;
            penetration = max(penetration, (uWorldAABB_min.z - pLoc.z) / outMargin);
        } else if (pLoc.z > uWorldAABB_max.z) {
            wallNormal.z = -1.0;
            penetration = max(penetration, (pLoc.z - uWorldAABB_max.z) / outMargin);
        }

        // 如果碰到了边界
        if (length(wallNormal) > 0.1) {
            wallNormal = normalize(wallNormal);
            penetration = clamp(penetration, 0.0, 1.0);

            // 1. 确定方向：远处随机，近处硬弹
            // 使用 smoothstep 让从随机到硬弹的过渡更集中在后半段
            vec3 randomDir = normalize(rand3(seedUV, uTime + float(row)) - 0.5);
            if (dot(randomDir, wallNormal) < 0.0) randomDir = -randomDir; // 保证指向内部
            
            vec3 hardDir = wallNormal; 
            
            // 混合因子的曲线控制：
            // 在 penetration < 0.5 时，几乎全是随机方向
            // 在 penetration > 0.5 后，迅速切换到硬反射方向
            float typeMix = smoothstep(0.4, 0.9, penetration); 
            vec3 steerForce = normalize(mix(randomDir, hardDir, typeMix));

            // 2. 【核心修改】确定力度（插值大小）：非线性增长
            // 使用 pow(x, 3.0) 甚至更高。
            // 效果：刚进 margin (0.1) 时，力度仅为 0.001 (极其顺滑)
            // 快到底 (0.9) 时，力度飙升到 0.7 (像弹球)
            float forceCurve = 3.0; // 3.0 到 4.0 之间效果最好，数字越大，远处越无感
            float applyWeight = pow(penetration, forceCurve);

            // 限制最大权重，防止完全覆盖原本的动量（保留一点惯性看起来更自然）
            applyWeight = clamp(applyWeight, 0.0, 0.85);
        
        // 应用混合
            targetDir = mix(targetDir, steerForce, applyWeight); 
        }
        // ----------------------------------------------------

        // 常规转向逻辑 - 质量影响转向速率 + 距离反弹区调整
        float speedNorm = clamp((pSpeed - minSpeed) / (maxSpeed - minSpeed + 1e-5), 0.0, 1.0);
        float baseTurnRate = (pPanic > 0.1) ? 0.5 : mix(0.05, 0.01, speedNorm); 
        
        // 距离反弹区的转向调整：越接近Actor，转向越快，防止质量大的鱼撞进去
        float bounceZone = actorR * 1.5; // 反弹区域
        float distToBounceZone = max(0.0, distToSurface - bounceZone);
        float proximityToActor = 1.0 - clamp(distToBounceZone / bounceZone, 0.0, 1.0); // 0=远离, 1=接触
        float turnRateBoost = 1.0 + proximityToActor * 3.0; // 最多增加3倍转向速率
        
        // 质量影响转向：质量越大转向越慢，质量越小转向越快
        float turnRate = (baseTurnRate / massFactor) * turnRateBoost;
        
        // 【新增】基于帧时间的转向插值上限，防止低帧率时转向过猛
        // 将 turnRate 转换为每秒的转向速率，然后乘以帧时间得到当前帧的实际转向量
        float maxTurnPerFrame = 0.15; // 每帧最大转向量上限，防止瞬间转向过猛
        float frameAdjustedTurnRate = min(turnRate * uDelta * 60.0, maxTurnPerFrame); // 假设60fps为基准
        
        float maxSlope = (pPanic > 0.1) ? 10.0 : 0.3;

        float lerpX = mix(pVec.x, targetDir.x, frameAdjustedTurnRate);
        float lerpZ = mix(pVec.z, targetDir.z, frameAdjustedTurnRate);
        float dy = targetDir.y - pVec.y;
        float lerpY = pVec.y + dy * frameAdjustedTurnRate;
        
        vec3 rawLerpDir = vec3(lerpX, lerpY, lerpZ);

        // 斜率限制
        float xzLen = length(vec2(rawLerpDir.x, rawLerpDir.z));
        float cappedY = rawLerpDir.y;
        if (xzLen > 1e-5 && maxSlope < 5.0) {
            float slope = abs(rawLerpDir.y / xzLen);
            if (slope > maxSlope) cappedY = sign(rawLerpDir.y) * (maxSlope * xzLen);
        }
        
        vec3 lerpDir = normalize(vec3(lerpX, cappedY, lerpZ));
        
        // 【修复】速度插值：防止鱼逐渐慢下来
        // 计算当前帧应该使用的速度
        float speedLerpRate = 0.1; // 速度插值速率，控制速度变化的平滑度
        float currentFrameSpeed = mix(pSpeed, tSpeed, speedLerpRate);
        
        vec3 intendedVelocity = lerpDir * currentFrameSpeed; 

        // --- 【修改】物理碰撞修正 (Slide Velocity) ---
        // 修正逻辑向外推移 outMargin，防止在原始边界处被硬切
        float collisionMargin = 0.1; 

        if (pLoc.x < uWorldAABB_min.x - outMargin + collisionMargin) 
            intendedVelocity = slideVelocity(intendedVelocity, vec3(1,0,0));
        if (pLoc.x > uWorldAABB_max.x + outMargin - collisionMargin) 
            intendedVelocity = slideVelocity(intendedVelocity, vec3(-1,0,0));
        
        if (pLoc.y < uWorldAABB_min.y - outMargin + collisionMargin) 
            intendedVelocity = slideVelocity(intendedVelocity, vec3(0,1,0));
        if (pLoc.y > uWorldAABB_max.y + outMargin - collisionMargin) 
            intendedVelocity = slideVelocity(intendedVelocity, vec3(0,-1,0));
        
        if (pLoc.z < uWorldAABB_min.z - outMargin + collisionMargin) 
            intendedVelocity = slideVelocity(intendedVelocity, vec3(0,0,1));
        if (pLoc.z > uWorldAABB_max.z + outMargin - collisionMargin) 
            intendedVelocity = slideVelocity(intendedVelocity, vec3(0,0,-1));

        // Actor 排斥
        if (distToSurface < 0.0) {
            vec3 normal = normalize(vecActorCenterToLoc); 
            if (dot(intendedVelocity, normal) < 0.0) {
                 intendedVelocity = slideVelocity(intendedVelocity, normal) + normal * 0.1;
            }
        }

        vec3 finalMoveVec = intendedVelocity;

        // Row 2: 输出速度
        if (row == 2) {
            finalOutput = vec4(finalMoveVec, 1.0);
        } 
        // Row 3: 输出位置
        else { 
            vec3 newLoc = pLoc + finalMoveVec * uDelta;
            
            // 1. Actor 球体约束
            if (distance(newLoc, actorCenterLoc) < actorR) {
                 vec3 dir = normalize(newLoc - actorCenterLoc);
                 newLoc = actorCenterLoc + dir * (actorR + 0.001);
            }
            
            // 2. 盒子约束：【修改】放宽至 Margin 区域
            // 使用 outMargin 允许它们稍微游出去
            newLoc = clamp(newLoc, uWorldAABB_min - vec3(outMargin), uWorldAABB_max + vec3(outMargin));

            finalOutput = vec4(newLoc, 1.0);
        }
    }
    else if (row == 4) {
        finalOutput = vec4(uActor.w, l, 0.0, 1.0);
    }
    
    fragColor = finalOutput;
}