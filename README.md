<p align="right"><strong>简体中文</strong> | <a href="README.en.md">English</a></p>

# Aidoku Sources

个人自建的 [Aidoku](https://aidoku.app) 漫画源列表，由 GitHub Actions 自动构建并发布到 GitHub Pages，自定义域名 `aidoku.winstonlab.dpdns.org` 指向同一份发布。

源列表地址（Aidoku → Settings → Source Lists 添加，任选其一）：

自定义域名版（推荐）：

```
https://aidoku.winstonlab.dpdns.org/index.min.json
```

GitHub 版（会自动跳转到自定义域名）：

```
https://kyushh0521.github.io/aidoku-sources/index.min.json
```

## 包含的源

| 源 | ID | 说明 |
| --- | --- | --- |
| 哔咔漫画 | `zh.picacomic` | API 型源，需 App 内登录；分流 1–6 可选「自动（延迟最低）」；修复了上游时间戳 bug（该 bug 会导致「无法访问，需检查登录状态」） |
| 禁漫天堂 | `zh.jmcomic` | 动态 API 域名自动刷新 |
| 漫小肆 | `zh.freexcomic` | 多镜像域名，默认 jjmhw14.com |
| 绅士漫画 | `zh.wnacg` | wnacg.com / wnacg.ru 等多备用站，支持 App 内登录（韩漫需登录） |

## 自定义网址

每个源的设置里都有「自定义网址」文本项：

- 留空：使用默认域名
- 填入备用站域名：直接切换，无需改代码重新打包（自动补 `https://`、去末尾斜杠）
- 注意：哔咔、禁漫天堂是 API 型源，填的必须是 **API 域名**，不是网页镜像域名；各自设置说明里有示例，照抄即可

## 构建

推送到 `main` 后，GitHub Actions 会自动构建全部源、校验 `.aix` 包并发布到 GitHub Pages，无需手动打包上传。

本地构建需要 Rust nightly + `wasm32-unknown-unknown` target + [aidoku-cli](https://github.com/Aidoku/aidoku-rs)：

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

哔咔、禁漫天堂、漫小肆、绅士漫画四个源改编自 [Aidoku-Community/sources](https://github.com/Aidoku-Community/sources)。整体以 MIT / Apache-2.0 双许可证发布，见 `LICENSE-MIT` / `LICENSE-APACHE`，各源目录内有出处说明。

本仓库仅包含源代码，不包含任何漫画内容。源仅用于访问用户有权访问的内容，请遵守目标站点的服务条款。
