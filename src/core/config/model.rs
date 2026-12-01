use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub page_length: i64,
    /// `Secure` flag on the session cookie. Browsers only send such cookies over HTTPS
    /// (and localhost), so set `COOKIE_SECURE=false` when serving plain HTTP on a network.
    pub cookie_secure: bool,
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().expect("Cannot read .env file. Panicking");
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL missing from .env");
        let page_length = env::var("PAGE_LENGTH")
            .expect("PAGE_LENGTH missing from .env")
            .parse::<i64>()
            .expect("PAGE_LENGTH is not a valid number");
        let cookie_secure = env::var("COOKIE_SECURE")
            .map(|v| !v.eq_ignore_ascii_case("false"))
            .unwrap_or(true);
        Self {
            database_url,
            page_length,
            cookie_secure,
        }
    }
}
