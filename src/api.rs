use flurl::body::FlUrlBody;
use flurl::{hyper::Method, FlUrl};
use serde::{de::DeserializeOwned, Serialize};
use std::fmt::Debug;
use std::time::Duration;

use crate::model::{SendEventsRequest, SendEventsResponse};

pub struct MetaConversionApi {
    access_token: String,
    base_url: String,
    pixel_id: String,
    timeout: Duration,
}

impl MetaConversionApi {
    pub fn new(
        access_token: impl Into<String>,
        pixel_id: impl Into<String>,
        timeout: Duration,
    ) -> Self {
        Self {
            access_token: access_token.into(),
            pixel_id: pixel_id.into(),
            base_url: "https://graph.facebook.com".to_string(),
            timeout,
        }
    }

    pub async fn send_events(&self, mut req: SendEventsRequest) -> Result<SendEventsResponse, String> {
        let endpoint = format!(
            "v25.0/{}/events?access_token={}",
            self.pixel_id, self.access_token
        );

        for evt in req.data.iter_mut() {
            evt.user_data.hash();
        }

        let method = Method::POST;
        self.send_flurl_deserialized(&endpoint, &method, &req).await
    }

    async fn send_flurl_deserialized<R: Serialize + Debug, T: DeserializeOwned + Debug>(
        &self,
        endpoint: &str,
        method: &Method,
        request: &R,
    ) -> Result<T, String> {
        let response = self.send_flurl(endpoint, method, request).await?;
        let result: Result<T, _> = serde_json::from_str(&response);

        let Ok(body) = result else {
            let msg = format!(
                "Failed to deserialize: {:?}. Url: {:?} {:?}. Request: {:?}. Body: {}",
                result, method, endpoint, request, response
            );
            return Err(msg);
        };

        Ok(body)
    }

    async fn send_flurl<R: Serialize + Debug>(
        &self,
        endpoint: &str,
        method: &Method,
        request: &R,
    ) -> Result<String, String> {
        let request_json = serde_json::to_string(&request).map_err(|e| format!("{:?}", e))?;
        // flurl 0.6.1 takes `impl Into<FlUrlBody>` instead of `Option<Vec<u8>>`.
        let body = FlUrlBody::from_raw_data(request_json.clone().into_bytes(), None);
        let flurl = self.build_flurl(endpoint);

        let result = if method == Method::GET {
            flurl.get().await
        } else if method == Method::POST {
            flurl.post(body).await
        } else if method == Method::PUT {
            flurl.put(body).await
        } else if method == Method::PATCH {
            flurl.patch(body).await
        } else if method == Method::DELETE {
            flurl.delete().await
        } else {
            panic!("not implemented");
        };

        let Ok(resp) = result else {
            return Err(format!(
                "FlUrl failed to receive_body: Url: {}. Request: {:?}. {:?}",
                endpoint,
                request_json,
                result.unwrap_err()
            ));
        };

        handle_flurl_resp(resp, Some(&request_json), endpoint, method).await
    }

    fn build_flurl(&self, endpoint: &str) -> FlUrl {
        let url = format!("{}/{}", self.base_url, endpoint);
        let flurl = FlUrl::new(&url).set_timeout(self.timeout);
        let flurl = self.add_headers(flurl);

        flurl
    }

    fn add_headers(&self, flurl: FlUrl) -> FlUrl {
        let content_str = "application/json";

        flurl
            .with_header("Content-Type", content_str)
            .with_header("Accept", content_str)
            .with_header("api_key", &self.access_token)
    }
}

async fn handle_flurl_resp(
    response: flurl::FlUrlResponse,
    request_json: Option<&str>,
    request_url: &str,
    request_method: &Method,
) -> Result<String, String> {
    let status_code = response.get_status_code();
    let result = response.receive_body().await;

    let Ok(body_bytes) = result else {
        return Err(format!("FlUrl failed to receive_body: {:?}", result.unwrap_err()).into());
    };

    let body_str = String::from_utf8(body_bytes).unwrap();

    if status_code > 299 {
        return Err(format!("Response code: {status_code:?}. Url: {request_method:?} {request_url}. Request: {request_json:?} Response: {body_str}"));
    }

    Ok(body_str)
}
