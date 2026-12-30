//! The notes use cases, implemented once for every transport.

use domain::{NewNote, Note, NoteId};

use crate::{Actor, ApplicationError, NoteRepository};

/// Notes use cases over a [`NoteRepository`] port.
///
/// The service is generic over the repository so tests use a fake
/// and binaries wire a real adapter, with no dynamic dispatch on
/// the hot path. Every method takes the [`Actor`] explicitly: the
/// template authorises nothing yet, but the identity is present at
/// exactly the point future authorisation checks belong.
#[derive(Debug)]
pub struct NotesService<R> {
    repository: R,
}

impl<R: NoteRepository> NotesService<R> {
    /// Creates the service over a repository implementation.
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    /// The underlying repository, for composition roots that need
    /// to derive related handles (for example a migrator sharing
    /// the same connection pool).
    pub fn repository(&self) -> &R {
        &self.repository
    }

    /// Creates a note for `actor`.
    ///
    /// # Errors
    ///
    /// Returns [`ApplicationError::Conflict`] or
    /// [`ApplicationError::Unavailable`] from storage.
    pub async fn create_note(
        &self,
        actor: &Actor,
        input: NewNote,
    ) -> Result<Note, ApplicationError> {
        // Authorisation point: check `actor` here when the project
        // gains per-user rules. The template allows everyone.
        let _ = actor;
        Ok(self.repository.create(input).await?)
    }

    /// Lists notes for `actor`, newest first.
    ///
    /// # Errors
    ///
    /// Returns [`ApplicationError::Unavailable`] from storage.
    pub async fn list_notes(&self, actor: &Actor) -> Result<Vec<Note>, ApplicationError> {
        let _ = actor;
        Ok(self.repository.list().await?)
    }

    /// Fetches one note for `actor`.
    ///
    /// # Errors
    ///
    /// Returns [`ApplicationError::NotFound`] when the note does
    /// not exist, or [`ApplicationError::Unavailable`] from storage.
    pub async fn get_note(&self, actor: &Actor, id: NoteId) -> Result<Note, ApplicationError> {
        let _ = actor;
        self.repository
            .get(id)
            .await?
            .ok_or(ApplicationError::NotFound)
    }

    /// Replaces a note's title and body for `actor`.
    ///
    /// # Errors
    ///
    /// Returns [`ApplicationError::NotFound`] when the note does
    /// not exist, [`ApplicationError::Conflict`] on a state
    /// conflict, or [`ApplicationError::Unavailable`] from storage.
    pub async fn update_note(
        &self,
        actor: &Actor,
        id: NoteId,
        input: NewNote,
    ) -> Result<Note, ApplicationError> {
        let _ = actor;
        Ok(self.repository.update(id, input).await?)
    }

    /// Deletes a note for `actor`.
    ///
    /// # Errors
    ///
    /// Returns [`ApplicationError::NotFound`] when the note does
    /// not exist, or [`ApplicationError::Unavailable`] from storage.
    pub async fn delete_note(&self, actor: &Actor, id: NoteId) -> Result<(), ApplicationError> {
        let _ = actor;
        if self.repository.delete(id).await? {
            Ok(())
        } else {
            Err(ApplicationError::NotFound)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;
    use domain::{NoteBody, NoteTitle};

    use super::*;
    use crate::RepositoryError;

    /// In-memory fake: the port contract, with no database. This is
    /// the isolation the hexagonal structure exists for.
    #[derive(Debug, Default)]
    struct FakeRepository {
        notes: Mutex<Vec<Note>>,
        next_id: Mutex<i64>,
        fail: bool,
    }

    impl FakeRepository {
        fn failing() -> Self {
            Self {
                fail: true,
                ..Self::default()
            }
        }

        fn guard(&self) -> Result<(), RepositoryError> {
            if self.fail {
                Err(RepositoryError::Unavailable)
            } else {
                Ok(())
            }
        }
    }

    #[async_trait]
    impl NoteRepository for FakeRepository {
        async fn create(&self, input: NewNote) -> Result<Note, RepositoryError> {
            self.guard()?;
            let mut next_id = self.next_id.lock().unwrap();
            *next_id += 1;
            let note = Note {
                id: NoteId::new(*next_id).unwrap(),
                title: input.title,
                body: input.body,
                created_at_unix: 1_700_000_000 + *next_id,
                updated_at_unix: 1_700_000_000 + *next_id,
            };
            self.notes.lock().unwrap().push(note.clone());
            Ok(note)
        }

        async fn list(&self) -> Result<Vec<Note>, RepositoryError> {
            self.guard()?;
            let mut notes = self.notes.lock().unwrap().clone();
            notes.sort_by_key(|note| std::cmp::Reverse((note.created_at_unix, note.id.get())));
            Ok(notes)
        }

        async fn get(&self, id: NoteId) -> Result<Option<Note>, RepositoryError> {
            self.guard()?;
            Ok(self
                .notes
                .lock()
                .unwrap()
                .iter()
                .find(|note| note.id == id)
                .cloned())
        }

        async fn update(&self, id: NoteId, input: NewNote) -> Result<Note, RepositoryError> {
            self.guard()?;
            let mut notes = self.notes.lock().unwrap();
            let note = notes
                .iter_mut()
                .find(|note| note.id == id)
                .ok_or(RepositoryError::NotFound)?;
            note.title = input.title;
            note.body = input.body;
            note.updated_at_unix += 1;
            Ok(note.clone())
        }

        async fn delete(&self, id: NoteId) -> Result<bool, RepositoryError> {
            self.guard()?;
            let mut notes = self.notes.lock().unwrap();
            let before = notes.len();
            notes.retain(|note| note.id != id);
            Ok(notes.len() != before)
        }
    }

    fn input(title: &str) -> NewNote {
        NewNote::from_parts(
            NoteTitle::new(title).unwrap(),
            NoteBody::new("body").unwrap(),
        )
    }

    #[tokio::test]
    async fn create_then_get_round_trip() {
        let service = NotesService::new(FakeRepository::default());
        let actor = Actor::anonymous();
        let created = service.create_note(&actor, input("First")).await.unwrap();
        let fetched = service.get_note(&actor, created.id).await.unwrap();
        assert_eq!(fetched, created);
    }

    #[tokio::test]
    async fn list_is_newest_first() {
        let service = NotesService::new(FakeRepository::default());
        let actor = Actor::anonymous();
        service.create_note(&actor, input("Old")).await.unwrap();
        service.create_note(&actor, input("New")).await.unwrap();
        let titles: Vec<String> = service
            .list_notes(&actor)
            .await
            .unwrap()
            .iter()
            .map(|note| note.title.as_str().to_owned())
            .collect();
        assert_eq!(titles, vec!["New".to_owned(), "Old".to_owned()]);
    }

    #[tokio::test]
    async fn get_missing_note_is_not_found() {
        let service = NotesService::new(FakeRepository::default());
        let err = service
            .get_note(&Actor::anonymous(), NoteId::new(99).unwrap())
            .await
            .unwrap_err();
        assert_eq!(err, ApplicationError::NotFound);
    }

    #[tokio::test]
    async fn update_and_delete_missing_note_are_not_found() {
        let service = NotesService::new(FakeRepository::default());
        let actor = Actor::anonymous();
        let missing = NoteId::new(99).unwrap();
        assert_eq!(
            service
                .update_note(&actor, missing, input("X"))
                .await
                .unwrap_err(),
            ApplicationError::NotFound
        );
        assert_eq!(
            service.delete_note(&actor, missing).await.unwrap_err(),
            ApplicationError::NotFound
        );
    }

    #[tokio::test]
    async fn update_then_delete() {
        let service = NotesService::new(FakeRepository::default());
        let actor = Actor::anonymous();
        let created = service.create_note(&actor, input("Before")).await.unwrap();
        let updated = service
            .update_note(&actor, created.id, input("After"))
            .await
            .unwrap();
        assert_eq!(updated.title.as_str(), "After");
        service.delete_note(&actor, created.id).await.unwrap();
        assert_eq!(service.list_notes(&actor).await.unwrap(), Vec::new());
    }

    #[tokio::test]
    async fn storage_failure_maps_to_unavailable() {
        let service = NotesService::new(FakeRepository::failing());
        let err = service.list_notes(&Actor::anonymous()).await.unwrap_err();
        assert_eq!(err, ApplicationError::Unavailable);
    }
}
