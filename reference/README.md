# 原件索引与复核方法

[首页](../README.md) · [作品集导读](../docs/design.md) · [工程谱系](../docs/history.md) · [TD 文本快照](td-legacy/README.md)

下面的原件名都相对于只读归档根，不是仓库内的失效链接。公开仓库保留解释、查找键、必要的历史代码与缩图；大文件仍在原件库。需要复查原件时，向项目维护者提供**相对路径和指纹**，由有权限的人核对。没有原件也能读懂两条线、取出两份着色器、查参数和比较画面。

## 如何查找

- [projects.csv](projects.csv)：按内部保存时间排列的 **200 个唯一 `.toe`**。`saved` 不推断时区；`nodes` 为 `project1` 自身加下属 `.n` 数；`pixel_sha256_8` 是内嵌 `glsl1_pixel` 正文指纹，空白表示无此记录，`fishglsl_commit` 空白表示没匹配到 Git 版本。`toe_sha256` 才是整个工程的 SHA-256。
- [assets.csv](assets.csv)：**其余 1,053 个文件**，含两份归档说明。74 个单文件逐一索引；两套序列按目录汇总 979 帧。目录行的摘要是对按文件名升序拼接的 `小写文件SHA256␠␠文件名换行` 做 SHA-256（UTF-8、两个 ASCII 空格、LF，仅文件名）。大小为字节总和。文件名中的空格、数字、拼写按原件保留。
- 计数边界：五个材料目录共 **1,251** 个内容文件，不含 `.git`；再加 `README_MANIFEST.md`（去重与别名）、`TOE_EVOLUTION_HISTORY.md`（工程台账）为 1,253。独立仓库 `.git` 的内部文件不纳入索引；随 Git 存储变化的文件数不是作品数量。[六篇云文档](../docs/archive-notes/README.md)单独随本仓库保存，不在 1,251 内。
- 本次以台账附录 A 为底，核对全部工程路径、大小和摘要前缀，重算文件 SHA-256；复核 `rechecked=yes` 的 **37** 项（18 个具名文件 + 19 个关键备份）时还独立解包，比对构建、时间、节点数与适用的像素程序指纹。其余内部字段沿用台账。Git 侧检查 11 个提交中 10 个着色器版本，按[正文口径](td-legacy/README.md)匹配；短指纹用来定位，不能代替全文相等验证。

**可选复核**：有原件时，在仓库根目录用 Python 3.11+ 运行 `python3 reference/verify_archive.py "$ARCHIVE"`（`ARCHIVE` 指向含 `README_MANIFEST.md` 的目录）。[检查脚本](verify_archive.py)只读两张表及原件，核对工程文件摘要、其他资产摘要和计数，报告缺失、差异和未登记文件；不解包、执行或改写历史工程。无原件时仍可[单独核对 A/B 文本](td-legacy/README.md)。

## 01_TouchDesigner_Main · 看效果还是看输入？

工程选择见[TD 管线](../docs/td-pipeline.md)。下表是 `ffprobe` 视频流信息与抽帧观察，不是实时性能测试。视频均为 1920×1080；帧率指文件，不代表 TD 帧耗。**输入与输出时长不同，不能按同一秒数逐帧配对。**

| 用途 | 文件 | 可复查的内容 |
| --- | --- | --- |
| 看响应 | `outputfish_2.mov`（53.38 s）、`outputfish.mov`（51.03 s） | 60 fps，只有视频轨。`白色小人` 的输出节点明确指向前者；可看约 11 s 的稀疏、22 s 开始可见的回填、34 s 的密集。两片都有白色人形，不能据此认定来自同一次运行。 |
| 看调试过程 | `fish.mp4`、`fish_2.mp4`（均 94.60 s） | 30 fps，有音轨。约 10–45 s 可并看 TD 网络、人物输入、圆环和鱼群；约 63 s 后可见方形鱼群视图。抽样画面相似但文件不同，不指定哪一份是母版。 |
| 追踪输入候选 | `personwalk.mp4`（25 fps，19.60 s）、`tmp/walk_0001…0490.jpg` | 数字人物行走；`前后`、`for 2023` 引用视频而非直接读取这一串图片。 |
| 停留对照 | `person_stop5s.mp4`、`person_stop15s.mp4`、`person_stop30s.mp4` | 30 fps，总长约 26.63 / 30.57 / 45.43 s。文件名并非总时长或实测反馈时延。末者为 `白色小人` 的输入。另有 `jieweidingge.mp4`（25.77 s，人物画面）。 |
| 造型与缓存 | `man.obj` / `man.mtl`、`final low poly character  rigged.blend`、`TDImportCache/` | 白人形 File In 引用 OBJ；不把 Blender 工程和四个 `.tdc` 缓存视为运行必需，也不假定它们与输入视频有确定的导出关系。 |
| 静帧 | `人动.png`、`人不动.png`、`4月18日*.png` | 这些图主要是人物，不是完整互动效果。对照圆环与鱼看 `render1/2.png`；看鱼群疏密查 `逃跑的鱼.png`、`安静的鱼.png`、`安静的鱼2/3.png`、`out1.tiff`。部分有透明通道。 |

## 02_FishGLSL_Shader 与 03_History_Prototypes · 查技术来源

- `02_FishGLSL_Shader`：独立 Git 历史及工作树。旧散落同名 `.frag` 据去重清单为早期 `c493a14`，不应按文件名覆盖末版。[提交与快照关系](../docs/history.md)给出没有对应工程的中间提交。
- `03_History_Prototypes/2025_10-12_Early_TD` 存早期七个具名工程和 119 份备份；`WeChat_Exclusive` 存六个独有文件。目录名不是日期或版本号。`Backup/前后.13.toe`、`.19.toe` 在 **01** 中，清单记为另存/外发别名，不能再计一次。
- `TopView_Walk_Test/tst_preson.mp4`（原拼写）：约 16.35 s，30000/1001 fps，490 帧。对应目录 `tmp_moive/` 只留 `tst_0001…0489.jpg`；清单记末帧与前一帧相同。`前后.6`、`.13`、`.19` 的 `moviefilein2` 保留同名外部路径，与后来的 `personwalk.mp4` 区分。

## 04_Spatial_Design 与 05_Docs_Portfolio · 查设计来源

| 目录 | 用途与定位 |
| --- | --- |
| `04_Spatial_Design/Station_Concept_Early` | `miro记录.txt`（[调研摘读](../docs/research.md)）；`车站场景.skp`、`车站.skp`、`车站门.skp`、`造型设计.skp`、`渲染用.skp`、`.skb` 备份、光效/视觉/实景参考及普通、噪点版渲染。和下一目录有同名异图。 |
| `04_Spatial_Design/Final_Space` | `完整设计.skp` / `完整设计*.png` 看整体与平面；`骨架设计.skp` / `骨架.png` / `back.png` / `front.png` 看肋架与外壳；`三视图渲染用.skp` / `正视图*` 看外形；`场景效果图.skp` / `渲染图.png` 看月台；`切面图.skp`（另有 `.skb`）/ `1.png` / `2.png` 看坐姿、座背与不同光线。按内嵌模型预览和渲染内容归类，未做 CAD 尺寸或模型依赖验证。 |
| `05_Docs_Portfolio` | `fishmove_418.pdf` 日文八页、`pages_1_to_8/` 对应单页；`游鱼.pdf` 与 `项目二-冥想.pdf` 是两份中文八页稿。按[逐页对照](../docs/design.md)检索，不能把文件数当成方案数。 |

## 公开衍生图与使用边界

只保留说明本项目所需的低分辨率 JPEG，重新编码并去除原始元数据。没有发布原视频、序列、二维码、人物采集素材或独立可用的三维资产。

| 仓库预览 | 来源与处理 |
| --- | --- |
| [疏密对照](../docs/images/stillness.jpg) | `01` 的 `outputfish_2.mov`，约 11 s、34 s 两幅等比缩小横拼，保持原黑底。 |
| [站台](../docs/images/station.jpg) | `Final_Space/渲染图.png`，缩小、透明处垫白。 |
| [结构](../docs/images/shell.jpg) | 同目录 `完整设计.png`、`back.png`、`front.png`，裁透明边后拼排，比例不统一，不可量尺。 |
| [坐姿切面](../docs/images/section.jpg) | `fishmove_418.pdf` 第 8 页插图，裁去页边文字与二维码后缩小；鱼是作品集示意的一部分。 |

**授权提醒**：最早的 `鱼_20251018_初版` 在 `base1/text1` 等 DAT 有外部教程署名及禁止转售、商用、改后售卖的说明。后续重写网络不等于取得网格授权。`鱼.toe` 的 `transform1.data` 和两线末版 `transform2.data` 同指纹（`fc4110eb0883…`），但不能由此追认网格的具体来源或许可。项目图仅作记录；新实现应另作或确认可用的鱼、人、空间与声音素材，记录来源、作者、许可和用途。未经确认，不分发旧模板、锁定数据、外部参考图、游戏截图或演示原片。
