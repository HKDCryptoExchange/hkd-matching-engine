/// Request logging middleware
///
/// Logs all incoming requests for debugging and monitoring

use tracing::{info, warn};

pub fn log_request(method: &str, path: &str, status: u16, duration_ms: u64) {
    if status >= 500 {
        warn!(
            method = method,
            path = path,
            status = status,
            duration_ms = duration_ms,
            "Request failed with server error"
        );
    } else if status >= 400 {
        warn!(
            method = method,
            path = path,
            status = status,
            duration_ms = duration_ms,
            "Request failed with client error"
        );
    } else {
        info!(
            method = method,
            path = path,
            status = status,
            duration_ms = duration_ms,
            "Request completed"
        );
    }
}
