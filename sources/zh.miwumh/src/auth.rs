//! Web login session.
//!
//! Every chapter on the site is gated behind a free account ("本章节需要
//! 登录后阅读"). The standard WordPress login page is hidden (404); login
//! happens through a modal on the homepage, so it must be done in the app's
//! web view. WordPress then sets `wordpress_logged_in_<hash>` (and
//! `wordpress_sec_<hash>`) cookies, which the app passes to
//! `handle_web_login`; the source stores them and attaches them to every
//! request.

use aidoku::{
	HashMap,
	alloc::{String, Vec, string::ToString as _},
	imports::{
		defaults::{DefaultValue, defaults_get, defaults_set},
		std::current_date,
	},
	prelude::*,
};

use crate::net::{base_url, request_with_cookie};

const COOKIE_KEY: &str = "auth_cookie";
const CF_COOKIE_KEY: &str = "cf_clearance_cookie";
const LOGGED_IN_AT_KEY: &str = "auth_logged_in_at";

/// A `login` notification received within this many seconds of a capture is
/// treated as a login, not a logout (same window as zh.wnacg).
const LOGIN_WINDOW: i64 = 60;

pub fn is_logged_in() -> bool {
	defaults_get::<String>(COOKIE_KEY)
		.is_some_and(|header| header.contains("wordpress_logged_in_"))
}

/// Login cookies plus any Cloudflare clearance captured in the login web
/// view, so plain source requests can pass the site's Cloudflare check.
pub fn cookie_header() -> Option<String> {
	let login = defaults_get::<String>(COOKIE_KEY).filter(|header| !header.is_empty());
	let clearance =
		defaults_get::<String>(CF_COOKIE_KEY).filter(|header| !header.is_empty());
	match (login, clearance) {
		(Some(login), Some(clearance)) if !login.contains("cf_clearance=") => {
			Some(format!("{login}; {clearance}"))
		}
		(Some(login), _) => Some(login),
		(None, clearance) => clearance,
	}
}

/// Called by `handle_web_login` on every cookie change of the login page.
/// Returns whether the source is now logged in, which the app uses to decide
/// when to close the login page.
pub fn capture_web_login(cookies: &HashMap<String, String>) -> bool {
	// The site is behind Cloudflare: the login page first shows the
	// verification, and only then the site itself. Capture the clearance
	// cookie as soon as it appears so browsing works even before login.
	if let Some(clearance) = cookies
		.get("cf_clearance")
		.filter(|value| !value.is_empty())
	{
		defaults_set(
			CF_COOKIE_KEY,
			DefaultValue::String(format!("cf_clearance={clearance}")),
		);
	}
	let Some(header) = login_cookie_header(cookies) else {
		return false;
	};
	// A wordpress_logged_in cookie is only set after a successful login.
	// Verification is best-effort: if the check request itself is blocked
	// by Cloudflare, still accept the login instead of trapping the user
	// in the login page.
	let _ = verify(&header);
	defaults_set(COOKIE_KEY, DefaultValue::String(header));
	defaults_set(
		LOGGED_IN_AT_KEY,
		DefaultValue::String(current_date().to_string()),
	);
	true
}

/// The app sends the same `login` notification for login and logout.
pub fn handle_login_notification() {
	let logged_in_at = defaults_get::<String>(LOGGED_IN_AT_KEY)
		.and_then(|value| value.parse::<i64>().ok())
		.unwrap_or(0);
	if current_date() - logged_in_at < LOGIN_WINDOW {
		defaults_set(LOGGED_IN_AT_KEY, DefaultValue::Null);
		return;
	}
	defaults_set(COOKIE_KEY, DefaultValue::Null);
	defaults_set(LOGGED_IN_AT_KEY, DefaultValue::Null);
}

fn login_cookie_header(cookies: &HashMap<String, String>) -> Option<String> {
	let mut pairs: Vec<String> = cookies
		.iter()
		.filter(|(name, value)| {
			(name.starts_with("wordpress_logged_in_")
				|| name.starts_with("wordpress_sec_")
				|| name.as_str() == "cf_clearance")
				&& !value.is_empty()
		})
		.map(|(name, value)| format!("{name}={value}"))
		.collect();
	pairs.sort();
	(!pairs.is_empty()).then(|| pairs.join("; "))
}

/// The homepage only carries the WordPress `logged-in` body class (and a
/// logout link) when the cookie is valid.
fn verify(header: &str) -> bool {
	let url = format!("{}/", base_url());
	let Some(response) = request_with_cookie(&url, Some(header))
		.ok()
		.and_then(|request| request.send().ok())
	else {
		return false;
	};
	if !(200..300).contains(&response.status_code()) {
		return false;
	}
	let Ok(html) = response.get_html() else {
		return false;
	};
	html.select_first("body.logged-in").is_some()
		|| html.select_first("a[href*=logout]").is_some()
}
