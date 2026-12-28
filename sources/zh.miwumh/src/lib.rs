#![no_std]

mod auth;
mod html;
mod net;

use aidoku::{
	Chapter, DeepLinkHandler, DeepLinkResult, DynamicSettings, FilterValue, GroupSetting, HashMap,
	ImageRequestProvider, Listing, ListingProvider, Manga, MangaPageResult, NotificationHandler,
	Page, PageContext, Result, Setting, Source, WebLoginHandler,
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
	/// Only reads defaults, never sends requests. Never return an empty list:
	/// that would disable every button on the settings page.
	fn get_dynamic_settings(&self) -> Result<Vec<Setting>> {
		let footer = if auth::is_logged_in() {
			"已登录，可以阅读章节。"
		} else {
			"尚未登录，章节需要登录后阅读。"
		};
		Ok(vec![
			GroupSetting {
				key: "accountInfo".into(),
				title: "账号信息".into(),
				items: Vec::new(),
				footer: Some(footer.into()),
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
