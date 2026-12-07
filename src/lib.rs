#[cfg(not(windows))]
compile_error!("gkms_fl only supports Windows");

pub mod config;
pub mod crypto;
pub mod device;
pub mod dgp;
pub mod diag;
pub mod dmm;
pub mod dmm_version;
pub mod error;
pub mod launch;
pub mod notice;
pub mod spawn;
pub mod ui;
