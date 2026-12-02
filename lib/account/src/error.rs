use fullapp_i18n::t;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Unreachable,
    InvalidCredentials,
    EmailTaken,
    PasswordTooShort,
    PasswordWeak,
    PasswordMissing,
    EmailInvalid,
    NameMissing,
    NoAccount,
    SessionExpired,
    RateLimited,
    Blocked,
    ProjectNotFound,
    RecoveryUrlRefused,
    RecoveryUnavailable,
    RecoveryLinkInvalid,
    NoSessionSecret,
    FileTooLarge,
    FolderUnsupported,
    Server { code: u16, message: String },
}

#[derive(Default, Deserialize)]
struct Body {
    #[serde(default)]
    message: String,
    #[serde(default, rename = "type")]
    kind: String,
}

impl Error {
    pub fn from_response(status: u16, body: &str) -> Error {
        let body: Body = serde_json::from_str(body).unwrap_or_default();
        let about = |param: &str| body.message.contains(&format!("`{param}`"));
        match body.kind.as_str() {
            "user_invalid_credentials" | "user_password_mismatch" => Error::InvalidCredentials,
            "user_already_exists" | "user_email_already_exists" => Error::EmailTaken,
            "password_recently_used" | "password_personal_data" => Error::PasswordWeak,
            "general_argument_invalid" if about("password") => Error::PasswordWeak,
            "general_argument_invalid" if about("email") => Error::EmailInvalid,
            "general_argument_invalid" if about("url") => Error::RecoveryUrlRefused,
            "general_argument_invalid" if about("name") => Error::NameMissing,
            "general_unauthorized_scope" | "user_unauthorized" | "user_session_not_found" | "user_jwt_invalid" => Error::SessionExpired,
            "user_not_found" => Error::NoAccount,
            "general_rate_limit_exceeded" => Error::RateLimited,
            "user_blocked" => Error::Blocked,
            "project_not_found" | "project_unknown" => Error::ProjectNotFound,
            "general_smtp_disabled" => Error::RecoveryUnavailable,
            "user_invalid_token" => Error::RecoveryLinkInvalid,
            _ => Error::Server { code: status, message: body.message.trim().to_string() },
        }
    }

    pub fn session_ended(&self) -> bool {
        *self == Error::SessionExpired
    }

    pub fn message(&self) -> String {
        match self {
            Error::Unreachable => t!("account-error-unreachable"),
            Error::InvalidCredentials => t!("account-error-invalid-credentials"),
            Error::EmailTaken => t!("account-error-email-taken"),
            Error::PasswordTooShort => t!("account-error-password-too-short"),
            Error::PasswordWeak => t!("account-error-password-weak"),
            Error::PasswordMissing => t!("account-error-password-missing"),
            Error::EmailInvalid => t!("account-error-email-invalid"),
            Error::NameMissing => t!("account-error-name-missing"),
            Error::NoAccount => t!("account-error-no-account"),
            Error::SessionExpired => t!("account-error-session-expired"),
            Error::RateLimited => t!("account-error-rate-limited"),
            Error::Blocked => t!("account-error-blocked"),
            Error::ProjectNotFound => t!("account-error-project-not-found"),
            Error::RecoveryUrlRefused => t!("account-error-recovery-url-refused"),
            Error::RecoveryUnavailable => t!("account-error-recovery-unavailable"),
            Error::RecoveryLinkInvalid => t!("account-error-recovery-link-invalid"),
            Error::NoSessionSecret => t!("account-error-no-session"),
            Error::FileTooLarge => t!("account-error-file-too-large"),
            Error::FolderUnsupported => t!("account-error-folder-unsupported"),
            Error::Server { code, message } if message.is_empty() => t!("account-error-server-code", code = code.to_string()),
            Error::Server { code, message } => t!("account-error-server", code = code.to_string(), message = message.clone()),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}

impl std::error::Error for Error {}
