use axum::{
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidEmail,
    InvalidPasswordLength,
    InvalidProfileName,
    EmailAlreadyExists,
    InvalidCredentials,
    RateLimited,
    ServerBusy,
    Unauthorized,
    CsrfInvalid,
    OriginForbidden,
    HostForbidden,
    ClientHeaderRequired,
    UnsupportedMediaType,
    PayloadTooLarge,
    InvalidJson,
    InvalidRecommendTarget,
    QueryTooLong,
    InvalidMoods,
    InvalidFilters,
    UnknownGenre,
    UnknownCreator,
    SeedRequired,
    InvalidSetting,
    InvalidFontScale,
    InvalidLanguage,
    ItemNotFound,
    InvalidRating,
    NotFound,
    MethodNotAllowed,
    Forbidden,
    Internal,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Wpisz poprawny adres e-mail.")]
    InvalidEmail,
    #[error("Hasło musi mieć od 12 do 128 znaków.")]
    InvalidPasswordLength,
    #[error("Nazwa profilu musi mieć od 1 do 40 znaków.")]
    InvalidProfileName,
    #[error("Nie można utworzyć konta z tym adresem. Jeśli już masz konto, zaloguj się.")]
    EmailAlreadyExists,
    #[error("Nieprawidłowy e-mail lub hasło.")]
    InvalidCredentials,
    #[error("Zbyt wiele prób. Spróbuj ponownie za 15 minut.")]
    RateLimited,
    #[error("Serwer obsługuje inne logowanie. Spróbuj za chwilę.")]
    ServerBusy,
    #[error("Zaloguj się, aby korzystać ze swojego konta.")]
    Unauthorized,
    #[error("Sesja formularza wygasła. Odśwież stronę.")]
    CsrfInvalid,
    #[error("Niedozwolone źródło zapytania.")]
    OriginForbidden,
    #[error("Nieprawidłowy adres serwera.")]
    HostForbidden,
    #[error("Nie można potwierdzić źródła zapytania. Odśwież stronę.")]
    ClientHeaderRequired,
    #[error("Oczekiwano danych JSON.")]
    UnsupportedMediaType,
    #[error("Za dużo danych.")]
    PayloadTooLarge,
    #[error("Niepoprawny format danych.")]
    InvalidJson,
    #[error("Wybierz kategorię i sposób dopasowania.")]
    InvalidRecommendTarget,
    #[error("Opis może mieć do 500 znaków.")]
    QueryTooLong,
    #[error("Nieprawidłowy nastrój.")]
    InvalidMoods,
    #[error("Nieprawidłowe filtry.")]
    InvalidFilters,
    #[error("Nieznany gatunek.")]
    UnknownGenre,
    #[error("Wybierz twórców z listy.")]
    UnknownCreator,
    #[error("Wybierz tytuł z podpowiedzi. Możesz też użyć opisu nastroju.")]
    SeedRequired,
    #[error("Nieprawidłowe ustawienie.")]
    InvalidSetting,
    #[error("Rozmiar tekstu musi mieścić się między 100% a 200%.")]
    InvalidFontScale,
    #[error("Nieobsługiwany język.")]
    InvalidLanguage,
    #[error("Nie znaleziono pozycji.")]
    ItemNotFound,
    #[error("Ocena musi mieścić się w zakresie 0–5.")]
    InvalidRating,
    #[error("Nie znaleziono zasobu.")]
    NotFound,
    #[error("Niedozwolona metoda.")]
    MethodNotAllowed,
    #[error("Brak dostępu.")]
    Forbidden,
    #[error("Nie udało się wykonać operacji. Spróbuj ponownie.")]
    Internal(#[source] Option<Box<dyn std::error::Error + Send + Sync>>),
}

impl AppError {
    pub fn internal<E: std::error::Error + Send + Sync + 'static>(err: E) -> Self {
        Self::Internal(Some(Box::new(err)))
    }

    pub const fn status(&self) -> StatusCode {
        match self {
            Self::InvalidEmail
            | Self::InvalidPasswordLength
            | Self::InvalidProfileName
            | Self::InvalidJson
            | Self::InvalidRecommendTarget
            | Self::QueryTooLong
            | Self::InvalidMoods
            | Self::InvalidFilters
            | Self::UnknownGenre
            | Self::UnknownCreator
            | Self::SeedRequired
            | Self::InvalidSetting
            | Self::InvalidFontScale
            | Self::InvalidLanguage
            | Self::InvalidRating => StatusCode::BAD_REQUEST,
            Self::InvalidCredentials | Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::CsrfInvalid
            | Self::OriginForbidden
            | Self::HostForbidden
            | Self::ClientHeaderRequired
            | Self::Forbidden => StatusCode::FORBIDDEN,
            Self::ItemNotFound | Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::EmailAlreadyExists => StatusCode::CONFLICT,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            Self::ServerBusy => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::InvalidEmail => ErrorCode::InvalidEmail,
            Self::InvalidPasswordLength => ErrorCode::InvalidPasswordLength,
            Self::InvalidProfileName => ErrorCode::InvalidProfileName,
            Self::EmailAlreadyExists => ErrorCode::EmailAlreadyExists,
            Self::InvalidCredentials => ErrorCode::InvalidCredentials,
            Self::RateLimited => ErrorCode::RateLimited,
            Self::ServerBusy => ErrorCode::ServerBusy,
            Self::Unauthorized => ErrorCode::Unauthorized,
            Self::CsrfInvalid => ErrorCode::CsrfInvalid,
            Self::OriginForbidden => ErrorCode::OriginForbidden,
            Self::HostForbidden => ErrorCode::HostForbidden,
            Self::ClientHeaderRequired => ErrorCode::ClientHeaderRequired,
            Self::UnsupportedMediaType => ErrorCode::UnsupportedMediaType,
            Self::PayloadTooLarge => ErrorCode::PayloadTooLarge,
            Self::InvalidJson => ErrorCode::InvalidJson,
            Self::InvalidRecommendTarget => ErrorCode::InvalidRecommendTarget,
            Self::QueryTooLong => ErrorCode::QueryTooLong,
            Self::InvalidMoods => ErrorCode::InvalidMoods,
            Self::InvalidFilters => ErrorCode::InvalidFilters,
            Self::UnknownGenre => ErrorCode::UnknownGenre,
            Self::UnknownCreator => ErrorCode::UnknownCreator,
            Self::SeedRequired => ErrorCode::SeedRequired,
            Self::InvalidSetting => ErrorCode::InvalidSetting,
            Self::InvalidFontScale => ErrorCode::InvalidFontScale,
            Self::InvalidLanguage => ErrorCode::InvalidLanguage,
            Self::ItemNotFound => ErrorCode::ItemNotFound,
            Self::InvalidRating => ErrorCode::InvalidRating,
            Self::NotFound => ErrorCode::NotFound,
            Self::MethodNotAllowed => ErrorCode::MethodNotAllowed,
            Self::Forbidden => ErrorCode::Forbidden,
            Self::Internal(_) => ErrorCode::Internal,
        }
    }

    pub fn payload(&self) -> ErrorPayload {
        ErrorPayload {
            error: self.to_string(),
            code: self.code(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ErrorPayload {
    pub error: String,
    pub code: ErrorCode,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        if let Self::Internal(Some(source)) = &self {
            tracing::error!(error = %source, "Internal server error");
        }
        let mut response = (status, Json(self.payload())).into_response();
        response.headers_mut().insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        );
        if matches!(self, Self::RateLimited) {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("900"));
        }
        response
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        Self::internal(err)
    }
}
