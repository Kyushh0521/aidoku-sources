<p align="right"><strong>English</strong> | <a href="README.zh-CN.md">简体中文</a></p>

<h1 align="center">Aidoku Sources</h1>

<p align="center">
  A personal <a href="https://aidoku.app">Aidoku</a> Chinese manga source list · custom-URL mirror switching · auto-built and published by GitHub Actions
</p>

<p align="center">
  <a href="https://github.com/Kyushh0521/aidoku-sources/actions/workflows/publish.yml"><img src="https://github.com/Kyushh0521/aidoku-sources/actions/workflows/publish.yml/badge.svg" alt="Build and publish source list"></a>
  <img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue" alt="License: MIT / Apache-2.0">
  <img src="https://img.shields.io/badge/sources-4-green" alt="4 sources">
</p>

## Quick start

In Aidoku, open **Settings → Source Lists** and add the source list URL (either one works):

Custom domain (recommended):

```
https://aidoku.winstonlab.dpdns.org/index.min.json
```

GitHub (redirects to the custom domain):

```
https://kyushh0521.github.io/aidoku-sources/index.min.json
```

Then install the sources below from the list. Every push to `main` is built, verified, and republished by GitHub Actions automatically — just refresh the source list in Aidoku to get the latest build.

## Sources

| Source | ID | Version | Login | Notes |
| --- | --- | --- | --- | --- |
| 哔咔漫画 (Picacomic) | `zh.picacomic` | v5 | Required | API-based source; routes 1–6 with an "auto (lowest latency)" option that re-probes every 12 hours; fixes an upstream timestamp bug that caused "inaccessible, check login status" errors |
| 禁漫天堂 (JMComic) | `zh.jmcomic` | v5 | Optional | Dynamic API domain refreshed automatically; content-blocking settings included |
| 漫小肆 (FreeXcomic) | `zh.freexcomic` | v2 | Not needed | Multiple mirror domains, defaults to jjmhw14.com |
| 绅士漫画 (WNACG) | `zh.wnacg` | v7 | Optional | wnacg.com / wnacg.ru and other mirrors; Korean titles require login |

## Custom URL

Every source has a "Custom URL" text setting, so when a domain is blocked or a site moves, you can switch without waiting for an update:

- Leave it empty to use the default domain
- Enter a mirror domain to switch instantly, no rebuild needed (`https://` is added automatically and trailing slashes are trimmed)
- Note: Picacomic and JMComic are API-based sources, so the value must be an **API domain**, not a web mirror domain; each source's setting description lists examples you can copy verbatim

## FAQ

**A source was updated but Aidoku shows no update?**
Version numbers stay flat during rapid iteration, so Aidoku will not prompt. Delete the source and reinstall it from the list to get the latest code (your library entries are unaffected).

**Still can't connect after setting a custom URL?**
Make sure you entered a bare domain with no path; Picacomic/JMComic need an API domain, not the web domain. If the site won't open in a browser either, it's likely your network or proxy node — try another node or a direct connection.

**Does switching domains break my login?**
No. Login state is stored on-device and is sent along after a domain switch; if a site (e.g. WNACG Korean titles) stops loading, logging out and back in usually fixes it.

## Repository layout

```
aidoku-sources/
├── sources/                 # one directory per source
│   ├── zh.picacomic/        # Picacomic
│   ├── zh.jmcomic/          # JMComic
│   ├── zh.freexcomic/       # FreeXcomic
│   └── zh.wnacg/            # WNACG
├── build.sh                 # build all sources and generate the list
└── .github/workflows/       # auto-build and publish to GitHub Pages on push
```

Each source directory contains the Rust code (`src/`), source info and settings (`res/source.json`, `res/settings.json`), an icon, and attribution notes.

## Building locally

Requires Rust nightly, the `wasm32-unknown-unknown` target, and [aidoku-cli](https://github.com/Aidoku/aidoku-rs):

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

The four sources are adapted from [Aidoku-Community/sources](https://github.com/Aidoku-Community/sources), with attribution inside each source directory. The repository is dual-licensed under MIT / Apache-2.0; see `LICENSE-MIT` / `LICENSE-APACHE`.

This repository contains source code only, no manga content. The sources are for accessing content you are entitled to access; please follow each target site's terms of service.
