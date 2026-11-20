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
    pooled(&CLIENT, || {
        builder().connect_timeout(Duration::from_secs(15))
    })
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
    let too_large = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Response exceeds the download limit",
        )
    };
    if response
        .content_length()
        .is_some_and(|length| length > limit)
    {
        return Err(too_large());
    }
    if io::copy(&mut response.by_ref().take(limit), output)? == limit
        && response.read(&mut [0])? != 0
    {
        return Err(too_large());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::thread::{self, JoinHandle};

    const TIMEOUT: Duration = Duration::from_secs(5);

    fn serve(responses: Vec<String>) -> (String, JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!(
            "http://{}/start?key=fixture-secret",
            listener.local_addr().unwrap()
        );
        let worker = thread::spawn(move || {
            for response in responses {
                let (mut stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(TIMEOUT)).unwrap();
                let mut request = BufReader::new(&mut stream);
                let mut line = String::new();
                while request.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
                    line.clear();
                }
                stream.write_all(response.as_bytes()).unwrap();
            }
        });
        (url, worker)
    }

    #[test]
    fn media_get_keeps_http_status_and_limits_redirects() {
        let redirects = (1..=5).map(|n| {
            format!("HTTP/1.1 302 Found\r\nLocation: /{n}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
        });
        let responses = redirects
            .clone()
            .chain([
                "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    .to_owned(),
            ])
            .collect();
        let (url, worker) = serve(responses);
        assert_eq!(get(&url, TIMEOUT).unwrap().status().as_u16(), 404);
        worker.join().unwrap();

        let responses = redirects.chain([
            "HTTP/1.1 302 Found\r\nLocation: /6?key=fixture-secret\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_owned(),
        ]).collect();
        let (url, worker) = serve(responses);
        assert!(!get(&url, TIMEOUT).unwrap_err().contains("fixture-secret"));
        worker.join().unwrap();
    }

    #[test]
    fn size_limit_applies_to_streamed_bodies_and_protects_cached_files() {
        let body = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n3\r\nabc\r\n0\r\n\r\n";
        let (url, worker) = serve(vec![body.into(), body.into(), body.into()]);
        assert_eq!(
            read_limited(get(&url, TIMEOUT).unwrap(), 3).unwrap(),
            b"abc"
        );

        let cache = tempfile::tempdir().unwrap();
        let path = cache.path().join("asset");
        std::fs::write(&path, b"old").unwrap();
        let error = write_limited(get(&url, TIMEOUT).unwrap(), &path, 2).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
        assert_eq!(std::fs::read_dir(cache.path()).unwrap().count(), 1);
        write_limited(get(&url, TIMEOUT).unwrap(), &path, 3).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"abc");
        worker.join().unwrap();
    }
}
