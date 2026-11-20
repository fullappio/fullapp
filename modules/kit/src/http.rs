pub use reqwest::blocking::Response;
use reqwest::blocking::{Client, ClientBuilder};
use reqwest::redirect::Policy;
pub use reqwest::Url;
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

/// The studios share one connection pool. Short requests can set their own timeout.
pub fn client() -> Result<Client, reqwest::Error> {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    pooled(&CLIENT, || builder().connect_timeout(Duration::from_secs(15)))
}

/// Project service requests carry credentials and return redirects to the caller.
pub fn client_without_redirects() -> Result<Client, reqwest::Error> {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    pooled(&CLIENT, || {
        builder()
            .connect_timeout(Duration::from_secs(10))
            .redirect(Policy::none())
    })
}

fn builder() -> ClientBuilder {
    Client::builder()
        .timeout(Duration::from_secs(120))
        .user_agent(concat!("FullApp/", env!("CARGO_PKG_VERSION")))
}

// reqwest applies redirect rules per client, so each rule has a reusable pool.
fn pooled(
    pool: &OnceLock<Client>,
    configure: impl FnOnce() -> ClientBuilder,
) -> Result<Client, reqwest::Error> {
    if let Some(client) = pool.get() {
        return Ok(client.clone());
    }
    let client = configure().build()?;
    Ok(pool.get_or_init(|| client).clone())
}

/// Fetch a media URL with at most five HTTP(S) redirects. HTTP error statuses are returned as responses.
pub fn get(url: &str, timeout: Duration) -> Result<Response, String> {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    get_with_pool(&CLIENT, url, timeout, 5, false)
}

/// Fetch an asset from the CDN or a font mirror, following at most 50 HTTP(S) redirects.
pub fn get_asset(url: &str, timeout: Duration) -> Result<Response, String> {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    get_with_pool(&CLIENT, url, timeout, 50, false)
}

/// Fetch a bucket asset over HTTPS, including every redirect.
pub fn get_https_asset(url: &str, timeout: Duration) -> Result<Response, String> {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    get_with_pool(&CLIENT, url, timeout, 50, true)
}

fn get_with_pool(
    pool: &OnceLock<Client>,
    url: &str,
    timeout: Duration,
    redirects: usize,
    https_only: bool,
) -> Result<Response, String> {
    let client = pooled(pool, || {
        builder()
            .redirect(Policy::limited(redirects))
            .https_only(https_only)
            .referer(false)
    })
    .map_err(|_| "HTTP client unavailable.".to_owned())?;
    client
        .get(url)
        .timeout(timeout)
        .send()
        .map_err(|_| "Could not reach the server (connection error or timeout).".to_owned())
}

pub fn read_limited(response: Response, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    copy_limited(response, limit as u64, &mut bytes)?;
    Ok(bytes)
}

/// Stream a download to a private temporary file before publishing it in the cache.
pub fn write_limited(response: Response, path: &Path, limit: u64) -> io::Result<()> {
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    copy_limited(response, limit, &mut file)?;
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

fn copy_limited(mut response: Response, limit: u64, output: &mut impl Write) -> io::Result<()> {
    let too_large = || io::Error::new(io::ErrorKind::InvalidData, "Response exceeds the download limit");
    if response.content_length().is_some_and(|length| length > limit) {
        return Err(too_large());
    }
    if io::copy(&mut response.by_ref().take(limit), output)? == limit
        && response.read(&mut [0])? != 0
    {
        return Err(too_large());
    }
    Ok(())
}
