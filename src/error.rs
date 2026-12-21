use std::fmt;

/* --- New config error --- */
// TODO: Single config error for multiple cases
#[derive(Debug)]
pub enum ConfigError {
    Serialize(toml::ser::Error),
    Deserialize(toml::de::Error),
    Io(std::io::Error),
}

impl From<toml::ser::Error> for ConfigError {
    fn from(value: toml::ser::Error) -> Self {
        ConfigError::Serialize(value)
    }
}

impl From<toml::de::Error> for ConfigError {
    fn from(value: toml::de::Error) -> Self {
        ConfigError::Deserialize(value)
    }
}

impl From<std::io::Error> for ConfigError {
    fn from(value: std::io::Error) -> Self {
        ConfigError::Io(value)
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(fmt, "{self}")
    }
}

//#[derive(Debug)]
//pub enum ConfigWriteError {
//    TomlSerError(toml::ser::Error),
//    IoError(std::io::Error),
//}
//
//impl From<toml::ser::Error> for ConfigWriteError {
//    fn from(value: toml::ser::Error) -> Self {
//        ConfigWriteError::TomlSerError(value)
//    }
//}
//
//impl From<std::io::Error> for ConfigWriteError {
//    fn from(value: std::io::Error) -> Self {
//        ConfigWriteError::IoError(value)
//    }
//}
//
//impl fmt::Display for ConfigWriteError {
//    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
//        write!(fmt, "{self}")
//    }
//}
//
//#[derive(Debug)]
//pub enum ConfigReadError {
//    TomlDeError(toml::de::Error),
//    IoError(std::io::Error),
//}
//
//impl From<toml::de::Error> for ConfigReadError {
//    fn from(value: toml::de::Error) -> Self {
//        ConfigReadError::TomlDeError(value)
//    }
//}
//
//impl From<std::io::Error> for ConfigReadError {
//    fn from(value: std::io::Error) -> Self {
//        ConfigReadError::IoError(value)
//    }
//}

// TODO: Improve errors
#[derive(Debug)]
pub enum QueryError {
    Ureq(ureq::Error),
    Regex(regex::Error),
    Capture,
}
impl From<ureq::Error> for QueryError {
    fn from(value: ureq::Error) -> Self {
        QueryError::Ureq(value)
    }
}
impl From<regex::Error> for QueryError {
    fn from(value: regex::Error) -> Self {
        QueryError::Regex(value)
    }
}
impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryError::Ureq(err) => write!(f, "{err}"),
            QueryError::Regex(err) => write!(f, "{err}"),
            QueryError::Capture => write!(f, "Regex capture error"),
        }
    }
}
