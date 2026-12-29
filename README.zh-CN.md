<p align="right"><a href="README.md">English</a> | <strong>简体中文</strong></p>

<h1 align="center">Aidoku Sources</h1>

<p align="center">
  个人自建的 <a href="https://aidoku.app">Aidoku</a> 中文漫画源列表 · 支持自定义网址切换镜像域名 · GitHub Actions 自动构建发布
</p>

<p align="center">
  <a href="https://github.com/Kyushh0521/aidoku-sources/actions/workflows/publish.yml"><img src="https://github.com/Kyushh0521/aidoku-sources/actions/workflows/publish.yml/badge.svg" alt="构建并发布源列表"></a>
  <img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue" alt="许可证：MIT / Apache-2.0">
  <img src="https://img.shields.io/badge/sources-4-green" alt="4 个源">
</p>

## 快速开始

在 Aidoku 中打开 **设置 → 源列表**，添加下面的源列表地址（任选其一）：

自定义域名（推荐）：

```
https://aidoku.winstonlab.dpdns.org/index.min.json
```

GitHub 地址（会跳转到自定义域名）：

```
https://kyushh0521.github.io/aidoku-sources/index.min.json
```

然后从列表里安装需要的源。每次推送到 `main`，GitHub Actions 都会自动构建、校验并重新发布——在 Aidoku 里刷新源列表即可拿到最新构建。

## 源

共 4 个中文源，自用维护。特点：

- 每个源都带**自定义网址**设置，镜像域名可在应用内直接切换，不用等更新
- API 型源会自动刷新接口域名；其中一个源会自动选择延迟最低的线路并定期重新测速
- 需要登录的站点支持在应用内登录，切换域名不影响登录状态
- 已知的上游 bug 在本地修复（例如某个源的时间戳问题曾导致无法登录）

每个源的细节见其在应用内的设置页说明。

## 自定义网址

每个源都有一个「自定义网址」文本设置，域名被墙或站点迁移时可直接切换，不用等更新：

- 留空使用默认域名
- 填入镜像域名立即生效，无需重新构建（会自动补 `https://` 并去掉末尾斜杠）
- 注意：API 型源需要填 **API 域名**，不是网页镜像域名；每个源的设置说明里都列了可直接复制的示例

## 常见问题

**源更新了但 Aidoku 没提示更新？**
快速迭代期间版本号保持不变，Aidoku 不会提示。删掉该源再从列表重装即可拿到最新代码（书架条目不受影响）。

**设置了自定义网址还是连不上？**
确认填的是不带路径的纯域名，并检查该源需要的是不是 API 域名而非网页域名。如果浏览器里也打不开，多半是网络或代理节点的问题，换个节点或直连试试。

**切换域名会掉登录吗？**
不会。登录状态保存在本机，切换域名后会自动带上；如果部分内容加载不出来，退出重新登录一般即可。

## 仓库结构

```
aidoku-sources/
├── sources/                 # 每个源一个目录
├── build.sh                 # 构建全部源并生成源列表
└── .github/workflows/       # 推送时自动构建并发布到 GitHub Pages
```

每个源目录包含 Rust 代码（`src/`）、源信息与设置（`res/source.json`、`res/settings.json`）、图标和出处说明。

## 本地构建

需要 Rust nightly、`wasm32-unknown-unknown` 目标和 [aidoku-cli](https://github.com/Aidoku/aidoku-rs)：

```bash
./build.sh
```

产物输出到 `public/`（`index.min.json`、每个源一个 `.aix` 包和图标），把 `public/` 内容部署到任意静态托管即可。

低配机器（1–2 核）请降低优化等级，否则构建会非常慢：

```bash
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_LTO=false \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_BUILD_JOBS=2 ./build.sh
```

## 出处与许可

各源改编自 [Aidoku-Community/sources](https://github.com/Aidoku-Community/sources)，出处说明在各源目录内。仓库采用 MIT / Apache-2.0 双许可证，见 `LICENSE-MIT` / `LICENSE-APACHE`。

本仓库只包含源代码，不包含任何漫画内容。源仅用于访问你有权访问的内容，请遵守各目标站点的服务条款。
