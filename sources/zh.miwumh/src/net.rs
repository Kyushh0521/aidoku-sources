use crate::auth;
use aidoku::{
	FilterValue, Result,
	alloc::{String, format},
	helpers::uri::QueryParameters,
	imports::{defaults::defaults_get, html::Document, net::Request},
	prelude::*,
};

pub const DEFAULT_BASE_URL: &str = "https://miwumh.com";
pub const CUSTOM_URL_KEY: &str = "customUrl";

// Desktop layout carries the full chapter list and search filters.
pub const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";

/// Site root without a trailing slash. The `customUrl` text setting wins
/// when filled in; a bare domain gets `https://` prepended.
pub fn base_url() -> String {
	normalize_base_url(defaults_get::<String>(CUSTOM_URL_KEY).as_deref())
}

fn normalize_base_url(raw: Option<&str>) -> String {
	let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
		return DEFAULT_BASE_URL.into();
	};
	let with_scheme = if raw.contains("://") {
		String::from(raw)
	} else {
		format!("https://{raw}")
	};
	let trimmed = with_scheme.trim_end_matches('/');
	if trimmed.is_empty() || trimmed.ends_with("://") {
		DEFAULT_BASE_URL.into()
	} else {
		String::from(trimmed)
	}
}

/// Makes a site-relative or protocol-relative URL absolute against the
/// current base URL. Absolute URLs pass through unchanged.
pub fn absolutize(url: &str) -> String {
	let url = url.trim();
	if url.starts_with("http://") || url.starts_with("https://") {
		String::from(url)
	} else if let Some(rest) = url.strip_prefix("//") {
		format!("https://{rest}")
	} else if url.starts_with('/') {
		format!("{}{url}", base_url())
	} else {
		format!("{}/{url}", base_url())
	}
}

pub fn request(url: &str) -> Result<Request> {
	request_with_cookie(url, auth::cookie_header().as_deref())
}

pub fn request_with_cookie(url: &str, cookie: Option<&str>) -> Result<Request> {
	let request = Request::get(url)?
		.header("User-Agent", USER_AGENT)
		.header("Referer", &format!("{}/", base_url()));
	Ok(match cookie {
		Some(cookie) => request.header("Cookie", cookie),
		None => request,
	})
}

pub fn fetch_html(url: &str) -> Result<Document> {
	let response = request(url)?.send()?;
	let status = response.status_code();
	if !(200..300).contains(&status) {
		// The site sits behind Cloudflare; datacenter IPs get an interactive
		// challenge (403). On-device requests usually pass, and Aidoku's web
		// view clearance can be triggered by opening the login page.
		bail!("站点返回 HTTP {status}，可能触发了 Cloudflare 验证或需要登录，可在源设置中打开「登录」完成验证后重试");
	}
	Ok(response.get_html()?)
}

/// Advanced-search URL, used for both keyword search and filtered browsing:
/// `/?s=<query>&post_type=wp-manga&genre[]=<slug>&status[]=<slug>&m_orderby=<sort>`
/// with `/page/<n>/` inserted before the query for pages after the first.
pub fn search_url(query: Option<&str>, page: i32, filters: &[FilterValue]) -> String {
	let mut params = QueryParameters::new();
	params.push("s", Some(query.unwrap_or_default()));
	params.push("post_type", Some("wp-manga"));
	let mut orderby = "latest";
	for filter in filters {
		match filter {
			FilterValue::Select { id, value } if !value.is_empty() => match id.as_str() {
				"genre" => params.push("genre[]", Some(value)),
				"status" => params.push("status[]", Some(value)),
				_ => {}
			},
			FilterValue::Sort { index, .. } => {
				orderby = match index {
					1 => "rating",
					2 => "views",
					3 => "new-manga",
					_ => "latest",
				};
			}
			_ => {}
		}
	}
	params.push("m_orderby", Some(orderby));
	let base = base_url();
	if page > 1 {
		format!("{base}/page/{page}/?{params}")
	} else {
		format!("{base}/?{params}")
	}
}

/// Category / ranking listing pages: `/<slug>/` then `/<slug>/page/<n>/`.
pub fn listing_url(slug: &str, page: i32) -> String {
	let base = base_url();
	if page > 1 {
		format!("{base}/{slug}/page/{page}/")
	} else {
		format!("{base}/{slug}/")
	}
}

pub fn manga_url(key: &str) -> String {
	format!("{}/manhwa/{key}/", base_url())
}

/// Chapter keys are `<manga-id>/<chapter-slug>`, e.g. `14580/c-1`.
pub fn chapter_url(key: &str) -> String {
	format!("{}/manhwa/{key}/", base_url())
}

#[cfg(test)]
mod test {
	use super::*;
	use aidoku_test::aidoku_test;

	#[aidoku_test]
	fn normalizes_custom_url() {
		assert_eq!(normalize_base_url(None), DEFAULT_BASE_URL);
		assert_eq!(normalize_base_url(Some("  ")), DEFAULT_BASE_URL);
		assert_eq!(normalize_base_url(Some("miwumh.com")), "https://miwumh.com");
		assert_eq!(
			normalize_base_url(Some("https://example.com/")),
			"https://example.com"
		);
		assert_eq!(
			normalize_base_url(Some(" http://example.com/// ")),
			"http://example.com"
		);
	}
}
