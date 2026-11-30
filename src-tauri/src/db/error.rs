use std::fmt;

#[derive(Debug)]
pub enum DbError {
    EmptyTopicName,
    NoteNotFound(String),
    TopicNotFound(String),
    JoinNotFound(String),
    Io(std::io::Error),
    Sqlite(rusqlite::Error),
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::EmptyTopicName => write!(f, "topic name must not be empty"),
            DbError::NoteNotFound(id) => write!(f, "note not found: {id}"),
            DbError::TopicNotFound(id) => write!(f, "topic not found: {id}"),
            DbError::JoinNotFound(id) => write!(f, "join not found: {id}"),
            DbError::Io(e) => write!(f, "{e}"),
            DbError::Sqlite(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for DbError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DbError::Io(e) => Some(e),
            DbError::Sqlite(e) => Some(e),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for DbError {
    fn from(value: rusqlite::Error) -> Self {
        DbError::Sqlite(value)
    }
}

pub type DbResult<T> = Result<T, DbError>;