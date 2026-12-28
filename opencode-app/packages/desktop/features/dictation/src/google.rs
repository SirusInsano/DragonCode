//! Google Gemini Transcribe 1 dictation: records the default microphone (WASAPI, 16 kHz mono)
//! while the user talks, then uploads one WAV to the Gemini Interactions endpoint and returns
//! the Smart transcript. Runs on its own thread per dictation, like Hex's worker.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use hex_client::{Cmd, Heard, Problem};

/// How often the recording is drained from the microphone.
const PULL_EVERY: Duration = Duration::from_millis(100);

/// A 16 kHz mono 16-bit PCM WAV of the recorded samples.
fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() as u32) * 2;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&16_000u32.to_le_bytes());
    out.extend_from_slice(&32_000u32.to_le_bytes()); // bytes per second
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(windows)]
pub(crate) fn run(key: &str, cmds: &Receiver<Cmd>, heard: &mut dyn FnMut(Heard)) {
    use hex_client::{Mic, TAIL};

    let mic = match Mic::open() {
        Ok(m) => m,
        Err(p) => return heard(Heard::Failed(p)),
    };
    heard(Heard::Ready);
    let mut samples: Vec<f32> = Vec::new();
    loop {
        match cmds.recv_timeout(PULL_EVERY) {
            Ok(Cmd::Stop) => break,
            Ok(Cmd::Cancel) | Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        if let Some(why) = mic.failure() {
            return heard(Heard::Failed(Problem::of(why)));
        }
        samples.extend(mic.take());
    }
    std::thread::sleep(TAIL);
    samples.extend(mic.take());
    drop(mic);
    if key.trim().is_empty() {
        return heard(Heard::Failed(Problem::of("Cole sua API key do Google no botao Google")));
    }
    if samples.is_empty() {
        return heard(Heard::Failed(Problem::of("Google heard nothing")));
    }
    match hex_client::google_transcribe(key, &wav(&samples)) {
        Ok(words) if !words.trim().is_empty() => heard(Heard::Words(words)),
        Ok(_) => heard(Heard::Failed(Problem::of("Google heard nothing"))),
        Err(why) => heard(Heard::Failed(Problem::of(why))),
    }
}

#[cfg(not(windows))]
pub(crate) fn run(_key: &str, _cmds: &Receiver<Cmd>, heard: &mut dyn FnMut(Heard)) {
    heard(Heard::Failed(Problem::of("Google dictation is Windows-only for now")));
}
