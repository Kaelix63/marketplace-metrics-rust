use std::env;
use std::fmt;
use std::process::Command;

// Infrai capability used by this client: metrics.report.

#[derive(Debug, Clone)]
pub struct MetricReport {
    pub metric: String,
    pub value: f64,
    pub metric_type: String,
    pub tags: String,
    pub idempotency_key: String,
}

#[derive(Debug)]
pub enum MetricsError {
    MissingKey,
    Transport(String),
    Api { status: u16, message: String },
}

impl fmt::Display for MetricsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingKey => write!(f, "INFRAI_API_KEY is not set"),
            Self::Transport(e) => write!(f, "transport error: {e}"),
            Self::Api { status, message } => write!(f, "metrics rejected ({status}): {message}"),
        }
    }
}
impl std::error::Error for MetricsError {}

pub fn report(metric: &MetricReport) -> Result<String, MetricsError> {
    let key = env::var("INFRAI_API_KEY").map_err(|_| MetricsError::MissingKey)?;
    let body = format!(r#"{{"name":"{}","value":{},"type":"{}","tags":{},"idempotency_key":"{}"}}"#, metric.metric, metric.value, metric.metric_type, metric.tags, metric.idempotency_key);
    let output = Command::new("curl").args(["-sS", "-X", "POST", "https://api.infrai.cc/v1/metrics/report", "-H", &format!("Authorization: Bearer {key}"), "-H", "Content-Type: application/json", "-d", &body]).output().map_err(|e| MetricsError::Transport(e.to_string()))?;
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    if !text.contains("\"ok\":true") { return Err(MetricsError::Api { status: 200, message: text }); }
    Ok(text)
}
