# 绯隼 AI · 当前状态

## M3 进行中

北京时间 2026 年 12 月 31 日，本地分支 `develop/m3`。先读 [M3](docs/M3.md) 和 [实验记录](experiments/m3/README.md)。仅八张开发图，三种子双起点，未开 M4。日常目录仍为只读。先前美军冠军 P56 保持不动，`python -X utf8 -m tools.m3_baseline` 可从标签和原始证据核验。

- C95 是基于同一 Git 提交 `69e4bff` 的整合评测，目录 `runs/m3-c95-matrix-20261230T214818362733Z`，标签 `m3-c95`。已核对三阵营 15 个基础场景、九组合 54 个接触场景和原准入探针。美军镜像和苏俄对美国均已双对手全胜，其余要以完赛审计为准。
- C100 在尤里对苏俄 VERA 达 36 胜，11 负，1 超时。保留 `m3-c100-lab` 原分支快照，C102 已拆分侦察、火控、机动、生产。C103 只调延续补兵。C96 对两名可见狂兽人的反应在 46 场中新增 1 胜。C97 两个海战僵局均已通过换向结束，[4 场重放](experiments/m3/selfplay-c97.json) 共 81,631 步。
- 现用 `node tests/suite.mjs --history` 区分主线和 4 类历史专项，`python -X utf8 -m tools.m3_cross lab/Bots/ScarletKestrel.wasm` 在隔离副本内运行 810 个接触采样。主线与已计分版本以字节为准，不能混淆。只有整套计分、重复运行、录像重算和公平性通过才可标为已冻结。
- [C35 九组合战报](experiments/m3/c35/index.html) 的第一轮 864 局为 VERA 324/432、SkyLyn 398/432，美军镜像 96/96，但有 22 场对手失效，不能冻结。计分标签 `m3-c35`，目录 `runs/m3-c35-matrix-20261230T174210158964Z`。[镜像对比](experiments/m3/mirror-c35.json) 有 94 场步数与可比事件均未改变。
- [C52 对照报告](experiments/m3/c52/index.html) 的整轮战绩为 VERA 305/432、SkyLyn 427/432，美军镜像 96 胜。2 次对手失效，未通过。标签 `m3-c52`，原始目录 `runs/m3-c52-matrix-20261230T190528736873Z`。C35、C44、C52 [冷构建凭据](experiments/m3/rebuild-early.json)。
- C00–70 共 297 批、8,982 局已经复核入档，无候选失控，57 次对手失效均未获胜。禁止将各版胜局拼接在一起。
- [C67 全量计分](experiments/m3/c67/index.html) 783/864，VERA 351/432，SkyLyn 432/432。美军镜像 96/96，无双方停机、接管和超时。尚无本版整轮重放。三阵营均出现己方舰载机或导弹，见 [海陆凭据](experiments/m3/navy-c67.json)。尤里对苏军 VERA 只有 18 胜，继续优化。C78 四组合 172/192，其他组合不能据此推算。
- C67 在 `m3-c67`（`48c453d`）下保存，模块 `cda5f6fc077c47194b054805251fa28ae2f8815f3de159692d8360e20fa98523`，计分目录 `runs/m3-c67-matrix-20261230T200459627699Z`。评测器提交与机器人提交不同，报告必须传入 `--tag m3-c67` 单独核验参赛快照。已通过三方 15 个真实宿主可见性场景，见 [测试](runs/m3-hidden-20261230T195753790228Z/verified.json)。
- 新增 [C85 证据](runs/m3-c85-supply-20261230T210911141910Z/score.json)，苏俄对美国 VERA 48 胜、美军对苏俄 39 胜。标签 `m3-c85`。C84 尤里对苏俄 29 胜。C87 已通过跨 9 组合、54 场景和 810 个采样的宿主隔离测试。C80–81、84–85 和 87 已另外归档，累计 356 批、10,224 场。C79、82–83、88–92 和 96、100 的独立记录随后追加。目前已归档 454 批 11,754 局，双席同版本海军自测另外保存。
- 阶段最优线索包括 C44 的尤里对苏军 SkyLyn 48 胜、C57 美军对苏军 SkyLyn 48 胜、C62 警犬掩护对苏军 VERA 39 胜、C69 第 16 套尤里对美军 VERA 48 胜。C71 后的未完成工作集中在对苏军的步兵攻坚和三方整合。尚未冻结 M3，不得启动 M4。
- 大规模试验统一由 `tools.m3`、`tools.m3_sweep` 或 `tools.m3_race` 启动，每批目录只写一次。用 `tools.m3_verify` 复核，`tools.m3_ledger --freeze 起始序号 结束序号` 校验已完成且未归档的连续批次。对手失效不得计胜，禁止调整其预算。下列 M2 记录为历史状态。

## M2 历史基线

北京时间 2026 年 12 月 31 日。**M2 强化已经完成。** 0.2.1 / P56 在同一份 Wasm 下取得 VERA AI 48/48、SkyLyn Experimental 0.1.3 48/48，完整 96 局均经独立复跑、重放和公平性复核。这里只覆盖开发集中的美军镜像。M3、独立验收和多人均未开始。

## 本地交接

- 目录 `I:\Red Alert 2\ScarletKestrel`，分支 `m2-dominance`。交付标签 `v0.2.1-m2plus`，计分战术源码标签 `m2plus-p56`，提交 `33db56233d634c1c55ad96f5f38ce6da8490be72`。代码分支保持独立。保留 `main` 的 E29、M1 和本轮 P12、P21、P31、P37、P39、P44 标签。
- 先读 [AGENTS.md](AGENTS.md)、[README](README.md)、[强化战报](docs/M2强化.md)、[设计](docs/设计.md) 与 [实验索引](experiments/m2plus/README.md)。[交互战报](experiments/m2plus/report/index.html) 可离线打开。
- [交付模块](artifacts/0.2.1/ScarletKestrel.wasm) 29,492 字节，SHA-256 为 `ae793f22cfd0ca8ac1c864aeb69877bb602313f2460704b2c8413c86b1ccd7d3`。[交付收据](artifacts/0.2.1/receipt.json)。工作副本 lab/Bots 与原始计分模块一致。旧版 [E29](artifacts/0.2.0/ScarletKestrel.wasm) 保持独立。
- [计分原件](runs/m2-p56-final-20261230T155750798174Z/results.json)，[复验原件](runs/m2-proof-20261230T160150080884Z/verified.json)。96 局均在 40,000 步内获胜。969,383 个逐帧状态全部匹配。单局最高 P99 为 54,649，单帧峰值 73,551。四域全程 0xf、六项援助均为零，无任何机器人停机或接管。
- P 系列 211 批共 2,584 个试验场次，含对照与失败。11 个中间版本共发生 14 次对手失效，均不计胜。归档 15 份、25,480 个文件仅保存在本机，各包清单和台账已入库。详细范围见 [台账](experiments/m2plus/trials.csv)。
- 已跑 Rust 16 项、Python 24 项、宿主策略 61 项、组局 8 项、独立 Wasm 同观测与战术测试。已重编验证、检查交互赛报 96 个场次和 678 条链接。

## 常用复核

```powershell
Set-Location -LiteralPath 'I:\Red Alert 2\ScarletKestrel'
python -X utf8 -m tools.verify_p56
python -X utf8 -m tools.m2_verify runs/m2-p56-final-20261230T155750798174Z --proof runs/m2-proof-20261230T160150080884Z
node tests/tactics.mjs artifacts/0.2.1/ScarletKestrel.wasm
```

第一条 Python 命令核验交付时的工作树、资源和已记录比赛，不开新局。加 `--archives --rebuild` 会核验全部压缩包并在新的空目录离线重编。后续源码改变时可只用第二条 Python 命令核对历史赛程与原始回放。

## 保持边界

- 只使用独立的 lab 与 development 编号 001–096，地图 ID 为 1、2、4、5、10、11、13、23，种子 1021、2467、9733。留出 4 图、复验 6 图、预留 7 图仍封存。不要据此宣称通过 M4 或开启多人。
- 维持 StandardPlayer、玩家经济和四域自管。VERA Adaptive 不削弱。SkyLyn 的 Compatibility 原件及指纹保持不变。引擎 v0.5.4 / 1ebc53b 与 SDK faa7dfe，独立补丁仍只含原先的 3 个文件差异。不要重置 external/vera20k。日常游戏、Mods 和桌面快捷方式保持原状。
- 分支选择依赖能否早期看到至少两名美国大兵，当前 96 局与对手完全相关。软件没有读取其身份。后续可优先用合成合法观测复查迟到侦察、敌军混编、受阻通路、伪装和局部兵力估计，注意 051、071 的长局。开发集已经没有未胜编号，不能继续用这些局数估算未知地图胜率。
- 下一里程碑 M3 按原计划在开发集另外组织苏军、尤里、海陆和交叉阵营实验。保留当前美军协议不动，使用独立赛程与新实验前缀。等三阵营候选与评测器一起冻结，再决定正式验收。
