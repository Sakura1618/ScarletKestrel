# 绯隼 AI · 交接状态

更新于 2026-12-30。**M0 评测环境与 M1 首个机器人已完成。** 当前保留 0.1.0-a，标签 m1-opening-a 对应首轮候选源码。阶段交付标签 v0.1.0-m1。M2 未开始，正式单挑验收未通过，未开展多人。

## 下一会话入口

1. 从 [AGENTS.md](AGENTS.md)、[README.md](README.md) 和 [设计](docs/设计.md) 了解公平边界。原规划书保留历史目录建议，实际工作区为 `I:\Red Alert 2\ScarletKestrel`。
2. 先核对本机原始日志和候选。再按需要重新编译，执行下方整套对战。全部命令在项目根运行。
3. 重点查看 [M1 失败分析](docs/M1.md) 中的 001 和 013，及 [实验记录](experiments/README.md)。原版客户端、日常配置、高清、Extended、副驾驶、存档、桌面快捷方式均不参与评测。

```powershell
python -X utf8 -m tools.evidence check experiments/m0-m1-evidence.json --raw
python -X utf8 -m unittest discover -s tests -v
python -X utf8 -m tools.build bot
python -X utf8 -m tools.arena round --jobs 3
```

## 已验证的基线

- [ScarletKestrel.wasm](artifacts/0.1.0-a/ScarletKestrel.wasm) 共 22,325 字节，SHA-256 为 `9110c530eb8911e780f2de24067da454eae701da47e97f424e24195db19fb807`。独立空缓存重建一致。当前 bot 源码与首轮标签相同。lab/Bots 下同名文件为工作副本。
- VERA20K 0.5.4 引擎提交 1ebc53b，SDK 提交 faa7dfe。评测器位于 lab/bin。external/vera20k 留有预期的 3 个文件差异，验证脚本要求其与登记补丁相同。禁止清除、重置或在源码副本上拉取覆盖。
- [M0](docs/M0.md) 基准对手互打，重复及重放均为 VERA 第 15,268 步获胜。独立权限、越权拒绝、隐蔽扰动、故障接管、超时、实际起点和全程审计均已测试。
- [M1](docs/M1.md) 原始编号 001、002、007、008、013、014、019、020。两张开发图、种子 1021，美国镜像。A 首轮 VERA 0/4，SkyLyn 4/4。全部正常终局，8/8 有效功能与审计证据，107,538 个回放帧均匹配。最高单局 P99 41,941，单帧峰值 77,451。B 对照同为 0/4、4/4，保留两套独立文件。B 的完整源码和编译命令分别见 m1-opening-b 标签与 [构建记录](artifacts/0.1.0-b/receipt.json)。
- [离线赛报](experiments/m1/index.html) 中每局有原始输出、审计和帧记录链接。首轮证据目录为 runs/round-m1-a-20261230T090229810429Z 与 runs/proof-m1-a-20261230T090645816674Z。最新固定命令复现为 runs/round-20261230T091127922715Z，不计新成绩。
- 已跑 Python 10 项、Rust 纯策略 5 项、宿主相关 61 项、评测器组局 8 项。需要候选的同观测测试在普通宿主测试中显式忽略，另由整套对战命令单独运行，四场景的实际 Wasm 指令一致。

## 仍未解封的范围与下一步

- 只可在 development 开发。已跑 ID 1、2。ID 4、5、10、11、13、23 尚未进入本轮固定规则表。扩展前核对其原始 MIX、有效摘要、规则哈希、双方 AMCV 和权限。holdout 4 图、confirmation 6 图、reserve 7 图都未参与开发，维持封存。
- VERA 四局全负，进攻、回防和增援衔接较弱。014 在首次主攻前未找到敌方建筑。013 在兵力掉至两辆后仍反复出击。M2 首先只改增援重整，保持经济和侦察不变，与 A 作相同编号对照。需要另测二厂现金门槛与第二条侦察路线。首辆坦克优先的单变量试验已经做过。
- 当前仅实现陆战美国开局。专门超武施放、海空岛图、其他阵营、参数优化、自我博弈与机器学习尚未实施。开发门槛仍需每位对手至少 34/48，不能用首轮外推。
