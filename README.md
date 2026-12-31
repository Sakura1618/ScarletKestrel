# 绯隼 AI · Scarlet Kestrel

**0.3.0 · M3 开发版已封存。** C162 在原版《尤里的复仇》1.001 的八张开发图上，用同一份 Wasm 完成 864 局并全胜。独立复跑和重放的 8,788,056 步全部核验一致。美国、苏俄、尤里九种阵营组合中，对 VERA 和 SkyLyn 分别都是每组 48/48。美军镜像保持 P56 的 96/96。

[交付模块](artifacts/0.3.0/ScarletKestrel.wasm) · [交付收据](artifacts/0.3.0/receipt.json) · [交互战报](experiments/m3/c162/index.html) · [逐局 CSV](experiments/m3/c162/matches.csv) · [汇总 JSON](experiments/m3/c162/summary.json)

| 对手 | 胜局 | 双起点均胜 | 每张图 | 中位步数 | 最长 |
|---|---:|---:|---:|---:|---:|
| VERA AI · Adaptive | 432/432 | 216/216 | 54/54 | 7,243.5 | 27,951 |
| SkyLyn Experimental 0.1.3 | 432/432 | 216/216 | 54/54 | 10,717.5 | 37,482 |

以上为开发成绩。相同地图、种子和交换起点之间有关联。没有开放留出、复验或预留地图，没有启动 M4 或多人。日常客户端、模组和快捷方式保持原样。

## 使用与复核

本项目只在隔离的原版 1v1 评测环境中加载。机器人必须占用 `StandardPlayer` 席位。推荐先阅读 [交接状态](STATUS.md)、[M3 对阵与复现](docs/M3.md)、[公平性审计](docs/M3公平性审计.md) 和 [设计](docs/设计.md)。打开交互战报后，选择对手和阵营格，再选场次，即可核对命令、己方事件所在的原始文件、终局、逐步哈希、独立录像和 C156 对照。

```powershell
Set-Location -LiteralPath 'I:\Red Alert 2\ScarletKestrel'
python -X utf8 -m tools.verify_m3
```

上面的命令会验证本机 0.3.0、计分原件、重放、当前代码、候选、评测器和归档索引。需要逐个读取所有压缩包及其原始文件并重新编译时，使用以下命令。取证时保留 `runs`、`lab` 与 `experiments/m3/archives`，原始日志和 ZIP 不随 Git 传输。

```powershell
python -X utf8 -m tools.verify_m3 --archives --rebuild
```

C162 的 SHA-256 为 `b6765166e3866305f62b5c2ea2e01d7b6309c690dd01749f70b0086276b50150`。策略与评测器标签为 `m3-c162`。运行识别码和全部证据路径见 [封存输入](experiments/m3/seal-final.json)。这个版本已在项目中交付，没有安装进日常游戏。

## 实验与历史版本

[实验索引](experiments/m3/README.md) · [1,424 批台账](experiments/m3/trials.csv) · [用时接近上限的局面](experiments/m3/analysis/delta-c162.csv) · [长局试验](experiments/m3/analysis/late-game.md)

- [C156 独立备份](artifacts/0.3.0-c156/ScarletKestrel.wasm) 首次在九组取得 864/864，并完成 8,809,907 步复验。[战报](experiments/m3/c156/index.html) 与 [检查记录](artifacts/0.3.0-c156/checkpoint.json) 单独保存。C162 保持全部胜场，减少 21,851 步。SS056 增加 832 步。
- [P56 · 0.2.1](artifacts/0.2.1/ScarletKestrel.wasm) 保留美军镜像 96/96 的 [原战报](experiments/m2plus/report/index.html) 和 [原有 969,383 步证据](docs/M2强化.md)。C162 的 96 局镜像合计 969,049 步。

## 运行原则

绯隼是独立的 StandardPlayer 电脑席位。Rust/Wasm 根据本席当前可见信息、己方状态、公开规则及已探索地形决策。Python 在局外组织实验与审计。禁止按地图名、种子、起点序号或对手身份切换战术。四域保持自管，六项援助都必须为零。失效和接管无法带来胜场。

**不要把该模块当作日常客户端的开放权限机器人使用。** 在普通 Compatibility 席位上，绯隼会拒绝下单。本项目的组局脚本明确传入 --standard-bot 1，SkyLyn 保持发布默认权限，VERA 使用原生 Adaptive。无需启动日常客户端。独立 lab/retail 只含七个固定归档，日常客户端、Mods、Extended、高清包、副驾驶、存档和快捷方式均不进入评测进程。

## 构建与测试

本机验证使用 Git、Python 3.15.2 标准库、MSVC、Rust 1.99.1 和 wasm32-unknown-unknown。额外的独立接口测试使用 Node.js 24，无第三方 npm 包。固定提交和哈希见 [版本锁](evaluation/sources.json)。首次准备使用 Git 和正常的本机工具链缓存。零售输入与对手仍须在原始清单指定的位置。

| 用途 | 项目根目录命令 |
| --- | --- |
| 新工作区拉取依赖及编译 | `python -X utf8 -m tools.build setup` |
| 验证资源和独立副本 | `python -X utf8 -m tools.workspace` |
| 重建工作副本 | `python -X utf8 -m tools.build bot` |
| M3 发布版与台账核对 | `python -X utf8 -m tools.verify_m3` |
| 当前 Wasm 和历史模块回归 | `node tests/suite.mjs --history` |
| Rust 策略单测 | `cargo +1.99.1 test --manifest-path bot/Cargo.toml --target x86_64-pc-windows-msvc --lib --locked` |
| Python 计分、隔离、回归 | `python -X utf8 -m unittest discover -s tests -v` |
| P56 的权限、改道、清场、部署和集火 | `node tests/tactics.mjs artifacts/0.2.1/ScarletKestrel.wasm` |
| 只读复核历史冠军 P56 | `python -X utf8 -m tools.m3_baseline` |
| P56 证据包与重编，仅在 P56 原代码树运行 | `python -X utf8 -m tools.verify_p56 --archives --rebuild` |
| E29 真实 Wasm 受控观测 | `node tests/seat.mjs artifacts/0.2.0/ScarletKestrel.wasm` |
| 标准权限和组局测试 | `python -X utf8 -m tools.build engine-tests` |
| M0 对照、超时与接管夹具 | `python -X utf8 -m tools.arena m0 --jobs 3` |
| 再核对 16 种开发布局 | `python -X utf8 -m tools.admit` |
| M2 只选 VERA 的 16 场配对 | `python -X utf8 -m tools.develop screen v16 "Recorded comparison" --jobs 6` |
| M2 历史索引 | `python -X utf8 -m tools.ledger` |

工作候选写入 lab/Bots/ScarletKestrel.wasm，每个新哈希的源码及字节会另存至 lab/candidates。正式评测时，候选和对手按候选哈希隔离在 lab/match-bots。每局保留原始输出、实际席位、每帧状态和审计，重复局另存。禁止覆盖 artifacts 下的交付文件。编译时要让 bot/.cargo/config.toml 生效，根目录下使用 tools.build 已处理。

## 版本与目录

| 位置 | 内容 |
| --- | --- |
| bot、tools、tests | Rust 机器人、局外评测与测试。 |
| evaluation、patches | [原始清单](evaluation/绯隼AI-原版评测清单.json)、[开发图准入](evaluation/development.json)、冻结规则与评测补丁。 |
| docs、experiments | [原始规划](docs/绯隼AI-项目规划书.md)、[M0](docs/M0.md)、[M1](docs/M1.md)、[M2](docs/M2.md)、[M2 强化](docs/M2强化.md)、[M3](docs/M3.md) 及各阶段记录。 |
| external | 固定版本的引擎副本和 SDK，不进入项目外层 Git。 |
| lab、runs | 构建目录、独立资源和原始证据。 |
| artifacts | [M1 基线 A](artifacts/0.1.0-a/ScarletKestrel.wasm)、[M1 对照 B](artifacts/0.1.0-b/ScarletKestrel.wasm)、[M2 版本 E29](artifacts/0.2.0/ScarletKestrel.wasm)、[M2 强化 P56](artifacts/0.2.1/ScarletKestrel.wasm)、[M3 C156](artifacts/0.3.0-c156/ScarletKestrel.wasm)、[M3 C162](artifacts/0.3.0/ScarletKestrel.wasm)。 |

M1 的旧版工具仅衡量两张图特定开局，不支持使用步兵提前取胜的 M2 功能判定。复核 M1 原始记录使用 `python -X utf8 -m tools.verify runs/round-m1-a-20261230T090229810429Z runs/proof-m1-a-20261230T090645816674Z --all-replays`。本轮只在本机开发，未执行外部发布。SDK 使用 [MIT](artifacts/LICENSE-wasm-sdk.txt)，引擎及补丁涉及的原有代码遵循 external/vera20k/LICENSE-GPL 和 LEGAL.md。禁止上传游戏资产、机器人和实验日志。
