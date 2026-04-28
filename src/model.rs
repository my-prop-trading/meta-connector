use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::api_hash;

#[derive(Debug, Serialize, Deserialize)]
pub struct SendEventsRequest {
    pub data: Vec<EventModel>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EventModel {
    pub event_name: EventName,
    pub event_id: String,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub event_time: DateTime<Utc>,
    pub user_data: UserDataModel,
    pub custom_data: CustomDataModel,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserDataModel {
    /// Email, hashing required
    #[serde(rename = "em")]
    pub email: String,
    /// First name, hashing required
    #[serde(rename = "fn")]
    pub first_name: String,
    /// Last name, hashing required
    #[serde(rename = "ln")]
    pub last_name: String,
    pub fbc: String,
    pub fbp: String,
    pub client_ip_address: Option<String>,
    pub client_user_agent: Option<String>,
    pub external_id: Option<String>,
}

impl UserDataModel {
    pub fn hash(&mut self) {
        self.email = api_hash(&self.email);
        self.first_name = api_hash(&self.first_name);
        self.last_name = api_hash(&self.last_name);
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomDataModel {
    pub currency: String,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventName {
    #[serde(rename = "Lead")]
    Lead,
    #[serde(rename = "InitiateCheckout")]
    InitiateCheckout,
    #[serde(rename = "Purchase")]
    Purchase,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SendEventsResponse {
    pub events_received: u32,
    pub messages: Vec<String>,
    pub fbtrace_id: String,
}
