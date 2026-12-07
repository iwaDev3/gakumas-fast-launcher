//! User-facing dialog content: what went wrong, what to do, and technical details.

use std::fmt::Display;
use std::path::Path;

/// Language of the dialogs. Follows the Windows display language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Zh,
    Ja,
}

impl Lang {
    /// `GKMS_FL_LANG=en|zh|ja` overrides the Windows display language, which
    /// is useful to preview the dialogs in another language.
    pub fn current() -> Self {
        if let Some(lang) = std::env::var("GKMS_FL_LANG")
            .ok()
            .and_then(|v| Self::parse(&v))
        {
            return lang;
        }
        let lang_id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
        Self::from_lang_id(lang_id)
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        let value = value.trim().to_ascii_lowercase();
        match value.split(['-', '_']).next()? {
            "en" => Some(Self::En),
            "zh" => Some(Self::Zh),
            "ja" => Some(Self::Ja),
            _ => None,
        }
    }

    pub(crate) fn from_lang_id(lang_id: u16) -> Self {
        const LANG_CHINESE: u16 = 0x04;
        const LANG_JAPANESE: u16 = 0x11;
        match lang_id & 0x3ff {
            LANG_CHINESE => Self::Zh,
            LANG_JAPANESE => Self::Ja,
            _ => Self::En,
        }
    }

    /// Pick the text for this language.
    pub fn pick<T>(self, en: T, zh: T, ja: T) -> T {
        match self {
            Self::En => en,
            Self::Zh => zh,
            Self::Ja => ja,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// One dialog. `heading` says what happened, `body` what the user should do,
/// `details` holds technical information that is collapsed by default.
#[derive(Clone, Debug)]
pub struct Notice {
    pub lang: Lang,
    pub severity: Severity,
    pub heading: String,
    pub body: String,
    pub details: Option<String>,
    /// Offer a button that opens DMM GAME PLAYER.
    pub open_dgp: bool,
}

impl Notice {
    pub fn error(lang: Lang, heading: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            lang,
            severity: Severity::Error,
            heading: heading.into(),
            body: body.into(),
            details: None,
            open_dgp: false,
        }
    }

    pub fn warning(lang: Lang, heading: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            ..Self::error(lang, heading, body)
        }
    }

    pub fn with_details(mut self, details: Details) -> Self {
        self.details = details.build();
        self
    }

    pub fn with_open_dgp(mut self, open_dgp: bool) -> Self {
        self.open_dgp = open_dgp;
        self
    }

    /// Shown when the launcher panics.
    pub fn panic(lang: Lang) -> Self {
        let log = crate::diag::file_name();
        Self::error(
            lang,
            lang.pick(
                "gkms_fl stopped unexpectedly",
                "gkms_fl 意外停止",
                "gkms_fl が予期せず停止しました",
            ),
            lang.pick(
                format!(
                    "Run gkms_fl again. If this happens again, update gkms_fl and attach {log} when you report the problem."
                ),
                format!("请重新运行 gkms_fl。如果问题再次出现，请更新 gkms_fl，并在反馈问题时附上 {log}。"),
                format!(
                    "gkms_fl をもう一度実行してください。再び発生する場合は gkms_fl を更新し、問題を報告する際に {log} を添付してください。"
                ),
            ),
        )
    }

    /// Shown when the diagnostic log stops accepting writes during a launch.
    pub fn log_write_failed(lang: Lang, path: &Path, source: &dyn Display) -> Self {
        Self::warning(
            lang,
            lang.pick(
                "Cannot write to the log file",
                "无法写入日志文件",
                "ログファイルに書き込めません",
            ),
            lang.pick(
                "The launch continues, but no more diagnostic information will be recorded. Make sure the folder of gkms_fl.exe is writable.",
                "启动会继续进行，但之后的诊断信息将不会被记录。请确认 gkms_fl.exe 所在文件夹可写入。",
                "起動は続行されますが、これ以降の診断情報は記録されません。gkms_fl.exe のフォルダーに書き込めることを確認してください。",
            ),
        )
        .with_details(
            Details::new(lang)
                .item(Label::File, path.display())
                .item(Label::WindowsReported, source),
        )
    }

    /// Text of the button that opens DMM GAME PLAYER.
    pub fn open_dgp_label(&self) -> &'static str {
        self.lang.pick(
            "Open DMM GAME PLAYER",
            "打开 DMM GAME PLAYER",
            "DMM GAME PLAYER を開く",
        )
    }

    /// Text of the footer link that shows the log file.
    pub fn show_log_label(&self) -> String {
        let log = crate::diag::file_name();
        self.lang.pick(
            format!("Show {log} in its folder"),
            format!("在文件夹中显示 {log}"),
            format!("{log} をフォルダーで表示"),
        )
    }

    /// The whole notice as plain text, for the message box fallback.
    pub fn plain_text(&self) -> String {
        let mut text = format!("{}\n\n{}", self.heading, self.body);
        if let Some(details) = &self.details {
            text.push_str("\n\n");
            text.push_str(details);
        }
        if self.open_dgp {
            text.push_str("\n\n");
            text.push_str(self.lang.pick(
                "Open DMM GAME PLAYER now?",
                "现在打开 DMM GAME PLAYER 吗？",
                "今すぐ DMM GAME PLAYER を開きますか？",
            ));
        }
        text
    }
}

/// Labels of the technical details.
#[derive(Clone, Copy, Debug)]
pub enum Label {
    File,
    Folder,
    MissingFile,
    ExpectedFile,
    ExpectedFolder,
    DefaultLocation,
    WindowsReported,
    ParserReported,
    NetworkError,
    ResultCode,
    DmmMessage,
    InstalledVersion,
    LatestVersion,
    ReportedVersion,
    GameType,
    CredentialFormat,
}

impl Label {
    fn text(self, lang: Lang) -> &'static str {
        match self {
            Label::File => lang.pick("File", "文件", "ファイル"),
            Label::Folder => lang.pick("Folder", "文件夹", "フォルダー"),
            Label::MissingFile => lang.pick("Missing file", "缺少的文件", "見つからないファイル"),
            Label::ExpectedFile => lang.pick("Expected file", "预期的文件", "想定されるファイル"),
            Label::ExpectedFolder => {
                lang.pick("Expected folder", "预期的文件夹", "想定されるフォルダー")
            }
            Label::DefaultLocation => lang.pick("Default location", "默认位置", "既定の場所"),
            Label::WindowsReported => {
                lang.pick("Windows reported", "Windows 返回", "Windows のエラー")
            }
            Label::ParserReported => lang.pick("Parser reported", "解析错误", "解析エラー"),
            Label::NetworkError => lang.pick("Network error", "网络错误", "ネットワークエラー"),
            Label::ResultCode => lang.pick("DMM result code", "DMM 结果代码", "DMM 結果コード"),
            Label::DmmMessage => lang.pick("DMM message", "DMM 消息", "DMM のメッセージ"),
            Label::InstalledVersion => lang.pick(
                "Installed version",
                "已安装版本",
                "インストール済みのバージョン",
            ),
            Label::LatestVersion => lang.pick("Required version", "所需版本", "必要なバージョン"),
            Label::ReportedVersion => lang.pick(
                "Reported DMM GAME PLAYER version",
                "上报的 DMM GAME PLAYER 版本",
                "報告した DMM GAME PLAYER のバージョン",
            ),
            Label::GameType => lang.pick("Game type", "游戏类型", "ゲームの種類"),
            Label::CredentialFormat => lang.pick("Credential format", "凭据格式", "認証情報の形式"),
        }
    }
}

/// Builder for the collapsed technical details of a notice.
pub struct Details {
    lang: Lang,
    lines: Vec<String>,
}

impl Details {
    pub fn new(lang: Lang) -> Self {
        Self {
            lang,
            lines: Vec::new(),
        }
    }

    pub fn item(mut self, label: Label, value: impl Display) -> Self {
        let value = value.to_string();
        let value = value.trim();
        let value = if value.is_empty() {
            self.lang.pick("(none)", "（无）", "（なし）")
        } else {
            value
        };
        let label = label.text(self.lang);
        let colon = self.lang.pick(":", "：", "：");
        // Long values such as paths and OS messages read better on their own line.
        if value.contains('\n') || value.chars().count() > 40 {
            self.lines.push(format!("{label}{colon}\n{value}"));
        } else {
            let space = if self.lang == Lang::En { " " } else { "" };
            self.lines.push(format!("{label}{colon}{space}{value}"));
        }
        self
    }

    pub fn build(self) -> Option<String> {
        if self.lines.is_empty() {
            None
        } else {
            Some(self.lines.join("\n"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_from_windows_lang_id() {
        assert_eq!(Lang::from_lang_id(0x0804), Lang::Zh); // zh-CN
        assert_eq!(Lang::from_lang_id(0x0404), Lang::Zh); // zh-TW
        assert_eq!(Lang::from_lang_id(0x0411), Lang::Ja); // ja-JP
        assert_eq!(Lang::from_lang_id(0x0409), Lang::En); // en-US
        assert_eq!(Lang::from_lang_id(0x0412), Lang::En); // ko-KR
    }

    #[test]
    fn lang_override_values() {
        assert_eq!(Lang::parse("zh-CN"), Some(Lang::Zh));
        assert_eq!(Lang::parse(" JA "), Some(Lang::Ja));
        assert_eq!(Lang::parse("en_US"), Some(Lang::En));
        assert_eq!(Lang::parse("fr"), None);
        assert_eq!(Lang::parse(""), None);
    }

    #[test]
    fn details_layout() {
        let details = Details::new(Lang::En)
            .item(Label::ResultCode, 912)
            .item(Label::DmmMessage, "")
            .item(
                Label::File,
                "C:\\Users\\someone\\AppData\\Roaming\\dmmgameplayer5\\x.enc",
            )
            .build()
            .unwrap();
        assert_eq!(
            details,
            "DMM result code: 912\nDMM message: (none)\nFile:\nC:\\Users\\someone\\AppData\\Roaming\\dmmgameplayer5\\x.enc"
        );
        assert!(Details::new(Lang::En).build().is_none());
        let details = Details::new(Lang::Zh)
            .item(Label::ResultCode, 912)
            .build()
            .unwrap();
        assert_eq!(details, "DMM 结果代码：912");
    }

    #[test]
    fn plain_text_includes_prompt_only_when_offering_dgp() {
        let notice = Notice::error(Lang::En, "Heading", "Body");
        assert_eq!(notice.plain_text(), "Heading\n\nBody");
        let notice = notice.with_open_dgp(true);
        assert!(notice.plain_text().ends_with("Open DMM GAME PLAYER now?"));
    }
}
