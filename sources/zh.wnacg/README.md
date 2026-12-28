# zh.wnacg（紳士漫畫）

改编自 Aidoku-Community/sources（https://github.com/Aidoku-Community/sources）的
`sources/zh.wnacg`，双许可证 MIT / Apache-2.0，见同目录 `LICENSE-MIT`、`LICENSE-APACHE`。

本地改动：
- 默认域名 https://www.wnacg.com（上游靠 App 内置域名选择，无默认值）。
- 新增「自定义网址」设置项（key `customUrl`，见 `res/settings.json`）：留空用默认域名，
  填了用填的，自动补 `https://` 并去掉末尾斜杠；备用站列表写在设置项说明里。
  登录页仍固定走 www.wnacg.com。
- `res/source.json` 的 urls 以 wnacg.com 为首、去掉实测超时的 www.wn07.ru，
  关闭内置域名选择（`allowsBaseUrlSelect: false`），版本 6 → 7。
