use std::collections::BTreeMap;
use std::sync::{Mutex, Arc};
use tokio::sync::OnceCell;
use anyhow::anyhow;

pub struct DataSource {
    year: usize,
    cookie: OnceCell<String>,
    cache: Mutex<BTreeMap<usize, Arc<OnceCell<String>>>>,
}

impl DataSource {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            year: 2026,
            cookie: OnceCell::new(),
            cache: Mutex::new(BTreeMap::new()),
        })
    }

    async fn load_cookie(&self) -> anyhow::Result<&String> {
        self.cookie
            .get_or_try_init(|| async {
                use cookie_scoop::*;

                println!("Attempting to fetch advent of code session cookie");
                println!("You may be prompted to enter a password");

                let cookies = get_cookies(
                    GetCookiesOptions::new("https://adventofcode.com")
                        .browsers(vec![
                            BrowserName::Chrome,
                            BrowserName::Firefox,
                            BrowserName::Edge,
                            BrowserName::Safari,
                        ])
                        .timeout_ms(u64::MAX)
                        .names(vec!["session".into()])
                        .mode(CookieMode::First)
                ).await;

                for warning in &cookies.warnings {
                    eprintln!("Cookie scoop warning: {}", warning);
                }

                if !cookies.cookies.is_empty() {
                    Ok(cookies.cookies[0].value.clone())
                } else {
                    println!("Session cookie couldn't be found");
                    println!("This may be because you haven't logged into adventofcode.com recently");
                    println!("You may need to login with a different browser e.g. Chrome");
                    println!("Please login and try again, or enter your session cookie here:");
                    let mut cookie_text = String::new();
                    std::io::stdin().read_line(&mut cookie_text)?;
                    Ok(cookie_text)
                }
            })
            .await
    }

    pub async fn fetch_data(&self, day: usize) -> anyhow::Result<String> {
        {
            self.cache
                .lock()
                .map_err(|_| anyhow!("Failed to get cache mutex lock"))?
                .entry(day)
                .or_insert_with(|| Arc::new(OnceCell::new()))
                .clone()
        }
            .get_or_try_init(|| async {
                eprintln!("Fetching data for day {day}");

                let cache_file_path = format!("./data_cache/{}/{day}/input.txt", self.year);
                let cache_file_path = std::path::Path::new(&cache_file_path);

                if let Ok(text) = tokio::fs::read_to_string(&cache_file_path).await {
                    eprintln!("Found on-disk cache for day {day}");
                    return Ok(text);
                }

                eprintln!("Sending request for day {day}");
                let url = format!("https://adventofcode.com/{}/day/{day}/input", self.year).parse()?;

                let cookie_jar = reqwest::cookie::Jar::default();
                cookie_jar.add_cookie_str(&format!("session={}", self.load_cookie().await?), &url);

                let response = reqwest::Client::builder()
                    .cookie_provider(cookie_jar.into())
                    .build()?
                    .get(url)
                    .send()
                    .await?;

                if response.status() != reqwest::StatusCode::OK {
                    return Err(anyhow!("Failed to fetch data"));
                }

                let response = response.text().await?;

                if let Some(parent) = cache_file_path.parent() {
                    tokio::fs::create_dir_all(parent).await?;
                }

                tokio::fs::write(&cache_file_path, &response).await?;
                eprintln!("Cached response for day {day}");
                Ok(response)
            }).await
            .cloned()
    }
}
