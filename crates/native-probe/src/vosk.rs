//! Audited development-only adapter to the official Vosk C ABI.
//! The binary library must come from a trusted, explicitly selected vendor directory.
use ada_core::{command::Interpreter, grammar, speech::{Capabilities, Recognizer, SpeechError, Transcript, TranscriptKind}};
use libloading::Library;
use std::{ffi::{CStr, CString, c_char, c_int, c_void}, path::Path, ptr::NonNull};

type NewModel = unsafe extern "C" fn(*const c_char) -> *mut c_void;
type Free = unsafe extern "C" fn(*mut c_void);
type NewRecognizer = unsafe extern "C" fn(*mut c_void, f32) -> *mut c_void;
type NewGrammar = unsafe extern "C" fn(*mut c_void, f32, *const c_char) -> *mut c_void;
type FindWord = unsafe extern "C" fn(*mut c_void, *const c_char) -> c_int;
type Accept = unsafe extern "C" fn(*mut c_void, *const i16, c_int) -> c_int;
type ResultFn = unsafe extern "C" fn(*mut c_void) -> *const c_char;

struct Api {
    model_new: NewModel,
    model_free: Free,
    recognizer_new: NewRecognizer,
    recognizer_new_grm: Option<NewGrammar>,
    find_word: Option<FindWord>,
    recognizer_free: Free,
    accept: Accept,
    result: ResultFn,
    partial: ResultFn,
    final_result: ResultFn,
    reset: Free,
    _lib: Library,
}

fn backend(message: impl std::fmt::Display) -> SpeechError {
    SpeechError::Backend(message.to_string())
}

impl Api {
    fn open(path: &Path) -> Result<Self, SpeechError> {
        let path = path.canonicalize().map_err(backend)?;
        if !path.is_file() {
            return Err(SpeechError::ModelUnavailable);
        }
        // SAFETY: this is an explicit trusted development binary, never a model-package member.
        #[cfg(windows)]
        let lib: Library = unsafe {
            libloading::os::windows::Library::load_with_flags(
                &path,
                0x00000100 | 0x00000800, // DLL_LOAD_DIR | SYSTEM32
            )
        }.map_err(backend)?.into();
        #[cfg(not(windows))]
        let lib = unsafe { Library::new(&path) }.map_err(backend)?;
        // SAFETY: names and types match the official Vosk 0.3.45 C ABI.
        // Function pointers are kept alive by _lib.
        unsafe {
            Ok(Self {
                model_new: *lib.get::<NewModel>(b"vosk_model_new\0").map_err(backend)?,
                model_free: *lib.get::<Free>(b"vosk_model_free\0").map_err(backend)?,
                recognizer_new: *lib.get::<NewRecognizer>(b"vosk_recognizer_new\0").map_err(backend)?,
                recognizer_new_grm: lib.get::<NewGrammar>(b"vosk_recognizer_new_grm\0").ok().map(|f| *f),
                find_word: lib.get::<FindWord>(b"vosk_model_find_word\0").ok().map(|f| *f),
                recognizer_free: *lib.get::<Free>(b"vosk_recognizer_free\0").map_err(backend)?,
                accept: *lib.get::<Accept>(b"vosk_recognizer_accept_waveform_s\0").map_err(backend)?,
                result: *lib.get::<ResultFn>(b"vosk_recognizer_result\0").map_err(backend)?,
                partial: *lib.get::<ResultFn>(b"vosk_recognizer_partial_result\0").map_err(backend)?,
                final_result: *lib.get::<ResultFn>(b"vosk_recognizer_final_result\0").map_err(backend)?,
                reset: *lib.get::<Free>(b"vosk_recognizer_reset\0").map_err(backend)?,
                _lib: lib,
            })
        }
    }
}

pub struct NativeVosk {
    api: Api,
    model: NonNull<c_void>,
    recognizer: NonNull<c_void>,
    rate: u32,
    utterance: u64,
    finished: bool,
    grammar_capable: bool,
}

impl NativeVosk {
    pub fn open(library: &Path, directory: &Path, rate: u32) -> Result<Self, SpeechError> {
        Self::open_mode(library, directory, rate, None)
    }

    pub fn open_mode(library: &Path, directory: &Path, rate: u32, parser: Option<&Interpreter>) -> Result<Self, SpeechError> {
        if !(8_000..=192_000).contains(&rate) {
            return Err(SpeechError::UnsupportedFormat);
        }
        // Vosk's C API takes a UTF-8 byte path; don't silently replace characters.
        let path = directory.to_str().ok_or(SpeechError::ModelUnavailable)?;
        if !directory.is_dir() {
            return Err(SpeechError::ModelUnavailable);
        }
        let dynamic_graph = directory.join("graph/HCLr.fst").is_file() && directory.join("graph/Gr.fst").is_file() && !directory.join("graph/HCLG.fst").exists();
        let path = CString::new(path).map_err(backend)?;
        let api = Api::open(library)?;
        let grammar_capable = dynamic_graph && api.recognizer_new_grm.is_some() && api.find_word.is_some();
        if parser.is_some() && !grammar_capable { return Err(backend("dynamic graph or grammar ABI unavailable; use full graph")); }
        // SAFETY: valid NUL-terminated path, owned model and recognizer handles.
        let model = NonNull::new(unsafe { (api.model_new)(path.as_ptr()) })
            .ok_or(SpeechError::ModelUnavailable)?;
        let result = Self::create_recognizer(&api, model, rate, parser);
        let recognizer = match result {
            Ok(handle) => handle,
            Err(error) => {
                unsafe { (api.model_free)(model.as_ptr()) };
                return Err(error);
            }
        };
        Ok(Self { api, model, recognizer, rate, utterance: 1, finished: false, grammar_capable })
    }

    fn create_recognizer(api: &Api, model: NonNull<c_void>, rate: u32, parser: Option<&Interpreter>) -> Result<NonNull<c_void>, SpeechError> {
        // Build and validate the grammar before entering the native constructor.
        let result = (|| -> Result<*mut c_void, SpeechError> {
            if let Some(parser) = parser {
                let find = api.find_word.ok_or_else(|| backend("word lookup unavailable"))?;
                let known = |word: &str| CString::new(word).is_ok_and(|word| unsafe { find(model.as_ptr(), word.as_ptr()) >= 0 });
                if !known("[unk]") { return Err(backend("missing [unk]; use full graph")); }
                let mut plan = grammar::plan(parser, known);
                if !plan.phrases.iter().any(|p| p == "ада стоп") {
                    return Err(backend("required wake/stop tokens missing; use full graph"));
                }
                println!("GRAMMAR supported={} omitted={}", plan.phrases.len(), plan.omitted.len());
                let missing: std::collections::BTreeSet<_> = plan.omitted.values().flatten().collect();
                println!("GRAMMAR missing words: {missing:?}");
                plan.phrases.push("[unk]".into());
                let json = CString::new(serde_json::to_string(&plan.phrases).map_err(backend)?).map_err(backend)?;
                let create = api.recognizer_new_grm.ok_or_else(|| backend("grammar unavailable"))?;
                Ok(unsafe { create(model.as_ptr(), rate as f32, json.as_ptr()) })
            } else {
                Ok(unsafe { (api.recognizer_new)(model.as_ptr(), rate as f32) })
            }
        })();
        result.and_then(|ptr| NonNull::new(ptr).ok_or_else(|| backend("recognizer creation failed")))
    }

    /// Build a replacement before freeing the previous decoder. The acoustic model is shared.
    /// Caller must discard buffered audio and never finalize the old stream.
    pub fn replace_decoder(&mut self, parser: Option<&Interpreter>) -> Result<(), SpeechError> {
        if parser.is_some() && !self.grammar_capable { return Err(backend("dynamic graph unavailable")); }
        let next_id = self.utterance.checked_add(1).ok_or_else(|| backend("utterance counter exhausted"))?;
        let next = Self::create_recognizer(&self.api, self.model, self.rate, parser)?;
        // SAFETY: replacement was successfully created, old handle is uniquely owned.
        unsafe { (self.api.recognizer_free)(self.recognizer.as_ptr()) };
        self.recognizer = next;
        self.utterance = next_id;
        self.finished = false;
        Ok(())
    }

    fn emit(&mut self, kind: TranscriptKind, function: ResultFn) -> Result<Vec<Transcript>, SpeechError> {
        // SAFETY: Vosk owns the result until the next call; copy immediately.
        let result = unsafe { function(self.recognizer.as_ptr()) };
        if result.is_null() {
            return Err(backend("null Vosk result"));
        }
        let bytes = unsafe { CStr::from_ptr(result) }.to_bytes();
        let data: serde_json::Value = serde_json::from_slice(bytes).map_err(backend)?;
        let field = if kind == TranscriptKind::Final { "text" } else { "partial" };
        let text = data.get(field).and_then(|v| v.as_str()).ok_or_else(|| backend("invalid Vosk result"))?.to_owned();
        let utterance = self.utterance;
        if kind == TranscriptKind::Final {
            self.utterance = self.utterance.checked_add(1).ok_or_else(|| backend("utterance counter exhausted"))?;
        }
        Ok(vec![Transcript { utterance, kind, text }])
    }
}

impl Recognizer for NativeVosk {
    fn capabilities(&self) -> Capabilities {
        // A new recognizer is required to switch modes; no mid-utterance mutation.
        Capabilities { streaming: true, dynamic_grammar: self.grammar_capable, vocabulary_lookup: self.api.find_word.is_some() }
    }
    fn sample_rate(&self) -> u32 { self.rate }
    fn accept_pcm(&mut self, mono: &[i16]) -> Result<Vec<Transcript>, SpeechError> {
        if self.finished { return Err(backend("stream finished; reset first")); }
        if mono.is_empty() { return Ok(Vec::new()); }
        let length = c_int::try_from(mono.len()).map_err(backend)?;
        // SAFETY: handle valid, slice contains exactly length samples for duration of call.
        match unsafe { (self.api.accept)(self.recognizer.as_ptr(), mono.as_ptr(), length) } {
            0 => self.emit(TranscriptKind::Partial, self.api.partial),
            1 => self.emit(TranscriptKind::Final, self.api.result),
            _ => Err(backend("Vosk rejected waveform")),
        }
    }
    fn finish(&mut self) -> Result<Vec<Transcript>, SpeechError> {
        if self.finished { return Ok(Vec::new()); }
        self.finished = true;
        self.emit(TranscriptKind::Final, self.api.final_result)
    }
    fn reset(&mut self) -> Result<(), SpeechError> {
        self.utterance = self.utterance.checked_add(1).ok_or_else(|| backend("utterance counter exhausted"))?;
        unsafe { (self.api.reset)(self.recognizer.as_ptr()) };
        self.finished = false;
        Ok(())
    }
}

impl Drop for NativeVosk {
    fn drop(&mut self) {
        // SAFETY: each handle owned once; recognizer must be freed first.
        unsafe {
            (self.api.recognizer_free)(self.recognizer.as_ptr());
            (self.api.model_free)(self.model.as_ptr());
        }
    }
}
