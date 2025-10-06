use crate::api::constants::{CAMPAIGN_ID, CATALOG_CLIENT_TYPE, CLIENT, DEVICE_FAMILY};
use crate::api::http::{SkuActionArguments};
use serde_derive::{Deserialize, Serialize};
use std::str::FromStr;
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct Good {
    #[serde(rename = "productId")]
    pub product_id: String,
    #[serde(rename = "skuId")]
    pub sku_id: String,
    #[serde(rename = "availabilityId")]
    pub availability_id: String,
    pub quantity: i64,
    #[serde(rename = "campaignId")]
    pub campaign_id: Option<String>,
    #[serde(rename = "optionalCampaignId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional_campaign_id: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ItemsToAdd {
    pub items: Vec<Good>,
}

#[derive(Serialize, Deserialize)]
pub struct ClientContext {
    pub client: String,
    #[serde(rename = "deviceFamily")]
    pub device_family: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deviceType: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Cart {
    pub market: String,
    pub locale: String,
    #[serde(rename = "riskSessionId")]
    pub risk_session_id: String,
    #[serde(rename = "catalogClientType")]
    pub catalog_client_type: String,
    #[serde(rename = "clientContext")]
    pub client_context: ClientContext,
    #[serde(rename = "friendlyName")]
    pub friendly_name: String,
    #[serde(rename = "itemsToAdd")]
    pub items_to_add: ItemsToAdd,
    #[serde(rename = "testScenarios")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_scenarios: Option<String>,
}

impl Cart {
    // 生成购物车
    pub fn generate(store_area: String, store_locale: String, sku: SkuActionArguments) -> Cart {
        let store_cart = Cart::generate_cart_store(&store_area.as_str());
        let product_id = sku.product_id;
        let sku_id = sku.sku_id;
        let availability_id = sku.availability_id.unwrap_or_else(|| "".to_string());
        let uuid = Uuid::new_v4(); // 生成一个随机的 UUID

        Cart {
            market: store_area,
            locale: store_locale,
            risk_session_id: uuid.to_string(),
            catalog_client_type: CATALOG_CLIENT_TYPE.to_string(),
            client_context: ClientContext {
                client: CLIENT.to_string(),
                device_family: DEVICE_FAMILY.to_string(),
                deviceType: None,
            },
            test_scenarios: None,
            friendly_name: store_cart,
            items_to_add: ItemsToAdd {
                items: vec![Good {
                    product_id,
                    campaign_id: Option::from(CAMPAIGN_ID.to_string()),
                    quantity: 1,
                    availability_id,
                    optional_campaign_id: None,
                    sku_id,
                }],
            },
        }
    }

    pub fn generate_cart_store(store: &str) -> String {
        format!("cart-{}", store)
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct Data {
    pub reason: String,
    #[serde(rename = "isUserError")]
    pub is_user_error: bool,
}

#[derive(Serialize, Deserialize, Debug)]
struct Struct {
    pub data: Data,
    #[serde(rename = "type")]
    pub r#type: String,
    pub code: String,
    pub provider: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Events {
    pub cart: Vec<Struct>,
}

#[derive(Serialize, Deserialize)]
pub struct CartResponse {
    pub events: Option<Events>,
}
