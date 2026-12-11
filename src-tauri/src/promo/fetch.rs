use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    thread,
    time::Duration,
};

use anyhow::{anyhow, bail, Context, Result};

const USER_AGENT: &str = concat!("Shopping/", env!("CARGO_PKG_VERSION"), " (desktop shopping list)");
const TIMEOUT: Duration = Duration::from_secs(40);
const MAX_BYTES: u64 = 25 * 1024 * 1024;
/// Parallel requests. Kept low so a refresh stays gentle on the shop's servers.
const WORKERS: usize = 4;

/// The only hosts the app ever downloads from.
const HOSTS: &[&str] = &["www.biedronka.pl", "leaflet-api.prod.biedronka.cloud", "images.biedronka.cloud"];

pub struct Http(ureq::Agent);

impl Default for Http {
    fn default() -> Self {
        let config = ureq::Agent::config_builder().timeout_global(Some(TIMEOUT)).user_agent(USER_AGENT).build();
        Self(config.into())
    }
}

/// Whether the app may download this address.
pub fn is_allowed(url: &str) -> bool {
    url.strip_prefix("https://")
        .and_then(|rest| rest.split(['/', '?', '#']).next())
        .is_some_and(|host| HOSTS.contains(&host))
}

impl Http {
    pub fn bytes(&self, url: &str) -> Result<Vec<u8>> {
        if !is_allowed(url) {
            bail!("refusing to download {url}");
        }
        // Leaflet file names can contain spaces.
        let encoded = url.replace(' ', "%20");
        let mut last = anyhow!("no attempt");
        for attempt in 0..3 {
            thread::sleep(Duration::from_millis(attempt * 800));
            let result = self
                .0
                .get(&encoded)
                .call()
                .and_then(|mut response| response.body_mut().with_config().limit(MAX_BYTES).read_to_vec());
            match result {
                Ok(bytes) => return Ok(bytes),
                // A missing page will not appear by asking again.
                Err(ureq::Error::StatusCode(code)) if code < 500 && code != 429 => {
                    bail!("{url} answered {code}")
                }
                Err(error) => last = error.into(),
            }
        }
        Err(last).with_context(|| format!("downloading {url}"))
    }

    pub fn text(&self, url: &str) -> Result<String> {
        Ok(String::from_utf8_lossy(&self.bytes(url)?).into_owned())
    }
}

/// Runs `task` for every item on a few threads, calling `done` after each.
/// Results keep the order of `items`.
pub fn parallel<T: Sync, R: Send>(items: &[T], task: impl Fn(&T) -> R + Sync, done: impl Fn(usize) + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let finished = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::with_capacity(items.len()));

    thread::scope(|scope| {
        for _ in 0..WORKERS.min(items.len()) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::SeqCst);
                let Some(item) = items.get(index) else { break };
                let result = task(item);
                if let Ok(mut results) = results.lock() {
                    results.push((index, result));
                }
                done(finished.fetch_add(1, Ordering::SeqCst) + 1);
            });
        }
    });

    let mut results = results.into_inner().unwrap_or_default();
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}
