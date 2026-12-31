# 从人的动作到一帧鱼群

[首页](../README.md) · [工程谱系](history.md) · [节点与参数原始摘录](../reference/td-legacy/network.txt) · [着色器审读](shader-audit.md)

这是**静态逆读**，不是运行手册或将来的接口承诺。以下节点均相对 `project1`。TOP 处理图像或数据纹理，CHOP 处理通道，DAT 保存文本程序，SOP 给出几何，COMP 组织相机、几何实例等。连线之外还要查参数对别的节点的引用。

## 选对观察点

| 工程 | 人与鱼 | 主要画面与输出 |
| --- | --- | --- |
| A · `鱼躲避` | 6,000 条，`25×6×25`；`999d6ca`；面板位置、半径 0 | `cam3 → render1`，仅 `fish_geo`，1080²，`aa32`，浅蓝背景。不是人体交互末版。 |
| B · `前后` | 1,500 条，`16×6×16`；以下三份均 `bebeb3a`；`personwalk.mp4`，输入有 `lock on` | `cam3 → render2`，仅鱼，1280×720，深度合成到 `matte1`。 |
| B · `for 2023` | 同上，仍为行走输入（两者保存速度 `0.484`），输入未见锁定 | `cam3` 仅鱼，4800×3600，`matte1 → out1`。适合查高分辨率构图。 |
| B · `白色小人` | `person_stop30s.mp4`，追加白人形 | `cam2`，`fish_geo geo6` 同场，1920×1080，`out1 → moviefileout1`，`h264nvgpu`，输出名 `outputfish_2.mov`。 |

**迁移时先区分三种相机**：视频输入的拍摄视角、把二维位置落入水体的 `cam1`、最后给观众看的 `cam2/3`。它们不等同。渲染分辨率也不是仿真纹理分辨率。

## B 线：一次检测分两路

```text
moviefilein2 → bodytrack1 → select1 (body1/bbox:u, v → tx, ty)
  ├─ 加输入尺寸 → 像素取整 → [-1,1] → cam1 射线与平面求交 → Actor.xyz、geo6 平移
  └─ slope → 取绝对值 → 两轴相加 → filter → 分档 → lag → 截断 → Actor.r
                                                Actor 的四个通道 → uActor → glsl1
```

这里 `Actor` 为 `x,y,z,r` 四个具名通道，**半径送到 `uActor.w`（GLSL `.a`）**，不是颜色的 `.r`。输入节点读的是测试影片；虽然打开 bbox 置信度，`select1` 只取 `body1` 的两个位置值，没有选择置信度或姿态关键点。未见多人分配、检测丢失时显式禁用的分支。

### 位置

1. `constant3` 取 `moviefilein2` 的分辨率参数 `sw/sh`（fit，1280×720），与 `select1` 在 `merge1` 合并后进入 `panel_inf`。`select5/7 → express1/2` 将两轴乘宽、高并转整数；`math1/3` 各自从 `[0,尺寸]` 映射至 `[-1,1]`，合成 `mouse_loc`。名字虽叫 mouse，B 此处不是鼠标输入。
2. `cal_space_loc` 调用 [script3_callbacks](../reference/td-legacy/script3_callbacks.py)，用 `cam1.worldTransform × cam1.projectionInverse(1280,720)` 变换近、远裁面两点（NDC z 为 −1、+1）。从近点沿两点差的单位方向发射。`inter_plane` 给出点 `(0,-0.8,0)` 和法向 `(0,1,0)`。分母绝对值小于 `10⁻⁶` 或交点在射线后方时返回无交，调用处输出零坐标，并非「人不存在」。
3. `space_loc` 把结果给 `Actor`，`geo6` 直接引用 `cal_space_loc`。`白色小人` 的 `geo6/filein1` 指向外部 `man.obj`，`geo6` 三轴缩放 0.1、材质 `constant4`。前两个 B 工程内是圆环占位，未列入它们的 `render2` 几何列表。

**A 的反例**：`panel_inf` 直接接 `container1/out1`（面板通道），`Actor.r` 保存为常数 0。`moviefilein1 → nvbackground1 → analyze1/2 → topto2/3` 是另一支；未见它驱动这里的 `panel_inf` 或半径。仅根据存在分割节点就称 A 已用身体驱动，会混淆试验与主路径。

### 扰动强度与恢复

`slope1` 保存 `type=slacc, method=pc`。`express4` 取绝对值，`select2/3` 拆轴，`math2` 相加后由 `filter1` 平滑。令 `m` 为 [script1_callbacks](../reference/td-legacy/script1_callbacks.py) 读到的第一输入第一通道。它不是世界坐标速度，也没有证据可把阈值直接标成 px/s。注意所有判断是**严格大于**。

| m | ≤300 | (300,400] | (400,500] | (500,1000] | (1000,3000] | >3000 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 目标半径 | 0 | 0.20 | 0.55 | 0.65 | 0.85 | 1.00 |

`lag1` 保存上行/下行参数 `0.2 / 5`、开启 time slice，体现快增慢退。`express5` 只让 `≥0.05` 的输出通过，其余写 0；不是将滤波器内部状态清零。**5 不是实测归零秒数**。精确响应还依赖 Lag 单位、算子实现、采样和上游平滑；测试片名里的 5、15、30 也不是恢复曲线。不能从静态值推出某个指数公式或几秒后必然聚拢。

## 两线共享的仿真契约

### 纹理与时间

`constant1.fish_count = N`。`noise1` 给 `N×2` 初值，`switch2` 的 **0 接 `feedback1`，1 接 `noise1`**，索引引用 `keyboardin1`。`glsl1` 的结果回接 `feedback1`。三者使用最近邻、`rgba32float`；`glsl1` 自定义输出 `N×4`，`glsl450`。反馈节点还保存 `reset on`。这是文件中的连接与设置，不足以确定打开工程后第一帧的操作、反馈调度或是否自动重置。

[像素程序](../reference/td-legacy/glsl1_pixel.frag#L26-L40)以 `textureSize(sTD2DInputs[0],0).y == 2` 判初始化，并非按时间判首帧；其他高度直接进入正常逻辑，期望四行。每列一条鱼，以下行号从 0 开始、按 `gl_FragCoord`，不是从图片上边缘数。

| 行 | `setupData` 写入 | 正常帧写入的 RGBA |
| ---: | --- | --- |
| 0 | 原样取输入第 0 行 | `newTarget.xyz, 1`，决策目标 |
| 1 | `(min+max)/2, 0, 0, 0` | `currentSpeed, targetSpeed, panic, 1`；第一项实际上没更新 |
| 2 | 指向目标的单位向量、w=0，距离 ≤0.0001 时取 +Y | `finalMoveVec.xyz, 1`，含速率的速度，不再是单位向量 |
| 3 | 原样取输入第 1 行 | `newLoc.xyz, 1`，经碰撞与盒约束的位置 |

输出高 4，代码里的 `row == 4` 调试项不会生成第五行。每个片元读取的是**上一轮**四行：0/1 各算一次决策，2/3 各用旧目标、速度等重算一次运动；同一轮的新目标不直接喂给位置。修改更新顺序会改变反应时序。

### 参数从哪里来

| 输入 | 来源与容易误读处 |
| --- | --- |
| `uTime`、`uDelta` | `absTime.seconds`、`absTime.stepSeconds`；后者参与位移、感知和转向，不是所有运算都已独立于帧率。 |
| `uWorldAABB_min/max` | `World_orgin`（原拼写）与 `WorldSize` → `WorldAABB`：[script2_callbacks](../reference/td-legacy/script2_callbacks.py)按中心 ± 半尺寸。以原点为中心，A 半尺寸 `(12.5,3,12.5)`，B `(8,3,8)`。不是舱体尺寸。 |
| `uSpeedRange`、`uMass` | 两线 `SpeedRange` 均为 `(0.03,1)`。数组来自 `Fish_Mass` Constant CHOP，末样本索引表达式 `N−1`，质量 **50**，未见随机分配。注释中的大小鱼档位不是已配置的种群。 |
| 初始分布 | `express3` 取尺寸最大值。A 的 `noise1` 用其 1/4 作振幅，尺寸比送到 `sx/sy/sz`；B 振幅为 1，尺寸比在 `tx/ty/tz`。不能默认同一种子就有同样的出生点。 |
| `l`（小写 L） | B 读 `vec3 uL` 的 `.r`，`glsl1` 绑定 `op('L')[0]`。`L` 同时存常数 1 和 `1 * maxSpeed * stepSeconds` 形式的表达式文本；其标志不同于明确的表达式绑定，**不把表达式当已证实的运行值**。A 已去 `uL`，见下。 |

A 的 `massFactor = clamp(mass/10, 0.1, 5)`；[动态阈值](../reference/td-legacy/glsl1_pixel.frag#L104-L118)在这个区间可简化成 `l = maxSpeed × Δt × (2 + 10 × massFactor)`。以质量 50、Δt=1/60 为例，约为 0.867。它还影响路径安全距离和强制惊吓，不只是到达判定。若比对两条线，需记录实际的 `L` 输出，不能拿同一常数替代两者。

## 几何、朝向与画面

- **网格与实例。** `transform2` 锁定数据 → `transform1` → `fish_geo/in1`（查 `.network` 的 `compinputs`）。`Fish_Loc` 从 `glsl1` 裁位置给 `fish_geo` 的 RGB 平移。`Fish_Vec → topto1 → fish_look` 提供旋转；两处 Crop 的 bottom/top 分别为 `3/4` 和 `3/2` 像素，后者次序反向，复现时应核对取行约定。不是纯 GPU 从头跑到尾。
- **朝向。** [cal_r](../reference/td-legacy/cal_r.py)逐样本处理，鱼头 +X，零向量回退 +X。`side = forward × 世界+Y`，长度小于 0.001 时暂用 +Z，再以 `side × forward` 构造 up。三列组成矩阵，`decompose` 取欧拉角送 `rx/ry/rz`，`fish_geo` 设 `rord=xzy`。有退化保护不等于全程无翻转，尤其要看过竖直方向时的连续性。
- **颜色与距离。** `noise8 → level2 → constant2.colormap` 驱动鱼材质。B 的 `depth1` 读 `render2` 的相机空间深度，经 `level1`（`inhigh=4, outlow=2, gamma2=0.25` 等）调节。`matte1` 三路为 `render2 / constant5 / level1`，遮罩取 RGB 平均；`constant5` 为 `(0,0.182206,0.351,0)`。这是深度衰减合成，不是最终仍在用镜头模糊。底层 alpha 为零，不能直接把颜色参数说成成片底色；[抽帧](design.md)可见黑底。

**复查边界**：A 仍留外部 `.frag` 和 `face.mp4` 路径，后者未在材料表找到；B 录制版 `man.obj` 在归档有同名文件但节点仍用绝对路径。查原件时应在副本上核对重链、锁定、模型运行环境、反馈启动和录制目标。这里未运行 TD GUI、人体推理或渲染，不主张「双击即可复现」。
