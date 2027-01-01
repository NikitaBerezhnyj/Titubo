//! Saved creatures and tracks: one file each, and a note of which creature is being trained.

use crate::brain::Brain;
use crate::creature::{Creature, Invalid};
use crate::storage;
use crate::track::Track;
use crate::trainer::Trainer;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::{fs, io};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub name: String,
    pub creature: Creature,
    /// The best brain, once a generation has finished.
    pub brain: Option<Brain>,
    pub generations: usize,
    /// The best distance of each generation on `track`.
    pub history: Vec<f32>,
    /// Files from before custom tracks were trained on Mixed.
    #[serde(default = "Track::mixed")]
    pub track: Track,
}

impl Saved {
    pub fn new(name: String, creature: Creature, trainer: &Trainer) -> Self {
        Self {
            name,
            creature,
            brain: trainer.champion().cloned(),
            generations: trainer.generations(),
            history: trainer.history().to_vec(),
            track: trainer.track().clone(),
        }
    }

    /// A trainer that carries on where this creature stopped. On another track
    /// the brain is kept and the chart starts over.
    pub fn trainer(&self, track: &Track, seed: u64) -> Result<Trainer, Invalid> {
        let mut trainer = Trainer::new(self.creature.skeleton.clone(), track, seed)?;
        if let Some(brain) = &self.brain {
            let history = if *track == self.track {
                self.history.clone()
            } else {
                Vec::new()
            };
            trainer.resume(brain.clone(), self.generations, history);
        }
        Ok(trainer)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedTrack {
    pub name: String,
    pub track: Track,
}

/// What the store can keep, each kind in a folder of its own.
pub trait Stored: Serialize + DeserializeOwned {
    const FOLDER: &'static str;
    fn name(&self) -> &str;
    fn is_consistent(&self) -> bool;
}

impl Stored for Saved {
    const FOLDER: &'static str = "creatures";

    fn name(&self) -> &str {
        &self.name
    }

    fn is_consistent(&self) -> bool {
        let skeleton = &self.creature.skeleton;
        skeleton.validate().is_ok()
            && self.creature.strokes.len() == skeleton.bones.len()
            && self
                .creature
                .strokes
                .iter()
                .all(|stroke| !stroke.is_empty())
            && self.brain.as_ref().is_none_or(|brain| brain.fits(skeleton))
    }
}

impl Stored for SavedTrack {
    const FOLDER: &'static str = "tracks";

    fn name(&self) -> &str {
        &self.name
    }

    fn is_consistent(&self) -> bool {
        !self.track.pieces.is_empty()
    }
}

/// The `save` folder. Errors meant for the user come back as messages.
pub struct Store<T = Saved> {
    folder: PathBuf,
    kept: PhantomData<T>,
}

impl Store {
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self::at(folder.into())
    }

    /// The creature to resume on launch, if there still is one.
    pub fn current(&self) -> Result<Option<(u32, Saved)>, String> {
        let pointer = self.folder.join("current.json");
        let id = match storage::read::<u32>(&pointer) {
            Ok(id) => id,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(explain(&pointer, error)),
        };
        if !self.path(id).exists() {
            return Ok(None);
        }
        self.load(id).map(|saved| Some((id, saved)))
    }

    pub fn set_current(&self, id: u32) -> io::Result<()> {
        storage::write(&self.folder.join("current.json"), &id)
    }
}

impl Store<SavedTrack> {
    pub fn tracks(folder: impl Into<PathBuf>) -> Self {
        Self::at(folder.into())
    }
}

impl<T: Stored> Store<T> {
    fn at(folder: PathBuf) -> Self {
        Self {
            folder,
            kept: PhantomData,
        }
    }

    /// The id and name of every readable file, oldest first, and what was
    /// wrong with the others.
    pub fn list(&self) -> (Vec<(u32, String)>, Vec<String>) {
        let mut found = Vec::new();
        let mut problems = Vec::new();
        for (id, path) in self.files() {
            if path
                .extension()
                .is_some_and(|extension| extension == "json")
            {
                match self.load(id) {
                    Ok(saved) => found.push((id, saved.name().to_owned())),
                    Err(problem) => problems.push(problem),
                }
            }
        }
        found.sort_by_key(|&(id, _)| id);
        (found, problems)
    }

    /// An unreadable file is moved aside, so that nothing saves over it.
    pub fn load(&self, id: u32) -> Result<T, String> {
        let path = self.path(id);
        let saved = storage::read::<T>(&path).and_then(|saved| {
            if saved.is_consistent() {
                Ok(saved)
            } else {
                Err(io::ErrorKind::InvalidData.into())
            }
        });
        saved.map_err(|error| explain(&path, error))
    }

    pub fn save(&self, id: u32, saved: &T) -> io::Result<()> {
        storage::write(&self.path(id), saved)
    }

    pub fn delete(&self, id: u32) -> io::Result<()> {
        fs::remove_file(self.path(id))
    }

    /// An id no file uses, including the ones moved aside.
    pub fn free_id(&self) -> u32 {
        self.files().map(|(id, _)| id).max().map_or(1, |id| id + 1)
    }

    fn path(&self, id: u32) -> PathBuf {
        self.folder.join(T::FOLDER).join(format!("{id}.json"))
    }

    fn files(&self) -> impl Iterator<Item = (u32, PathBuf)> {
        fs::read_dir(self.folder.join(T::FOLDER))
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let path = entry.ok()?.path();
                let id = path.file_stem()?.to_str()?.parse().ok()?;
                Some((id, path))
            })
    }
}

fn explain(path: &Path, error: io::Error) -> String {
    if error.kind() == io::ErrorKind::NotFound {
        format!("{} no longer exists", path.display())
    } else {
        storage::set_aside(path, error)
    }
}
