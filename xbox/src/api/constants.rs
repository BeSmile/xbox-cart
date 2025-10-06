use crate::shared::{GLOBAL_AUTHORIZATION, GLOBAL_PRODUCT_NAME, GLOBAL_X_AUTHORIZATION_MUID};

pub const API_PRODUCT: &str = "https://emerald.xboxservices.com/xboxcomfd/productActions";
pub const API_VECTOR: &str = "https://emerald.xboxservices.com/xboxcomfd/cart/vector";
pub const API_CART: &str = "https://cart.production.store-web.dynamics.com/v1.0/cart/loadCart?cartType=consumer&appId=XboxWeb";

pub const CLIENT: &str = "XboxCom";
pub const DEVICE_FAMILY: &str = "web";
pub const CATALOG_CLIENT_TYPE: &str = "storeWeb";
pub const CAMPAIGN_ID: &str = "xboxcomct";

#[derive(PartialEq, Eq, Debug)]
pub enum RequestType {
    VECTOR,
    PRODUCT,
    CART,
    MSVC,
    // APPROVAL,
    // PURCHASE,
    DETAIL,
    // STORE_CART,
}

pub enum HttpMethod {
    GET,
    POST(Option<String>),
    PUT(Option<String>),
}

pub fn get_global_product_name() -> String{
    let product_name = GLOBAL_PRODUCT_NAME.lock().unwrap();
    product_name.clone()
}

pub fn get_global_x_authorization_muid() -> String{
    let global_x_authorization_muid = GLOBAL_X_AUTHORIZATION_MUID.lock().unwrap();
    global_x_authorization_muid.clone()
}

pub fn get_global_authorization() -> String{
    let global_authorization = GLOBAL_AUTHORIZATION.lock().unwrap();
    global_authorization.clone()
}