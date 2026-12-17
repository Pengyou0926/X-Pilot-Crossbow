//! Concord MITM & Modules persistence and YAML rendering.
//!
//! Only applied when the active engine is `Engine::Concord`. Modules may be
//! Surge `.sgmodule`, Loon plugins, Quantumult X snippets, or Stash `.stoverride`
//! files; Concord parses all four natively from `mitm.modules[].text`.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_yaml::{Mapping, Value};

fn default_true() -> bool {
    true
}

/// An imported MITM / script / rewrite module for Concord.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MitmModule {
    pub id: String,
    pub name: String,
    /// `"url"` or `"local"`
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Raw module text (Surge `.sgmodule`, Loon plugin, QX snippet, or Stash `.stoverride`).
    pub content: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub arguments: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

/// Top-level Concord MITM & module configuration stored in `StoreSchema`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MitmConfig {
    #[serde(default)]
    pub enable: bool,
    #[serde(default)]
    pub decrypt_tls: bool,
    #[serde(default)]
    pub skip_server_cert_verify: bool,
    #[serde(default)]
    pub h2: bool,
    #[serde(default = "default_true")]
    pub auto_quic_block: bool,
    #[serde(default)]
    pub hostnames: Vec<String>,
    #[serde(default)]
    pub modules: Vec<MitmModule>,
}

impl Default for MitmConfig {
    fn default() -> Self {
        Self {
            enable: false,
            decrypt_tls: false,
            skip_server_cert_verify: false,
            h2: false,
            auto_quic_block: true,
            hostnames: Vec::new(),
            modules: Vec::new(),
        }
    }
}

/// Clean and deduplicate MITM hostnames (supports comma or newline separated input).
pub fn normalize_hostnames(entries: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for raw in entries {
        for piece in raw.split([',', '\n', '\r']) {
            let trimmed = piece.trim();
            if trimmed.is_empty() {
                continue;
            }
            if seen.insert(trimmed.to_ascii_lowercase()) {
                out.push(trimmed.to_string());
            }
        }
    }
    out
}

/// Infer a display name from module headers (`#!name=...` or Stash YAML `name:`).
pub fn infer_module_name(content: &str, fallback: &str) -> String {
    for line in content.lines().take(40) {
        let trimmed = line.trim();
        if let Some(rest) = trimmed
            .strip_prefix("#!name=")
            .or_else(|| trimmed.strip_prefix("#!name ="))
        {
            let name = rest.trim().trim_matches('"').trim_matches('\'');
            if !name.is_empty() {
                return name.to_string();
            }
        }
        if let Some(rest) = trimmed.strip_prefix("name:") {
            let name = rest.trim().trim_matches('"').trim_matches('\'');
            if !name.is_empty() && !trimmed.starts_with('#') {
                return name.to_string();
            }
        }
    }
    let fb = fallback.trim();
    if fb.is_empty() {
        "Untitled Module".to_string()
    } else {
        fb.to_string()
    }
}

/// Inject the `mitm:` section into a Clash YAML document for Concord.
///
/// When `mitm.enable` is false, the YAML document is returned untouched.
pub fn inject_concord_mitm_yaml(
    config_yaml: &str,
    mitm: &MitmConfig,
    lang: &str,
) -> Result<String, String> {
    if !mitm.enable {
        return Ok(config_yaml.to_string());
    }
    let mut doc: Value = serde_yaml::from_str(config_yaml).map_err(|e| e.to_string())?;
    let root = doc
        .as_mapping_mut()
        .ok_or_else(|| "config root must be a YAML mapping".to_string())?;

    let mut section = Mapping::new();
    section.insert(Value::from("enable"), Value::from(true));
    section.insert(Value::from("decrypt-tls"), Value::from(mitm.decrypt_tls));
    section.insert(
        Value::from("skip-server-cert-verify"),
        Value::from(mitm.skip_server_cert_verify),
    );
    section.insert(Value::from("h2"), Value::from(mitm.h2));
    section.insert(
        Value::from("auto-quic-block"),
        Value::from(mitm.auto_quic_block),
    );
    let hostnames = normalize_hostnames(&mitm.hostnames);
    if !hostnames.is_empty() {
        section.insert(
            Value::from("hostname"),
            Value::Sequence(hostnames.into_iter().map(Value::from).collect()),
        );
    }
    let module_lang = if lang.eq_ignore_ascii_case("en") {
        "en"
    } else {
        "zh-Hans"
    };
    section.insert(Value::from("module-language"), Value::from(module_lang));

    let mut seen_names = HashSet::new();
    let mut module_values = Vec::new();
    for module in mitm.modules.iter().filter(|m| m.enabled) {
        let mut unique_name = module.name.trim().to_string();
        if unique_name.is_empty() {
            unique_name = module.id.clone();
        }
        if !seen_names.insert(unique_name.clone()) {
            let mut suffix = 2usize;
            while !seen_names.insert(format!("{unique_name} ({suffix})")) {
                suffix += 1;
            }
            unique_name = format!("{unique_name} ({suffix})");
        }
        let mut entry = Mapping::new();
        entry.insert(Value::from("name"), Value::from(unique_name));
        entry.insert(Value::from("enabled"), Value::from(true));
        entry.insert(Value::from("text"), Value::from(module.content.as_str()));
        if !module.arguments.is_empty() {
            let mut args = Mapping::new();
            for (k, v) in &module.arguments {
                args.insert(Value::from(k.as_str()), Value::from(v.as_str()));
            }
            entry.insert(Value::from("arguments"), Value::Mapping(args));
        }
        module_values.push(Value::Mapping(entry));
    }
    if !module_values.is_empty() {
        section.insert(Value::from("modules"), Value::Sequence(module_values));
    }

    root.insert(Value::from("mitm"), Value::Mapping(section));
    serde_yaml::to_string(&doc).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_module_name_from_surge_and_stash() {
        assert_eq!(
            infer_module_name("#!name=YouTube AdBlock\n#!desc=test\n", "fallback"),
            "YouTube AdBlock"
        );
        assert_eq!(
            infer_module_name("name: \"Stash Rewrite\"\ndesc: demo\n", "fallback"),
            "Stash Rewrite"
        );
        assert_eq!(infer_module_name("[rewrite_local]\n", "qx.conf"), "qx.conf");
    }

    #[test]
    fn normalizes_and_deduplicates_hostnames() {
        let input = vec![
            "example.com, *.api.example.com".into(),
            "EXAMPLE.COM\n-excluded.example.com".into(),
        ];
        assert_eq!(
            normalize_hostnames(&input),
            vec!["example.com", "*.api.example.com", "-excluded.example.com"]
        );
    }

    #[test]
    fn injects_mitm_section_only_when_enabled() {
        let base = "proxies: []\nrules:\n  - MATCH,DIRECT\n";
        let disabled = MitmConfig::default();
        assert_eq!(
            inject_concord_mitm_yaml(base, &disabled, "zh").unwrap(),
            base
        );

        let enabled = MitmConfig {
            enable: true,
            decrypt_tls: true,
            hostnames: vec!["example.com".into()],
            modules: vec![
                MitmModule {
                    id: "m1".into(),
                    name: "Demo".into(),
                    kind: "local".into(),
                    url: None,
                    content: "#!name=Demo\n[MITM]\nhostname = %APPEND% api.example.com\n".into(),
                    enabled: true,
                    arguments: BTreeMap::new(),
                    last_updated: None,
                    last_error: None,
                    warnings: vec![],
                },
                MitmModule {
                    id: "m2".into(),
                    name: "Off".into(),
                    kind: "local".into(),
                    url: None,
                    content: "#!name=Off\n".into(),
                    enabled: false,
                    arguments: BTreeMap::new(),
                    last_updated: None,
                    last_error: None,
                    warnings: vec![],
                },
            ],
            ..Default::default()
        };
        let rendered = inject_concord_mitm_yaml(base, &enabled, "zh").unwrap();
        let parsed: Value = serde_yaml::from_str(&rendered).unwrap();
        assert_eq!(parsed["mitm"]["enable"], Value::Bool(true));
        assert_eq!(parsed["mitm"]["decrypt-tls"], Value::Bool(true));
        assert_eq!(parsed["mitm"]["module-language"], Value::from("zh-Hans"));
        let mods = parsed["mitm"]["modules"].as_sequence().unwrap();
        assert_eq!(mods.len(), 1);
        assert_eq!(mods[0]["name"], Value::from("Demo"));
    }
}
