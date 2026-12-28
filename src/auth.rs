use axum::{
    extract::Request,
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use std::env;

/// Authentication error response
pub struct AuthError {
    message: String,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let body = Json(json!({
            "success": false,
            "error": self.message,
        }));

        (StatusCode::UNAUTHORIZED, body).into_response()
    }
}

/// Middleware function to validate API key from request headers
pub async fn auth_middleware(
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Result<Response, AuthError> {
    // Get API key from environment
    let valid_api_key = env::var("API_KEY")
        .unwrap_or_else(|_| "your-secret-api-key-here".to_string());
    let configured_api_keys = env::var("API_KEYS").ok();

    // Check for API key in headers
    // Support both "X-API-Key" and "Authorization: Bearer <token>" formats
    let api_key = headers
        .get("X-API-Key")
        .and_then(|h| h.to_str().ok())
        .or_else(|| {
            headers
                .get("Authorization")
                .and_then(|h| h.to_str().ok())
                .and_then(|auth| auth.strip_prefix("Bearer "))
        });

    match api_key {
        Some(key) if is_valid_key(key, &valid_api_key, configured_api_keys.as_deref()) => {
            // Key is valid, proceed to the next handler
            Ok(next.run(request).await)
        }
        Some(_) => {
            // Key exists but is invalid
            Err(AuthError {
                message: "Invalid API key".to_string(),
            })
        }
        None => {
            // No key provided
            Err(AuthError {
                message: "Missing API key. Provide 'X-API-Key' header or 'Authorization: Bearer <token>' header".to_string(),
            })
        }
    }
}

/// Check if the provided key is valid
/// Supports both single key and comma-separated multiple keys
fn is_valid_key(provided_key: &str, configured_key: &str, configured_keys: Option<&str>) -> bool {
    if let Some(api_keys) = configured_keys {
        return api_keys
            .split(',')
            .map(|k| k.trim())
            .any(|k| k == provided_key);
    }

    // Otherwise, check against single API_KEY
    provided_key == configured_key
}

/// Optional: Admin-level authorization middleware
/// This checks for a specific admin key/secret combination
#[allow(dead_code)]
pub async fn admin_auth_middleware(
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Result<Response, AuthError> {
    // Get admin secret from environment
    let admin_secret = env::var("API_SECRET")
        .unwrap_or_else(|_| "your-secret-api-secret-here".to_string());

    // Check for admin authorization
    let provided_secret = headers
        .get("X-API-Secret")
        .and_then(|h| h.to_str().ok());

    match provided_secret {
        Some(secret) if secret == admin_secret => {
            // Admin credentials are valid
            Ok(next.run(request).await)
        }
        Some(_) => {
            Err(AuthError {
                message: "Invalid admin credentials".to_string(),
            })
        }
        None => {
            Err(AuthError {
                message: "Missing admin credentials. Admin access required.".to_string(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_valid_key_single() {
        assert!(is_valid_key("test-key", "test-key", None));
        assert!(!is_valid_key("wrong-key", "test-key", None));
    }

    #[test]
    fn test_is_valid_key_multiple() {
        let configured_keys = Some("key1,key2,key3");
        assert!(is_valid_key("key1", "test-key", configured_keys));
        assert!(is_valid_key("key2", "test-key", configured_keys));
        assert!(is_valid_key("key3", "test-key", configured_keys));
        assert!(!is_valid_key("key4", "test-key", configured_keys));
    }
}
