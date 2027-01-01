use std::collections::{HashMap, HashSet};

/// The version of the JSON [`WfcRules::parse`] reads.
pub const WFC_SCHEMA_VERSION: u32 = 2;

/// Why a set of rules cannot be used.
#[derive(Clone, Debug, PartialEq)]
pub enum WfcError {
    /// The JSON itself could not be read.
    Json(String),
    /// The declared schema is not the one this engine understands.
    UnsupportedSchema {
        /// What the file declared.
        found: u32,
        /// What this engine accepts.
        expected: u32,
    },
    /// The weight of nothing was not a positive, finite number.
    InvalidEmptyWeight {
        /// What the file declared.
        found: f64,
    },
    /// A weight was not a finite number of zero or more (zero keeps a blueprint out of the solve).
    InvalidWeight {
        /// The blueprint the weight was declared for.
        blueprint: String,
    },
    /// A weight is declared for a blueprint the game does not have.
    UnknownBlueprint {
        /// The missing blueprint.
        blueprint: String,
    },
    /// A blueprint that needs a weight has none, so it would silently never grow.
    MissingBlueprint {
        /// The missing blueprint.
        blueprint: String,
    },
    /// A `maxPerChunk` entry names neither a blueprint nor a family.
    UnknownCapKey {
        /// The key as written.
        key: String,
    },
    /// A `maxPerChunk` cap was not a positive, finite number.
    InvalidCap {
        /// The key the cap was declared under.
        key: String,
        /// What the file declared.
        found: f64,
    },
    /// An empty family can never produce an entity, so its cap could never fire.
    EmptyFamily {
        /// The family as written.
        family: String,
    },
    /// A blueprint joins two families, making its count ambiguous.
    BlueprintInTwoFamilies {
        /// The blueprint in both families.
        blueprint: String,
        /// The first family named in file order.
        first: String,
        /// The second family named in file order.
        second: String,
    },
    /// A family id that is also a blueprint id, making `maxPerChunk` lookups ambiguous.
    FamilyCollidesWithBlueprint {
        /// The offending id.
        family: String,
    },
    /// A `clusters` rule lists a member the game does not have.
    UnknownClusterMember {
        /// The cluster the member was listed in.
        key: String,
        /// The missing blueprint.
        blueprint: String,
    },
    /// A `clusters` rule has no members, a scale or multiplier that is not positive and finite.
    InvalidCluster {
        /// The key the rule was declared under.
        key: String,
    },
}

impl std::fmt::Display for WfcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WfcError::Json(reason) => write!(f, "wfc JSON could not be parsed: {reason}"),
            WfcError::UnsupportedSchema { found, expected } => write!(
                f,
                "unsupported wfc schema version {found}, expected {expected}"
            ),
            WfcError::InvalidEmptyWeight { found } => {
                write!(
                    f,
                    "emptyWeight must be a positive, finite number, got {found}"
                )
            }
            WfcError::InvalidWeight { blueprint } => write!(
                f,
                "blueprint {blueprint} has an invalid weight: expected a finite number of zero or more"
            ),
            WfcError::UnknownBlueprint { blueprint } => {
                write!(
                    f,
                    "wfc references blueprint {blueprint}, which the game does not have"
                )
            }
            WfcError::MissingBlueprint { blueprint } => write!(
                f,
                "blueprint {blueprint} has no wfc weight: it would never grow"
            ),
            WfcError::UnknownCapKey { key } => {
                write!(
                    f,
                    "maxPerChunk references {key}, which is neither a family nor a blueprint"
                )
            }
            WfcError::InvalidCap { key, found } => {
                write!(
                    f,
                    "maxPerChunk cap for {key} must be a positive, finite number, got {found}"
                )
            }
            WfcError::UnknownClusterMember { key, blueprint } => write!(
                f,
                "cluster {key} lists {blueprint}, which the game does not have"
            ),
            WfcError::InvalidCluster { key } => write!(
                f,
                "cluster {key} needs members, a positive scale, inside and outside, and a threshold in [0, 1]"
            ),
            WfcError::EmptyFamily { family } => {
                write!(
                    f,
                    "family {family} has no members and can never produce an entity"
                )
            }
            WfcError::BlueprintInTwoFamilies {
                blueprint,
                first,
                second,
            } => write!(
                f,
                "blueprint {blueprint} belongs to both family {first} and family {second}"
            ),
            WfcError::FamilyCollidesWithBlueprint { family } => {
                write!(f, "family id {family} collides with a blueprint id")
            }
        }
    }
}

impl std::error::Error for WfcError {}

/// Where some blueprints grow in clumps: their weight follows a smooth noise.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct ClusterRule {
    /// The blueprints that grow in the same clumps.
    pub members: Vec<String>,
    /// About the size of a clump, in cells.
    pub scale: f64,
    /// The noise above which a cell is in a clump, in `[0, 1]`.
    pub threshold: f64,
    /// What weights are multiplied by inside a clump.
    pub inside: f64,
    /// What weights are multiplied by between clumps.
    pub outside: f64,
}

impl ClusterRule {
    /// What the weight is multiplied by where the noise is `noise`, blending over `edge`.
    pub(super) fn factor(&self, noise: f64, edge: f64) -> f64 {
        let t = ((noise - self.threshold) / edge * 0.5 + 0.5).clamp(0.0, 1.0);
        self.outside + (self.inside - self.outside) * t * t * (3.0 - 2.0 * t)
    }
}

/// How the solver works, whatever the rules are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WfcConfig {
    /// Cells kept free around a blueprint for others of the same kind.
    pub same_kind_gap: i32,
    /// How wide the blend at the edge of a clump is, in units of noise; more than zero.
    pub cluster_edge: f64,
    /// Cells decided in each step of a solve that is spread over frames.
    pub cells_per_step: usize,
}

impl WfcConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        same_kind_gap: 1,
        cluster_edge: 0.12,
        cells_per_step: 16,
    };
}

impl Default for WfcConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(serde::Deserialize)]
struct RawRules {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    #[serde(rename = "emptyWeight")]
    empty_weight: f64,
    weights: HashMap<String, f64>,
    #[serde(default)]
    families: HashMap<String, Vec<String>>,
    #[serde(default, rename = "maxPerChunk")]
    max_per_chunk: HashMap<String, f64>,
    #[serde(default)]
    clusters: HashMap<String, ClusterRule>,
}

/// What may grow in a chunk, how often, and how often nothing does.
#[derive(Clone, Debug, PartialEq)]
pub struct WfcRules {
    /// How heavy it is that nothing grows on a cell, next to the weights of the blueprints.
    pub empty_weight: f64,
    /// The weight of each blueprint by id.
    pub weights: HashMap<String, f64>,
    /// Named groups of blueprints, which can share a cap.
    pub families: HashMap<String, Vec<String>>,
    /// The most a chunk may grow of a blueprint or of a whole family.
    pub max_per_chunk: HashMap<String, f64>,
    /// The clump rules by name.
    pub clusters: HashMap<String, ClusterRule>,
}

impl WfcRules {
    /// Rules with a weight for each blueprint and for nothing, without caps or clumps.
    pub fn new<'a>(empty_weight: f64, weights: impl IntoIterator<Item = (&'a str, f64)>) -> Self {
        let weights = weights
            .into_iter()
            .map(|(id, weight)| (id.to_owned(), weight))
            .collect();
        Self {
            empty_weight,
            weights,
            families: HashMap::new(),
            max_per_chunk: HashMap::new(),
            clusters: HashMap::new(),
        }
    }

    /// The weight of `blueprint`, or `0` when the rules do not list it, and it never grows.
    pub fn weight_of(&self, blueprint: &str) -> f64 {
        self.weights.get(blueprint).copied().unwrap_or(0.0)
    }

    /// Reads rules from JSON about the blueprints `ids`; each of `required` must have a weight.
    pub fn parse(json: &str, ids: &[&str], required: &[&str]) -> Result<Self, WfcError> {
        let raw: RawRules =
            serde_json::from_str(json).map_err(|err| WfcError::Json(err.to_string()))?;
        if raw.schema_version != WFC_SCHEMA_VERSION {
            return Err(WfcError::UnsupportedSchema {
                found: raw.schema_version,
                expected: WFC_SCHEMA_VERSION,
            });
        }
        if !raw.empty_weight.is_finite() || raw.empty_weight <= 0.0 {
            return Err(WfcError::InvalidEmptyWeight {
                found: raw.empty_weight,
            });
        }
        let blueprint_ids: HashSet<&str> = ids.iter().copied().collect();
        for (blueprint, weight) in &raw.weights {
            if !weight.is_finite() || *weight < 0.0 {
                return Err(WfcError::InvalidWeight {
                    blueprint: blueprint.clone(),
                });
            }
            if !blueprint_ids.contains(blueprint.as_str()) {
                return Err(WfcError::UnknownBlueprint {
                    blueprint: blueprint.clone(),
                });
            }
        }
        for id in required {
            if !raw.weights.contains_key(*id) {
                return Err(WfcError::MissingBlueprint {
                    blueprint: (*id).to_owned(),
                });
            }
        }
        let mut family_of: HashMap<&str, &str> = HashMap::new();
        let mut families: Vec<_> = raw.families.iter().collect();
        families.sort_by_key(|(family, _)| *family);
        for (family, members) in families {
            if family.is_empty() {
                return Err(WfcError::EmptyFamily {
                    family: family.clone(),
                });
            }
            if blueprint_ids.contains(family.as_str()) {
                return Err(WfcError::FamilyCollidesWithBlueprint {
                    family: family.clone(),
                });
            }
            if members.is_empty() {
                return Err(WfcError::EmptyFamily {
                    family: family.clone(),
                });
            }
            for member in members {
                if !blueprint_ids.contains(member.as_str()) {
                    return Err(WfcError::UnknownBlueprint {
                        blueprint: member.clone(),
                    });
                }
                if let Some(first) = family_of.insert(member.as_str(), family.as_str()) {
                    return Err(WfcError::BlueprintInTwoFamilies {
                        blueprint: member.clone(),
                        first: first.to_owned(),
                        second: family.clone(),
                    });
                }
            }
        }
        for (key, cap) in &raw.max_per_chunk {
            if !blueprint_ids.contains(key.as_str()) && !raw.families.contains_key(key) {
                return Err(WfcError::UnknownCapKey { key: key.clone() });
            }
            if !cap.is_finite() || *cap < 1.0 {
                return Err(WfcError::InvalidCap {
                    key: key.clone(),
                    found: *cap,
                });
            }
        }
        for (key, rule) in &raw.clusters {
            if let Some(member) = rule
                .members
                .iter()
                .find(|member| !blueprint_ids.contains(member.as_str()))
            {
                return Err(WfcError::UnknownClusterMember {
                    key: key.clone(),
                    blueprint: member.clone(),
                });
            }
            let positive = |value: f64| value.is_finite() && value > 0.0;
            if rule.members.is_empty()
                || !positive(rule.scale)
                || !positive(rule.inside)
                || !positive(rule.outside)
                || !(0.0..=1.0).contains(&rule.threshold)
            {
                return Err(WfcError::InvalidCluster { key: key.clone() });
            }
        }
        Ok(Self {
            empty_weight: raw.empty_weight,
            weights: raw.weights,
            families: raw.families,
            max_per_chunk: raw.max_per_chunk,
            clusters: raw.clusters,
        })
    }
}

#[cfg(test)]
#[path = "rules.test.rs"]
mod tests;
