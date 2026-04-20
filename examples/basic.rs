use std::time::Duration;

use chrono::Utc;
use meta_connector::{
    api::MetaConversionApi,
    api_hash,
    model::{CustomDataModel, EventModel, SendEventsRequest, UserDataModel},
};

#[tokio::main]
async fn main() {
    let access_token = std::env::var("ACCESS_TOKEN").unwrap();
    let pixel_id = std::env::var("PIXEL_ID").unwrap();
    let api = MetaConversionApi::new(access_token, pixel_id, Duration::from_secs(15));
    let now = Utc::now();

    let result = api
        .send_events(&SendEventsRequest {
            data: vec![EventModel {
                event_name: "".to_string(),
                event_id: "test-1".to_string(),
                event_time: now.timestamp_millis() as u64,
                user_data: UserDataModel {
                    em: vec![api_hash("test@mailinator.com")],
                    first_name: "test".to_string(),
                    ln: "test".to_string(),
                    fbc: "".to_string(),
                    fbp: "".to_string(),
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
