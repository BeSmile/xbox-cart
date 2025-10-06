# xbox购物车

## 打包成windows程序

```
cross build -r --target x86_64-pc-windows-gnu

CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C link-args=-Wl,--subsystem,windows" cross build --release --target x86_64-pc-windows-gnu
```

## 打包tauri

打包环境安装[环境安装](https://tauri.app/v1/guides/building/cross-platform/)

安装pc 64

```bash
rustup target add x86_64-pc-windows-msvc
```
```bash
nvm use v20.15.0 && chmod 777 scripts/build_tauri.sh && ./scripts/build_tauri.sh
```

## 功能介绍
加入购物车工具，此版本不支持游戏隐藏内购加入购物车以及发起家庭组。`x_authorization_muid`,`xToken`为登录后的用户凭证。PC网页登录xbox后自行通过F12抓取。

## 免责协议
使用本工具前，请仔细阅读并理解以下条款：
  * 风险自担：使用该工具所承受的风险由使用者自行承担。
  * 无责任声明：开发者不对使用本工具导致的任何直接、间接、偶然、特殊或后果性损害承担责任。
  * 无技术支持保证：开发者没有义务提供技术支持、更新或维护服务。
  * 使用本工具即表示您同意本免责条款。