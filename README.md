<div align="center">

# ◉ KeyDock

**一个窗口，管理手边的 FIDO2 安全密钥。**

[![Desktop](https://github.com/xingwangzhe/KeyDock/actions/workflows/ci.yml/badge.svg)](https://github.com/xingwangzhe/KeyDock/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/license-MIT-0b7763)](LICENSE)
![nsh](https://img.shields.io/badge/nsh-0.10.0-153543)

[下载](https://github.com/xingwangzhe/KeyDock/releases) · [使用指南](docs/guide.md) · [构建与测试](docs/build.md)

</div>

KeyDock is a local desktop companion for FIDO2 authenticators. One nsh interface talks to Yubico libfido2 through Rust on Linux, macOS and Windows. Platform validation is tracked in CI.

| 想做什么 | 打开 KeyDock |
| --- | --- |
| 出门前确认备用钥匙是否可用 | 插入后重新扫描，查看协议、剩余容量和 PIN 状态 |
| 整理旧账户 | 用 PIN 打开站点列表，选择账户，核对后保留或删除 |
| 更换 PIN | 输入当前 PIN，再输入两次新 PIN |
| 调整 PIN 策略 | 支持该能力的设备会显示最小长度按钮 |

**首次体验请先只读查看。** 删除凭据可能导致账户无法登录。确认另有登录方式后再操作。KeyDock 不提供私钥导出或出厂重置。

### 开发预览

先安装 [系统依赖](docs/build.md)，然后在项目根目录运行

```sh
nsh check
nsh test
nsh run
```

### A small promise

MIT 授权，允许自由修改、分发和商用。若这把小工具帮你找回了一点时间，把它留给喜欢的人吧。此句只是祝福，授权条款以 [LICENSE](LICENSE) 为准。
