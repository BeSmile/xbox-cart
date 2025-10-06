use std::collections::HashMap;
use std::fmt;
use std::fmt::{Formatter};
use serde_derive::{Deserialize, Serialize};
use reqwest::{Client, RequestBuilder, Error, Response};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, ACCEPT_ENCODING, ACCEPT_LANGUAGE, CONTENT_TYPE, DNT, ORIGIN, REFERER, USER_AGENT};
use crate::api::constants::{HttpMethod, RequestType};
use crate::shared::{get_global_ms_cv, GLOBAL_AUTHORIZATION, GLOBAL_PRODUCT_NAME, GLOBAL_VECTOR, GLOBAL_X_AUTHORIZATION_MUID};
use rand::Rng;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SkuActionArguments {
    #[serde(rename = "ProductId")]
    pub product_id: String,
    #[serde(rename = "SkuId")]
    pub sku_id: String,
    #[serde(rename = "AvailabilityId")]
    pub availability_id: Option<String>,
    #[serde(rename = "AvailabilityIdDiscount")]
    pub availability_id_up_sell: Option<String>,
}

impl Default for SkuActionArguments {
    fn default() -> Self {
        SkuActionArguments{
            product_id: String::new(),
            sku_id: String::new(),
            availability_id: None,
            availability_id_up_sell: None,
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SkuActionsStruct {
    #[serde(rename = "actionType")]
    pub action_type: String,
    #[serde(rename = "actionArguments")]
    pub action_arguments: SkuActionArguments,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ActionArguments {
    #[serde(rename = "ProductId")]
    pub product_id: Option<String>,
    #[serde(rename = "EditionIdsList")]
    pub edition_ids_list: Option<String>,
    #[serde(rename = "SkuId")]
    pub sku_id: Option<String>,
    #[serde(rename = "AvailabilityId")]
    pub availability_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ProductActionsStruct {
    #[serde(rename = "actionType")]
    pub action_type: String,
    #[serde(rename = "actionArguments")]
    pub action_arguments: ActionArguments,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ProductStruct {
    #[serde(rename = "productId")]
    pub product_id: String,
    #[serde(rename = "productActions")]
    pub product_actions: Vec<ProductActionsStruct>,
    #[serde(rename = "skuActionsBySkuId")]
    pub sku_actions_by_sku_id: HashMap<String, Vec<SkuActionsStruct>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ProductResponse {
    #[serde(rename = "productActions")]
    pub product_actions: Vec<ProductStruct>,
}

#[derive(Serialize, Deserialize)]
pub struct VectorResponse {
    #[serde(rename = "vectorId")]
    pub vector_id: String
}

#[derive(Debug)]
pub enum XboxError {
    Network(reqwest::Error),
    Parse(serde_json::Error),
    Request(String),
    Parameter(String),
}


impl fmt::Display for XboxError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            XboxError::Network(e) => write!(f, "Network error: {}", e),
            XboxError::Parse(e) => write!(f, "Parse error: {}", e),
            XboxError::Request(e) => write!(f, "Request error: {}", e),
            XboxError::Parameter(e) => write!(f, "Parameter error: {}", e),
        }
    }
}

pub fn construct_headers(request_type: RequestType) -> HeaderMap {
    let mut headers = HeaderMap::new();

    let authorization = GLOBAL_AUTHORIZATION.lock().unwrap();

    let ms_cv = get_global_ms_cv();
    headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
    headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en,zh-CN;q=0.9,zh;q=0.8,ko;q=0.7,zh-TW;q=0.6"));
    headers.insert(DNT, HeaderValue::from_static("1"));
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(ORIGIN, HeaderValue::from_static("https://www.xbox.com"));
    headers.insert("priority", HeaderValue::from_static("u=1, i"));
    headers.insert("ms-cv", HeaderValue::from_str(ms_cv.as_str()).unwrap());
    headers.insert("authorization", HeaderValue::from_str(&authorization).unwrap());
    headers.insert(REFERER, HeaderValue::from_static("https://www.xbox.com/"));
    headers.insert("sec-ch-ua-mobile", HeaderValue::from_static("?0"));
    #[cfg(target_os = "windows")] {
        headers.insert("sec-ch-ua-platform", HeaderValue::from_static(r#""Windows""#));
    }
    #[cfg(target_os = "macos")] {
        headers.insert("sec-ch-ua-platform", HeaderValue::from_static(r#""macOs""#));
    }
    headers.insert("sec-fetch-dest", HeaderValue::from_static("empty"));
    headers.insert("sec-fetch-mode", HeaderValue::from_static("cors"));
    #[cfg(target_os = "windows")] {
        headers.insert(USER_AGENT, HeaderValue::from_static("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/135.0.0.0 Safari/537.36 Edg/135.0.0.0"));
    }
    #[cfg(target_os = "macos")] {
        headers.insert(USER_AGENT, HeaderValue::from_static("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/137.0.0.0 Safari/537.36"));
    }
    headers.insert("sec-fetch-site", HeaderValue::from_static("cross-site"));
    // headers.insert("x-ms-api-version", HeaderValue::from_static("1.0"));

    #[cfg(target_os = "windows")] {
        headers.insert("sec-ch-ua", HeaderValue::from_static(r#""Chromium";v="134", "Not:A-Brand";v="24", "Google Chrome";v="134""#));
    }

    #[cfg(target_os = "macos")] {
        headers.insert("sec-ch-ua", HeaderValue::from_static(r#""Google Chrome";v="137", "Chromium";v="137", "Not/A)Brand";v="24"#));
    }

    headers.insert("accept-language", HeaderValue::from_static("en"));

    match request_type {
        RequestType::PRODUCT => {
            headers.insert("xbl-experiments", HeaderValue::from_static("enableuhfcache,forcerefreshexp,forceservernav,enableaamscript,enableserversideuserfeatureassignments,enableserverauthv3,72c8i906,autofullscreenpersist,disablemuidsync,disablexgp,enableaapaddfriendstream,enableaapmultiplayertitle,enableaapscreentimestream,enableabsolutemouse,enableaccountlinking,enableachievements,enableaskaparentaddfriend,enableaskaparentcontent,enableaskaparentscreentime,enableauthv2ew,enableauthv2ewtizen,enablebrowsepage,enablebundlebuilderadobelaunch,enablebuynowxboxuiexp,enablechatimageupload,enableclientauthv3,enableclientguide,enableclientguideinstream,enablecontextualstorebrowse,enablecontrollerstatusv2,enabledisconnectwarning,enableeditionupgradeoffer,enableenhancedreportaproduct,enableenhancedreportareview,enablefriendlinksharing,enablegameinvites,enablegtaplus,enableguidechattab,enableguidehometab,enableguidenotifications,enableguideprofiletab,enableiapbrowseexperience,enablelaunchpad,enablemecontrolgamerscore,enablemecontrolpresence,enablemediaplayonweb,enablemiconmacsafari,enableminipdprefreshexp,enableminipdpsubsrefreshexp,enablemouseandkeyboard,enablemultiupsellbutton,enablenewsearchexperience,enablenewsearchgeneraltab,enableparties,enablepdpgallery,enableplaywithfriendsrow,enablepresenceheartbeat,enableprivacycontrols,enablereactcheckout,enablereactgiftflow,enablereactredeem,enableredeemcodemodal,enablesearchpagev2,enablesenerchia,enablesisuucssupport,enabletakhighcontrastmode,enabletvlayerhint,enabletvonboardingpromo,enableubisoftplusdata,enableusbguidance,enableuseretryafterheader,enableuserprofilepage,enableuserstoragemenu,enablewishlistgifting,enablexboxcomnewui,enablexboxonerfaccountsettings,enablexboxonerfsetupredirectpage,purchasesdkcartcheckout,showmousekeyboardsetting,skipredirectcounter,usepostmessagehelper,usetizenh264mainsdphack,usev2msaxblauth,xboxwebusertestaa"));
        }
        RequestType::DETAIL => {
            // headers.insert("ms-cv", HeaderValue::from_static("kQrRPuVLlA8SMTrRH4ELOW.10"));
            headers.insert("x-ms-api-version", HeaderValue::from_static("2.0"));
        }
        RequestType::VECTOR => {
            let muid = GLOBAL_X_AUTHORIZATION_MUID.lock().unwrap();
            headers.insert("x-authorization-muid", HeaderValue::from_str(&muid).unwrap());
        }
        RequestType::CART => {
            let muid = GLOBAL_X_AUTHORIZATION_MUID.lock().unwrap();
            let product_name = GLOBAL_PRODUCT_NAME.lock().unwrap();
            let vector = GLOBAL_VECTOR.lock().unwrap();

            headers.insert(ACCEPT_ENCODING, HeaderValue::from_static("gzip, deflate, br, zstd"));
            headers.insert("x-authorization-muid", HeaderValue::from_str(&muid).unwrap());
            headers.insert("x-validation-field-1", HeaderValue::from_str(&product_name.to_lowercase()).unwrap());
            headers.insert("x-ms-vector-id", HeaderValue::from_str(&vector).unwrap());
        }
        RequestType::MSVC => {
            headers.insert("x-xbl-contract-version", HeaderValue::from_static("3"));
        }
    }

    headers
}

fn generate_random_in_range(min: i32, max: i32) -> i32 {
    let mut rng = rand::thread_rng();
    rng.gen_range(min..=max)
}

// 辅助函数，统一处理可选的请求体
fn apply_body(builder: RequestBuilder, body: Option<String>) -> RequestBuilder {
    match body {
        Some(content) => builder.body(content),
        None => builder,
    }
}

pub fn get_client () -> reqwest::Result<Client> {
    Client::builder().default_headers(construct_headers(RequestType::DETAIL))
        // .http2_prior_knowledge() // 强制使用 HTTP/2
        .build()
}

pub async fn request(url: &str, http_method: HttpMethod, request_type: RequestType) -> Result<Response, Error> {
    let client = Client::builder().default_headers(construct_headers(request_type)).http2_adaptive_window(true).build()?;

    let builder = match http_method {
        HttpMethod::GET => {
            client.get(url)
        }
        HttpMethod::POST(body) => apply_body(client.post(url), body),
        HttpMethod::PUT(body) => apply_body(client.put(url), body),
    };

    builder.send().await
}