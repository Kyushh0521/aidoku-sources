# zh.jmcomic（禁漫天堂）

改编自 Aidoku-Community/sources（https://github.com/Aidoku-Community/sources）的
`sources/zh.jmcomic`，双许可证 MIT / Apache-2.0，见同目录 `LICENSE-MIT`、`LICENSE-APACHE`。

本地改动：
- 新增「自定义网址」设置项（key `customUrl`，见 `res/settings.json`）：
  留空自动获取最新 API 域名（上游的域名刷新机制，推荐）；
  填了优先用填的 API 域名（自动补 `https://`、去掉末尾斜杠），
  探测失败自动切回自动获取的域名，自动刷新拿不到列表时也能单独用。
  网页域名 https://18comic.vip 不是 API 域名，不要填；
  作品网页链接仍固定走 18comic.vip。
- `res/source.json` 关闭内置域名选择（`allowsBaseUrlSelect: false`），版本 4 → 5。

2026-12-28 服务器实测：域名刷新文件（bytepluses 三个地址中两个）200，
解密得到 4 个 API 域名（www.cdnbtd.net、www.cdnutc.cc、www.cdngwc.net、
www.cdngwc.club），各自 `/setting` 均 200；网页 https://18comic.vip
首页与 `/setting` 均为 Cloudflare 403（Just a moment），
但 API 链路不走网页域名，服务器被挡不影响 App 使用。
