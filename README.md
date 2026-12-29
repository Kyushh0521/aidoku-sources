<p align="right"><strong>简体中文</strong> | <a href="README.en.md">English</a></p>

<h1 align="center">Aidoku Sources</h1>

<p align="center">
  个人自建的 <a href="https://aidoku.app">Aidoku</a> 中文漫画源列表 · 自定义网址切换备用站 · GitHub Actions 自动构建发布
</p>

<p align="center">
  <a href="https://github.com/Kyushh0521/aidoku-sources/actions/workflows/publish.yml"><img src="https://github.com/Kyushh0521/aidoku-sources/actions/workflows/publish.yml/badge.svg" alt="Build and publish source list"></a>
  <img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue" alt="License: MIT / Apache-2.0">
  <img src="https://img.shields.io/badge/sources-4-green" alt="4 sources">
</p>

## 快速开始

在 Aidoku 中打开 **Settings → Source Lists**，添加源列表地址（任选其一）：

自定义域名版（推荐）：

```
https://aidoku.winstonlab.dpdns.org/index.min.json
```

GitHub 版（会自动跳转到自定义域名）：

```
https://kyushh0521.github.io/aidoku-sources/index.min.json
```

添加后即可在源列表中安装下面的源。代码推送到 `main` 后，GitHub Actions 会自动构建、校验并重新发布，Aidoku 里刷新源列表即可拿到最新版。

## 包含的源

| 源 | ID | 版本 | 登录 | 说明 |
| --- | --- | --- | --- | --- |
| 哔咔漫画 | `zh.picacomic` | v5 | 需要 | API 型源；分流 1–6 可选「自动（延迟最低）」，每 12 小时测速选最快一条；修复了上游时间戳 bug（该 bug 会导致「无法访问，需检查登录状态」） |
| 禁漫天堂 | `zh.jmcomic` | v5 | 可选 | 动态 API 域名自动刷新，支持内容封锁设置 |
| 漫小肆 | `zh.freexcomic` | v2 | 不需要 | 多镜像域名，默认 jjmhw14.com |
| 绅士漫画 | `zh.wnacg` | v7 | 可选 | wnacg.com / wnacg.ru 等多备用站；韩漫需登录后阅读 |

## 自定义网址

每个源的设置里都有「自定义网址」文本项，域名被墙或站点换域名时不用等更新，自己就能切换：

- 留空：使用默认域名
- 填入备用站域名：直接切换，无需改代码重新打包（自动补 `https://`、去末尾斜杠）
- 注意：哔咔、禁漫天堂是 API 型源，填的必须是 **API 域名**，不是网页镜像域名；各自设置说明里有示例，照抄即可

## 常见问题

**源更新了但 Aidoku 里没提示更新？**
快速迭代期间版本号保持不变，Aidoku 不会提示更新。把该源删掉、从源列表重新安装即可拿到最新代码（书库记录不受影响）。

**填了自定义网址还是打不开？**
先确认填的是域名本身、不带路径；哔咔/禁漫要填 API 域名而不是网页域名。如果站点在浏览器里也打不开，多半是网络或代理节点的问题，换节点或直连再试。

**登录状态会因为切换域名失效吗？**
不会。登录状态保存在设备上，切换自定义网址后仍会带上；个别站点（如绅士漫画韩漫）打不开时，登出再登录一次通常可恢复。

## 仓库结构

```
aidoku-sources/
├── sources/                 # 每个源一个目录
│   ├── zh.picacomic/        # 哔咔漫画
│   ├── zh.jmcomic/          # 禁漫天堂
│   ├── zh.freexcomic/       # 漫小肆
│   └── zh.wnacg/            # 绅士漫画
├── build.sh                 # 一键构建全部源并生成源列表
└── .github/workflows/       # push 后自动构建并发布到 GitHub Pages
```

每个源目录内含 Rust 源码（`src/`）、源信息与设置（`res/source.json`、`res/settings.json`）、图标和出处说明。

## 本地构建

需要 Rust nightly + `wasm32-unknown-unknown` target + [aidoku-cli](https://github.com/Aidoku/aidoku-rs)：

```bash
./build.sh
```

产物输出到 `public/`（`index.min.json` + 各源 `.aix` 包 + 图标），把 `public/` 内容部署到任意静态托管即可。

低配机器（1–2 CPU）建议降低编译优化级别，否则极慢：

```bash
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_LTO=false \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_BUILD_JOBS=2 ./build.sh
```

## 出处与许可证

四个源改编自 [Aidoku-Community/sources](https://github.com/Aidoku-Community/sources)，各源目录内有出处说明。整体以 MIT / Apache-2.0 双许可证发布，见 `LICENSE-MIT` / `LICENSE-APACHE`。

本仓库仅包含源代码，不包含任何漫画内容。源仅用于访问用户有权访问的内容，请遵守目标站点的服务条款。
