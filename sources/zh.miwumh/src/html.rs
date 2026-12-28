use crate::{
	auth,
	net::{absolutize, base_url},
};
use aidoku::{
	Chapter, ContentRating, Manga, MangaPageResult, MangaStatus, Page, PageContent, Result, Viewer,
	alloc::{String, Vec, format},
	imports::{
		html::{Document, Element},
		std::current_date,
	},
	prelude::*,
};

pub trait Parser {
	fn manga_list(&self) -> MangaPageResult;
	fn update_details(&self, manga: &mut Manga) -> Result<()>;
	fn chapters(&self, manga_key: &str) -> Result<Vec<Chapter>>;
	fn pages(&self) -> Result<Vec<Page>>;
}

impl Parser for Document {
	/// Three card layouts share the site: search/genre archives use
	/// `.mkjp-sr__item`, category pages use the stock Madara
	/// `.page-item-detail`, and the ranking page uses `.mkjp-rk__card`.
	fn manga_list(&self) -> MangaPageResult {
		let mut entries: Vec<Manga> = Vec::new();
		for item in self
			.select(".mkjp-sr__item, .page-item-detail, .mkjp-rk__card")
			.into_iter()
			.flatten()
		{
			if let Some(manga) = manga_item(&item)
				&& !entries.iter().any(|entry| entry.key == manga.key)
			{
				entries.push(manga);
			}
		}
		MangaPageResult {
			entries,
			has_next_page: self.select_first("a.nextpostslink").is_some(),
		}
	}

	fn update_details(&self, manga: &mut Manga) -> Result<()> {
		let title = self
			.select_first("h1.mkjp-mh__title")
			.or_else(|| self.select_first("h1"))
			.and_then(|heading| heading.text());
		let Some(title) = title.filter(|title| !title.trim().is_empty()) else {
			bail!("未找到漫画详情，页面结构可能已变化或触发了验证");
		};
		manga.title = String::from(title.trim());
		manga.cover = self
			.select_first(".mkjp-mh__cover img")
			.and_then(|img| img.attr("src"))
			.map(|src| absolutize(&src));
		manga.authors = self.select(".mkjp-mh__by a").map(|links| {
			links
				.filter_map(|link| link.text())
				.map(|name| String::from(name.trim()))
				.filter(|name| !name.is_empty())
				.collect()
		});
		manga.description = self
			.select_first(".mkjp-summary__text")
			.and_then(|summary| summary.text())
			.map(|text| String::from(text.trim()))
			.filter(|text| !text.is_empty());
		manga.status = self
			.select_first(".mkjp-mh__badge")
			.and_then(|badge| badge.text())
			.map(|text| parse_status(text.trim()))
			.unwrap_or_default();
		let mut tags: Vec<String> = Vec::new();
		for link in self
			.select(".mkjp-mh__genres a, .tags-content a")
			.into_iter()
			.flatten()
		{
			if let Some(tag) = link.text() {
				let tag = String::from(tag.trim());
				if !tag.is_empty() && !tags.contains(&tag) {
					tags.push(tag);
				}
			}
		}
		manga.tags = (!tags.is_empty()).then_some(tags);
		// Mostly vertical-scroll manhwa.
		manga.viewer = Viewer::Webtoon;
		manga.content_rating = ContentRating::NSFW;
		manga.url = Some(format!("{}/manhwa/{}/", base_url(), manga.key));
		Ok(())
	}

	fn chapters(&self, manga_key: &str) -> Result<Vec<Chapter>> {
		let logged_in = auth::is_logged_in();
		let mut chapters: Vec<Chapter> = Vec::new();
		// Custom child-theme list, newest chapter first.
		for item in self.select(".mkjp-chapter").into_iter().flatten() {
			let Some(link) = item.select_first(".mkjp-chapter__text a") else {
				continue;
			};
			let Some(slug) = link.attr("href").and_then(|href| chapter_slug(&href)) else {
				continue;
			};
			let key = format!("{manga_key}/{slug}");
			if chapters.iter().any(|chapter| chapter.key == key) {
				continue;
			}
			let text = link.text().unwrap_or_default();
			let (chapter_number, title) = parse_chapter_title(text.trim(), &slug);
			chapters.push(Chapter {
				url: Some(format!("{}/manhwa/{key}/", base_url())),
				thumbnail: item
					.select_first(".mkjp-chapter__thumb img")
					.and_then(|img| img.attr("src"))
					.map(|src| absolutize(&src)),
				date_uploaded: item
					.select_first(".chapter-release-date i")
					.and_then(|date| date.text())
					.and_then(|date| parse_date(date.trim())),
				locked: !logged_in && item.select_first(".mkjp-ea-badge").is_some(),
				key,
				title,
				chapter_number,
				..Default::default()
			});
		}
		if chapters.is_empty() {
			// Stock Madara fallback in case the child theme changes.
			for link in self
				.select("ul.main.version-chap li.wp-manga-chapter a")
				.into_iter()
				.flatten()
			{
				let Some(slug) = link.attr("href").and_then(|href| chapter_slug(&href)) else {
					continue;
				};
				let key = format!("{manga_key}/{slug}");
				if chapters.iter().any(|chapter| chapter.key == key) {
					continue;
				}
				let text = link.text().unwrap_or_default();
				let (chapter_number, title) = parse_chapter_title(text.trim(), &slug);
				chapters.push(Chapter {
					url: Some(format!("{}/manhwa/{key}/", base_url())),
					locked: !logged_in,
					key,
					title,
					chapter_number,
					..Default::default()
				});
			}
		}
		if chapters.is_empty() {
			bail!("未找到章节列表，页面结构可能已变化或触发了验证");
		}
		Ok(chapters)
	}

	fn pages(&self) -> Result<Vec<Page>> {
		if self.select_first(".mkjp-ea-lock").is_some() {
			bail!("本章节需要登录后阅读，请先在源设置中登录（免费注册即可）");
		}
		// Logged-in reader pages carry the images inline as
		// `img.wp-manga-chapter-img[data-manga-src]`; a small inline script
		// copies data-manga-src into src on DOMContentLoaded.
		let mut urls: Vec<String> = Vec::new();
		for img in self
			.select(".reading-content img.wp-manga-chapter-img, .reading-content .page-break img")
			.into_iter()
			.flatten()
		{
			if let Some(url) = img
				.attr("data-manga-src")
				.or_else(|| img.attr("data-src"))
				.or_else(|| img.attr("src"))
			{
				let url = absolutize(&url);
				if !url.is_empty() && !urls.contains(&url) {
					urls.push(url);
				}
			}
		}
		if urls.is_empty() {
			bail!("未找到阅读图片，可能需要登录，或页面结构已变化");
		}
		Ok(urls
			.into_iter()
			.map(|url| Page {
				content: PageContent::url(url),
				..Default::default()
			})
			.collect())
	}
}

fn manga_item(item: &Element) -> Option<Manga> {
	let link = item
		.select_first(".mkjp-sr__title a")
		.or_else(|| item.select_first(".post-title a"))
		.or_else(|| item.select_first(".mkjp-rk__name a"))?;
	let key = manga_key(&link.attr("href")?)?;
	let title = link
		.attr("title")
		.or_else(|| link.text())
		.filter(|title| !title.trim().is_empty())?;
	Some(Manga {
		key,
		title: String::from(title.trim()),
		cover: item
			.select_first(".mkjp-sr__cover img, .item-thumb img, .mkjp-rk__cover img")
			.and_then(|img| img.attr("data-src").or_else(|| img.attr("src")))
			.map(|src| absolutize(&src)),
		status: item
			.select_first(".mkjp-sr__status")
			.and_then(|status| status.text())
			.map(|text| parse_status(text.trim()))
			.unwrap_or_default(),
		content_rating: ContentRating::NSFW,
		viewer: Viewer::Webtoon,
		..Default::default()
	})
}

/// `https://miwumh.com/manhwa/14580/` -> `14580`
pub fn manga_key(href: &str) -> Option<String> {
	let rest = href.split("/manhwa/").nth(1)?;
	let id: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
	(!id.is_empty()).then_some(id)
}

/// `https://miwumh.com/manhwa/14580/c-1/` -> `c-1`
fn chapter_slug(href: &str) -> Option<String> {
	let rest = href.split("/manhwa/").nth(1)?;
	let slug = rest.split('/').nth(1)?.trim();
	(!slug.is_empty()).then(|| String::from(slug))
}

fn parse_status(text: &str) -> MangaStatus {
	match text {
		"连载中" | "連載中" => MangaStatus::Ongoing,
		"完结" | "已完结" | "完結" | "已完結" => MangaStatus::Completed,
		"停刊" => MangaStatus::Cancelled,
		"休刊" => MangaStatus::Hiatus,
		_ => MangaStatus::Unknown,
	}
}

/// "第24话 标题" -> (24, "标题"); falls back to the number in slug `c-24`.
fn parse_chapter_title(text: &str, slug: &str) -> (Option<f32>, Option<String>) {
	let parsed = text.strip_prefix('第').and_then(|rest| {
		let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.'))?;
		let number = rest[..end].parse::<f32>().ok()?;
		let title = rest[end..].strip_prefix(['话', '話', '回', '章'])?;
		Some((
			number,
			title.trim_start_matches(['-', ':', '：', ' ']).trim(),
		))
	});
	match parsed {
		Some((number, title)) => (Some(number), (!title.is_empty()).then(|| title.into())),
		None => {
			let number = slug
				.strip_prefix("c-")
				.and_then(|rest| rest.parse::<f32>().ok());
			(number, (!text.is_empty()).then(|| text.into()))
		}
	}
}

/// Accepts `2026-12-08` and relative forms like `21 小时前` / `3 天前`.
fn parse_date(text: &str) -> Option<i64> {
	let mut parts = text.split('-');
	if let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next())
		&& let (Ok(year), Ok(month), Ok(day)) = (
			year.trim().parse::<i64>(),
			month.trim().parse::<i64>(),
			day.trim().parse::<i64>(),
		) {
		return Some(days_from_civil(year, month, day) * 86_400);
	}
	let amount: i64 = text
		.chars()
		.take_while(|c| c.is_ascii_digit())
		.collect::<String>()
		.parse()
		.ok()?;
	let seconds = if text.contains("分钟") {
		amount * 60
	} else if text.contains("小时") {
		amount * 3_600
	} else if text.contains('天') {
		amount * 86_400
	} else {
		return None;
	};
	Some(current_date() - seconds)
}

/// Days since 1970-01-01 (Howard Hinnant's civil calendar algorithm).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
	let year = if month <= 2 { year - 1 } else { year };
	let era = if year >= 0 { year } else { year - 399 } / 400;
	let yoe = year - era * 400;
	let mp = (month + 9) % 12;
	let doy = (153 * mp + 2) / 5 + day - 1;
	let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
	era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod test {
	use super::*;
	use aidoku_test::aidoku_test;

	#[aidoku_test]
	fn parses_keys() {
		assert_eq!(
			manga_key("https://miwumh.com/manhwa/14580/").as_deref(),
			Some("14580")
		);
		assert_eq!(
			chapter_slug("https://miwumh.com/manhwa/14580/c-1/").as_deref(),
			Some("c-1")
		);
	}

	#[aidoku_test]
	fn parses_chapter_titles() {
		assert_eq!(
			parse_chapter_title("第24话 标题", "c-24"),
			(Some(24.0), Some("标题".into()))
		);
		assert_eq!(parse_chapter_title("第1话", "c-1"), (Some(1.0), None));
		assert_eq!(
			parse_chapter_title("番外", "c-25"),
			(Some(25.0), Some("番外".into()))
		);
	}

	#[aidoku_test]
	fn parses_dates() {
		assert_eq!(parse_date("1970-01-02"), Some(86_400));
		assert_eq!(parse_date("2026-12-08"), Some(1_796_688_000));
	}
}
