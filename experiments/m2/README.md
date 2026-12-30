# M2 · 本机实验索引

[逐批台账](trials.csv)　·　[每批复算](reaudit.json)　·　[赛报](report/index.html)　·　[96 局数据](report/matches.csv)　·　[筛选与失败分析](../../docs/M2.md)

## 分母与筛选

2026 年 12 月 30 日共 55 批，包含 988 个实验场次、15,007,217 个原始模拟步。这里包含基线复跑、同编号策略对照、失效及参数筛选。M2 成绩只采用 E29 的单次完整 96 局。E29 另有独立的 96 局复跑与 96 个重放，计分时不重复加入。地图准入的 16 个短局和测试夹具也不参与计分。

- [最初的对照登记](PLAN.md) 与 [E00 至 E26](E00-E26.md)。首批两张图严格使用相同的八个编号，对照后才读取其余开发图的实际配置。
- G02 以 E26 为基础，每次单改展开半径或首波人数。8 组各 16 局，对 VERA 为 6、6、5、6、7、5、6、7 胜，没有超过原有 8 胜。
- E27 让增援步兵在出击时行军，到达接敌距离再展开，在 v16 为 9 胜。E28 逐个友军跟踪部署间隔，10 胜，未用作 E29 的基线。
- G03 在 E27 上逐项调参，每组 v16。G03-04 只把侦察前最大预备人数从 7 改为 10，取得 12 胜，冻结原字节作 E29。为了防止短样本误导，所有成绩都需要重新在完整清单中验证。
- E29 的候选、源码和评分记录在 [原始目录](../../runs/m2-e29-full-20261230T103901332808Z)，独立验证在 [复跑目录](../../runs/m2-proof-20261230T104439424488Z)。原候选由独立参数工作区构建，SDK 相对路径不同。切回主项目并更新包版本后，编译出的模块仍与参赛模块完全相同。
- E30 与 G04 在 E29 运行时独立做敏感性检查，使用隔离的 Wasm 文件和目录。E30 为 11/16。G04 是从先前成绩中选择的四个困难起点对，共 8 局一组，不能直接与 v16 或全量结果对比。没有修改计分进程的输入。
- 留出、复验、预留未参与评测或训练。每局计分必须完整满足公平审计。早期 E19 的 45 次对手停机保留为对手失效，未把接管后的结果计胜。

## 存档

每个包都从工作目录的 runs 子目录开始保存路径。归档中包含己方 Wasm、候选快照、命令、配置、原始输出、哈希、审计或回放。原始评测日志中的全局字段只供裁判使用，不得作为决策或学习输入。存档含本机路径，仅本地保存。禁止上传。此前 M0/M1 包保持不变。

| 包 | 内容 | 文件数 | 清单 |
| --- | --- | ---: | --- |
| [opening](archives/opening.zip) | 地图准入与 E00 至 E09 | 1,222 | [SHA-256](archives/opening.json) |
| [armor](archives/armor.zip) | E10 至 E19 筛选 | 1,196 | [SHA-256](archives/armor.json) |
| [scouting](archives/scouting.zip) | E19 失效版本全量、其余手工试验 | 2,307 | [SHA-256](archives/scouting.json) |
| [parameters](archives/parameters.zip) | G02、G03、G04 的独立参数工作区快照及赛果 | 2,502 | [SHA-256](archives/parameters.json) |
| [scores](archives/scores.zip) | E29 原始 96 局 | 689 | [SHA-256](archives/scores.json) |
| [proof](archives/proof.zip) | E29 复跑、单独录制和重放重算 | 1,253 | [SHA-256](archives/proof.json) |

共 9,169 个文件。项目工作目录已保留全部原件。在无历史记录的新工作区，将需要的包恢复至项目根目录下相同相对路径。不要覆盖已有实验。赛报所需的两个包为 scores 和 proof。原始启动命令包含绝对路径，同一机器按原位置恢复可直接验证。

```powershell
Get-ChildItem -LiteralPath 'experiments\m2\archives' -Filter '*.json' | ForEach-Object {
    python -X utf8 -m tools.evidence check $_.FullName --raw
    if ($LASTEXITCODE -ne 0) { throw "证据校验失败 $($_.Name)" }
}
```

参数实验用 tools.sweep 在 lab/sweeps 内构建，使用统一全局常量，工作区按时间戳新建。每份原始实验通过 m2.json 保存参数，environment.json 保存工具版本及源码哈希，source 保存可恢复代码。若恢复独立临时源码为正式项目，保留项目原本的 Cargo.toml 相对路径，只替换需要验证的 Rust 文件，并核对编译输出 SHA-256。独立试验完成后才考虑晋升为保留版。
