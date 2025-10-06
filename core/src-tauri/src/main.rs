#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod commands;
mod http;

use std::env;
extern crate xbox;
use tauri::{generate_context};
use serde::{Deserialize, Serialize};
use tracing::{Level};

use crate::commands::xbox::{
    get_add_good_cart
};

#[derive(Deserialize, Debug)]
struct InitialForm {
    #[serde(rename = "xToken")]
    x_token: String,
    #[serde(rename = "store")]
    store: String,
    #[serde(rename = "muid")]
    m_uid: String,
    #[serde(rename = "productName")]
    product_name: Option<String>,
}

fn setup_tracing() {
    let collector = tracing_subscriber::fmt()
        .with_max_level(Level::TRACE) // 设置日志级别
        .finish();

    // 安装全局默认的 subscriber
    tracing::subscriber::set_global_default(collector).expect("Setting default subscriber failed");
}

fn main() -> Result<(), ()> {
    setup_tracing();

    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        // .setup(|app| {
        //     Ok(())
        // })
        .invoke_handler(tauri::generate_handler![
            get_add_good_cart,
        ])
        .run(generate_context!())
        .expect("error while running tauri application");

    Ok(())
}
