<p align="right"><a href="README.md">简体中文</a> | <strong>English</strong></p>

# Aidoku Sources

A personal [Aidoku](https://aidoku.app) manga source list, built and published to GitHub Pages automatically by GitHub Actions, with the custom domain `aidoku.winstonlab.dpdns.org` pointing at the same release.

Source list URL (add it in Aidoku → Settings → Source Lists; either one works):

Custom domain (recommended):

```
https://aidoku.winstonlab.dpdns.org/index.min.json
```

GitHub (redirects to the custom domain):

```
https://kyushh0521.github.io/aidoku-sources/index.min.json
```

## Sources

| Source | ID | Notes |
| --- | --- | --- |
| 哔咔漫画 (Picacomic) | `zh.picacomic` | API-based source, in-app login required; routes 1–6 with an "auto (lowest latency)" option; fixes an upstream timestamp bug that caused "inaccessible, check login status" errors |
| 禁漫天堂 (JMComic) | `zh.jmcomic` | Dynamic API domain, refreshed automatically |
| 漫小肆 (FreeXcomic) | `zh.freexcomic` | Multiple mirror domains, defaults to jjmhw14.com |
| 绅士漫画 (WNACG) | `zh.wnacg` | wnacg.com / wnacg.ru and other mirrors, in-app login supported (required for Korean titles) |

## Custom URL

Every source has a "Custom URL" text setting:

- Leave it empty to use the default domain
- Enter a mirror domain to switch instantly, no rebuild needed (`https://` is added automatically and trailing slashes are trimmed)
- Note: Picacomic and JMComic are API-based sources, so the value must be an **API domain**, not a web mirror domain; each source's setting description lists examples you can copy verbatim

## Building

Pushing to `main` makes GitHub Actions build all sources, verify the `.aix` packages, and publish to GitHub Pages — no manual packaging or uploading.

Local builds need Rust nightly, the `wasm32-unknown-unknown` target, and [aidoku-cli](https://github.com/Aidoku/aidoku-rs):

```bash
./build.sh
```

Output goes to `public/` (`index.min.json`, one `.aix` package per source, and icons); deploy the contents of `public/` to any static host.

On low-spec machines (1–2 CPUs), lower the optimization level or builds will be extremely slow:

```bash
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_LTO=false \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_BUILD_JOBS=2 ./build.sh
```

## Attribution and license

The four sources (Picacomic, JMComic, FreeXcomic, WNACG) are adapted from [Aidoku-Community/sources](https://github.com/Aidoku-Community/sources). The repository is dual-licensed under MIT / Apache-2.0; see `LICENSE-MIT` / `LICENSE-APACHE`, with per-source attribution inside each source directory.

This repository contains source code only, no manga content. The sources are for accessing content you are entitled to access; please follow each target site's terms of service.
