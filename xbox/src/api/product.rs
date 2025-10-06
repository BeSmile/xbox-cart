use std::fmt::format;
use futures_util::TryFutureExt;
use tracing::debug;
use tools::error::{DynResult, DynXboxError};
use crate::api::cart::{get_locale};
use crate::api::constants::{HttpMethod, RequestType};
use crate::api::http::{request, ProductResponse, SkuActionArguments};
use crate::models::product::{ProductFullDetail, ProductSummary};
use crate::shared::GLOBAL_STORE_AREA;

// 查看商品详情需要用到
pub  async fn fake_product_detail(product_name: String, store: String) -> DynResult<ProductFullDetail> {
    let locale = get_locale(store);
    let product_url = format!("https://emerald.xboxservices.com/xboxcomfd/productDetails/{}?locale={}&enableFullDetail=true", &product_name, locale);
    debug!("{}", product_url);

    let response = request(&product_url, HttpMethod::GET, RequestType::DETAIL).await?;
    let product_info = response.text().map_err(|err| {
        debug!("获取失败: {}", err);
        DynXboxError::RequestError(err)
    }).await?;

    let product_info = serde_json::from_str::<ProductFullDetail>(&product_info).map_err(|err| {
        DynXboxError::ParseError(err)
    })?;

    Ok(product_info)
}