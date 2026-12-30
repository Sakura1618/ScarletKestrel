# 绯隼 AI · Scarlet Kestrel

本地离线项目。仅使用 VERA20K 0.5.4 和《尤里的复仇》原版数据，在 1v1 中独立控制一个美国电脑席位。先读 [进度](STATUS.md)、[原始计划](docs/绯隼AI-项目规划书.md) 与 [评测环境](docs/M0.md)。

## 从现有工作区运行

在 PowerShell 进入项目根目录。以下命令按顺序检查原料、运行审计单测和实际 M0 对照试验。

```powershell
Set-Location -LiteralPath 'I:\Red Alert 2\ScarletKestrel'
python -X utf8 -m tools.workspace
python -X utf8 -m unittest discover -s tests -v
python -X utf8 -m tools.arena m0 --jobs 3
```

新工作区先用 `python -X utf8 -m tools.build setup` 克隆并校验固定版本、构建独立引擎工具和负向测试模块。使用本机 Python 3.15 标准库、Git、MSVC、Rust 1.99.1 和 wasm32-unknown-unknown。仅修改项目目录中的文件，构建工具使用正常的本机工具链缓存。原版资产、已装 EXE 和 SkyLyn 必须与清单一致。

- `python -X utf8 -m tools.build engine-tests` 运行引擎的标准席位和组局测试。
- `python -X utf8 -m tools.build engine` 只重建独立 headless 工具。
- `python -X utf8 -m tools.build probe` 只构建权限和故障测试夹具。
- `runs/` 保留每次启动的命令、日志、结果、帧序列和单独的重放。版本库保存源码、补丁、关键夹具与实验证据索引。

严格限制 development，目前只给前两张图办理了规则核验。禁止将观战记录和裁判侧数据用于策略输入或训练。禁止在日常客户端使用未明确授予 StandardPlayer 的席位计分。
