use std::collections::HashMap;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Serialize, Deserialize)]
pub struct EligibilityInfo {
    pub eligibility: String,
    #[serde(rename = "type")]
    pub r#type: String,
}

#[derive(Serialize, Deserialize)]
struct Price {
    pub msrp: f64,
    #[serde(rename = "listPrice")]
    pub list_price: f64,
    // #[serde(rename = "recurrencePrice")]
    // pub recurrence_price: Option<_>,
    #[serde(rename = "eligibilityInfo")]
    pub eligibility_info: EligibilityInfo,
    pub currency: String,
    // #[serde(rename = "xPriceOfferInfo")]
    // pub x_price_offer_info: Option<_>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PurchaseAble {
    #[serde(rename = "skuId")]
    pub sku_id: String,
    #[serde(rename = "availabilityId")]
    pub availability_id: String,
    #[serde(rename = "listPrice")]
    pub list_price: f32,
    #[serde(rename = "msrp")]
    pub msrp: f32,
    #[serde(rename = "currency")]
    pub currency_code: String,
    #[serde(rename = "discountPercentage")]
    pub discount_percentage: f32,
    // #[serde(rename = "recurrencePrice")]
    // pub recurrence_price: Option<_>,
    #[serde(rename = "hasXPriceOffer")]
    pub has_x_price_offer: Option<bool>,
    #[serde(rename = "endDateUtc")]
    pub end_date: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SpecificPrices {
    #[serde(rename =  "purchaseable")]
    pub purchase_able: Vec<PurchaseAble>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LanguagesSupported {
    #[serde(rename = "areSubtitlesSupported")]
    pub are_subtitles_supported: bool,
    #[serde(rename = "isAudioSupported")]
    pub is_audio_supported: bool,
    #[serde(rename = "isInterfaceSupported")]
    pub is_interface_supported: bool,
    #[serde(rename = "languageDisplayName")]
    pub language_display_name: String,
}


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImageInfo {
    pub url: String,
    pub width: i64,
    pub height: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Images {
    #[serde(rename = "boxArt")]
    pub box_art: Option<ImageInfo>,
    pub poster: Option<ImageInfo>,
    #[serde(rename = "superHeroArt")]
    pub super_hero_art: Option<ImageInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ContentRating {
    #[serde(rename = "boardName")]
    pub board_name: Option<String>,
    pub description: Option<String>,
    pub descriptors: Option<Vec<String>>,
    #[serde(rename = "imageUri")]
    pub image_uri: Option<String>,
    #[serde(rename = "imageLinkUri")]
    pub image_link_uri: Option<String>,
    #[serde(rename = "interactiveDescriptions")]
    pub interactive_descriptions: Option<Vec<String>>,
    pub rating: Option<String>,
    #[serde(rename = "ratingAge")]
    pub rating_age: Option<i64>,
    #[serde(rename = "ratingDescription")]
    pub rating_description: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Capabilities {
    #[serde(rename = "XblOnlineMultiPlayer")]
    pub xbl_online_multi_player: Option<String>,
    #[serde(rename = "Capability4k")]
    pub capability4k: Option<String>,
    #[serde(rename = "CapabilityHDR")]
    pub capability_hdr: Option<String>,
    #[serde(rename = "60fps")]
    pub _60fps: Option<String>,
    #[serde(rename = "ConsoleGen9Optimized")]
    pub console_gen9optimized: Option<String>,
    #[serde(rename = "ConsoleCrossGen")]
    pub console_cross_gen: Option<String>,
    #[serde(rename = "XblAchievements")]
    pub xbl_achievements: Option<String>,
    #[serde(rename = "XblPresence")]
    pub xbl_presence: Option<String>,
    #[serde(rename = "XblClubs")]
    pub xbl_clubs: Option<String>,
    #[serde(rename = "XblCloudSaves")]
    pub xbl_cloud_saves: Option<String>,
    #[serde(rename = "XboxLive")]
    pub xbox_live: Option<String>,
    #[serde(rename = "XPA")]
    pub xpa: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProductSummary {
    #[serde(rename = "availableOn")]
    pub available_on: Option<Vec<String>>,
    #[serde(rename = "averageRating")]
    pub average_rating: f64,
    pub capabilities: Option<Capabilities>,
    pub categories: Option<Vec<String>>,
    #[serde(rename = "contentRating")]
    pub content_rating: Option<ContentRating>,
    pub description: Option<String>,
    #[serde(rename = "developerName")]
    pub developer_name: Option<String>,
    pub editions: Option<Vec<String>>,
    #[serde(rename = "franchiseId")]
    pub franchise_id: Option<String>,
    #[serde(rename = "franchiseName")]
    pub franchise_name: Option<String>,
    pub images: Images,
    #[serde(rename = "languagesSupported")]
    pub languages_supported: Option<HashMap<String, LanguagesSupported>>,
    #[serde(rename = "maxInstallSize")]
    pub max_install_size: Option<i64>,
    #[serde(rename = "optimalSkuId")]
    pub optimal_sku_id: Option<String>,
    #[serde(rename = "preferredSkuId")]
    pub preferred_sku_id: Option<String>,
    #[serde(rename = "productFamily")]
    pub product_family: Option<String>,
    #[serde(rename = "productId")]
    pub product_id: String,
    #[serde(rename = "productKind")]
    pub product_kind: String,
    #[serde(rename = "publisherName")]
    pub publisher_name: Option<String>,
    #[serde(rename = "ratingCount")]
    pub rating_count: i32,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<String>,
    #[serde(rename = "shortDescription")]
    pub short_description: Option<String>,
    #[serde(rename = "showSupportedLanguageDisclaimer")]
    pub show_supported_language_disclaimer: bool,
    #[serde(rename = "specificPrices")]
    pub specific_prices: SpecificPrices,
    pub title: String,
}

fn deserialize_first_n<'de, D>(deserializer: D) -> Result<Vec<ProductSummary>, D::Error>
where
    D: Deserializer<'de>,
{
    let vec: Vec<ProductSummary> = Deserialize::deserialize(deserializer)?;
    Ok(vec.into_iter().take(1).collect()) // 只取前3个
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProductFullDetail {
    #[serde(rename = "productSummaries", deserialize_with = "deserialize_first_n")]
    pub product_summaries: Vec<ProductSummary>,
}