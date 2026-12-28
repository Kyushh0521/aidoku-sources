#![no_std]

mod auth;
mod html;
mod net;

use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, DynamicSettings, FilterValue, GroupSetting, HashMap,
	ImageRequestProvider, Listing, ListingProvider, Manga, MangaPageResult, NotificationHandler,
	LoginMethod, LoginSetting, Page, PageContext, Result, Setting, Source, TextSetting,
	WebLoginHandler,
	alloc::{String, Vec, vec},
	imports::net::Request,
	prelude::*,
};
use html::Parser as _;

struct Miwumh;

impl Source for Miwumh {
	fn new() -> Self {
		Self
	}

	fn get_search_manga_list(
		&self,
		query: Option<String>,
		page: i32,
		filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		let query = query
			.as_deref()
			.map(str::trim)
			.filter(|query| !query.is_empty());
		let url = net::search_url(query, page, &filters);
		Ok(net::fetch_html(&url)?.manga_list())
	}

	fn get_manga_update(
		&self,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let document = net::fetch_html(&net::manga_url(&manga.key))?;
		if needs_details {
			document.update_details(&mut manga)?;
		}
		if needs_chapters {
			manga.chapters = Some(document.chapters(&manga.key)?);
		}
		Ok(manga)
	}

	fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		net::fetch_html(&net::chapter_url(&chapter.key))?.pages()
	}
}

impl ListingProvider for Miwumh {
	fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
		let url = match listing.id.as_str() {
			"latest" => net::search_url(None, page, &[]),
			"zh-manhwa" | "bl-manhwa" | "gl-manhwa" | "en-manhwa" | "allages-manhwa"
			| "new-manhwa" | "rankings" => net::listing_url(&listing.id, page),
			_ => bail!("Invalid listing"),
		};
		Ok(net::fetch_html(&url)?.manga_list())
	}
}

impl ImageRequestProvider for Miwumh {
	fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
		// Chapter images live on a separate CDN host (e.g. t1.bakamh.de) and
		// currently answer without a Referer, but send one anyway in case
		// hotlink protection is turned on.
		Ok(Request::get(net::absolutize(&url))?
			.header("User-Agent", net::USER_AGENT)
			.header("Referer", &format!("{}/", net::base_url())))
	}
}

impl DeepLinkHandler for Miwumh {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		let Some(manga_key) = html::manga_key(&url) else {
			return Ok(None);
		};
		// /manhwa/<id>/<chapter-slug>/ is a chapter, /manhwa/<id>/ a manga.
		let slug = url
			.split("/manhwa/")
			.nth(1)
			.and_then(|rest| rest.split('/').nth(1))
			.map(|slug| slug.trim_matches(['?', '#']))
			.filter(|slug| !slug.is_empty());
		Ok(Some(match slug {
			Some(slug) => DeepLinkResult::Chapter {
				key: format!("{manga_key}/{slug}"),
				manga_key,
			},
			None => DeepLinkResult::Manga { key: manga_key },
		}))
	}
}

impl WebLoginHandler for Miwumh {
	fn handle_web_login(&self, key: String, cookies: HashMap<String, String>) -> Result<bool> {
		if key != "login" {
			bail!("Invalid login key: {key}");
		}
		Ok(auth::capture_web_login(&cookies))
	}
}

impl NotificationHandler for Miwumh {
	fn handle_notification(&self, notification: String) {
		// Fires for both login and logout; `auth` tells them apart.
		if notification == "login" {
			auth::handle_login_notification();
		}
	}
}


impl DynamicSettings for Miwumh {
	/// Aidoku 一旦有动态设置就只显示动态返回的列表，静态 settings.json
	/// 不再显示，所以这里必须把登录、自定义网址一并返回，再加上单独的
	/// 「账号信息」已登录提示。改设置项时要和 res/settings.json 保持一致。
	/// 只读 defaults，不发请求。
	fn get_dynamic_settings(&self) -> Result<Vec<Setting>> {
		let account_footer = if auth::is_logged_in() {
			"已登录，可以阅读章节。"
		} else {
			"尚未登录，章节需要登录后阅读。"
		};
		Ok(vec![
			GroupSetting {
				key: "account".into(),
				title: "账号".into(),
				footer: Some(
					"本站章节需要登录后阅读（免费注册即可）。按「登录」打开网站首页，点右上角「登录」完成登录；成功后登录页会自动关闭，下方「账号信息」显示已登录。\n登录状态保存在此设备，不保存密码。按「登出」即清除。"
						.into(),
				),
				items: vec![LoginSetting {
					key: "login".into(),
					title: "登录".into(),
					method: LoginMethod::Web,
					url: Some("https://miwumh.com/".into()),
					logout_title: Some("登出".into()),
					clear_cookies_on_log_out: true,
					notification: Some("login".into()),
					refreshes: Some(vec!["settings".into(), "listings".into(), "content".into()]),
					..Default::default()
				}
				.into()],
				..Default::default()
			}
			.into(),
			GroupSetting {
				key: "accountInfo".into(),
				title: "账号信息".into(),
				items: Vec::new(),
				footer: Some(account_footer.into()),
				..Default::default()
			}
			.into(),
			GroupSetting {
				key: "network".into(),
				title: "网络".into(),
				footer: Some(
					"域名被封时可填镜像网址，例如 miwumh.com 或 https://example.com/，会自动补 https:// 并去掉末尾斜杠。留空使用默认 https://miwumh.com。注意：上方「登录」打开的仍是默认域名，换镜像后如章节仍提示登录，请确认镜像与默认域名账号互通。"
						.into(),
				),
				items: vec![TextSetting {
					key: "customUrl".into(),
					title: "自定义网址".into(),
					placeholder: Some("https://miwumh.com".into()),
					autocapitalization_type: Some(0),
					autocorrection_disabled: Some(true),
					keyboard_type: Some(3),
					refreshes: Some(vec!["content".into(), "listings".into()]),
					..Default::default()
				}
				.into()],
				..Default::default()
			}
			.into(),
		])
	}
}

register_source!(
	Miwumh,
	ListingProvider,
	ImageRequestProvider,
	DeepLinkHandler,
	WebLoginHandler,
	NotificationHandler,
	DynamicSettings
);
