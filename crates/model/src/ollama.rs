//! Models that run on this computer, through the person's own Ollama.
//!
//! Ollama copies the chat API other servers share, but is asked through its own: only there can a
//! model be told not to think first, and be given room for everything it is sent.

use opendive_core::prompt::{instructions, question};
use opendive_core::{Ask, Model, ModelError, Scale};
use serde::Serialize;
use serde_json::{Value, json};

use crate::chat::{picture, sightless};
use crate::codex::Offered;
use crate::transport::{Answer, HttpTransport, JSON, Transport};

/// Where Ollama listens unless it is told otherwise.
const ADDRESS: &str = "http://127.0.0.1:11434";

/// The tokens a model is given room for: the instructions, a full list of controls, the picture and
/// the turns so far. Ollama's own choice can be half of it, and what does not fit is cut off unsaid.
const ROOM: u32 = 8192;

/// The most tokens of one reply. A few commands are far shorter; a small model can write on forever.
const LONGEST: u32 = 1024;

/// Whether goals can be sent to Ollama, for the settings to show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum State {
    /// Nothing answers where Ollama listens.
    Missing,
    /// Ollama has no model on this computer that can read a picture.
    NoModels,
    /// The models on this computer that can read a picture, the last one changed first.
    Ready {
        models: Vec<Offered>,
    },
    Failed {
        message: String,
    },
}

/// Asks the Ollama on this computer what it has. Nothing is sent to a model.
pub fn state() -> State {
    state_of(&HttpTransport::default())
}

/// The same over any transport.
pub fn state_of(transport: &impl Transport) -> State {
    let Ok(answer) = transport.get(&format!("{ADDRESS}/api/tags")) else {
        return State::Missing;
    };
    let tags = match answer.json() {
        Ok(tags) => tags,
        Err(error) => {
            return State::Failed {
                message: error.to_string(),
            };
        }
    };
    let models: Vec<Offered> = tags["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|model| !is_elsewhere(model))
        .filter_map(|model| model["name"].as_str())
        .filter(|name| reads_pictures(transport, name))
        .map(|name| Offered {
            value: name.to_owned(),
            label: name.to_owned(),
        })
        .collect();
    if models.is_empty() {
        State::NoModels
    } else {
        State::Ready { models }
    }
}

/// Whether the model only looks installed: Ollama also lists models it sends on to its own servers,
/// and a picture of the screen must not go there from a choice that says it stays here.
fn is_elsewhere(model: &Value) -> bool {
    ["remote_host", "remote_model"]
        .iter()
        .any(|name| model[name].as_str().is_some_and(|value| !value.is_empty()))
}

/// Whether Ollama says the model takes pictures. One it says nothing about is let through: an older
/// Ollama does not say, and a model that cannot is found out when it is asked.
fn reads_pictures(transport: &impl Transport, name: &str) -> bool {
    let body = json!({ "model": name }).to_string();
    let shown = transport
        .post(&format!("{ADDRESS}/api/show"), None, JSON, body.as_bytes())
        .ok()
        .and_then(|answer| answer.json().ok());
    match shown.as_ref().and_then(|shown| shown["capabilities"].as_array()) {
        Some(capabilities) => capabilities.iter().any(|capability| capability == "vision"),
        None => true,
    }
}

pub struct OllamaModel<T = HttpTransport> {
    model: String,
    transport: T,
}

impl OllamaModel<HttpTransport> {
    /// A model of the Ollama on this computer.
    pub fn installed(model: String) -> Self {
        Self::new(model, HttpTransport::default())
    }
}

impl<T: Transport> OllamaModel<T> {
    pub fn new(model: String, transport: T) -> Self {
        Self { model, transport }
    }
}

impl<T: Transport> Model for OllamaModel<T> {
    fn next(&mut self, ask: &Ask<'_>) -> Result<String, ModelError> {
        let body = json!({
            "model": self.model,
            "stream": false,
            "think": false,
            "options": { "num_ctx": ROOM, "num_predict": LONGEST },
            "messages": [
                { "role": "system", "content": instructions(ask.picture.size(), Scale::Pixels) },
                { "role": "user", "content": question(ask.goal, ask.controls, ask.past), "images": [picture(ask.picture)?] },
            ],
        });
        let answer: Answer = self
            .transport
            .post(&format!("{ADDRESS}/api/chat"), None, JSON, body.to_string().as_bytes())
            .map_err(|reason| ModelError::Unreachable(format!("{reason} Check that Ollama is running.")))?;
        let body = answer.json().map_err(sightless)?;
        body["message"]["content"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| answer.unreadable())
    }
}
