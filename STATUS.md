# 绯隼 AI · 当前状态

## M2 强化开发中

本地 m2-dominance 分支，E29 原件保持不变。P12 已实测 VERA 42/48、SkyLyn 40/48。P21 为 42/48、46/48，但出现 4 场相对 P12 的 VERA 回退。P26 的基地清场等待修复在 16 局回归测试有效，继续核对火线冲突与湖泊之战。所有测试仍在 development。参看 [实验设计](experiments/m2plus/PLAN.md)、[行军](experiments/m2plus/ROUTES.md) 和 [对照](experiments/m2plus/BATTLES.md)。其中间候选未经过交付级逐帧复跑与回放，旧版交付信息如下。

2026-12-30。**M0、M1、M2 已完成。** M2 同一份 E29 模块已满足开发集两个 34/48 胜场门槛，独立复跑及回放重算通过。M3、M4 与多人均未开始，不能把开发结果当作独立验收结论。

## 从这里继续

1. 阅读 [AGENTS.md](AGENTS.md)、[M2 战报](docs/M2.md)、[设计](docs/设计.md) 及 [实验索引](experiments/m2/README.md)。项目根目录为 `I:\Red Alert 2\ScarletKestrel`。
2. 本地 Git 交付标签为 `v0.2.0-m2`，战术源码标签为 `m2-e29`，上一阶段为 `v0.1.0-m1`。版本号从 0.1.0 更新为 0.2.0 后重新构建，字节与 E29 完全相同。保留所有旧版。
3. 在项目根目录核对证据。只读复核无需开局。重新比赛命令见 [README](README.md)。

```powershell
python -X utf8 -m tools.m2_verify runs/m2-e29-full-20261230T103901332808Z --proof runs/m2-proof-20261230T104439424488Z
python -X utf8 -m unittest discover -s tests -v
node tests/seat.mjs artifacts/0.2.0/ScarletKestrel.wasm
```

## 冻结交付

- [ScarletKestrel.wasm](artifacts/0.2.0/ScarletKestrel.wasm) 共 27,869 字节。SHA-256 为 `1908b8e4582022b90ee9b164925f6963202ba04c8d531ebcf4e6d5c180d6d6d2`。工作副本为 lab/Bots 同名文件。
- [原始计分轮](runs/m2-e29-full-20261230T103901332808Z/results.json) 对 VERA 34 胜 14 负，对 SkyLyn 40 胜 8 超时。所有分母均为 48。没有任何停机、失控、候选援助或对手替换。最高单局 P99 为 54,915，峰值 78,501。
- [复验依据](runs/m2-proof-20261230T104439424488Z/verified.json) 单独复跑 96 局，并分别录制重算。共 1,447,761 步，计分帧与复跑帧文件逐字节相同，回放每帧状态一致。复跑不计分。
- 已跑 Python 16 项、Rust 7 项。M0 的 61 项宿主测试、8 项组局测试仍保留。每份 M2 参赛字节另跑引擎内的实际 Wasm 同观测测试，0.2.0 增加了独立 ABI 测试。55 批共 988 个试验场次均已从原始数据复核，见 [台账](experiments/m2/trials.csv)。
- 固定 VERA20K v0.5.4 引擎 1ebc53b，SDK faa7dfe，独立补丁保持 M1 的 3 个文件差异。不要重置 external/vera20k 的工作树。日常游戏只读，候选必须在 StandardPlayer 席位运行。
- [交互赛报](experiments/m2/report/index.html) 可直接打开。6 份本机证据包和逐文件校验清单位于 experiments/m2/archives。交付评价只用 E29，绝不能复用早期 E19 被接管后的结果。

## 已知弱点与范围

- 仅开发集 8 张图、种子 1021/2467/9733、美军镜像。留出 4 图、复验 6 图、预留 7 图均保持封存。未做正式 1v1 验收，未开启多人。
- VERA 过线没有富余，城市突击战 0/6，火线冲突 2/6。对 SkyLyn 有 8 局超时，其中 4 局在岛屿之战。重点样例为 085 快攻减员、056 有余力却未终结、068 消耗战。增援和重整可继续改善。
- 两种战术由合法侦察发现的敌步兵数量触发，在这轮比赛中刚好与对手完全相关。未使用对手身份，但泛化尚未验证。后续保留 E29 复测，优先用开发集检查不同兵力、不同接敌距离和编队路径。
- 下一里程碑为 M3，仅在开发集针对苏军、尤里、海陆作战与跨阵营建立独立对照。先冻结完整跨阵营候选和评测器，再按原计划考虑解锁留出测试。当前 tools.develop 仍刻意限制为已核验的美国镜像 1v1。
