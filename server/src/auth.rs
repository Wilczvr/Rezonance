use std::sync::LazyLock;

use argon2::{
    password_hash::{rand_core::OsRng as ArgonOsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rand::RngCore;
use scrypt::Params as ScryptParams;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::error::AppError;

pub const SESSION_TTL_MS: i64 = 7 * 24 * 60 * 60 * 1000;
pub const THROTTLE_WINDOW_MS: i64 = 15 * 60 * 1000;
pub const SESSION_COOKIE_NAME: &str = "rezonance_session";

static DUMMY_HASH: LazyLock<String> = LazyLock::new(|| {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let seed = hex::encode(bytes);
    hash_password(&seed).unwrap_or_else(|_| {
        "$argon2id$v=19$m=19456,t=2,p=1$AAAAAAAAAAAAAAAAAAAAAA$AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".to_string()
    })
});

pub fn dummy_hash() -> &'static str {
    &DUMMY_HASH
}

pub fn normalize_email(raw: Option<&str>) -> Result<String, AppError> {
    let raw = raw.ok_or(AppError::InvalidEmail)?;
    let normalized = raw.trim().to_lowercase();
    if normalized.len() > 254 {
        return Err(AppError::InvalidEmail);
    }

    let Some((local, domain)) = normalized.split_once('@') else {
        return Err(AppError::InvalidEmail);
    };
    if domain.contains('@')
        || local.is_empty()
        || local.chars().count() > 64
        || local.chars().any(char::is_whitespace)
    {
        return Err(AppError::InvalidEmail);
    }

    if domain.chars().any(char::is_whitespace) {
        return Err(AppError::InvalidEmail);
    }
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2
        || labels.iter().any(|l| l.is_empty())
        || labels.last().is_none_or(|tld| tld.chars().count() < 2)
    {
        return Err(AppError::InvalidEmail);
    }

    Ok(normalized)
}

pub fn validate_password(password: Option<&str>) -> Result<&str, AppError> {
    let pw = password.ok_or(AppError::InvalidPasswordLength)?;
    let len = pw.chars().count();
    if !(12..=128).contains(&len) {
        return Err(AppError::InvalidPasswordLength);
    }
    Ok(pw)
}

pub fn validate_profile_name(name: Option<&str>) -> Result<String, AppError> {
    let trimmed = name.map(str::trim).unwrap_or("");
    let len = trimmed.chars().count();
    if !(1..=40).contains(&len) {
        return Err(AppError::InvalidProfileName);
    }
    Ok(trimmed.to_string())
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut ArgonOsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(Some(e.to_string().into())))
}

pub fn verify_password(password: &str, stored: &str) -> bool {
    if stored.starts_with("$argon2") {
        let Ok(parsed) = PasswordHash::new(stored) else {
            return false;
        };
        return Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok();
    }

    if let Some(rest) = stored.strip_prefix("scrypt$") {
        return verify_legacy_node_scrypt(password, rest);
    }

    false
}

fn verify_legacy_node_scrypt(password: &str, encoded: &str) -> bool {
    let parts: Vec<&str> = encoded.split('$').collect();
    if parts.len() != 5 {
        return false;
    }
    let (Ok(n), Ok(r), Ok(p)) = (
        parts[0].parse::<u32>(),
        parts[1].parse::<u32>(),
        parts[2].parse::<u32>(),
    ) else {
        return false;
    };
    if n == 0 || !n.is_power_of_two() || n != 131_072 || r != 8 || p != 1 {
        return false;
    }
    let Ok(salt) = hex::decode(parts[3]) else {
        return false;
    };
    let Ok(expected) = hex::decode(parts[4]) else {
        return false;
    };
    if salt.is_empty() || expected.len() != 64 {
        return false;
    }

    let log_n = n.trailing_zeros() as u8;
    let Ok(params) = ScryptParams::new(log_n, r, p, 64) else {
        return false;
    };
    let mut actual = [0u8; 64];
    if scrypt::scrypt(password.as_bytes(), &salt, &params, &mut actual).is_err() {
        return false;
    }
    bool::from(actual.ct_eq(&expected))
}

pub fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn is_valid_token(token: &str) -> bool {
    token.len() == 43
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn digest_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn build_session_cookie(token: Option<&str>, secure: bool) -> String {
    let (value, max_age) = match token {
        Some(t) if !t.is_empty() => (t, SESSION_TTL_MS / 1000),
        _ => ("", 0),
    };
    let secure_attr = if secure { "; Secure" } else { "" };
    format!(
        "{SESSION_COOKIE_NAME}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={max_age}{secure_attr}"
    )
}
