# 绯隼 AI · 当前状态

## M3 当前交接

北京时间 2026 年 12 月 31 日。分支 `develop/m3`。P56 的交付目录、两个标签及美军镜像证据保持不变。日常游戏客户端、资源、存档和模组没有参与运行。只开放 8 张 development 地图。未运行 M4 或多人。

**C156 的同一份 Wasm 已完成原版 1v1 全部 864 局并全胜。** VERA 和 SkyLyn 各 432/432，美军镜像 96/96，交换起点双胜 432/432 对。计分已从原始文件重新审计，8,809,907 步，操作峰值 207,581，单局最高 P99 为 153,915。[对阵表](docs/M3.md) · [原始计分](runs/m3-c156-matrix-20261231T032231463274Z/score.json) · [P56 对照](experiments/m3/mirror-c156.json) · [海军附录](experiments/m3/navy-c156.json) · [公平性复核](docs/M3公平性审计.md)。

- 同一策略、测试及评测工具标签 `m3-c156`，提交 `d800ecec78ca19c769784f36c64ae30204613c87`。模块 SHA-256 为 `6a90eede0c65352b0a83a60f76130a07b18e822012fe3222b55fdbb3b2444978`。C155 与 C156 二进制相同。独立重编已核对。
- [独立复跑和重放](runs/m3-proof-20261231T034649085270Z/verified.json) 已完成 864 局，8,809,907 步全部一致。[来源核验](experiments/m3/provenance-c156.json) 和 [交互战报](experiments/m3/c156/index.html) 均通过。尚未签收 0.3.0。中断时先查现有进程和证据，禁止重复启动同一任务或覆盖已有目录。
- [长局实验](experiments/m3/analysis/late-game.md) 独立使用 C156 的源码副本。C157 增大集结人数、C158 额外补兵均未保住全胜。C159 车厂扩建有订单来源问题，且扩测出现对手失效。C160 修复非扩建订单的误取消。C161 只在美苏常规矿车体系尝试扩建，正在评估。若修改交付候选，须重新完成九种对阵全量计分、审计和复验。
- 先看 [实验记录](experiments/m3/README.md) 和 [版本化台账](experiments/m3/trials.csv)。归档至 C159，含 1,412 批、27,856 场，包括对照和失败。后续阶段完成后逐批追加。自战、准入与独立复跑不计入实战胜率。

## M3 历史节点

- [C154 苏俄镜像](experiments/m3/records/c154-c154.json) 对两位对手各 48/48，1,291,127 步。C155 只提高应急变卖所需的可见武装矿车数量。已验证真实宿主中下令当帧失去视野会阻止出售。C155 的 18 局同模块双席自战均在陆战阶段结束，重放核对通过。C153 尤里对苏俄、C155 苏俄镜像各自完成 96/96。
- [C152 尤里对苏俄](experiments/m3/records/c152-c152.json) 专项对 VERA 48/48 胜，`m3-c152` 对应 `b5fb681`，离线重编一致。46 场与 C147 的可比日志和结束时间一致，追回 YS052，保住 YS054。新版本把可见采矿设施和前哨后的车厂分开处理。C153 统一火控类型与油井判断。
- [C138 完整战报](experiments/m3/c138/index.html) 858/864 胜。VERA 426/432，SkyLyn 432/432，美军镜像 96/96。比 C120 追回 18 场且没有回退。提交 `991bfb1`，标签 `m3-c138`，8,895,558 步，尚未做整套复跑。六场败局为苏俄镜像 SS006、039、040，尤里对苏俄 YS003、006、052，均是 VERA。详见 [审计与对照](docs/M3.md)。
- C123 的 48 局和 C134 的 96 局已各自重放通过。C145 苏俄镜像 47/48，C147 尤里对苏俄 47/48，分别仍负 SS040 和 YS052。保留 `m3-c149-lab`。C146、148 比较受掩护的生产区进攻和经济响应，C149、150 比较尤里工业区前集结策略。只按己方事件和终局做选择，未用地图、种子、敌方国家或控制器名。
- [C120 完整战报](experiments/m3/c120/index.html) 840/864 胜，VERA 408/432，SkyLyn 432/432，美军镜像 96/96，24 负且无超时，尚未附整轮复跑。标签 `m3-c120`，提交 `5bf0446`。C123 尤里镜像和 C134 美军对苏俄、苏俄对尤里各 48/48，单列专项证据。C124 对苏俄镜像与 C136 尤里对苏俄各 45 胜。C138 已整合这些响应。不得拼接胜局。
- [C95 战报](experiments/m3/c95/index.html) 为前一轮记录。821 胜、41 负、2 超时。VERA 389/432，SkyLyn 432/432，保持美军镜像 96 胜。全部健康且每组至少 35/48，尚无整套逐步复跑。标签 `m3-c95`，提交 `69e4bff`，目录 `runs/m3-c95-matrix-20261230T214818362733Z`。[审计与复现入口](docs/M3.md)。
- [C67](experiments/m3/c67/index.html) 原为 783 胜，无异常。[C35](experiments/m3/c35/index.html)、[C52](experiments/m3/c52/index.html) 分别发生 22 和 2 次对手失效，仅作失败对照。所有完整版本均保留在独立目录与 Git 标记下。P56 仍保留原始交付版和独立 96 局证据。
- 主线 C102 之后把侦察、机动、火控和训练分离。C103 实测尤里对苏俄 37/48，C107 美军对苏俄 46/48，均为 VERA 专项，尚未作为一份模块整合。C97 双席海战自测的 4 个场次都已分出胜负，81,631 步重放一致，不计入对手样本。
- C115 以后的分轮实验与积分材料各自独立。新一轮计分使用干净的同一提交和唯一标签。先运行 `node tests/suite.mjs --history`、`python -X utf8 -m tools.m3_cross lab/Bots/ScarletKestrel.wasm` 与 `python -X utf8 -m tools.m3_hidden lab/Bots/ScarletKestrel.wasm`。最终模块与评测器必须验证完整复跑和重放，再使用 `tools.verify_m3` 封存 M3，不能开启 M4。
- 大规模试验统一由 `tools.m3`、`tools.m3_sweep` 或 `tools.m3_race` 启动，每批目录只写一次。用 `tools.m3_verify` 复核，`tools.m3_ledger --freeze 起始序号 结束序号` 校验已完成且未归档的连续批次。对手失效不得计胜，禁止调整其预算。下列 M2 记录为历史状态。

## M2 历史基线

北京时间 2026 年 12 月 31 日。**M2 强化已经完成。** 0.2.1 / P56 在同一份 Wasm 下取得 VERA AI 48/48、SkyLyn Experimental 0.1.3 48/48，完整 96 局均经独立复跑、重放和公平性复核。这里只覆盖开发集中的美军镜像。下列交接内容仅适用于 M2 的历史工作树。

### M2 本地交接

- 目录 `I:\Red Alert 2\ScarletKestrel`，分支 `m2-dominance`。交付标签 `v0.2.1-m2plus`，计分战术源码标签 `m2plus-p56`，提交 `33db56233d634c1c55ad96f5f38ce6da8490be72`。代码分支保持独立。保留 `main` 的 E29、M1 和本轮 P12、P21、P31、P37、P39、P44 标签。
- 先读 [AGENTS.md](AGENTS.md)、[README](README.md)、[强化战报](docs/M2强化.md)、[设计](docs/设计.md) 与 [实验索引](experiments/m2plus/README.md)。[交互战报](experiments/m2plus/report/index.html) 可离线打开。
- [交付模块](artifacts/0.2.1/ScarletKestrel.wasm) 29,492 字节，SHA-256 为 `ae793f22cfd0ca8ac1c864aeb69877bb602313f2460704b2c8413c86b1ccd7d3`。[交付收据](artifacts/0.2.1/receipt.json)。工作副本 lab/Bots 与原始计分模块一致。旧版 [E29](artifacts/0.2.0/ScarletKestrel.wasm) 保持独立。
- [计分原件](runs/m2-p56-final-20261230T155750798174Z/results.json)，[复验原件](runs/m2-proof-20261230T160150080884Z/verified.json)。96 局均在 40,000 步内获胜。969,383 个逐帧状态全部匹配。单局最高 P99 为 54,649，单帧峰值 73,551。四域全程 0xf、六项援助均为零，无任何机器人停机或接管。
- P 系列 211 批共 2,584 个试验场次，含对照与失败。11 个中间版本共发生 14 次对手失效，均不计胜。归档 15 份、25,480 个文件仅保存在本机，各包清单和台账已入库。详细范围见 [台账](experiments/m2plus/trials.csv)。
- 已跑 Rust 16 项、Python 24 项、宿主策略 61 项、组局 8 项、独立 Wasm 同观测与战术测试。已重编验证、检查交互赛报 96 个场次和 678 条链接。

### M2 常用复核

```powershell
Set-Location -LiteralPath 'I:\Red Alert 2\ScarletKestrel'
python -X utf8 -m tools.verify_p56
python -X utf8 -m tools.m2_verify runs/m2-p56-final-20261230T155750798174Z --proof runs/m2-proof-20261230T160150080884Z
node tests/tactics.mjs artifacts/0.2.1/ScarletKestrel.wasm
```

第一条 Python 命令核验交付时的工作树、资源和已记录比赛，不开新局。加 `--archives --rebuild` 会核验全部压缩包并在新的空目录离线重编。后续源码改变时可只用第二条 Python 命令核对历史赛程与原始回放。

### M2 保持边界

- 只使用独立的 lab 与 development 编号 001–096，地图 ID 为 1、2、4、5、10、11、13、23，种子 1021、2467、9733。留出 4 图、复验 6 图、预留 7 图仍封存。不要据此宣称通过 M4 或开启多人。
- 维持 StandardPlayer、玩家经济和四域自管。VERA Adaptive 不削弱。SkyLyn 的 Compatibility 原件及指纹保持不变。引擎 v0.5.4 / 1ebc53b 与 SDK faa7dfe，独立补丁仍只含原先的 3 个文件差异。不要重置 external/vera20k。日常游戏、Mods 和桌面快捷方式保持原状。
- 分支选择依赖能否早期看到至少两名美国大兵，当前 96 局与对手完全相关。软件没有读取其身份。后续可优先用合成合法观测复查迟到侦察、敌军混编、受阻通路、伪装和局部兵力估计，注意 051、071 的长局。开发集已经没有未胜编号，不能继续用这些局数估算未知地图胜率。
- 下一里程碑 M3 按原计划在开发集另外组织苏军、尤里、海陆和交叉阵营实验。保留当前美军协议不动，使用独立赛程与新实验前缀。等三阵营候选与评测器一起冻结，再决定正式验收。
