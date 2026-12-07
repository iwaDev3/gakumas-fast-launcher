use crate::notice::{Details, Label, Lang, Notice};
use std::io;
use std::path::PathBuf;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("DGP directory missing")]
    DgpDirMissing,
    #[error("DGP directory unavailable at {}: {source}", path.display())]
    DgpDirUnavailable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("DMMGamePlayer.exe missing")]
    DgpExeMissing,
    #[error("Local State missing")]
    LocalStateMissing,
    #[error("Local State unreadable at {}: {source}", path.display())]
    LocalStateUnreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("encrypted_key invalid")]
    EncryptedKeyInvalid,
    #[error("DPAPI decrypt failed: {detail}")]
    DpapiFailed { detail: String },
    #[error("auth store missing")]
    AuthStoreMissing,
    #[error("auth store unreadable at {}: {source}", path.display())]
    AuthStoreUnreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("unsupported auth prefix: {prefix}")]
    AuthPrefixUnsupported { prefix: String },
    #[error("auth decrypt failed")]
    AuthDecryptFailed,
    #[error("accessToken missing")]
    AccessTokenMissing,
    #[error("dmmgame.cnf missing")]
    ConfigMissing,
    #[error("dmmgame.cnf invalid: {source}")]
    ConfigInvalid {
        #[source]
        source: serde_json::Error,
    },
    #[error("dmmgame.cnf unreadable at {}: {source}", path.display())]
    ConfigUnreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("gakumas not installed")]
    GakumasNotInstalled,
    #[error("unsupported gameType: {0}")]
    GameTypeUnsupported(String),
    #[error("DMM token expired")]
    TokenExpired,
    #[error("DMM device auth required")]
    DeviceAuthRequired,
    #[error("DMM area blocked result_code={result_code}")]
    AreaBlocked { result_code: i64 },
    #[error("version mismatch local={local} latest={latest}")]
    VersionMismatch { local: String, latest: String },
    #[error("DMM requires a newer DMM GAME PLAYER result_code={result_code}")]
    ClientVersionRejected {
        result_code: i64,
        detail: String,
        /// Client version sent to DMM. Filled in by the caller of the launch API.
        reported_version: String,
        /// Whether the version was read from the installed DMMGamePlayer.exe
        /// rather than taken from the built-in fallback.
        version_from_client: bool,
    },
    #[error("DRM token unsupported")]
    DrmUnsupported,
    #[error("exe missing: {}", .0.display())]
    ExeMissing(PathBuf),
    #[error("spawn failed: {detail}")]
    SpawnFailed { detail: String },
    #[error("http error: {0}")]
    Http(String),
    #[error("DMM api result_code={result_code}: {error}")]
    Api { result_code: i64, error: String },
    #[error("launch response parse failed")]
    LaunchParse,
    #[error("device RNG failed")]
    DeviceRandomFailed,
    #[error("config.toml invalid: {source}")]
    SettingsInvalid {
        #[source]
        source: toml::de::Error,
    },
    #[error("config.toml unreadable at {}: {source}", path.display())]
    SettingsUnreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("dmm_proxy invalid")]
    ProxyInvalid,
    #[error("log path unavailable")]
    LogPathUnavailable,
    #[error("log write failed at {}: {source}", path.display())]
    LogWriteFailed {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// "Sign in to DMM GAME PLAYER, close it, then run gkms_fl again."
fn sign_in_body(lang: Lang, again: bool) -> &'static str {
    if again {
        lang.pick(
            "Open DMM GAME PLAYER and sign in again. Then close DMM GAME PLAYER and run gkms_fl again.",
            "请打开 DMM GAME PLAYER 重新登录，然后关闭 DMM GAME PLAYER，再重新运行 gkms_fl。",
            "DMM GAME PLAYER を開いてログインし直し、DMM GAME PLAYER を終了してから gkms_fl をもう一度実行してください。",
        )
    } else {
        lang.pick(
            "Open DMM GAME PLAYER and sign in. Then close DMM GAME PLAYER and run gkms_fl again.",
            "请打开 DMM GAME PLAYER 并登录，然后关闭 DMM GAME PLAYER，再重新运行 gkms_fl。",
            "DMM GAME PLAYER を開いてログインし、DMM GAME PLAYER を終了してから gkms_fl をもう一度実行してください。",
        )
    }
}

/// "Make sure this Windows account can read the file/folder."
fn access_body(lang: Lang, folder: bool) -> &'static str {
    if folder {
        lang.pick(
            "Close DMM GAME PLAYER and make sure the current Windows account can read this folder. Then run gkms_fl again.",
            "请关闭 DMM GAME PLAYER，并确认当前 Windows 账户有权读取该文件夹，然后重新运行 gkms_fl。",
            "DMM GAME PLAYER を終了し、現在の Windows アカウントでこのフォルダーを読み取れることを確認してから、gkms_fl をもう一度実行してください。",
        )
    } else {
        lang.pick(
            "Close DMM GAME PLAYER and make sure the current Windows account can read this file. Then run gkms_fl again.",
            "请关闭 DMM GAME PLAYER，并确认当前 Windows 账户有权读取该文件，然后重新运行 gkms_fl。",
            "DMM GAME PLAYER を終了し、現在の Windows アカウントでこのファイルを読み取れることを確認してから、gkms_fl をもう一度実行してください。",
        )
    }
}

/// "Update gkms_fl. Until then, start the game from DMM GAME PLAYER."
fn update_launcher_body(lang: Lang) -> &'static str {
    lang.pick(
        "Update gkms_fl to the latest release. Until then, start the game from DMM GAME PLAYER.",
        "请将 gkms_fl 更新到最新版本。在此之前，请通过 DMM GAME PLAYER 启动游戏。",
        "gkms_fl を最新版に更新してください。それまでは DMM GAME PLAYER からゲームを起動してください。",
    )
}

impl Error {
    /// Dialog content for this error in the given language.
    pub fn notice(&self, lang: Lang) -> Notice {
        let log_file = crate::diag::file_name();
        let details = Details::new(lang);
        let notice = match self {
            Error::DgpDirMissing => Notice::error(
                lang,
                lang.pick(
                    "DMM GAME PLAYER data was not found",
                    "找不到 DMM GAME PLAYER 的数据",
                    "DMM GAME PLAYER のデータが見つかりません",
                ),
                lang.pick(
                    "Install DMM GAME PLAYER and sign in to your DMM account. Then run gkms_fl again.",
                    "请安装 DMM GAME PLAYER 并登录 DMM 账号，然后重新运行 gkms_fl。",
                    "DMM GAME PLAYER をインストールして DMM アカウントにログインしてから、gkms_fl をもう一度実行してください。",
                ),
            )
            .with_details(details.item(Label::ExpectedFolder, "%APPDATA%\\dmmgameplayer5")),
            Error::DgpDirUnavailable { path, source } => Notice::error(
                lang,
                lang.pick(
                    "Cannot access the DMM GAME PLAYER data folder",
                    "无法访问 DMM GAME PLAYER 的数据文件夹",
                    "DMM GAME PLAYER のデータフォルダーにアクセスできません",
                ),
                access_body(lang, true),
            )
            .with_details(
                details
                    .item(Label::Folder, path.display())
                    .item(Label::WindowsReported, source),
            ),
            Error::DgpExeMissing => Notice::error(
                lang,
                lang.pick(
                    "DMM GAME PLAYER was not found",
                    "找不到 DMM GAME PLAYER",
                    "DMM GAME PLAYER が見つかりません",
                ),
                lang.pick(
                    "Install DMM GAME PLAYER in its default location. If it is installed elsewhere, set dmm_path in config.toml (next to gkms_fl.exe) to DMMGamePlayer.exe or its folder.",
                    "请将 DMM GAME PLAYER 安装到默认位置。如果安装在其他位置，请在 gkms_fl.exe 同目录的 config.toml 中，将 dmm_path 设为 DMMGamePlayer.exe 或其所在文件夹。",
                    "DMM GAME PLAYER を既定の場所にインストールしてください。別の場所にある場合は、gkms_fl.exe と同じフォルダーの config.toml で dmm_path に DMMGamePlayer.exe またはそのフォルダーを指定してください。",
                ),
            )
            .with_details(details.item(
                Label::DefaultLocation,
                "%PROGRAMFILES%\\DMMGamePlayer\\DMMGamePlayer.exe",
            )),
            Error::LocalStateMissing => Notice::error(
                lang,
                lang.pick(
                    "DMM GAME PLAYER sign-in data is incomplete",
                    "DMM GAME PLAYER 的登录数据不完整",
                    "DMM GAME PLAYER のログインデータが不完全です",
                ),
                sign_in_body(lang, false),
            )
            .with_details(details.item(Label::MissingFile, "Local State")),
            Error::LocalStateUnreadable { path, source } => Notice::error(
                lang,
                lang.pick(
                    "Cannot read the DMM GAME PLAYER sign-in data",
                    "无法读取 DMM GAME PLAYER 的登录数据",
                    "DMM GAME PLAYER のログインデータを読み取れません",
                ),
                access_body(lang, false),
            )
            .with_details(
                details
                    .item(Label::File, path.display())
                    .item(Label::WindowsReported, source),
            ),
            Error::EncryptedKeyInvalid => Notice::error(
                lang,
                lang.pick(
                    "Cannot use the saved DMM sign-in data",
                    "无法使用已保存的 DMM 登录数据",
                    "保存されている DMM ログインデータを利用できません",
                ),
                lang.pick(
                    format!(
                        "{}\n\nIf this keeps happening, update gkms_fl.",
                        sign_in_body(lang, true)
                    ),
                    format!(
                        "{}\n\n如果问题持续出现，请更新 gkms_fl。",
                        sign_in_body(lang, true)
                    ),
                    format!(
                        "{}\n\n繰り返し発生する場合は gkms_fl を更新してください。",
                        sign_in_body(lang, true)
                    ),
                ),
            )
            .with_details(details.item(Label::File, "Local State (os_crypt.encrypted_key)")),
            Error::DpapiFailed { detail } => Notice::error(
                lang,
                lang.pick(
                    "Windows cannot decrypt the saved DMM sign-in data",
                    "Windows 无法解密已保存的 DMM 登录数据",
                    "Windows が保存済みの DMM ログインデータを復号できません",
                ),
                lang.pick(
                    "Run gkms_fl with the same Windows account you use for DMM GAME PLAYER. Do not use \"Run as different user\".",
                    "请使用登录 DMM GAME PLAYER 时所用的同一个 Windows 账户运行 gkms_fl，不要使用“以其他用户身份运行”。",
                    "DMM GAME PLAYER を使っているのと同じ Windows アカウントで gkms_fl を実行してください。「別のユーザーとして実行」は使わないでください。",
                ),
            )
            .with_details(details.item(Label::WindowsReported, detail)),
            Error::AuthStoreMissing => Notice::error(
                lang,
                lang.pick(
                    "You are not signed in to DMM GAME PLAYER",
                    "尚未登录 DMM GAME PLAYER",
                    "DMM GAME PLAYER にログインしていません",
                ),
                sign_in_body(lang, false),
            )
            .with_details(details.item(Label::MissingFile, "authAccessTokenData.enc")),
            Error::AuthStoreUnreadable { path, source } => Notice::error(
                lang,
                lang.pick(
                    "Cannot read the saved DMM sign-in data",
                    "无法读取已保存的 DMM 登录数据",
                    "保存されている DMM ログインデータを読み取れません",
                ),
                access_body(lang, false),
            )
            .with_details(
                details
                    .item(Label::File, path.display())
                    .item(Label::WindowsReported, source),
            ),
            Error::AuthPrefixUnsupported { prefix } => Notice::error(
                lang,
                lang.pick(
                    "This DMM GAME PLAYER version is not supported yet",
                    "暂不支持当前版本的 DMM GAME PLAYER",
                    "この DMM GAME PLAYER のバージョンにはまだ対応していません",
                ),
                update_launcher_body(lang),
            )
            .with_details(details.item(Label::CredentialFormat, prefix)),
            Error::AuthDecryptFailed => Notice::error(
                lang,
                lang.pick(
                    "The saved DMM sign-in data is invalid",
                    "已保存的 DMM 登录数据无效",
                    "保存されている DMM ログインデータが無効です",
                ),
                sign_in_body(lang, true),
            ),
            Error::AccessTokenMissing => Notice::error(
                lang,
                lang.pick(
                    "Please sign in to DMM GAME PLAYER again",
                    "需要重新登录 DMM GAME PLAYER",
                    "DMM GAME PLAYER へのログインが必要です",
                ),
                sign_in_body(lang, true),
            ),
            Error::ConfigMissing => Notice::error(
                lang,
                lang.pick(
                    "Gakuen Idolmaster installation was not found",
                    "找不到《学园偶像大师》的安装信息",
                    "「学園アイドルマスター」のインストール情報が見つかりません",
                ),
                lang.pick(
                    "Install Gakuen Idolmaster in DMM GAME PLAYER. Then run gkms_fl again.",
                    "请在 DMM GAME PLAYER 中安装《学园偶像大师》，然后重新运行 gkms_fl。",
                    "DMM GAME PLAYER で「学園アイドルマスター」をインストールしてから、gkms_fl をもう一度実行してください。",
                ),
            )
            .with_details(details.item(Label::MissingFile, "dmmgame.cnf")),
            Error::ConfigInvalid { source } => Notice::error(
                lang,
                lang.pick(
                    "The DMM GAME PLAYER game list is invalid",
                    "DMM GAME PLAYER 的游戏列表无效",
                    "DMM GAME PLAYER のゲーム一覧が無効です",
                ),
                lang.pick(
                    "Open DMM GAME PLAYER and repair Gakuen Idolmaster. If this keeps happening, update gkms_fl.",
                    "请打开 DMM GAME PLAYER 修复《学园偶像大师》。如果问题持续出现，请更新 gkms_fl。",
                    "DMM GAME PLAYER を開いて「学園アイドルマスター」を修復してください。繰り返し発生する場合は gkms_fl を更新してください。",
                ),
            )
            .with_details(
                details
                    .item(Label::File, "dmmgame.cnf")
                    .item(Label::ParserReported, source),
            ),
            Error::ConfigUnreadable { path, source } => Notice::error(
                lang,
                lang.pick(
                    "Cannot read the DMM GAME PLAYER game list",
                    "无法读取 DMM GAME PLAYER 的游戏列表",
                    "DMM GAME PLAYER のゲーム一覧を読み取れません",
                ),
                access_body(lang, false),
            )
            .with_details(
                details
                    .item(Label::File, path.display())
                    .item(Label::WindowsReported, source),
            ),
            Error::GakumasNotInstalled => Notice::error(
                lang,
                lang.pick(
                    "Gakuen Idolmaster is not installed",
                    "尚未安装《学园偶像大师》",
                    "「学園アイドルマスター」がインストールされていません",
                ),
                lang.pick(
                    "Install Gakuen Idolmaster in DMM GAME PLAYER, or repair it there if it is already installed. Then run gkms_fl again.",
                    "请在 DMM GAME PLAYER 中安装《学园偶像大师》；如果已经安装，请在其中修复游戏。然后重新运行 gkms_fl。",
                    "DMM GAME PLAYER で「学園アイドルマスター」をインストールしてください。インストール済みの場合は修復してください。その後、gkms_fl をもう一度実行してください。",
                ),
            ),
            Error::GameTypeUnsupported(ty) => Notice::error(
                lang,
                lang.pick(
                    "This game installation type is not supported",
                    "不支持此游戏安装类型",
                    "このゲームのインストール形式には対応していません",
                ),
                lang.pick(
                    "Update gkms_fl to the latest release. If this keeps happening, repair the game in DMM GAME PLAYER.",
                    "请将 gkms_fl 更新到最新版本。如果问题持续出现，请在 DMM GAME PLAYER 中修复游戏。",
                    "gkms_fl を最新版に更新してください。繰り返し発生する場合は DMM GAME PLAYER でゲームを修復してください。",
                ),
            )
            .with_details(details.item(Label::GameType, format!("{ty} (GCL / ACL)"))),
            Error::TokenExpired => Notice::error(
                lang,
                lang.pick(
                    "Your DMM sign-in has expired",
                    "DMM 登录已过期",
                    "DMM のログインの有効期限が切れています",
                ),
                sign_in_body(lang, true),
            ),
            Error::DeviceAuthRequired => Notice::error(
                lang,
                lang.pick(
                    "DMM needs to verify this device",
                    "DMM 需要验证此设备",
                    "DMM によるデバイス認証が必要です",
                ),
                lang.pick(
                    "Open DMM GAME PLAYER and start Gakuen Idolmaster from there once. Then close the game and run gkms_fl again.",
                    "请打开 DMM GAME PLAYER，从中启动一次《学园偶像大师》。然后关闭游戏，再重新运行 gkms_fl。",
                    "DMM GAME PLAYER を開き、そこから「学園アイドルマスター」を一度起動してください。その後ゲームを終了し、gkms_fl をもう一度実行してください。",
                ),
            ),
            Error::AreaBlocked { result_code } => Notice::error(
                lang,
                lang.pick(
                    "DMM blocked access from your region",
                    "DMM 拒绝了来自当前地区的访问",
                    "DMM が現在の地域からのアクセスを拒否しました",
                ),
                lang.pick(
                    "Connect through a network in Japan and try again.\n\nTo route only gkms_fl through a proxy, set dmm_proxy in config.toml (next to gkms_fl.exe), for example:\nhttp://127.0.0.1:7890\nsocks5h://127.0.0.1:7891",
                    "请通过日本地区的网络连接后重试。\n\n如果只想让 gkms_fl 使用代理，请在 gkms_fl.exe 同目录的 config.toml 中设置 dmm_proxy，例如：\nhttp://127.0.0.1:7890\nsocks5h://127.0.0.1:7891",
                    "日本国内のネットワークに接続してから、もう一度お試しください。\n\ngkms_fl だけをプロキシ経由にするには、gkms_fl.exe と同じフォルダーの config.toml で dmm_proxy を設定してください。例：\nhttp://127.0.0.1:7890\nsocks5h://127.0.0.1:7891",
                ),
            )
            .with_details(details.item(Label::ResultCode, result_code)),
            Error::VersionMismatch { local, latest } => Notice::error(
                lang,
                lang.pick(
                    "Gakuen Idolmaster needs an update",
                    "《学园偶像大师》需要更新",
                    "「学園アイドルマスター」の更新が必要です",
                ),
                lang.pick(
                    "Open DMM GAME PLAYER and update the game. After that, start it from DMM GAME PLAYER or run gkms_fl again.",
                    "请打开 DMM GAME PLAYER 更新游戏。更新完成后，可直接在 DMM GAME PLAYER 中启动，或重新运行 gkms_fl。",
                    "DMM GAME PLAYER を開いてゲームを更新してください。更新後は DMM GAME PLAYER から起動するか、gkms_fl をもう一度実行してください。",
                ),
            )
            .with_details(
                details
                    .item(Label::InstalledVersion, local)
                    .item(Label::LatestVersion, latest),
            ),
            Error::ClientVersionRejected {
                result_code,
                detail,
                reported_version,
                version_from_client,
            } => {
                let mut body = lang
                    .pick(
                        "Open DMM GAME PLAYER and let it update itself. Then close DMM GAME PLAYER and run gkms_fl again.",
                        "请打开 DMM GAME PLAYER，等待其自动更新完成，然后关闭 DMM GAME PLAYER，再重新运行 gkms_fl。",
                        "DMM GAME PLAYER を開いて自動更新を完了させ、DMM GAME PLAYER を終了してから gkms_fl をもう一度実行してください。",
                    )
                    .to_string();
                if !version_from_client {
                    body.push_str(lang.pick(
                        "\n\ngkms_fl could not read the version of the installed DMM GAME PLAYER. If it is installed in a custom folder, set dmm_path in config.toml (next to gkms_fl.exe).",
                        "\n\ngkms_fl 无法读取已安装的 DMM GAME PLAYER 的版本。如果它安装在自定义位置，请在 gkms_fl.exe 同目录的 config.toml 中设置 dmm_path。",
                        "\n\ngkms_fl はインストール済みの DMM GAME PLAYER のバージョンを読み取れませんでした。別の場所にインストールしている場合は、gkms_fl.exe と同じフォルダーの config.toml で dmm_path を設定してください。",
                    ));
                }
                let details = if reported_version.is_empty() {
                    details
                } else {
                    details.item(Label::ReportedVersion, reported_version)
                };
                Notice::error(
                    lang,
                    lang.pick(
                        "DMM GAME PLAYER needs an update",
                        "DMM GAME PLAYER 需要更新",
                        "DMM GAME PLAYER の更新が必要です",
                    ),
                    body,
                )
                .with_details(
                    details
                        .item(Label::ResultCode, result_code)
                        .item(Label::DmmMessage, detail),
                )
            }
            Error::DrmUnsupported => Notice::error(
                lang,
                lang.pick(
                    "Start the game from DMM GAME PLAYER",
                    "请通过 DMM GAME PLAYER 启动游戏",
                    "DMM GAME PLAYER からゲームを起動してください",
                ),
                lang.pick(
                    "DMM requires DRM handling that gkms_fl does not support for this launch.",
                    "DMM 要求进行 gkms_fl 不支持的 DRM 处理。",
                    "DMM が gkms_fl の対応していない DRM 処理を要求しています。",
                ),
            ),
            Error::ExeMissing(path) => Notice::error(
                lang,
                lang.pick(
                    "The game executable was not found",
                    "找不到游戏程序",
                    "ゲームの実行ファイルが見つかりません",
                ),
                lang.pick(
                    "Repair or reinstall Gakuen Idolmaster in DMM GAME PLAYER. Then run gkms_fl again.",
                    "请在 DMM GAME PLAYER 中修复或重新安装《学园偶像大师》，然后重新运行 gkms_fl。",
                    "DMM GAME PLAYER で「学園アイドルマスター」を修復または再インストールしてから、gkms_fl をもう一度実行してください。",
                ),
            )
            .with_details(details.item(Label::ExpectedFile, path.display())),
            Error::SpawnFailed { detail } => Notice::error(
                lang,
                lang.pick(
                    "Windows could not start the program",
                    "Windows 无法启动程序",
                    "Windows がプログラムを起動できませんでした",
                ),
                lang.pick(
                    "1. Close DMM GAME PLAYER and the game if they are running.\n2. Check whether antivirus software blocked the program.\n3. Try again, and allow the Windows UAC prompt if it appears.",
                    "1. 如果 DMM GAME PLAYER 或游戏正在运行，请先关闭。\n2. 检查杀毒软件是否拦截了程序。\n3. 重试，如果出现 Windows 用户账户控制（UAC）提示，请点击“是”。",
                    "1. DMM GAME PLAYER やゲームが起動中の場合は終了してください。\n2. ウイルス対策ソフトがプログラムをブロックしていないか確認してください。\n3. もう一度お試しください。Windows のユーザーアカウント制御（UAC）が表示されたら許可してください。",
                ),
            )
            .with_details(details.item(Label::WindowsReported, detail)),
            Error::Http(detail) => Notice::error(
                lang,
                lang.pick(
                    "Cannot connect to DMM",
                    "无法连接到 DMM",
                    "DMM に接続できません",
                ),
                lang.pick(
                    "1. Check your internet connection.\n2. If config.toml sets dmm_proxy, make sure the proxy is running.\n3. Try again.",
                    "1. 请检查网络连接。\n2. 如果 config.toml 中设置了 dmm_proxy，请确认代理正在运行。\n3. 重试。",
                    "1. インターネット接続を確認してください。\n2. config.toml で dmm_proxy を設定している場合は、プロキシが動作していることを確認してください。\n3. もう一度お試しください。",
                ),
            )
            .with_details(details.item(Label::NetworkError, detail)),
            Error::Api { result_code, error } => Notice::error(
                lang,
                lang.pick(
                    "DMM rejected the launch request",
                    "DMM 拒绝了启动请求",
                    "DMM が起動リクエストを拒否しました",
                ),
                lang.pick(
                    "Try again. If it keeps failing, start the game from DMM GAME PLAYER.",
                    "请重试。如果仍然失败，请通过 DMM GAME PLAYER 启动游戏。",
                    "もう一度お試しください。それでも失敗する場合は DMM GAME PLAYER からゲームを起動してください。",
                ),
            )
            .with_details(
                details
                    .item(Label::ResultCode, result_code)
                    .item(Label::DmmMessage, error),
            ),
            Error::LaunchParse => Notice::error(
                lang,
                lang.pick(
                    "DMM returned an unexpected response",
                    "DMM 返回了无法识别的数据",
                    "DMM から想定外の応答が返されました",
                ),
                update_launcher_body(lang),
            ),
            Error::DeviceRandomFailed => Notice::error(
                lang,
                lang.pick(
                    "Cannot create a temporary device ID",
                    "无法生成临时设备标识",
                    "一時的なデバイス ID を生成できません",
                ),
                lang.pick(
                    "Run gkms_fl again. If this keeps happening, restart Windows.",
                    "请重新运行 gkms_fl。如果问题持续出现，请重启 Windows。",
                    "gkms_fl をもう一度実行してください。繰り返し発生する場合は Windows を再起動してください。",
                ),
            ),
            Error::SettingsInvalid { source } => Notice::error(
                lang,
                lang.pick(
                    "config.toml contains an error",
                    "config.toml 中有错误",
                    "config.toml に誤りがあります",
                ),
                lang.pick(
                    "Fix config.toml by comparing it with example_cfg.toml. If you need neither a proxy nor a custom DMM GAME PLAYER path, delete config.toml.",
                    "请参照 example_cfg.toml 修正 config.toml。如果既不需要代理也不需要自定义 DMM GAME PLAYER 路径，可以直接删除 config.toml。",
                    "example_cfg.toml と見比べて config.toml を修正してください。プロキシも DMM GAME PLAYER のパス指定も不要な場合は、config.toml を削除してください。",
                ),
            )
            .with_details(details.item(Label::ParserReported, source)),
            Error::SettingsUnreadable { path, source } => Notice::error(
                lang,
                lang.pick(
                    "Cannot read config.toml",
                    "无法读取 config.toml",
                    "config.toml を読み取れません",
                ),
                lang.pick(
                    "Make sure the current Windows account can read this file. If you do not need custom settings, delete it.",
                    "请确认当前 Windows 账户有权读取该文件。如果不需要自定义设置，可以直接删除它。",
                    "現在の Windows アカウントでこのファイルを読み取れることを確認してください。設定が不要な場合は削除してください。",
                ),
            )
            .with_details(
                details
                    .item(Label::File, path.display())
                    .item(Label::WindowsReported, source),
            ),
            Error::ProxyInvalid => Notice::error(
                lang,
                lang.pick(
                    "dmm_proxy in config.toml is invalid",
                    "config.toml 中的 dmm_proxy 无效",
                    "config.toml の dmm_proxy が無効です",
                ),
                lang.pick(
                    "Use a value like one of these:\nhttp://127.0.0.1:7890\nsocks5h://127.0.0.1:7891\n\nTo connect directly, remove dmm_proxy.",
                    "请使用如下格式的值：\nhttp://127.0.0.1:7890\nsocks5h://127.0.0.1:7891\n\n如需直连，请删除 dmm_proxy。",
                    "次のような形式で指定してください：\nhttp://127.0.0.1:7890\nsocks5h://127.0.0.1:7891\n\n直接接続する場合は dmm_proxy を削除してください。",
                ),
            ),
            Error::LogPathUnavailable => Notice::error(
                lang,
                lang.pick(
                    "Cannot create the log file",
                    "无法创建日志文件",
                    "ログファイルを作成できません",
                ),
                lang.pick(
                    "Move gkms_fl.exe to a regular folder that you can write to. Then run it again.",
                    "请将 gkms_fl.exe 移动到一个可写入的普通文件夹，然后重新运行。",
                    "gkms_fl.exe を書き込み可能な通常のフォルダーに移動してから、もう一度実行してください。",
                ),
            ),
            Error::LogWriteFailed { path, source } => Notice::error(
                lang,
                lang.pick(
                    "Cannot create the log file",
                    "无法创建日志文件",
                    "ログファイルを作成できません",
                ),
                lang.pick(
                    format!(
                        "Move gkms_fl.exe to a folder that you can write to, or fix the folder permissions. Then run it again.\n\ngkms_fl writes {log_file} next to gkms_fl.exe."
                    ),
                    format!(
                        "请将 gkms_fl.exe 移动到可写入的文件夹，或修正文件夹权限，然后重新运行。\n\ngkms_fl 会在 gkms_fl.exe 同目录写入 {log_file}。"
                    ),
                    format!(
                        "gkms_fl.exe を書き込み可能なフォルダーに移動するか、フォルダーのアクセス許可を修正してから、もう一度実行してください。\n\ngkms_fl は gkms_fl.exe と同じフォルダーに {log_file} を作成します。"
                    ),
                ),
            )
            .with_details(
                details
                    .item(Label::File, path.display())
                    .item(Label::WindowsReported, source),
            ),
        };
        notice.with_open_dgp(self.offers_open_dgp())
    }

    /// Whether opening DMM GAME PLAYER is the way to resolve this error.
    pub fn offers_open_dgp(&self) -> bool {
        matches!(
            self,
            Error::DgpDirMissing
                | Error::LocalStateMissing
                | Error::EncryptedKeyInvalid
                | Error::AuthStoreMissing
                | Error::AuthPrefixUnsupported { .. }
                | Error::AuthDecryptFailed
                | Error::AccessTokenMissing
                | Error::ConfigMissing
                | Error::ConfigInvalid { .. }
                | Error::GakumasNotInstalled
                | Error::TokenExpired
                | Error::DeviceAuthRequired
                | Error::VersionMismatch { .. }
                | Error::ClientVersionRejected { .. }
                | Error::DrmUnsupported
                | Error::ExeMissing(_)
                | Error::LaunchParse
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rejected(version_from_client: bool) -> Error {
        Error::ClientVersionRejected {
            result_code: 912,
            detail: "outdated".into(),
            reported_version: "5.5.28".into(),
            version_from_client,
        }
    }

    fn every_error() -> Vec<Error> {
        let io = || io::Error::other("denied");
        let path = || PathBuf::from(r"C:\x\y");
        let json = || serde_json::from_str::<serde_json::Value>("{").unwrap_err();
        let toml = || toml::from_str::<toml::Value>("=").unwrap_err();
        vec![
            Error::DgpDirMissing,
            Error::DgpDirUnavailable {
                path: path(),
                source: io(),
            },
            Error::DgpExeMissing,
            Error::LocalStateMissing,
            Error::LocalStateUnreadable {
                path: path(),
                source: io(),
            },
            Error::EncryptedKeyInvalid,
            Error::DpapiFailed { detail: "x".into() },
            Error::AuthStoreMissing,
            Error::AuthStoreUnreadable {
                path: path(),
                source: io(),
            },
            Error::AuthPrefixUnsupported {
                prefix: "v99".into(),
            },
            Error::AuthDecryptFailed,
            Error::AccessTokenMissing,
            Error::ConfigMissing,
            Error::ConfigInvalid { source: json() },
            Error::ConfigUnreadable {
                path: path(),
                source: io(),
            },
            Error::GakumasNotInstalled,
            Error::GameTypeUnsupported("XXX".into()),
            Error::TokenExpired,
            Error::DeviceAuthRequired,
            Error::AreaBlocked { result_code: 803 },
            Error::VersionMismatch {
                local: "1".into(),
                latest: "2".into(),
            },
            rejected(true),
            Error::DrmUnsupported,
            Error::ExeMissing(path()),
            Error::SpawnFailed { detail: "x".into() },
            Error::Http("x".into()),
            Error::Api {
                result_code: 500,
                error: "boom".into(),
            },
            Error::LaunchParse,
            Error::DeviceRandomFailed,
            Error::SettingsInvalid { source: toml() },
            Error::SettingsUnreadable {
                path: path(),
                source: io(),
            },
            Error::ProxyInvalid,
            Error::LogPathUnavailable,
            Error::LogWriteFailed {
                path: path(),
                source: io(),
            },
        ]
    }

    #[test]
    fn every_error_has_text_in_every_language() {
        for error in every_error() {
            for lang in [Lang::En, Lang::Zh, Lang::Ja] {
                let notice = error.notice(lang);
                assert!(!notice.heading.trim().is_empty(), "{error:?} {lang:?}");
                assert!(!notice.body.trim().is_empty(), "{error:?} {lang:?}");
                assert!(!notice.heading.contains('\n'), "{error:?} {lang:?}");
                assert_eq!(notice.open_dgp, error.offers_open_dgp());
                if lang != Lang::En {
                    assert_ne!(
                        notice.heading,
                        error.notice(Lang::En).heading,
                        "{error:?} {lang:?} is not translated"
                    );
                }
            }
        }
    }

    #[test]
    fn technical_details_stay_out_of_the_body() {
        let notice = Error::DgpDirUnavailable {
            path: PathBuf::from(r"C:\data"),
            source: io::Error::other("access denied"),
        }
        .notice(Lang::En);
        assert!(!notice.body.contains("access denied"));
        let details = notice.details.unwrap();
        assert!(details.contains(r"C:\data"));
        assert!(details.contains("access denied"));
    }

    #[test]
    fn dmm_path_hint_only_when_version_was_not_read() {
        let from_client = rejected(true).notice(Lang::En);
        assert!(!from_client.body.contains("dmm_path"));
        let fallback = rejected(false).notice(Lang::En);
        assert!(fallback.body.contains("dmm_path"));
        let details = fallback.details.unwrap();
        assert!(details.contains("5.5.28"));
        assert!(details.contains("912"));
        assert!(details.contains("outdated"));
    }

    #[test]
    fn open_dgp_offers() {
        assert!(Error::TokenExpired.offers_open_dgp());
        assert!(Error::AuthStoreMissing.offers_open_dgp());
        assert!(
            Error::VersionMismatch {
                local: "1".into(),
                latest: "2".into()
            }
            .offers_open_dgp()
        );
        assert!(rejected(true).offers_open_dgp());
        assert!(Error::LaunchParse.offers_open_dgp());
        assert!(Error::ExeMissing(PathBuf::from("gakumas.exe")).offers_open_dgp());
        // Permission problems are not solved by opening DMM GAME PLAYER.
        assert!(
            !Error::AuthStoreUnreadable {
                path: PathBuf::from("auth.enc"),
                source: io::Error::other("locked"),
            }
            .offers_open_dgp()
        );
        assert!(!Error::Http("x".into()).offers_open_dgp());
        assert!(!Error::AreaBlocked { result_code: 803 }.offers_open_dgp());
        assert!(
            !Error::SpawnFailed {
                detail: "test".into()
            }
            .offers_open_dgp()
        );
    }
}
