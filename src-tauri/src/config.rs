use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub attachments: Attachments,

    /// Keyed by the numeric ID as a string (e.g. "1")
    #[serde(default)]
    pub associations: HashMap<String, Association>,

    /// Keyed by display name (e.g. "ALLIANCE_SELECTION")
    #[serde(default)]
    pub display_associations: HashMap<String, Association>,

    #[serde(default)]
    pub audience_display_options: AudienceDisplayOptions,

    #[serde(default)]
    pub recording_options: RecordingOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachments {
    pub fieldset: u32,
    pub division: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Association {
    pub obs: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AudienceDisplayOptions {
    pub queue_intro: bool,
    pub saved_score: bool,
    pub flash_rankings: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RecordingOptions {
    pub record_individual_matches: bool,
}
