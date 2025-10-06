use crate::http::response::{Response, StatusCode};
use crate::{InitialForm};
use serde_json::{json, Value};
use std::collections::HashMap;
use tools::error::{DynResult, DynXboxError};
use tracing::debug;
use xbox::api::cart::{
    execute_cart,
};
use xbox::shared::{
    init_ms_cv, GLOBAL_AUTHORIZATION, GLOBAL_PRODUCT_NAME, GLOBAL_STORE_AREA,
    GLOBAL_X_AUTHORIZATION_MUID,
};

#[tauri::command]
pub async fn get_add_good_cart(
    params: InitialForm,
) -> DynResult<Response> {
    debug!("params: {:?}", params);

    if let Some(product_name) = params.product_name.clone() {
        {
            let mut global_authorization = GLOBAL_AUTHORIZATION.lock().unwrap();
            *global_authorization = params.x_token;
        }

        {
            let mut global_x_authorization_muid = GLOBAL_X_AUTHORIZATION_MUID.lock().unwrap();
            if *global_x_authorization_muid != params.m_uid {
                init_ms_cv()
            }
            *global_x_authorization_muid = params.m_uid;
        }
        {
            let mut global_product_name = GLOBAL_PRODUCT_NAME.lock().unwrap();
            *global_product_name = product_name.clone();
        }
        {
            let mut global_store_area = GLOBAL_STORE_AREA.lock().unwrap();
            *global_store_area = params.store.clone();
        }

        let _ = execute_cart(&product_name, &params.store.as_str())
            .await
            .map_err(|err| {
                err
            })?;
        Ok(Response {
            code: StatusCode::OK,
            data: Value::Null,
            message: String::new(),
        })
    } else {
        Err(DynXboxError::BadRequest("商品参数错误".to_string()))
    }
}

fn bool_to_i8(value: bool) -> i32 {
    value.then(|| 1).unwrap_or(0)
}
