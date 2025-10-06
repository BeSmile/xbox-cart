extern crate chrono;
use chrono::{DateTime, Utc, FixedOffset};

// 函数：将 UTC 时间字符串转换为北京时间
pub fn convert_utc_to_beijing(utc_datetime: &str) -> DateTime<FixedOffset> {
    // 从 UTC 时间字符串解析时间
    let utc_time: DateTime<Utc> = utc_datetime.parse().expect("Invalid UTC datetime format");

    // 设置东八区的时间偏移量
    let east_eight_offset = FixedOffset::east(8 * 3600); // 8小时*3600秒

    // 转换为东八区时间
    let beijing_time = utc_time.with_timezone(&east_eight_offset);

    beijing_time
}