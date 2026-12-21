use serde::{Deserialize, Serialize};

/// GPU micro-architecture. Serialized form is stable (`ada`, `blackwell`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GpuArchitecture {
    Blackwell,
    Ada,
    Hopper,
    Ampere,
    Turing,
    Volta,
    Pascal,
    Maxwell,
    Kepler,
    Unknown,
}

impl GpuArchitecture {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Blackwell => "blackwell",
            Self::Ada => "ada",
            Self::Hopper => "hopper",
            Self::Ampere => "ampere",
            Self::Turing => "turing",
            Self::Volta => "volta",
            Self::Pascal => "pascal",
            Self::Maxwell => "maxwell",
            Self::Kepler => "kepler",
            Self::Unknown => "unknown",
        }
    }

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Blackwell => "arch.blackwell",
            Self::Ada => "arch.ada",
            Self::Ampere => "arch.ampere",
            Self::Turing => "arch.turing",
            Self::Pascal => "arch.pascal",
            Self::Maxwell => "arch.maxwell",
            _ => "arch.unknown",
        }
    }

    pub fn from_vendor_string(value: &str) -> Option<Self> {
        let lower = value.to_ascii_lowercase();
        if lower.contains("blackwell") {
            Some(Self::Blackwell)
        } else if lower.contains("ada") {
            Some(Self::Ada)
        } else if lower.contains("hopper") {
            Some(Self::Hopper)
        } else if lower.contains("ampere") {
            Some(Self::Ampere)
        } else if lower.contains("turing") {
            Some(Self::Turing)
        } else if lower.contains("volta") {
            Some(Self::Volta)
        } else if lower.contains("pascal") {
            Some(Self::Pascal)
        } else if lower.contains("maxwell") {
            Some(Self::Maxwell)
        } else if lower.contains("kepler") {
            Some(Self::Kepler)
        } else {
            None
        }
    }

    /// Conservative fallback based on publicly documented product families.
    /// Unknown names stay `Unknown`; the compatibility engine then reports
    /// insufficient evidence rather than guessing.
    pub fn infer_from_name(name: &str) -> Self {
        let upper = name.to_ascii_uppercase();
        if upper.contains("RTX 50") || upper.contains("GB20") || upper.contains("B200") {
            Self::Blackwell
        } else if upper.contains("RTX 40") || upper.contains("AD10") || upper.contains("L40") {
            Self::Ada
        } else if upper.contains("H100") || upper.contains("H200") || upper.contains("GH200") {
            Self::Hopper
        } else if upper.contains("RTX 30")
            || upper.contains("A100")
            || upper.contains("A30")
            || upper.contains("GA10")
        {
            Self::Ampere
        } else if upper.contains("RTX 20") || upper.contains("GTX 16") || upper.contains("TU1") {
            Self::Turing
        } else if upper.contains("V100") {
            Self::Volta
        } else if upper.contains("GTX 10") || upper.contains("P100") || upper.contains("P40") {
            Self::Pascal
        } else if upper.contains("GTX 9") || upper.contains("M40") {
            Self::Maxwell
        } else if upper.contains("GTX 7") || upper.contains("K80") {
            Self::Kepler
        } else {
            Self::Unknown
        }
    }

    /// Documented compute capabilities for the consumer/workstation variants
    /// NeuralBridge targets. Returns `(capability, sm)`.
    pub fn compute_capability(self, name: &str) -> (Option<String>, Option<String>) {
        let upper = name.to_ascii_uppercase();
        let value = match self {
            Self::Blackwell => {
                if upper.contains("B200") || upper.contains("GB200") {
                    "10.0"
                } else {
                    "12.0"
                }
            }
            Self::Ada => "8.9",
            Self::Hopper => "9.0",
            Self::Ampere => {
                if upper.contains("A100") || upper.contains("A30") {
                    "8.0"
                } else {
                    "8.6"
                }
            }
            Self::Turing => "7.5",
            Self::Volta => "7.0",
            Self::Pascal => "6.1",
            Self::Maxwell => "5.2",
            Self::Kepler => "3.5",
            Self::Unknown => return (None, None),
        };
        let sm = format!("sm_{}", value.replace('.', ""));
        (Some(value.to_string()), Some(sm))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_families_from_names() {
        assert_eq!(
            GpuArchitecture::infer_from_name("NVIDIA GeForce RTX 4090 D"),
            GpuArchitecture::Ada
        );
        assert_eq!(
            GpuArchitecture::infer_from_name("NVIDIA GeForce RTX 5090"),
            GpuArchitecture::Blackwell
        );
        assert_eq!(
            GpuArchitecture::infer_from_name("Some Future GPU"),
            GpuArchitecture::Unknown
        );
    }

    #[test]
    fn parses_vendor_architecture_strings() {
        assert_eq!(
            GpuArchitecture::from_vendor_string("Ada Lovelace"),
            Some(GpuArchitecture::Ada)
        );
        assert_eq!(
            GpuArchitecture::from_vendor_string("Blackwell"),
            Some(GpuArchitecture::Blackwell)
        );
    }
}
