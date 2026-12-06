use core::fmt;

pub type DomainResult<T> = Result<T, DomainError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    InvalidGeometry(&'static str),
    InvalidAspectRatio,
    InvalidRatio,
    InvalidConstraints(&'static str),
    InvalidMonitorGeometry(&'static str),
    EmptyRuleMatcher,
    MissingWindow,
    MissingWorkspace,
    MissingMonitor,
    MissingProfile,
    MissingGroup,
    MissingPrimaryMonitor,
    DuplicatePrimaryMonitor,
    InvalidActiveWorkspace,
    InvalidRelation,
    RelationCycle,
    InvalidGroup,
    StaleGeneration,
    InvalidTransition(&'static str),
    DuplicateEntity,
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidGeometry(v) => write!(f, "invalid geometry: {v}"),
            Self::InvalidAspectRatio => f.write_str("aspect ratio components must be positive"),
            Self::InvalidRatio => f.write_str("ratio components must be positive"),
            Self::InvalidConstraints(v) => write!(f, "invalid size constraints: {v}"),
            Self::InvalidMonitorGeometry(v) => write!(f, "invalid monitor geometry: {v}"),
            Self::EmptyRuleMatcher => {
                f.write_str("a window rule must contain at least one condition")
            }
            Self::MissingWindow => f.write_str("window does not exist"),
            Self::MissingWorkspace => f.write_str("workspace does not exist"),
            Self::MissingMonitor => f.write_str("monitor does not exist or is unavailable"),
            Self::MissingProfile => f.write_str("profile does not exist"),
            Self::MissingGroup => f.write_str("window group does not exist"),
            Self::MissingPrimaryMonitor => f.write_str("no available primary monitor exists"),
            Self::DuplicatePrimaryMonitor => {
                f.write_str("more than one available primary monitor exists")
            }
            Self::InvalidActiveWorkspace => {
                f.write_str("active workspace references an unavailable workspace or monitor")
            }
            Self::InvalidRelation => {
                f.write_str("window relation references a missing window or itself")
            }
            Self::RelationCycle => {
                f.write_str("ownership and transient relations must not contain cycles")
            }
            Self::InvalidGroup => f.write_str("window group membership is inconsistent"),
            Self::StaleGeneration => f.write_str("event belongs to a stale backend generation"),
            Self::InvalidTransition(v) => write!(f, "invalid state transition: {v}"),
            Self::DuplicateEntity => f.write_str("entity identifier already exists"),
        }
    }
}

impl std::error::Error for DomainError {}
