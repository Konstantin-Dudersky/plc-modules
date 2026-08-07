use reqwest::{blocking::Client, header};
use serde::Deserialize;
use tracing::{debug, warn};

use crate::error::Error;

pub fn req_part(
    client: &Client,
    part_ipn: &str,
    inventree_token: &str,
    inventree_url: &str,
) -> Result<Option<ResponsePart>, Error> {
    let url = format!("{inventree_url}/part/");

    let response = client
        .get(url)
        .header(header::AUTHORIZATION, inventree_token)
        .query(&[("IPN", &part_ipn)])
        .send()
        .map_err(|e| Error::Request {
            source: e,
            part_ipn: part_ipn.to_string(),
        })?;

    if response.status() != reqwest::StatusCode::OK {
        warn!("Response status: {}", response.status());
        warn!("Response status: {:?}", response.text());
        return Ok(None);
    }

    debug!("Response: {:?}", response);

    let r = response
        .json::<Vec<ResponsePart>>()
        .map_err(|e| Error::PartPkDeser {
            source: e,
            part_ipn: part_ipn.to_string(),
        })?;

    let response_part = match r.first() {
        Some(v) => v,
        None => {
            warn!("В базе Inventree не найдена деталь с IPN {}", part_ipn);
            return Ok(None);
        }
    };

    Ok(Some(response_part.clone()))
}

#[derive(Clone, Deserialize)]
pub struct ResponsePart {
    pub pk: u32,
    pub pricing_min: Option<f32>,
    pub pricing_max: Option<f32>,
    pub minimum_stock: f32,
    pub in_stock: f32,
    pub ordering: f32,
}
