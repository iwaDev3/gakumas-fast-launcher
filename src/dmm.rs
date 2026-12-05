//! DMM wire contract — edit this file first when Game Player or the launch API changes.

use crate::device::DeviceFingerprint;
use crate::error::Error;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use zeroize::Zeroizing;

pub const PRODUCT_ID: &str = "gakumas";
pub const FALLBACK_EXE: &str = "gakumas.exe";
pub const API_ORIGIN: &str = "https://apidgp-gameplayer.games.dmm.com";
pub const LAUNCH_CL: &str = "https://apidgp-gameplayer.games.dmm.com/v5/r2/launch/cl";
pub const LAUNCH_PKG: &str = "https://apidgp-gameplayer.games.dmm.com/v5/r2/launch/pkg";
pub const CLIENT_APP: &str = "DMMGamePlayer5";
/// DMM GAME PLAYER version this launcher claims to be.
///
/// DMM rejects clients older than the version it requires with result code 912,
/// so this must follow the official release. `tools/dgp_version.py` keeps it current.
pub const CLIENT_VERSION: &str = "5.5.28";
/// Electron version bundled with [`CLIENT_VERSION`], reported in the User-Agent.
pub const ELECTRON_VERSION: &str = "45.3.3";
pub const GAME_OS: &str = "win";
pub const LAUNCH_TYPE: &str = "LIB";
pub const USER_OS: &str = "win";
pub const RESULT_OK: i64 = 100;
pub const RESULT_TOKEN: i64 = 203;
/// The client version reported by the request is older than DMM supports.
pub const RESULT_CLIENT_VERSION: i64 = 912;

pub fn user_agent(client_version: &str) -> String {
    format!("DMMGamePlayer5-Win/{client_version} Electron/{ELECTRON_VERSION}")
}

/// True for the `major.minor.patch` form DMM uses for its client versions.
pub fn is_valid_client_version(value: &str) -> bool {
    let mut parts = 0;
    for part in value.split('.') {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        parts += 1;
    }
    parts >= 2
}

#[derive(Serialize)]
pub struct LaunchRequest<'a> {
    pub product_id: &'a str,
    pub game_type: &'a str,
    pub game_os: &'a str,
    pub launch_type: &'a str,
    pub mac_address: &'a str,
    pub hdd_serial: &'a str,
    pub motherboard: &'a str,
    pub user_os: &'a str,
}

#[derive(Deserialize, Debug)]
pub struct DmmEnvelope<T> {
    pub result_code: i64,
    pub data: Option<T>,
    pub error: Option<String>,
    /// Message DMM sends when it requires a newer DMM GAME PLAYER (result code 912).
    #[serde(default)]
    pub force_update_msg: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct LaunchData {
    pub exec_file_name: String,
    pub latest_version: String,
    pub execute_args: String,
    pub is_administrator: bool,
    #[serde(default)]
    pub drm_auth_token: Option<String>,
}

#[derive(Debug)]
pub struct LaunchOk {
    pub exec_file_name: String,
    pub latest_version: String,
    pub execute_args: Zeroizing<String>,
    pub is_administrator: bool,
}

fn launch_url(game_type: &str) -> Result<&'static str, Error> {
    match game_type {
        "GCL" | "ACL" => Ok(LAUNCH_CL),
        "AMAIN" | "GMAIN" => Ok(LAUNCH_PKG),
        other => Err(Error::GameTypeUnsupported(other.to_string())),
    }
}

pub fn map_launch_envelope(env: DmmEnvelope<LaunchData>) -> Result<LaunchOk, Error> {
    let err = env.error.as_deref().unwrap_or("");
    if env.result_code == RESULT_TOKEN || err.contains("E210012") {
        return Err(Error::TokenExpired);
    }
    if err.to_ascii_lowercase().contains("authenticate device") {
        return Err(Error::DeviceAuthRequired);
    }
    if env.result_code == RESULT_CLIENT_VERSION {
        let mut detail = String::new();
        for part in [env.error.as_deref(), env.force_update_msg.as_deref()] {
            if let Some(part) = part.map(str::trim).filter(|p| !p.is_empty()) {
                if !detail.is_empty() {
                    detail.push('\n');
                }
                detail.push_str(part);
            }
        }
        return Err(Error::ClientVersionRejected {
            result_code: env.result_code,
            detail,
        });
    }
    if (801..=803).contains(&env.result_code) {
        return Err(Error::AreaBlocked {
            result_code: env.result_code,
        });
    }
    if env.result_code != RESULT_OK {
        return Err(Error::Api {
            result_code: env.result_code,
            error: env.error.unwrap_or_default(),
        });
    }
    let mut data = env.data.ok_or(Error::LaunchParse)?;
    if data.exec_file_name.is_empty() {
        data.exec_file_name = FALLBACK_EXE.to_string();
    }
    if data
        .drm_auth_token
        .as_deref()
        .is_some_and(|t| !t.is_empty())
    {
        return Err(Error::DrmUnsupported);
    }
    Ok(LaunchOk {
        exec_file_name: data.exec_file_name,
        latest_version: data.latest_version,
        execute_args: Zeroizing::new(data.execute_args),
        is_administrator: data.is_administrator,
    })
}

pub fn post_launch(
    token: &str,
    game_type: &str,
    device: &DeviceFingerprint,
    dmm_proxy: Option<&str>,
    client_version: &str,
) -> Result<LaunchOk, Error> {
    let url = launch_url(game_type)?;
    crate::diag::info(&format!(
        "dmm POST {url} game_type={game_type} client_version={client_version}"
    ));
    let user_agent = user_agent(client_version);
    crate::diag::debug(&format!(
        "dmm headers UA actauth(len={}) Cookie=age_check_done=0",
        token.len()
    ));
    let proxy = match dmm_proxy {
        Some(spec) => Some(ureq::Proxy::new(spec).map_err(|_| Error::ProxyInvalid)?),
        None => None,
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .proxy(proxy)
        .build()
        .into();
    let request = LaunchRequest {
        product_id: PRODUCT_ID,
        game_type,
        game_os: GAME_OS,
        launch_type: LAUNCH_TYPE,
        mac_address: &device.mac_address,
        hdd_serial: &device.hdd_serial,
        motherboard: &device.motherboard,
        user_os: USER_OS,
    };
    let mut response = agent
        .post(url)
        .header("User-Agent", user_agent.as_str())
        .header("Client-App", CLIENT_APP)
        .header("Client-Version", client_version)
        .header("Connection", "keep-alive")
        .header("Sec-Fetch-Site", "none")
        .header("Sec-Fetch-Mode", "no-cors")
        .header("Sec-Fetch-Dest", "empty")
        .header("Accept-Language", "ja")
        .header("Priority", "u=1, i")
        .header("actauth", token)
        .header("Cookie", "age_check_done=0")
        .send_json(&request)
        .map_err(|e| {
            crate::diag::error(&format!("dmm http {}", e));
            Error::Http(e.to_string())
        })?;
    crate::diag::debug(&format!("dmm http_status={}", response.status()));
    let envelope: DmmEnvelope<LaunchData> = response.body_mut().read_json().map_err(|e| {
        crate::diag::error(&format!("dmm json {e}"));
        Error::LaunchParse
    })?;
    crate::diag::info(&format!(
        "dmm result_code={} error={:?} force_update_msg={:?} has_data={}",
        envelope.result_code,
        envelope.error.as_deref().unwrap_or(""),
        envelope.force_update_msg.as_deref().unwrap_or(""),
        envelope.data.is_some()
    ));
    if let Some(data) = envelope.data.as_ref() {
        crate::diag::info(&format!(
            "dmm exec={} latest={} admin={} drm={}",
            data.exec_file_name,
            data.latest_version,
            data.is_administrator,
            data.drm_auth_token
                .as_deref()
                .map(|s| !s.is_empty())
                .unwrap_or(false)
        ));
        crate::diag::debug(&format!("dmm execute_args_len={}", data.execute_args.len()));
    }
    map_launch_envelope(envelope)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_url_dispatch() {
        assert_eq!(launch_url("GCL").unwrap(), LAUNCH_CL);
        assert_eq!(launch_url("ACL").unwrap(), LAUNCH_CL);
        assert_eq!(launch_url("AMAIN").unwrap(), LAUNCH_PKG);
        assert_eq!(launch_url("GMAIN").unwrap(), LAUNCH_PKG);
        match launch_url("XXX") {
            Err(Error::GameTypeUnsupported(ty)) => assert_eq!(ty, "XXX"),
            other => panic!("expected GameTypeUnsupported, got {other:?}"),
        }
    }

    fn data() -> LaunchData {
        LaunchData {
            exec_file_name: "gakumas.exe".into(),
            latest_version: "1.10.1".into(),
            execute_args: "/viewer_id=a".into(),
            is_administrator: false,
            drm_auth_token: None,
        }
    }

    fn envelope(
        result_code: i64,
        data: Option<LaunchData>,
        error: Option<&str>,
    ) -> DmmEnvelope<LaunchData> {
        DmmEnvelope {
            result_code,
            data,
            error: error.map(str::to_string),
            force_update_msg: None,
        }
    }

    #[test]
    fn envelope_ok() {
        let ok = map_launch_envelope(envelope(100, Some(data()), None)).unwrap();
        assert_eq!(ok.exec_file_name, "gakumas.exe");
        assert_eq!(&*ok.execute_args, "/viewer_id=a");
    }

    #[test]
    fn envelope_203_token_expired() {
        assert!(matches!(
            map_launch_envelope(envelope(203, None, None)),
            Err(Error::TokenExpired)
        ));
    }

    #[test]
    fn envelope_e210012_token_expired() {
        assert!(matches!(
            map_launch_envelope(envelope(101, None, Some("E210012 token gone"))),
            Err(Error::TokenExpired)
        ));
    }

    #[test]
    fn envelope_device_auth() {
        assert!(matches!(
            map_launch_envelope(envelope(
                100,
                Some(data()),
                Some("failed to authenticate device")
            )),
            Err(Error::DeviceAuthRequired)
        ));
    }

    #[test]
    fn envelope_912_client_version() {
        let message = "ご利用のDMM GAMES PLAYERは、バージョンが古くなっています。";
        match map_launch_envelope(envelope(912, None, Some(message))) {
            Err(Error::ClientVersionRejected {
                result_code,
                detail,
            }) => {
                assert_eq!(result_code, 912);
                assert_eq!(detail, message);
            }
            other => panic!("expected ClientVersionRejected, got {other:?}"),
        }
    }

    #[test]
    fn envelope_912_force_update_msg() {
        let mut env = envelope(912, None, None);
        env.force_update_msg = Some("update required".into());
        match map_launch_envelope(env) {
            Err(Error::ClientVersionRejected { detail, .. }) => {
                assert_eq!(detail, "update required");
            }
            other => panic!("expected ClientVersionRejected, got {other:?}"),
        }
    }

    #[test]
    fn envelope_912_without_message() {
        match map_launch_envelope(envelope(912, None, None)) {
            Err(Error::ClientVersionRejected { detail, .. }) => assert!(detail.is_empty()),
            other => panic!("expected ClientVersionRejected, got {other:?}"),
        }
    }

    #[test]
    fn envelope_without_force_update_msg_parses() {
        let env: DmmEnvelope<LaunchData> = serde_json::from_str(
            r#"{"result_code":100,"data":{"exec_file_name":"gakumas.exe","latest_version":"1.10.1","execute_args":"","is_administrator":false},"error":null}"#,
        )
        .expect("parse");
        assert!(env.force_update_msg.is_none());
    }

    #[test]
    fn envelope_drm() {
        let mut d = data();
        d.drm_auth_token = Some("x".into());
        assert!(matches!(
            map_launch_envelope(envelope(100, Some(d), None)),
            Err(Error::DrmUnsupported)
        ));
    }

    #[test]
    fn envelope_empty_exe_fallback() {
        let mut d = data();
        d.exec_file_name.clear();
        let ok = map_launch_envelope(envelope(100, Some(d), None)).unwrap();
        assert_eq!(ok.exec_file_name, FALLBACK_EXE);
    }

    #[test]
    fn envelope_missing_data() {
        assert!(matches!(
            map_launch_envelope(envelope(100, None, None)),
            Err(Error::LaunchParse)
        ));
    }

    #[test]
    fn envelope_other_api() {
        match map_launch_envelope(envelope(500, None, Some("boom"))) {
            Err(Error::Api { result_code, error }) => {
                assert_eq!(result_code, 500);
                assert_eq!(error, "boom");
            }
            _ => panic!("expected Api"),
        }
    }

    #[test]
    fn envelope_area_blocked() {
        for code in [801_i64, 802, 803] {
            match map_launch_envelope(envelope(code, None, None)) {
                Err(Error::AreaBlocked { result_code }) => assert_eq!(result_code, code),
                _ => panic!("expected AreaBlocked({code})"),
            }
        }
    }

    #[test]
    fn user_agent_reports_client_and_electron_versions() {
        assert_eq!(
            user_agent(CLIENT_VERSION),
            format!("DMMGamePlayer5-Win/{CLIENT_VERSION} Electron/{ELECTRON_VERSION}")
        );
        assert_eq!(
            user_agent("5.6.0"),
            "DMMGamePlayer5-Win/5.6.0 Electron/45.3.3"
        );
    }

    #[test]
    fn client_version_shape() {
        for valid in ["5.5.28", "5.5", "10.0.0"] {
            assert!(is_valid_client_version(valid), "{valid}");
        }
        for invalid in ["", "5", ".5.5", "5..5", "5.5.28 ", "5.5.28-beta", "v5.5.28"] {
            assert!(!is_valid_client_version(invalid), "{invalid}");
        }
        assert!(is_valid_client_version(CLIENT_VERSION));
        assert!(is_valid_client_version(ELECTRON_VERSION));
    }
}
