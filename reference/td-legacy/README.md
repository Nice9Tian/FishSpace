# TouchDesigner 参考快照

[资产索引](../README.md) · [版本关系](../../docs/history.md) · [读网络](../../docs/td-pipeline.md) · [读算法](../../docs/shader-audit.md)

这里回答「当时文件里是什么」。以下都是历史文本，不随新实现修 bug。`.frag` 依赖 GLSL TOP 注入的 `sTD2DInputs` 等符号；`.py` 由 TD 调用，依赖 `op`、`tdu` 或 `scriptCHOP` 等运行环境。不能直接用普通 Python、WebGL 或单文件播放器运行。

| 入口 | 原始位置和作用 |
| --- | --- |
| [glsl1_pixel.frag](glsl1_pixel.frag) | **A · 鱼躲避** 内嵌像素程序，等于 FishGLSL `999d6ca` 的正文。包含原注释及缺陷。 |
| [presentation.patch](presentation.patch) | **A → B · 白色小人** 的完整正文差异（格式规范化后）。恢复 `bebeb3a` 的 `vec3 uL` 与 `l = uL.r`，移除动态计算。不是修复补丁，也不会转换 TD 网络。 |
| [network.txt](network.txt) | 按功能摘录 `白色小人.toe` 的 `project1`，末尾分别列 `前后`、`for 2023` 和 `鱼躲避` 的对照片段。查 `L`、`Actor`、`Fish_Mass`、`glsl1`、`render2` 等方括号节点名。 |
| [script1_callbacks.py](script1_callbacks.py) | B：`script1` 把动作强度映射到目标半径；滤波、Lag、归零在 Python 之外。 |
| [script2_callbacks.py](script2_callbacks.py) | `WorldAABB` 从原点和尺寸求盒边界。A 少三处空行字符，逻辑相同。 |
| [script3_callbacks.py](script3_callbacks.py) | `cal_space_loc` 的逆投影与射线求交。 |
| [cal_r.py](cal_r.py) | `fish_look` 从向量求鱼体姿态。 |

四个 Python 正文取自 `白色小人`；在 `前后`、`for 2023` 中相应 DAT 正文字节也相同。A 也有后两项，没有这套分档回调。没有把默认示例 `glsl1_compute` 当作仿真内核收录。

## 对照 B，不另存一份近乎相同的 shader

在仓库根目录运行以下命令（Git、POSIX shell、GNU `sha256sum`）。只在临时目录应用，输出 SHA-256 应与下表右列一致。不要向工作树应用或提交生成物。

```sh
(
  set -eu
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  cp reference/td-legacy/glsl1_pixel.frag reference/td-legacy/presentation.patch "$tmp/"
  cd "$tmp"
  sha256sum glsl1_pixel.frag
  git apply --check presentation.patch
  git apply presentation.patch
  sha256sum glsl1_pixel.frag
)
```

## 提取口径

1. 只在仓库、归档之外对工作副本使用 `toeexpand`（此批复核工具版本 2025.32050）。检查 `.toc` 和 `.dir` 是否实际生成，不凭退出码推断。查 `.build`、`project1/*.n`（节点类型和有线输入）、`.network`（组件连接）、`.parm`（参数与表达式），再查相应 Text DAT。无需启动 GUI。
2. 对本批单文本 DAT，验证文件以 `2\n*` 起始、字节偏移 `[23,27)` 的大端无符号整数等于剩余字节数，取第 27 字节偏移起的正文。对原 Git 用 `git show <提交>:glsl1_pixel.frag` 取 blob，略去开头 UTF-8 BOM；不要拿 Windows 工作树的 CRLF 直接比。这一步的 SHA-256 用于[工程表](../projects.csv)。A、B 两个端点均做了全文字节比对。
3. 仓库阅读版统一 UTF-8 无 BOM、LF，去行末空白与末尾空行，以一个换行结束。补丁在两份同规则正文间生成；没有重写变量、注释或公式。原文与阅读版的哈希**不可混用**。

| 正文 | 原始字节数 | 原文 SHA-256 前 12 位 | 阅读版 SHA-256 前 12 位 |
| --- | ---: | --- | --- |
| A | 33,082 | `639c505ddfc5` | `0c010b27e6c9` |
| B | 32,363 | `ac1a5def80b1` | `3e688f5caa04` |
| script1_callbacks | 520 | `09804b33dcd3` | `b3323938d6d5` |
| script2_callbacks | 786 | `0f1a311280ad` | `c30e6cb739a3` |
| script3_callbacks | 3,244 | `5a584e764923` | `c44dec9d73de` |
| cal_r | 2,312 | `b64431d80515` | `543217557936` |

`network.txt` 是人工选取节点的静态摘录，去除面板布局、自动导出、模型文件夹等无关字段；外部绝对路径用 `<external>` 代替目录，保留文件名。`inputs` 沿用序列化索引，不能直接当作 shader 数组下标。参数名后的大整数是标志，不是数值；常数和表达式可同时保存在文件里，表达式不一定激活。未列项不代表零或节点不存在。这不是可重打包的工程。
