use opendive_core::{ModelError, Sound};
use opendive_model::fakes::FakeTransport;
use opendive_model::{Config, SpeechModel};

fn config(vars: &[(&str, &str)]) -> Config {
    Config::from_env(|name| vars.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned())).unwrap()
}

/// Half a second of quiet.
fn sound() -> Sound {
    Sound::from_microphone(16_000, 1, &[0.0; 8_000])
}

/// Sends the sound to OpenAI once.
fn hear(transport: &FakeTransport) -> Result<String, ModelError> {
    SpeechModel::new(config(&[("OPENAI_API_KEY", "sk-test")]), transport.clone())?.words(&sound())
}

fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

const HEARD: &str = r#"{"text":"turn on dark mode","languages":[{"code":"en"}]}"#;

#[test]
fn the_sound_goes_to_the_speech_address_with_the_key() {
    let transport = FakeTransport::answering(200, HEARD);

    hear(&transport).unwrap();

    let posted = transport.posted();
    assert_eq!(posted.len(), 1);
    assert_eq!(posted[0].url, "https://api.openai.com/v1/audio/transcriptions");
    assert_eq!(posted[0].key.as_deref(), Some("sk-test"));
}

#[test]
fn it_is_sent_as_a_form_with_the_model_and_the_sound_as_a_wav_file() {
    let transport = FakeTransport::answering(200, HEARD);

    hear(&transport).unwrap();

    let posted = &transport.posted()[0];
    let boundary = posted.content_type.strip_prefix("multipart/form-data; boundary=").expect("a form");
    let form = &posted.bytes;
    assert!(form.starts_with(format!("--{boundary}\r\n").as_bytes()));
    assert!(form.ends_with(format!("\r\n--{boundary}--\r\n").as_bytes()));
    assert!(holds(form, b"name=\"model\"\r\n\r\ngpt-transcribe\r\n"));
    assert!(holds(
        form,
        b"name=\"file\"; filename=\"speech.wav\"\r\nContent-Type: audio/wav\r\n\r\nRIFF"
    ));
    assert!(holds(form, &sound().wav()));
}

#[test]
fn the_words_are_the_text_of_the_answer() {
    assert_eq!(hear(&FakeTransport::answering(200, HEARD)).unwrap(), "turn on dark mode");
}

#[test]
fn the_space_around_the_words_is_left_out() {
    assert_eq!(
        hear(&FakeTransport::answering(200, r#"{"text":" open the settings\n"}"#)).unwrap(),
        "open the settings"
    );
}

#[test]
fn sound_with_no_words_in_it_gives_none() {
    assert_eq!(hear(&FakeTransport::answering(200, r#"{"text":""}"#)).unwrap(), "");
}

#[test]
fn openrouter_is_sent_its_own_model_at_its_own_address() {
    let transport = FakeTransport::answering(200, HEARD);

    SpeechModel::new(config(&[("OPENROUTER_API_KEY", "or-test")]), transport.clone())
        .unwrap()
        .words(&sound())
        .unwrap();

    let posted = &transport.posted()[0];
    assert_eq!(posted.url, "https://openrouter.ai/api/v1/audio/transcriptions");
    assert!(holds(&posted.bytes, b"\r\n\r\nopenai/whisper-large-v3\r\n"));
}

#[test]
fn another_server_must_have_its_speech_model_named_before_anything_is_said() {
    let local = config(&[("OPENDIVE_BASE_URL", "http://localhost:8000/v1"), ("OPENDIVE_MODEL", "local-model")]);

    let error = SpeechModel::new(local, FakeTransport::default()).err().unwrap();

    assert_eq!(
        error.to_string(),
        "No model is set up. Set the speech model in OPENDIVE_SPEECH_MODEL."
    );
}

#[test]
fn another_server_is_sent_the_speech_model_that_was_named() {
    let transport = FakeTransport::answering(200, HEARD);
    let local = config(&[
        ("OPENDIVE_BASE_URL", "http://localhost:8000/v1"),
        ("OPENDIVE_MODEL", "local-model"),
        ("OPENDIVE_SPEECH_MODEL", "local-speech"),
    ]);

    SpeechModel::new(local, transport.clone()).unwrap().words(&sound()).unwrap();

    let posted = &transport.posted()[0];
    assert_eq!(posted.url, "http://localhost:8000/v1/audio/transcriptions");
    assert_eq!(posted.key, None);
    assert!(holds(&posted.bytes, b"\r\n\r\nlocal-speech\r\n"));
}

#[test]
fn a_refusal_carries_the_servers_own_message() {
    let refused = r#"{"error":{"message":"Incorrect API key provided.","type":"invalid_request_error"}}"#;

    let error = hear(&FakeTransport::answering(401, refused)).unwrap_err();

    assert_eq!(
        error.to_string(),
        "The model rejected the request (401): Incorrect API key provided."
    );
}

#[test]
fn no_connection_is_reported_as_unreachable() {
    let error = hear(&FakeTransport::failing("the connection was refused")).unwrap_err();

    assert_eq!(error, ModelError::Unreachable("the connection was refused".into()));
}

#[test]
fn an_answer_with_no_text_in_it_cannot_be_read() {
    let error = hear(&FakeTransport::answering(200, r#"{"words":[]}"#)).unwrap_err();

    assert_eq!(error.to_string(), "The model's answer could not be read: {\"words\":[]}");
}

/// Tries a server of the person's own, set up with a speech model.
fn check(transport: &FakeTransport) -> Result<(), ModelError> {
    let local = config(&[
        ("OPENDIVE_BASE_URL", "http://localhost:1234/v1"),
        ("OPENDIVE_MODEL", "local-model"),
        ("OPENDIVE_SPEECH_MODEL", "local-speech"),
    ]);
    SpeechModel::new(local, transport.clone())?.check()
}

#[test]
fn a_server_of_ones_own_has_speech_when_it_writes_down_a_moment_of_quiet() {
    let transport = FakeTransport::answering(200, r#"{"text":""}"#);

    assert_eq!(check(&transport), Ok(()));

    let posted = transport.posted();
    assert_eq!(posted[0].url, "http://localhost:1234/v1/audio/transcriptions");
    assert!(holds(&posted[0].bytes, b"local-speech"));
    assert!(holds(&posted[0].bytes, b"RIFF"));
}

#[test]
fn a_server_with_no_speech_is_said_to_have_none() {
    for (status, body) in [(404, r#"{"error":"Not found"}"#), (200, r#"{"error":"Not found"}"#)] {
        let error = check(&FakeTransport::answering(status, body)).unwrap_err();
        assert_eq!(error, ModelError::NoVoice("Not found".into()));
    }
}

/// A server that reads every request as text, as in issue 36: it refuses the sound too.
#[test]
fn a_server_that_refuses_the_sound_is_said_to_have_no_speech() {
    let refused = r#"{"error":{"message":"'utf-8' codec can't decode byte 0x8b in position 243: invalid start byte"}}"#;

    let error = check(&FakeTransport::answering(400, refused)).unwrap_err();

    assert!(matches!(error, ModelError::NoVoice(message) if message.contains("utf-8")));
}

#[test]
fn a_server_whose_answer_holds_no_words_is_said_to_have_no_speech() {
    let error = check(&FakeTransport::answering(200, r#"{"choices":[]}"#)).unwrap_err();

    assert_eq!(error, ModelError::NoVoice(r#"{"choices":[]}"#.into()));
}

#[test]
fn a_server_that_wants_a_key_says_so_before_anyone_speaks() {
    let error = check(&FakeTransport::answering(401, r#"{"error":"Invalid key"}"#)).unwrap_err();

    assert!(matches!(error, ModelError::Refused { status: 401, .. }));
}

#[test]
fn a_known_provider_is_not_tried_first() {
    let transport = FakeTransport::default();

    SpeechModel::new(config(&[("OPENAI_API_KEY", "sk-test")]), transport.clone())
        .unwrap()
        .check()
        .unwrap();

    assert_eq!(transport.posted(), []);
}
