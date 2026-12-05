use serde::{Deserialize, Serialize};

pub const MATCH_TIMES_HEADER: &str =
    "Timestamp,Recording Time,Stream Time,Scheduled Time,Match,Team 1,Team 2,Team 3,Team 4";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchTimeRecord {
    #[serde(rename(serialize = "Timestamp", deserialize = "timestamp"))]
    pub timestamp: String,

    #[serde(rename(serialize = "Recording Time", deserialize = "recordingTime"))]
    pub recording_time: String,

    #[serde(rename(serialize = "Stream Time", deserialize = "streamTime"))]
    pub stream_time: String,

    #[serde(rename(serialize = "Scheduled Time", deserialize = "scheduledTime"))]
    pub scheduled_time: String,

    #[serde(rename(serialize = "Match", deserialize = "match"))]
    pub match_name: String,

    #[serde(rename(serialize = "Team 1", deserialize = "team1"), default)]
    pub team_1: Option<String>,

    #[serde(rename(serialize = "Team 2", deserialize = "team2"), default)]
    pub team_2: Option<String>,

    #[serde(rename(serialize = "Team 3", deserialize = "team3"), default)]
    pub team_3: Option<String>,

    #[serde(rename(serialize = "Team 4", deserialize = "team4"), default)]
    pub team_4: Option<String>,
}
