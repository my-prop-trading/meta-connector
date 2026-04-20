use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SendEventsRequest {
    pub data: Vec<EventModel>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EventModel {
    pub event_name: EventName,
    pub event_id: String,
    pub event_time: u64,
    pub user_data: UserDataModel,
    pub custom_data: CustomDataModel,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserDataModel {
    /// Email, hashing required
    pub em: Vec<String>,
    /// First name, hashing required
    #[serde(rename = "fn")]
    pub first_name: String,
    /// Last name, hashing required
    pub ln: String,
    pub fbc: String,
    pub fbp: String,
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
