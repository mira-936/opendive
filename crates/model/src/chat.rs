//! One question to a chat endpoint: the instructions, what has happened so far, and the picture.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use opendive_core::prompt::{instructions, question};
use opendive_core::{Ask, Frame, Model, ModelError, Scale};
use serde_json::{Value, json};

use crate::config::Config;
use crate::spent::{OnSpent, Spent};
use crate::transport::{HttpTransport, JSON, Transport};

/// How finely the picture is kept, from 1 to 100. Small text must stay readable.
const PICTURE_QUALITY: u8 = 85;

pub struct ChatModel<T = HttpTransport> {
    config: Config,
    transport: T,
    on_spent: OnSpent,
}

impl ChatModel<HttpTransport> {
    /// A model reached over the real network.
    pub fn over_http(config: Config) -> Self {
        Self::new(config, HttpTransport::default())
    }
}

impl<T: Transport> ChatModel<T> {
    pub fn new(config: Config, transport: T) -> Self {
        Self {
            config,
            transport,
            on_spent: Box::new(|_| {}),
        }
    }

    /// Calls `on_spent` with what each answer cost, even when its words cannot be used.
    pub fn with_spent(mut self, on_spent: impl Fn(Spent) + Send + 'static) -> Self {
        self.on_spent = Box::new(on_spent);
        self
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    fn body(&self, ask: &Ask<'_>) -> Result<Value, ModelError> {
        Ok(json!({
            "model": self.config.model,
            "messages": [
                { "role": "system", "content": instructions(ask.picture.size(), self.scale()) },
                { "role": "user", "content": [
                    { "type": "text", "text": question(ask.goal, ask.controls, ask.past) },
                    // "high" keeps the picture at its own size, so a pixel the model names is a pixel of it.
                    { "type": "image_url", "image_url": { "url": picture_url(ask.picture)?, "detail": "high" } },
                ] },
            ],
        }))
    }
}

impl<T: Transport> Model for ChatModel<T> {
    fn next(&mut self, ask: &Ask<'_>) -> Result<String, ModelError> {
        let body = self.body(ask)?.to_string();
        let answer = self
            .transport
            .post(&self.config.url, self.config.key(), JSON, body.as_bytes())
            .map_err(ModelError::Unreachable)?;
        let body = answer.json().map_err(sightless)?;
        if let Some(spent) = Spent::on(&body, self.config.provider) {
            (self.on_spent)(spent);
        }
        reply_text(&body).ok_or_else(|| answer.unreadable())
    }

    /// Gemini was taught to point from 0 to 1000, and does so even when it is asked for pixels.
    fn scale(&self) -> Scale {
        if self.config.model.to_ascii_lowercase().contains("gemini") {
            Scale::Thousandths
        } else {
            Scale::Pixels
        }
    }
}

/// The picture as an image URL, which holds the picture itself.
pub(crate) fn picture_url(frame: &Frame) -> Result<String, ModelError> {
    Ok(format!("data:image/jpeg;base64,{}", picture(frame)?))
}

/// The picture as a JPEG, written in base64.
pub(crate) fn picture(frame: &Frame) -> Result<String, ModelError> {
    let jpeg = frame
        .jpeg(PICTURE_QUALITY)
        .map_err(|error| ModelError::Unreadable(error.to_string()))?;
    Ok(STANDARD.encode(jpeg))
}

/// What a refusal means when it is the picture that was refused. Servers have no code for it, only
/// words of their own, so those are kept beside it.
pub(crate) fn sightless(error: ModelError) -> ModelError {
    let ModelError::Refused { message, .. } = &error else {
        return error;
    };
    let words = message.to_lowercase();
    let picture = ["image", "vision", "multimodal", "mmproj"].iter().any(|word| words.contains(word));
    let unable = ["support", "not a multimodal", "at most 0", "missing data", "mmproj"]
        .iter()
        .any(|word| words.contains(word));
    if picture && unable {
        ModelError::Sightless(message.clone())
    } else {
        error
    }
}

/// The text of the first choice: a plain string, or the text parts of a list joined. A model that
/// spent its whole answer on thinking leaves nothing there, which is an empty reply.
fn reply_text(body: &Value) -> Option<String> {
    let message = body.get("choices")?.get(0)?.get("message")?;
    match message.get("content").unwrap_or(&Value::Null) {
        Value::Null => Some(String::new()),
        Value::String(text) => Some(text.clone()),
        Value::Array(parts) => {
            let texts: Vec<&str> = parts.iter().filter_map(|part| part.get("text")?.as_str()).collect();
            (!texts.is_empty()).then(|| texts.join("\n"))
        }
        _ => None,
    }
}
