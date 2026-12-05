use serde::{Deserialize, Serialize};

pub const VEX_TM_CLIENT_ID: &str = env!("TM_SWITCHER_VEX_TM_CLIENT_ID");
pub const VEX_TM_CLIENT_SECRET: &str = env!("TM_SWITCHER_VEX_TM_CLIENT_SECRET");
pub const VEX_TM_EXPIRATION_DATE: &str = env!("TM_SWITCHER_VEX_TM_EXPIRATION_DATE");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TmAuthOptions {
    pub client_id: &'static str,
    pub client_secret: &'static str,
    pub expiration_date: &'static str,
}
