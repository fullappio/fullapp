pub mod admin;
mod client;
mod config;
mod error;
mod vault;

pub use client::{recovery_link, Client, CloudFile, Http, Method, Request, Response, Session, Transport, User};
pub use config::{Config, Saved, DEFAULT_ENDPOINT, DEFAULT_PROJECT, DEFAULT_RECOVERY_URL, ENDPOINT_VAR, PROJECT_VAR, RECOVERY_VAR};
pub use error::Error;
pub use vault::{Place, Vault, NO_KEYCHAIN_VAR, SERVICE};

#[cfg(any(test, feature = "test-support"))]
pub use client::Recorded;

pub static LOCALE: fullapp_i18n::Catalog = fullapp_i18n::catalog!("account");

#[cfg(test)]
mod tests;
