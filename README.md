# 绯隼 AI · Scarlet Kestrel

原版《尤里的复仇》1.001 的独立电脑席位机器人。Rust 编译为 Wasm，在 VERA20K 0.5.4 的 StandardPlayer 权限内行动。Python 只在局外组织试验、审计与报告。

**M0、M1 已完成。** 美国镜像首轮 8 局，对 VERA AI 0 胜 4 负，对 SkyLyn 4 胜 0 负。结果来自两张开发图和种子 1021。尚未达到稳定击败两位对手的目标。

[当前进度](STATUS.md)　·　[交付模块](artifacts/0.1.0-a/ScarletKestrel.wasm)　·　[首轮报告](docs/M1.md)　·　[离线赛报](experiments/m1/index.html)　·　[设计与边界](docs/设计.md)

## 在本机运行

使用 PowerShell，在项目根目录运行。已配置独立环境和保留版 A，无需启动日常客户端。

```powershell
Set-Location -LiteralPath 'I:\Red Alert 2\ScarletKestrel'
python -X utf8 -m tools.arena round --jobs 3
```

上面的命令先用实际 Wasm 做同观测检查，再跑清单中 8 个原始编号、8 局确定性复跑和单独的录制重算。每局最多 40,000 步。新数据进入 runs/round-时间戳，包含完整的启动参数、模块副本、场次记录、按帧哈希、审计、重放和指标。无须清理历史结果。只想检查开局时可执行 `python -X utf8 -m tools.arena smoke --id 13 --ticks 6000`，不计成绩。

**请保持 StandardPlayer。** 不要直接把候选复制到日常 Bots 目录当作普通开放席位运行。首版在开放权限下会拒绝下单。工具为同目录中的候选和对手分配不同策略，绯隼用 --standard-bot 1，SkyLyn 保持发布默认权限。

## 看结果，无需重跑

- [交互赛报](experiments/m1/index.html) 用浏览器直接打开。切换首轮、对照和开局差异，展开场次可查看日志、审计、回放链接。
- [首轮 A 数据](experiments/m1/A.csv) 和 [对照 B 数据](experiments/m1/B.csv) 以 UTF-8 BOM 保存。名为 tick 的时间量指模拟步。
- [原始证据包](experiments/m0-m1-evidence.zip) 与 [逐文件指纹](experiments/m0-m1-evidence.json) 包含 14 组实验。请保留本机原始 runs。新工作区若无 runs，在空目录解包恢复同一层级后再核对。
- 原版工具与配套评测器的证据见 [M0](docs/M0.md)。首轮及选择 A 的依据见 [M1](docs/M1.md)。

```powershell
python -X utf8 -m tools.evidence check experiments/m0-m1-evidence.json --raw
python -X utf8 -m tools.verify runs/round-m1-a-20261230T090229810429Z runs/proof-m1-a-20261230T090645816674Z --all-replays
python -X utf8 -m tools.verify runs/round-m1-b-20261230T090454168988Z
python -X utf8 -m tools.verify runs/round-20261230T091127922715Z --all-replays
```

## 开发与重建

本机验证的依赖为 Git、Python 3.15.2 标准库、MSVC、Rust 1.99.1 及 wasm32-unknown-unknown。首次构建会用到网络和正常的本机工具链缓存。固定版本和额外语言归档哈希见 [sources.json](evaluation/sources.json)。原始游戏输入仍须在清单指定的路径，且文件与登记哈希相符。

| 操作 | 项目根目录命令 |
| --- | --- |
| 新检出的工作区初始化 | `python -X utf8 -m tools.build setup` |
| 校验原版输入与本地副本 | `python -X utf8 -m tools.workspace` |
| 重新编译候选 | `python -X utf8 -m tools.build bot` |
| 重建评测工具或测试夹具 | `python -X utf8 -m tools.build engine` 或 `python -X utf8 -m tools.build probe` |
| Rust 纯策略单测 | `cargo +1.99.1 test --manifest-path bot/Cargo.toml --target x86_64-pc-windows-msvc --lib --locked` |
| Python 审计与历史记录回归 | `python -X utf8 -m unittest discover -s tests -v` |
| 宿主权限与组局测试 | `python -X utf8 -m tools.build engine-tests` |
| 跑基准对手、拒绝、接管和超时检查 | `python -X utf8 -m tools.arena m0 --jobs 3` |

编译候选会更新 lab/Bots/ScarletKestrel.wasm。每份新字节及源码先放入 lab/candidates/<SHA-256>。已交付的版本在 artifacts 下，禁止覆盖。不要从项目根直接调用裸 cargo build 编译 Wasm，bot/.cargo/config.toml 的目标特性和重定位压缩需要从 bot 目录生效。根目录的 tools.build 已处理此事。

## 目录与约束

| 路径 | 内容 |
| --- | --- |
| bot | 本席查询、规则决策、编队与 Wasm 入口。 |
| tools、tests、patches | Python 工具、负向夹具和相对 v0.5.4 的独立评测补丁。 |
| evaluation | [原始赛程](evaluation/绯隼AI-原版评测清单.json)、输入指纹和 [冻结规则](evaluation/battle.json)。 |
| docs、experiments | [原始规划书](docs/绯隼AI-项目规划书.md)、阶段文档和 [实验索引](experiments/README.md)。 |
| external | 固定提交的引擎副本及 SDK，独立于日常安装，不纳入外层 Git。 |
| lab、runs | 工具二进制、白名单资源、独立 Bots、逐局证据。大文件按实验归档。 |

只开放 development，目前评测入口已核验其中两张图。留出、复验、预留地图不用于开发。不得用全局日志训练或控制机器人。版本库仅在本机维护，未创建远程仓库。原版游戏资产和 SkyLyn 不进入源代码包。SDK 授权文本见 [MIT](artifacts/LICENSE-wasm-sdk.txt)，引擎及其补丁涉及的原有代码遵循 external/vera20k/LICENSE-GPL 与 LEGAL.md。
