use std::fmt;

/// Every failure the CLI reports, and the exit code it maps to.
#[derive(Debug)]
pub enum AppError {
    /// Bad arguments, missing files, a missing repo root.
    Usage(String),
    /// A local filesystem operation failed.
    Io(String, std::io::Error),
    /// AoC or the LLM endpoint could not be reached, or rejected the session.
    Network(String),
    /// A child process could not be started.
    Spawn(String),
    /// AoC rejected an answer.
    Rejected(String),
    /// AoC says to wait before answering again.
    TooSoon(String),
    /// A child process ran and failed; its own exit code carries through.
    Child(i32),
}

impl AppError {
    pub fn usage(message: impl Into<String>) -> Self {
        AppError::Usage(message.into())
    }

    pub fn io(context: impl Into<String>, source: std::io::Error) -> Self {
        AppError::Io(context.into(), source)
    }

    pub fn network(message: impl Into<String>) -> Self {
        AppError::Network(message.into())
    }

    pub fn spawn(message: impl Into<String>) -> Self {
        AppError::Spawn(message.into())
    }

    pub fn rejected(message: impl Into<String>) -> Self {
        AppError::Rejected(message.into())
    }

    pub fn too_soon(message: impl Into<String>) -> Self {
        AppError::TooSoon(message.into())
    }

    pub fn child(code: i32) -> Self {
        AppError::Child(code)
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            AppError::Usage(_) | AppError::Io(..) => 1,
            AppError::Network(_) => 2,
            AppError::Spawn(_) => 3,
            AppError::Rejected(_) => 4,
            AppError::TooSoon(_) => 5,
            AppError::Child(code) => (*code).clamp(1, 255) as u8,
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Usage(m) | AppError::Network(m) | AppError::Spawn(m) => f.write_str(m),
            AppError::Rejected(m) | AppError::TooSoon(m) => f.write_str(m),
            AppError::Child(code) => write!(f, "child process exited with {code}"),
            AppError::Io(context, source) => write!(f, "{context}: {source}"),
        }
    }
}

impl std::error::Error for AppError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_has_an_exit_code() {
        assert_eq!(AppError::usage("x").exit_code(), 1);
        assert_eq!(AppError::network("x").exit_code(), 2);
        assert_eq!(AppError::spawn("x").exit_code(), 3);
        assert_eq!(AppError::rejected("x").exit_code(), 4);
        assert_eq!(AppError::too_soon("x").exit_code(), 5);
        assert_eq!(AppError::child(7).exit_code(), 7);
    }
}
