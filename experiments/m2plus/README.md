# M2 强化 · 实验索引

[逐局战报](report/index.html)　·　[对照表](report/matches.csv)　·　[汇总](report/summary.json)　·　[逐批记录](trials.csv)　·　[原始复算](reaudit.json)　·　[分析与局限](../../docs/M2强化.md)

基线是 [E29](../m2/README.md)。本阶段新增 211 批，2,584 个试验场次，35,477,957 步。包含重复使用的开发编号和失败方案。P56 的成绩只计本轮 001–096，另外 96 局独立复跑和 96 份回放均未计分。工具会在启用开发图条件后独立重读每批原始命令和结果。所有试验的候选技术负及援助违规均为零。

## 顺序与证据

1. [试验约定](PLAN.md) 和 [P00–P04 行军诊断](ROUTES.md)。
2. [P04b–P27 开局和阵形](BATTLES.md)。
3. [P28–P56 清场与装甲增援](ENDGAME.md)。
4. [重构一致性](comparison.json)、[空目录重编](rebuild.json)、[战报检查](report-check.json)、[测试收据](tests/tests.json)。
5. [原始计分](../../runs/m2-p56-final-20261230T155750798174Z/results.json) 与 [独立证书](../../runs/m2-proof-20261230T160150080884Z/verified.json)。

| 同一模块的完整轮次 | VERA | SkyLyn | 备注 |
| --- | ---: | ---: | --- |
| E29 | 34/48 | 40/48 | 上版冻结基线 |
| P12 | 42/48 | 40/48 | 有效绕行和出厂保护 |
| P21 | 42/48 | 46/48 | 四胜四负互换，需复查局部回退 |
| P39 | 48/48 | 46/48 | 首个对 VERA 全胜版本，已复跑重算 |
| P44 | 48/48 | 46/48 | 移除试验开关和位置诊断，已复跑重算 |
| P56 | 48/48 | 48/48 | 当前交付，已复跑重算 |

**失效隔离。** P08-01、P08-02、P25-04、P36c-01、P36c-02、P42-04、P48-02 和 P50b 的四个变体，共 11 个候选出现 14 次对手停机。台账中的 opponent_failure 均未计胜。原始失败保留，不修补对手，不给其更低预算，不使用接管后结果。另有部分未产生预期策略动作的调试轮，不作为该项策略的成功证据。

## 本机保全

[逐包清单](inventory.json) 含 15 个 ZIP 包，共 25,480 个文件，逐包、逐文件与本机原件比对通过。计分包为 [p56-p56](archives/p56-p56.zip)，复验包为 [proof-p56](archives/proof-p56.zip)。两份独立清单分别为 [计分清单](archives/p56-p56.json)、[复验清单](archives/proof-p56.json)。原件在 runs，压缩包在本机 experiments/m2plus/archives，新增 ZIP 不进入 Git。换机时应将需要的包按原路径还原到空目录，不能覆盖旧实验。核验命令中的绝对路径以本机 I 盘为准。

台账的 directory 指向 runs 的原件。每批 m2.json 记录参赛编号、调参差异和模块指纹，environment.json 记录代码及评测环境，source 是提交当时的实际源码副本。参数试验的 Cargo.toml 使用隔离工作区相对路径。恢复到项目 bot 下时保留本机 SDK 的正确相对路径，并复核产物哈希。

例子中只读本席位的 P00 证据，列出 085 最初接触时的位置与任务。诊断模块输出的是限长抽样，不能把缺失值解读为视野外敌情。后期交付版移除了位置诊断。

```powershell
python -X utf8 -m tools.sight runs/m2-p00-sight-20261230T143023843156Z 85 --from-tick 3550 --to-tick 4250 --detail
python -X utf8 -m tools.verify_p56 --archives --rebuild
```

后续实验使用新前缀和新目录，保留 P56 分数、源码和回放。当前软件只对原版 1v1 开发赛程计分，严禁把这些裁判数据输入策略。
