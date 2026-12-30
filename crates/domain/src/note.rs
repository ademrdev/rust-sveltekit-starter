//! The example `Note` entity and its validated value objects.

use std::fmt;

use crate::DomainError;

/// Maximum note title length, in characters (after trimming).
const MAX_TITLE_CHARS: usize = 200;
/// Maximum note body length, in characters.
const MAX_BODY_CHARS: usize = 10_000;

/// A note identifier. Always positive: the database generates ids
/// starting from 1, so zero or negative values can only be caller
/// mistakes and are rejected at construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NoteId(i64);

impl NoteId {
    /// Creates a note id from a raw value.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InvalidNoteId`] when `value` is not
    /// positive.
    pub fn new(value: i64) -> Result<Self, DomainError> {
        if value > 0 {
            Ok(Self(value))
        } else {
            Err(DomainError::InvalidNoteId(value))
        }
    }

    /// The raw identifier value, for adapters that must store or
    /// serialise it.
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl fmt::Display for NoteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A note title: trimmed, between 1 and 200 characters.
///
/// The stored value is the trimmed one, so titles never carry
/// leading or trailing whitespace into storage or display.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NoteTitle(String);

impl NoteTitle {
    /// Creates a title, trimming surrounding whitespace first.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::TitleEmpty`] when nothing remains
    /// after trimming, or [`DomainError::TitleTooLong`] when the
    /// trimmed title exceeds 200 characters.
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let trimmed = value.into().trim().to_owned();
        let actual = trimmed.chars().count();
        if actual == 0 {
            return Err(DomainError::TitleEmpty);
        }
        if actual > MAX_TITLE_CHARS {
            return Err(DomainError::TitleTooLong {
                max: MAX_TITLE_CHARS,
                actual,
            });
        }
        Ok(Self(trimmed))
    }

    /// The trimmed title text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consumes the title, returning the owned text. For adapters
    /// that store it without cloning.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for NoteTitle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A note body: at most 10,000 characters, possibly empty.
///
/// Unlike the title, the body is stored verbatim; whitespace in a
/// body is content, not noise.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NoteBody(String);

impl NoteBody {
    /// Creates a body from raw text.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::BodyTooLong`] when the body exceeds
    /// 10,000 characters.
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        let actual = value.chars().count();
        if actual > MAX_BODY_CHARS {
            return Err(DomainError::BodyTooLong {
                max: MAX_BODY_CHARS,
                actual,
            });
        }
        Ok(Self(value))
    }

    /// The body text, verbatim.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consumes the body, returning the owned text. For adapters
    /// that store it without cloning.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for NoteBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Validated input for creating or replacing a note.
///
/// Constructing a `NewNote` is the single validation gate: the
/// application and adapters only ever see valid titles and bodies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewNote {
    /// The validated title.
    pub title: NoteTitle,
    /// The validated body.
    pub body: NoteBody,
}

impl NewNote {
    /// Validates raw title and body text into a `NewNote`.
    ///
    /// The title is validated first; callers that need every field
    /// error at once (for example an HTTP form) should validate
    /// [`NoteTitle`] and [`NoteBody`] separately and then use
    /// [`NewNote::from_parts`].
    ///
    /// # Errors
    ///
    /// Returns the first [`DomainError`] encountered.
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Result<Self, DomainError> {
        Ok(Self {
            title: NoteTitle::new(title)?,
            body: NoteBody::new(body)?,
        })
    }

    /// Assembles a `NewNote` from already-validated parts.
    #[must_use]
    pub const fn from_parts(title: NoteTitle, body: NoteBody) -> Self {
        Self { title, body }
    }
}

/// A stored note, as the domain sees it.
///
/// Timestamps are Unix seconds (UTC). Adapters convert to and from
/// their storage representation (for example `TIMESTAMPTZ`) and
/// incoming adapters format them for display (for example RFC 3339).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// The note identifier.
    pub id: NoteId,
    /// The note title.
    pub title: NoteTitle,
    /// The note body.
    pub body: NoteBody,
    /// Creation time, Unix seconds.
    pub created_at_unix: i64,
    /// Last update time, Unix seconds.
    pub updated_at_unix: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_id_accepts_positive_values() {
        assert_eq!(NoteId::new(1).unwrap().get(), 1);
        assert_eq!(NoteId::new(i64::MAX).unwrap().get(), i64::MAX);
    }

    #[test]
    fn note_id_rejects_zero_and_negatives() {
        assert_eq!(NoteId::new(0), Err(DomainError::InvalidNoteId(0)));
        assert_eq!(NoteId::new(-7), Err(DomainError::InvalidNoteId(-7)));
    }

    #[test]
    fn title_is_trimmed() {
        assert_eq!(NoteTitle::new("  hello \n").unwrap().as_str(), "hello");
    }

    #[test]
    fn title_rejects_empty_and_whitespace_only() {
        assert_eq!(NoteTitle::new(""), Err(DomainError::TitleEmpty));
        assert_eq!(NoteTitle::new("   \t\n"), Err(DomainError::TitleEmpty));
    }

    #[test]
    fn title_length_boundaries_are_in_characters() {
        assert!(NoteTitle::new("a".repeat(200)).is_ok());
        assert_eq!(
            NoteTitle::new("a".repeat(201)),
            Err(DomainError::TitleTooLong {
                max: 200,
                actual: 201
            })
        );
        // Multi-byte characters count once, not per byte.
        assert!(NoteTitle::new("é".repeat(200)).is_ok());
    }

    #[test]
    fn body_may_be_empty_and_is_verbatim() {
        assert_eq!(NoteBody::new("").unwrap().as_str(), "");
        assert_eq!(NoteBody::new("  spaced  ").unwrap().as_str(), "  spaced  ");
    }

    #[test]
    fn body_length_boundary() {
        assert!(NoteBody::new("a".repeat(10_000)).is_ok());
        assert_eq!(
            NoteBody::new("a".repeat(10_001)),
            Err(DomainError::BodyTooLong {
                max: 10_000,
                actual: 10_001
            })
        );
    }

    #[test]
    fn new_note_validates_title_before_body() {
        let err = NewNote::new("", "a".repeat(10_001)).unwrap_err();
        assert_eq!(err, DomainError::TitleEmpty);
    }

    #[test]
    fn new_note_from_parts_keeps_values() {
        let note = NewNote::from_parts(
            NoteTitle::new("Title").unwrap(),
            NoteBody::new("Body").unwrap(),
        );
        assert_eq!(note.title.as_str(), "Title");
        assert_eq!(note.body.as_str(), "Body");
    }
}
