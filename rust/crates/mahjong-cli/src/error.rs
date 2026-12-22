use std::fmt;

use mahjong_variants::AnalysisLimitation;

/// CLI 错误分类：决定退出码与 JSON 的 `error.kind`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// 用法、参数、牌张或规则校验失败。
    Usage,
    /// 运行期失败（I/O 等）。
    Runtime,
}

impl ErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorKind::Usage => "usage",
            ErrorKind::Runtime => "runtime",
        }
    }

    pub fn exit_code(self) -> i32 {
        match self {
            ErrorKind::Usage => 2,
            ErrorKind::Runtime => 1,
        }
    }
}

/// 命令行错误，保留稳定分类与原始信息。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliError {
    pub kind: ErrorKind,
    pub message: String,
    /// 已知缺参时的说明；空表示没有可补充的局限。
    pub limitations: Vec<AnalysisLimitation>,
}

impl CliError {
    pub fn usage(message: impl Into<String>) -> CliError {
        CliError {
            kind: ErrorKind::Usage,
            message: message.into(),
            limitations: Vec::new(),
        }
    }

    pub fn runtime(message: impl Into<String>) -> CliError {
        CliError {
            kind: ErrorKind::Runtime,
            message: message.into(),
            limitations: Vec::new(),
        }
    }

    /// 追加缺失输入说明；`kind` 与退出码不变。
    pub fn with_limitations(mut self, limitations: Vec<AnalysisLimitation>) -> CliError {
        self.limitations = limitations;
        self
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CliError {}

impl From<mahjong_core::Error> for CliError {
    fn from(error: mahjong_core::Error) -> CliError {
        CliError::usage(error.to_string())
    }
}
