#[warn(unused_attributes)]

use lazy_static::lazy_static;
use std::sync::{Mutex};
use xal::cvlib::CorrelationVector;

lazy_static!{
    pub static ref GLOBAL_X_AUTHORIZATION_MUID: Mutex<String> = Mutex::new(String::from(""));// uid
    pub static ref GLOBAL_MS_CV: Mutex<CorrelationVector> = Mutex::new(CorrelationVector::new());
    pub static ref GLOBAL_CV_SERVERSEED: Mutex<String> = Mutex::new(String::from(""));
    pub static ref GLOBAL_USER_NAME: Mutex<String> = Mutex::new(String::from(""));// id name
    pub static ref GLOBAL_VECTOR: Mutex<String> = Mutex::new(String::from(""));
    pub static ref GLOBAL_TRACKING_ID: Mutex<String> = Mutex::new(String::from(""));
    pub static ref GLOBAL_REFERENCE_ID: Mutex<String> = Mutex::new(String::from(""));
    pub static ref GLOBAL_STORE_AREA: Mutex<String> = Mutex::new(String::from("NG"));
    pub static ref GLOBAL_CORRELATION_ID: Mutex<String> = Mutex::new(String::from(""));
    pub static ref GLOBAL_PRODUCT_NAME: Mutex<String> = Mutex::new(String::from("9N9LJ3N3TRZX"));
    pub static ref GLOBAL_AUTHORIZATION: Mutex<String> = Mutex::new(String::from(""));//
}

pub fn get_global_ms_cv() -> String{
    let mut ms_cv = GLOBAL_MS_CV.lock().unwrap();

    println!("MS-CV: {}", ms_cv);
    ms_cv.increment();

    ms_cv.to_string()
}

pub fn init_ms_cv() {
    let mut ms_cv = GLOBAL_MS_CV.lock().unwrap();
    *ms_cv = CorrelationVector::new()
}