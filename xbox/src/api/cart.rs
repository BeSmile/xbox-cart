use crate::api::constants::{
    HttpMethod, RequestType, API_CART, API_PRODUCT, API_VECTOR,
};
use crate::api::http::{
    construct_headers, request, ProductResponse, SkuActionArguments,
    VectorResponse, XboxError,
};
use crate::models::cart::{Cart, CartResponse, ClientContext, Good, ItemsToAdd};
use crate::models::product::ProductFullDetail;
use crate::shared::{
    get_global_ms_cv, GLOBAL_AUTHORIZATION, GLOBAL_CORRELATION_ID, GLOBAL_CV_SERVERSEED,
    GLOBAL_PRODUCT_NAME, GLOBAL_REFERENCE_ID, GLOBAL_STORE_AREA, GLOBAL_TRACKING_ID,
    GLOBAL_VECTOR, GLOBAL_X_AUTHORIZATION_MUID,
};
use futures_util::TryFutureExt;
use regex::Regex;
use reqwest::header::{HeaderMap, HeaderValue};
use std::fmt::format;
use tracing::debug;

use tools::error::{DynResult, DynXboxError};

// 购物车函数
pub async fn execute_cart(product_name: &str, store: &str) -> DynResult<()> {
    let vector_id = get_vector().await?;

    {
        // 保存当前的vector
        let mut vector = GLOBAL_VECTOR.lock().unwrap();
        *vector = vector_id.to_string();
    }

    let sku_action = find_product(&product_name, "Cart".to_string()).await?;

    let store_area = GLOBAL_STORE_AREA.lock().unwrap().clone();
    let store_locale = get_locale(store_area.clone()).clone();

    let Some(sku) = sku_action else {
        return Err(DynXboxError::BadRequest(
            "invoke::execute_cart 商品未找到".to_string(),
        ));
    };

    let cart = Cart::generate(store_area, store_locale, sku.clone());
    load_cart(cart).await
}

async fn load_cart(cart: Cart) -> DynResult<()> {
    let cart_url = format!("{}", API_CART);
    let data_raw = serde_json::to_string(&cart).map_err(|err| {
        err
    })?;

    debug!("data-raw 购物车信息: {}", data_raw);
    debug!("cart_url: {}", cart_url);

    let response = request(
        &cart_url,
        HttpMethod::PUT(Option::from(data_raw)),
        RequestType::CART,
    )
    .await
    .map_err(|err| {
        debug!("调用购物车失败 {}", err);
        err
    })?;

    let cart_info = response.text().await.map_err(|err| {
        debug!("获取失败: {}", err);
        err
    })?;

    debug!("加入购物车返回参数 : {}", &cart_info);
    let res = serde_json::from_str::<CartResponse>(&cart_info).map_err(|err| {
        err
    })?;

    debug!("购物车信息: {}", cart_info.as_str());

    if let Some(events) = res.events {
        let error_msg = format!("json: {:?}", events);
        return Err(DynXboxError::BadRequest(error_msg));
    }
    Ok(())
}

pub async fn find_product(
    product_name: &str,
    condition_type: String,
) -> DynResult<Option<SkuActionArguments>> {
    let store_locale = get_locale(GLOBAL_STORE_AREA.lock().unwrap().clone());
    let product_url = format!("{}/{}?locale={}", API_PRODUCT, product_name, store_locale);
    debug!("find_product: {}", product_url);
    let response = request(&product_url, HttpMethod::GET, RequestType::PRODUCT).await?;

    let product_body = response.text().await?;
    debug!("product_body: {}", &product_body);
    let product = serde_json::from_str::<ProductResponse>(&product_body).map_err(|err| {
        err
    })?;

    let mut sku_action: Option<SkuActionArguments> = None;

    for product_action in product.product_actions {
        for (_, sku_actions) in product_action.sku_actions_by_sku_id.iter() {
            for sku in sku_actions {
                // let mut condition_type = "Cart".to_string();
                debug!("类型 : {}", condition_type.clone());
                if sku.action_type == condition_type {
                    debug!("find : {} {:?}", condition_type.clone(), sku);
                    sku_action = Some(sku.action_arguments.clone());
                    break;
                }
            }
        }
    }
    Ok(sku_action)
}

async fn get_vector() -> DynResult<String> {
    let vector_url = format!("{}", API_VECTOR);
    let response = request(&vector_url, HttpMethod::GET, RequestType::VECTOR)
        .map_err(|err| {
            err
        })
        .await?;
    let vector = response.text().await?;
    let code = serde_json::from_str::<VectorResponse>(&vector).map_err(|err| {
        err
    })?;
    // println!("返回vector_id: {}", code.vector_id);
    Ok(code.vector_id)
}

pub fn get_locale(store_area: String) -> String {
    match store_area.as_str() {
        "AR" => "es-AR".to_string(),
        "NG" => "en-NG".to_string(),
        "EG" => "en-EG".to_string(),
        "HK" => "zh-HK".to_string(),
        "JP" => "ja-JP".to_string(),
        "KR" => "ko-KR".to_string(),
        "US" => "en-US".to_string(),
        "BR" => "pt-BR".to_string(),
        "GB" => "en-GB".to_string(),
        "ZA" => "en-ZA".to_string(),
        "SG" => "en-SG".to_string(),
        "FR" => "fr-FR".to_string(),
        "CL" => "es-CL".to_string(),
        "PH" => "en-PH".to_string(),
        _ => String::new(),
    }
}