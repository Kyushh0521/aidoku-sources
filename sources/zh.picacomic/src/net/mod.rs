use crate::crypto;
use aidoku::{
	FilterValue, Result,
	alloc::{String, string::ToString},
	error,
	helpers::uri::encode_uri,
	imports::{
		defaults::{DefaultValue, defaults_get, defaults_set},
		net::{HttpMethod, Request},
		std::current_date,
	},
	prelude::*,
};
use core::fmt::{Display, Formatter, Result as FmtResult};
use md5::compute;

/// 默认 API 域名。注意这不是网页域名（manhuabika.com / manhuapica.com
/// 不提供 API 接口），「自定义网址」填的也必须是 API 域名。
const DEFAULT_API_URL: &str = "https://picaapi.picacomic.com";

/// 「自定义网址」设置项的 key，见 `res/settings.json`。
const CUSTOM_URL_KEY: &str = "customUrl";

/// 实际 API 请求域名：填了「自定义网址」就用填的，留空用默认域名。
pub fn api_url() -> String {
	defaults_get::<String>(CUSTOM_URL_KEY)
		.and_then(|url| normalize_base_url(&url))
		.unwrap_or_else(|| DEFAULT_API_URL.into())
}

/// 规范化用户填的网址：去首尾空白和末尾斜杠，缺协议时补 `https://`。
/// 空字符串返回 `None`，表示使用默认域名。
fn normalize_base_url(raw: &str) -> Option<String> {
	let url = raw.trim().trim_end_matches('/');
	if url.is_empty() || url == "http:" || url == "https:" {
		return None;
	}
	if url.starts_with("http://") || url.starts_with("https://") {
		Some(url.into())
	} else if let Some(rest) = url.strip_prefix("//") {
		Some(format!("https://{rest}"))
	} else {
		Some(format!("https://{url}"))
	}
}

const API_KEY: &str = "C69BAF41DA5ABD1FFEDC6D2FEA56B";
const KEY: &[u8; 63] = br"~d}$Q7$eIni=V)9\RK/P.RM4;9[7|@/CA}b~OW!3?EV`:<>M7pddUBL5n|0/*Cn";

pub fn gen_time() -> String {
	// current_date() 是带小数的 f64 秒数，直接 to_string 会得到
	// "1798459315.123456" 这样的时间戳，服务器会以
	// 400 / error 1029 "time is not sync" 拒绝（登录也一样），
	// 表现为「无法访问，需检查登录状态」。必须取整为整数秒。
	(current_date() as u64).to_string()
}

pub fn gen_nonce() -> String {
	format!("{:x}", compute(gen_time()))
}

pub fn gen_signature(url: &str, time: &str, nonce: &str, method: &str) -> Result<String> {
	let prefix = format!("{}/", api_url());
	let url = url.trim_start_matches(prefix.as_str());
	let text = format!("{}{}{}{}{}", url, time, nonce, method, API_KEY).to_ascii_lowercase();
	crypto::encrypt(text.as_bytes(), KEY)
}

#[derive(Clone)]
pub enum Url {
	Explore {
		category: String,
		sort: String,
		page: i32,
	},
	Search {
		query: String,
		sort: String,
		page: i32,
	},
	Author {
		author: String,
		sort: String,
		page: i32,
	},
	Rank {
		time: String,
	},
	Random,
	Favourite {
		sort: String,
		page: i32,
	},
	Manga {
		id: String,
	},
	ChapterList {
		id: String,
		page: i32,
	},
	PageList {
		manga_id: String,
		chapter_id: String,
		page: i32,
	},
}

impl Url {
	pub fn from_query_or_filters(
		query: Option<&str>,
		page: i32,
		filters: &[FilterValue],
	) -> Result<Self> {
		let mut category = String::new();
		let mut sort = String::from("dd");

		if let Some(q) = query {
			return Ok(Self::Search {
				query: q.to_string(),
				sort,
				page,
			});
		}

		for filter in filters {
			match filter {
				FilterValue::Text { id, value } => match id.as_str() {
					"author" => {
						return Ok(Self::Author {
							author: value.to_string(),
							sort,
							page,
						});
					}
					_ => {
						// Title search
						return Ok(Self::Search {
							query: value.to_string(),
							sort,
							page,
						});
					}
				},
				FilterValue::Select { id, value } => match id.as_str() {
					"类别" => {
						category = if value.as_str() == "全部" {
							String::new()
						} else {
							value.to_string()
						};
					}
					"genre" => {
						return Ok(Self::Search {
							query: value.to_string(),
							sort,
							page,
						});
					}
					_ => {}
				},
				FilterValue::Sort { id, index, .. } if id.as_str() == "排序" => {
					let sorts = ["dd", "da", "ld", "vd"];
					if let Some(s) = sorts.get(*index as usize) {
						sort = s.to_string();
					}
				}
				_ => {}
			}
		}

		Ok(Self::Explore {
			category,
			sort,
			page,
		})
	}

	pub fn request(&self) -> Result<Request> {
		let url = self.to_string();
		let method = match self {
			Url::Search { .. } => HttpMethod::Post,
			_ => HttpMethod::Get,
		};
		let body = match self {
			Url::Search { query, sort, .. } => Some(
				serde_json::json!({
					"keyword": query,
					"sort": sort
				})
				.to_string(),
			),
			_ => None,
		};

		create_request(url, method, body)
	}
}

pub fn gen_explore_url(category: String, sort: String, page: i32) -> String {
	if category.is_empty() {
		format!("{}/comics?page={}&s={}", api_url(), page, sort)
	} else {
		format!(
			"{}/comics?page={}&c={}&s={}",
			api_url(),
			page,
			encode_uri(category),
			sort
		)
	}
}

pub fn gen_rank_url(time: String) -> String {
	format!("{}/comics/leaderboard?tt={}&ct=VC", api_url(), time)
}

impl Display for Url {
	fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
		match self {
			Url::Explore {
				category,
				sort,
				page,
			} => {
				write!(
					f,
					"{}",
					gen_explore_url(category.to_string(), sort.to_string(), *page)
				)
			}
			Url::Search { page, .. } => {
				write!(f, "{}/comics/advanced-search?page={}", api_url(), page)
			}
			Url::Author { author, sort, page } => {
				write!(
					f,
					"{}/comics?page={}&a={}&s={}",
					api_url(),
					page,
					encode_uri(author),
					sort
				)
			}
			Url::Rank { time } => {
				write!(f, "{}", gen_rank_url(time.to_string()))
			}
			Url::Random => {
				write!(f, "{}/comics/random", api_url())
			}
			Url::Favourite { sort, page } => {
				write!(f, "{}/users/favourite?page={}&s={}", api_url(), page, sort)
			}
			Url::Manga { id } => {
				write!(f, "{}/comics/{}", api_url(), id)
			}
			Url::ChapterList { id, page } => {
				write!(f, "{}/comics/{}/eps?page={}", api_url(), id, page)
			}
			Url::PageList {
				manga_id,
				chapter_id,
				page,
			} => {
				write!(
					f,
					"{}/comics/{}/order/{}/pages?page={}",
					api_url(), manga_id, chapter_id, page
				)
			}
		}
	}
}

pub fn login() -> Result<String> {
	let username = crate::settings::get_username()?;
	let password = crate::settings::get_password()?;

	if username.is_empty() || password.is_empty() {
		bail!("Need to log in first");
	}

	let body = serde_json::json!({
		"email": username,
		"password": password,
	})
	.to_string();

	let request = create_request(gen_login_url(), HttpMethod::Post, Some(body))?;
	// Override authorization header for login
	let request = request.header("Authorization", "");

	let mut response = request.send()?;

	if response.status_code() != 200 {
		bail!("Login failed (HTTP {})", response.status_code());
	}

	let json: serde_json::Value = response.get_json()?;
	let data = json.get("data").ok_or(error!("No data in response"))?;
	let token = data.get("token").ok_or(error!("No token in response"))?;
	let token_str = token.as_str().ok_or(error!("Token is not a string"))?;

	defaults_set("token", DefaultValue::String(token_str.to_string()));

	Ok(token_str.to_string())
}

pub fn gen_login_url() -> String {
	format!("{}/{}", api_url(), "auth/sign-in")
}


// 宿主的 std.current_date 返回带小数的 f64 秒，aidoku 封装的
// current_date() 把它截断成整数秒，测延迟不够用，这里直接声明导入。
#[link(wasm_import_module = "std")]
unsafe extern "C" {
	#[link_name = "current_date"]
	fn current_date_f64() -> f64;
}

fn now_secs() -> f64 {
	unsafe { current_date_f64() }
}

/// 「自动」分流的测速缓存：上次选中的分流与测速时间（秒，存字符串）。
const AUTO_CHANNEL_CACHE_KEY: &str = "autoChannel";
const AUTO_CHANNEL_CHECKED_KEY: &str = "autoChannelCheckedAt";
/// 自动测速的缓存时长：12 小时内直接用上次最快的分流，不重复测速。
const AUTO_CHANNEL_TTL_SECS: f64 = 12.0 * 60.0 * 60.0;

fn cached_auto_channel() -> Option<String> {
	defaults_get::<String>(AUTO_CHANNEL_CACHE_KEY)
		.filter(|channel| matches!(channel.as_str(), "1" | "2" | "3" | "4" | "5" | "6"))
}

fn auto_channel_cache_fresh() -> bool {
	defaults_get::<String>(AUTO_CHANNEL_CHECKED_KEY)
		.and_then(|checked| checked.parse::<f64>().ok())
		.is_some_and(|checked| {
			let now = now_secs();
			now >= checked && now - checked < AUTO_CHANNEL_TTL_SECS
		})
}

/// 决定本次请求实际使用的分流。手动选了分流就用选的；选「自动」时
/// 用缓存里上次测速最快的，缓存过期（12 小时）才重新测速。
/// 登录请求不测速（测速接口需要 token），先用缓存或分流3 登录，
/// 登录后的第一个请求再测速。
fn resolve_channel(token: &Option<String>, is_sign_in: bool) -> String {
	let setting = crate::settings::get_app_channel();
	if setting != "auto" {
		return setting;
	}
	if is_sign_in || token.is_none() {
		return cached_auto_channel().unwrap_or_else(|| "3".into());
	}
	if auto_channel_cache_fresh() {
		if let Some(channel) = cached_auto_channel() {
			return channel;
		}
	}
	probe_fastest_channel(token)
}

/// 依次用分流1–6 请求分类接口计时，选响应最快的一条并缓存。
/// 全部失败时回退到上次缓存（没有则分流3），10 分钟后再重试测速，
/// 避免每次请求都先测一轮。
fn probe_fastest_channel(token: &Option<String>) -> String {
	let mut best: Option<(f64, String)> = None;
	for channel in ["1", "2", "3", "4", "5", "6"] {
		let url = format!("{}/categories", api_url());
		let Ok(request) = build_request(url, HttpMethod::Get, None, token, channel) else {
			continue;
		};
		let start = now_secs();
		let Ok(response) = request.send() else {
			continue;
		};
		let elapsed = now_secs() - start;
		if response.status_code() == 200
			&& best.as_ref().is_none_or(|(fastest, _)| elapsed < *fastest)
		{
			best = Some((elapsed, channel.into()));
		}
	}
	let (chosen, checked_at) = match best {
		Some((_, channel)) => (channel, now_secs()),
		None => (
			cached_auto_channel().unwrap_or_else(|| "3".into()),
			now_secs() - AUTO_CHANNEL_TTL_SECS + 600.0,
		),
	};
	defaults_set(
		AUTO_CHANNEL_CACHE_KEY,
		DefaultValue::String(chosen.clone()),
	);
	defaults_set(
		AUTO_CHANNEL_CHECKED_KEY,
		DefaultValue::String(checked_at.to_string()),
	);
	chosen
}

pub fn create_request(url: String, method: HttpMethod, body: Option<String>) -> Result<Request> {
	let mut token: Option<String> = defaults_get("token");

	if url.contains("sign-in") {
		token = None;
	} else if token.is_none() {
		token = Some(login()?);
	}

	let channel = resolve_channel(&token, url.contains("sign-in"));
	build_request(url, method, body, &token, &channel)
}

fn build_request(
	url: String,
	method: HttpMethod,
	body: Option<String>,
	token: &Option<String>,
	channel: &str,
) -> Result<Request> {
	let mut request = Request::new(url.clone(), method)?;
	request = request.header("api-key", API_KEY);
	request = request.header("app-build-version", "45");
	request = request.header("app-channel", channel);
	request = request.header("app-platform", "android");
	request = request.header("app-uuid", "defaultUuid");
	request = request.header("app-version", "2.2.1.3.3.4");
	request = request.header("image-quality", &crate::settings::get_image_quality());

	let time = gen_time();
	let nonce = gen_nonce();
	let signature = gen_signature(
		&url,
		&time,
		&nonce,
		match method {
			HttpMethod::Get => "GET",
			HttpMethod::Post => "POST",
			_ => "GET",
		},
	)?;

	request = request.header("time", &time);
	request = request.header("nonce", &nonce);
	request = request.header("signature", &signature);

	request = request.header("Accept", "application/vnd.picacomic.com.v1+json");
	if let Some(token) = token {
		request = request.header("Authorization", token);
	}
	request = request.header("Content-Type", "application/json; charset=UTF-8");
	request = request.header("User-Agent", "okhttp/3.8.1");

	if let Some(body) = body {
		request = request.body(body.as_bytes());
	}

	Ok(request)
}

pub fn request_json<T>(url: Url) -> Result<T>
where
	T: serde::de::DeserializeOwned,
{
	let request = url.request()?;
	let mut response = request.send()?;

	if response.status_code() == 401 {
		// Token expired, login again
		login()?;
		// Retry with new token
		let request = url.request()?;
		response = request.send()?;
	}

	response.get_json_owned()
}
