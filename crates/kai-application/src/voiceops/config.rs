//! VoiceOps configuration: thresholds, notification policy and safety
//! policy. Read from `KIRI_*` settings by [`VoiceOpsConfig::from_lookup`],
//! so the composition root decides where they come from (environment, a
//! settings file) and tests pass a map.

use std::time::Duration;

use kai_domain::voiceops::{Operation, PhoneNumber, Severity};

#[derive(Clone, Debug, PartialEq)]
pub struct VoiceOpsConfig {
    /// How Kiri addresses the owner ("Vinay"). Never a phone number.
    pub owner_name: String,
    pub owner_phone: Option<PhoneNumber>,
    /// Outbound calls on/off (also switchable at runtime from the desktop).
    pub calls_enabled: bool,
    /// Only incidents at least this severe trigger a call.
    pub call_min_severity: Severity,
    /// Deaths of one container within `restart_window` that make a restart loop.
    pub restart_threshold: u32,
    pub restart_window: Duration,
    /// After a call for a container, no new call for it until this passes.
    pub call_cooldown: Duration,
    pub max_call_attempts: u32,
    pub call_retry_delay: Duration,
    pub ring_timeout_secs: u32,
    pub max_call_secs: u32,
    /// A pending approval expires after this.
    pub approval_ttl: Duration,
    /// How long verification waits for a container to be running and healthy.
    pub verify_timeout: Duration,
    /// How long it must then stay up (not restart again) to count as recovered.
    pub verify_stable: Duration,
    /// Operations VoiceOps may perform at all.
    pub allowed_operations: Vec<Operation>,
    /// Never modified by VoiceOps, whoever asks (names or name parts).
    pub protected_containers: Vec<String>,
    /// Unhealthy alone is CRITICAL for these (otherwise WARNING).
    pub critical_containers: Vec<String>,
    /// Watch only these (empty: all containers).
    pub monitored_containers: Vec<String>,
    /// After an incident closes, the same container opens no new one for this long.
    pub incident_cooldown: Duration,
    /// Transcription language hints.
    pub language_codes: Vec<String>,
    pub voice_name: Option<String>,
}

impl Default for VoiceOpsConfig {
    fn default() -> Self {
        Self {
            owner_name: "there".into(),
            owner_phone: None,
            calls_enabled: false,
            call_min_severity: Severity::Critical,
            restart_threshold: 5,
            restart_window: Duration::from_secs(300),
            call_cooldown: Duration::from_secs(300),
            max_call_attempts: 2,
            call_retry_delay: Duration::from_secs(60),
            ring_timeout_secs: 30,
            max_call_secs: 900,
            approval_ttl: Duration::from_secs(120),
            verify_timeout: Duration::from_secs(60),
            verify_stable: Duration::from_secs(8),
            allowed_operations: Operation::ALL.to_vec(),
            protected_containers: Vec::new(),
            critical_containers: Vec::new(),
            monitored_containers: Vec::new(),
            incident_cooldown: Duration::from_secs(120),
            language_codes: vec!["kn-IN".into(), "en-IN".into()],
            voice_name: None,
        }
    }
}

fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

impl VoiceOpsConfig {
    /// Builds the configuration from `KIRI_*` keys. Invalid values keep the
    /// default and produce a warning (never echoing secrets).
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> (Self, Vec<String>) {
        let mut c = Self::default();
        let mut warnings = Vec::new();
        let get = |k: &str| {
            get(k)
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        macro_rules! number {
            ($key:literal, $apply:expr) => {
                if let Some(v) = get($key) {
                    match v.parse::<u64>() {
                        Ok(n) => $apply(n),
                        Err(_) => {
                            warnings.push(format!("{} is not a number; using the default", $key))
                        }
                    }
                }
            };
        }
        if let Some(v) = get("KIRI_OWNER_NAME") {
            c.owner_name = v.chars().take(40).collect();
        }
        if let Some(v) = get("KIRI_OWNER_PHONE_NUMBER") {
            match PhoneNumber::parse(&v) {
                Ok(n) => c.owner_phone = Some(n),
                Err(e) => warnings.push(format!("KIRI_OWNER_PHONE_NUMBER: {e}")),
            }
        }
        if let Some(v) = get("KIRI_CALL_ENABLED") {
            c.calls_enabled =
                matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on");
        }
        if let Some(v) = get("KIRI_CALL_MIN_SEVERITY") {
            match Severity::parse(&v) {
                Some(s) => c.call_min_severity = s,
                None => {
                    warnings.push("KIRI_CALL_MIN_SEVERITY must be INFO, WARNING or CRITICAL".into())
                }
            }
        }
        number!("KIRI_CRITICAL_RESTART_THRESHOLD", |n: u64| c
            .restart_threshold =
            (n as u32).max(1));
        number!("KIRI_RESTART_WINDOW_SECONDS", |n: u64| c.restart_window =
            Duration::from_secs(n));
        number!("KIRI_CALL_COOLDOWN_SECONDS", |n: u64| c.call_cooldown =
            Duration::from_secs(n));
        number!("KIRI_MAX_CALL_ATTEMPTS", |n: u64| c.max_call_attempts =
            (n as u32).clamp(1, 5));
        number!("KIRI_CALL_RETRY_SECONDS", |n: u64| c.call_retry_delay =
            Duration::from_secs(n.max(10)));
        number!("KIRI_CALL_RING_TIMEOUT_SECONDS", |n: u64| c
            .ring_timeout_secs =
            (n as u32).clamp(10, 60));
        number!("KIRI_CALL_MAX_SECONDS", |n: u64| c.max_call_secs =
            (n as u32).clamp(60, 3600));
        number!("KIRI_APPROVAL_TTL_SECONDS", |n: u64| c.approval_ttl =
            Duration::from_secs(n.clamp(15, 900)));
        number!("KIRI_VERIFY_TIMEOUT_SECONDS", |n: u64| c.verify_timeout =
            Duration::from_secs(n.clamp(5, 600)));
        number!("KIRI_INCIDENT_COOLDOWN_SECONDS", |n: u64| c
            .incident_cooldown =
            Duration::from_secs(n));
        if let Some(v) = get("KIRI_ALLOWED_OPERATIONS") {
            let ops: Vec<Operation> = list(&v)
                .iter()
                .filter_map(|w| Operation::parse(w))
                .collect();
            if ops.len() != list(&v).len() {
                warnings.push("KIRI_ALLOWED_OPERATIONS may list only restart, start, stop".into());
            }
            c.allowed_operations = ops;
        }
        if let Some(v) = get("KIRI_PROTECTED_CONTAINERS") {
            c.protected_containers = list(&v);
        }
        if let Some(v) = get("KIRI_CRITICAL_CONTAINERS") {
            c.critical_containers = list(&v);
        }
        if let Some(v) = get("KIRI_MONITORED_CONTAINERS") {
            c.monitored_containers = list(&v);
        }
        if let Some(v) = get("KIRI_LANGUAGE_CODES") {
            c.language_codes = list(&v);
        }
        c.voice_name = get("KIRI_VOICE_NAME");
        if c.calls_enabled && c.owner_phone.is_none() {
            warnings.push("KIRI_CALL_ENABLED is on but KIRI_OWNER_PHONE_NUMBER is not set".into());
        }
        (c, warnings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn from(pairs: &[(&str, &str)]) -> (VoiceOpsConfig, Vec<String>) {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        VoiceOpsConfig::from_lookup(|k| map.get(k).cloned())
    }

    #[test]
    fn settings_are_read_and_bad_values_warn_without_echoing() {
        let (c, warnings) = from(&[
            ("KIRI_OWNER_PHONE_NUMBER", "+91 98765 43210"),
            ("KIRI_CALL_ENABLED", "true"),
            ("KIRI_CRITICAL_RESTART_THRESHOLD", "3"),
            ("KIRI_CALL_COOLDOWN_SECONDS", "soon"),
            ("KIRI_PROTECTED_CONTAINERS", "postgres, redis"),
            ("KIRI_ALLOWED_OPERATIONS", "restart,start"),
        ]);
        assert!(c.calls_enabled);
        assert_eq!(c.restart_threshold, 3);
        assert_eq!(c.call_cooldown, Duration::from_secs(300));
        assert_eq!(c.protected_containers, ["postgres", "redis"]);
        assert_eq!(c.allowed_operations, [Operation::Restart, Operation::Start]);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("KIRI_CALL_COOLDOWN_SECONDS"));
    }

    #[test]
    fn calls_without_a_number_warn() {
        let (c, warnings) = from(&[
            ("KIRI_CALL_ENABLED", "1"),
            ("KIRI_OWNER_PHONE_NUMBER", "98765"),
        ]);
        assert!(c.owner_phone.is_none());
        assert_eq!(warnings.len(), 2);
    }
}
