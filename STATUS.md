# 绯隼 AI · 当前状态

## 当前交付

2026 年 12 月 31 日，北京时间。项目位于 `I:\Red Alert 2\ScarletKestrel`，分支 `develop/m3`。**M3 开发目标达成，0.3.0 已在本地封存。** 开放范围仍为八张 development 地图、原版 1v1。未运行 M4，未触碰留出、复验、预留地图，也未进行多人开发。日常客户端、GameData、模组、存档和快捷方式均未改动。

- [C162 交付模块](artifacts/0.3.0/ScarletKestrel.wasm) 105,017 字节，[收据](artifacts/0.3.0/receipt.json)。SHA-256 为 `b6765166e3866305f62b5c2ea2e01d7b6309c690dd01749f70b0086276b50150`。
- 策略与评测器标签 `m3-c162`，提交 `2a0fd59412787fe78f5f3204fda8927032056183`。交付标签 `v0.3.0-m3` 同时保留文档、收据和实验索引。历史标签不得移动。
- [计分原件](runs/m3-c162-matrix-20261231T052824662506Z/score.json) 与 [复跑和重放](runs/m3-proof-20261231T054807980283Z/verified.json) 覆盖 864 局。VERA、SkyLyn 各 432/432，九种阵营组合每位对手各 48/48。双胜 432/432 对，两个起点分别 432/432。美军镜像 96/96。8,788,056 步逐步一致。
- 候选全程 StandardPlayer，四域自管，六项援助均为零。8,788,920 次候选守护检查，无失效、接管或超时。最高单场 P99 为 153,915，单帧峰值 207,581。对手保持原件和原策略。
- 8 局建成船厂，6 局建成重舰，5 局记录到己方舰载机或导弹。[海上活动](experiments/m3/navy-c162.json) 只证明生产、移动与发射的已记录部分。
- [战报](experiments/m3/c162/index.html) · [完整对阵与阶段历史](docs/M3.md) · [公平性审计](docs/M3公平性审计.md) · [设计](docs/设计.md) · [迭代记录](experiments/m3/README.md) · [实验台账](experiments/m3/trials.csv)。

## 从这里继续

在不改变代码的情况下，先检查当前源码树和已封存证据。

```powershell
Set-Location -LiteralPath 'I:\Red Alert 2\ScarletKestrel'
git status -sb
python -X utf8 -m tools.verify_m3
python -X utf8 -m tools.m3_baseline
```

完整归档与离线重编使用 `python -X utf8 -m tools.verify_m3 --archives --rebuild`。封存器同时检查当前工作文件。若已切换到新候选，先检查分支，禁止直接用旧文件覆盖新工作。历史复跑的独立核验命令见 [M3 复现](docs/M3.md)。

1. 仅重做开发回归时，为新候选、新试验、原始记录和证据包分别建立新名称。不能修改已封存的计分原件。全程使用原版资源、候选标准权限和原始对手，不以观战数据决策。
2. 旧版 [C156 全胜备份](artifacts/0.3.0-c156/ScarletKestrel.wasm) 与 [P56](artifacts/0.2.1/ScarletKestrel.wasm) 均可独立回查。C156 全量复跑标签为 `m3-c156-verified`，P56 交付标签为 `v0.2.1-m2plus`。P56 仅覆盖美军镜像。
3. [长局清单](experiments/m3/analysis/delta-c162.csv) 仍有 10 局达到 30,000 步，最长 37,482 步。C162 较 C156 有 8 局提前结束，SS056 晚 832 步，其余 855 局时间不变。C157 直接提高集结人数和 C158 持续追加步兵都造成过未胜。C159 旧订单处理缺陷已修复，不能直接采用旧稿。
4. 历史台账累计 1,424 批 29,078 个实验场次，含重复配对、淘汰版本、超时和 76 次对手失效。它们不能纳入交付胜率。另有不计分的双席自战和合成测试。
5. 下一阶段为规划书中的 M4 独立验收。等待用户明确开放后，先锁定候选、参数、对手和规则，再按规划分阶段进行。当前不应预读其他地图做分析或调优。多人仍须等待 1v1 正式验收。

[规划书](docs/绯隼AI-项目规划书.md) · [原始清单](evaluation/绯隼AI-原版评测清单.json) · [M2 强化记录](docs/M2强化.md) · [M2](docs/M2.md) · [M1](docs/M1.md) · [M0](docs/M0.md)
