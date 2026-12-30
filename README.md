# 绯隼 AI · Scarlet Kestrel

**M2 通过。** 在原版《尤里的复仇》1.001 的美国镜像开发集上，0.2.0 / E29 对 VERA AI 为 34 胜 14 负，对 SkyLyn Experimental 0.1.3 为 40 胜 8 超时。每位对手的分母为 48，完整 96 局均独立复跑和重算。成绩仅覆盖开发集。留出、复验、预留及多人尚未开放。

[当前模块](artifacts/0.2.0/ScarletKestrel.wasm)　·　[交互赛报](experiments/m2/report/index.html)　·　[完整分析](docs/M2.md)　·　[进度交接](STATUS.md)　·　[设计](docs/设计.md)

## 在本机复核

在 PowerShell 进入项目根目录，执行下方命令从原始证据重算判决、对照逐帧状态与回放，无须重新比赛。

```powershell
Set-Location -LiteralPath 'I:\Red Alert 2\ScarletKestrel'
python -X utf8 -m tools.m2_verify runs/m2-e29-full-20261230T103901332808Z --proof runs/m2-proof-20261230T104439424488Z
```

要用预装的独立工具重新运行完整 96 局，执行下面这条命令。每次都会建立带时间戳的新目录。

```powershell
python -X utf8 -m tools.develop reproduce all "E29 local development repeat" --jobs 6
```

如需对新一轮再独立复跑和单独重放，可将其输出目录作为 tools.m2_verify 的第一个参数并加上 --reproduce --jobs 6。完整重放入口会先检查该轮通过两个独立门槛。仅核对原始成绩时，请使用本节第一条复核命令，不重复计分。

## 如何查看数据

- [逐局互动表](experiments/m2/report/index.html) 在本地浏览器中打开。选择 96 个编号之一可查看命令、日志、哈希与回放。可突出显示负局或超时局。
- [逐局 CSV](experiments/m2/report/matches.csv) · [汇总 JSON](experiments/m2/report/summary.json) · [55 批实验台账](experiments/m2/trials.csv) · [归档与复算记录](experiments/m2/README.md)。
- 实验文件在 runs，解释性文档和冻结压缩包在 experiments。更换工作区后需在空目录按原始相对路径恢复 scores 和 proof，才可重新校验或直接查看每局日志。命令核验还会校验本机的绝对路径。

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
| Rust 策略单测 | `cargo +1.99.1 test --manifest-path bot/Cargo.toml --target x86_64-pc-windows-msvc --lib --locked` |
| Python 计分、隔离、回归 | `python -X utf8 -m unittest discover -s tests -v` |
| E29 真实 Wasm 受控观测 | `node tests/seat.mjs artifacts/0.2.0/ScarletKestrel.wasm` |
| 标准权限和组局测试 | `python -X utf8 -m tools.build engine-tests` |
| M0 对照、超时与接管夹具 | `python -X utf8 -m tools.arena m0 --jobs 3` |
| 再核对 16 种开发布局 | `python -X utf8 -m tools.admit` |
| 仅筛选 VERA 的 16 场配对 | `python -X utf8 -m tools.develop screen v16 "Recorded comparison" --jobs 6` |
| 列示每批试验结果 | `python -X utf8 -m tools.ledger` |

工作候选写入 lab/Bots/ScarletKestrel.wasm，每个新哈希的源码及字节会另存至 lab/candidates。正式评测时，候选和对手按候选哈希隔离在 lab/match-bots。每局保留原始输出、实际席位、每帧状态和审计，重复局另存。禁止覆盖 artifacts 下的交付文件。编译时要让 bot/.cargo/config.toml 生效，根目录下使用 tools.build 已处理。

## 版本与目录

| 位置 | 内容 |
| --- | --- |
| bot、tools、tests | Rust 机器人、局外评测与测试。 |
| evaluation、patches | [原始清单](evaluation/绯隼AI-原版评测清单.json)、[开发图准入](evaluation/development.json)、冻结规则与评测补丁。 |
| docs、experiments | [原始规划](docs/绯隼AI-项目规划书.md)、[M0](docs/M0.md)、[M1](docs/M1.md)、[M2](docs/M2.md) 及各阶段记录。 |
| external | 固定版本的引擎副本和 SDK，不进入项目外层 Git。 |
| lab、runs | 构建目录、独立资源和原始证据。 |
| artifacts | [M1 基线 A](artifacts/0.1.0-a/ScarletKestrel.wasm)、[M1 对照 B](artifacts/0.1.0-b/ScarletKestrel.wasm)、[M2 版本 E29](artifacts/0.2.0/ScarletKestrel.wasm)。 |

M1 的旧版工具仅衡量两张图特定开局，不支持使用步兵提前取胜的 M2 功能判定。复核 M1 原始记录使用 `python -X utf8 -m tools.verify runs/round-m1-a-20261230T090229810429Z runs/proof-m1-a-20261230T090645816674Z --all-replays`。工作区只在本机维护。SDK 使用 [MIT](artifacts/LICENSE-wasm-sdk.txt)，引擎及补丁涉及的原有代码遵循 external/vera20k/LICENSE-GPL 和 LEGAL.md。禁止上传游戏资产、机器人和实验日志。
