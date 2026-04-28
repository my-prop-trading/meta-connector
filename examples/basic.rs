use std::time::Duration;

use chrono::Utc;
use meta_connector::{
    api::MetaConversionApi,
    model::{CustomDataModel, EventModel, EventName, SendEventsRequest, UserDataModel},
};

#[tokio::main]
async fn main() {
    let access_token = std::env::var("ACCESS_TOKEN").unwrap_or("".to_string());
    let pixel_id = std::env::var("PIXEL_ID").unwrap_or("".to_string());
    let api = MetaConversionApi::new(access_token, pixel_id, Duration::from_secs(15));
    let now = Utc::now();

    let result = api
        .send_events(SendEventsRequest {
            data: vec![EventModel {
                event_name: EventName::Lead,
                event_id: format!("{}", now),
                event_time: now,
                user_data: UserDataModel {
                    email: "test-2@mailinator.com".to_string(),
                    first_name: "test".to_string(),
                    last_name: "test".to_string(),
                    fbc: "".to_string(),
                    fbp: "".to_string(),
                    client_ip_address: None,
                    client_user_agent: None,
                    external_id: None,
                },
                custom_data: CustomDataModel {
                    currency: "USD".to_string(),
                    value: 100.0,
                },
            }],
        })
        .await;
    println!("{result:?}");

    println!("RUN basic example: OK");
}
