//! Transcripción local: pasa a texto la voz de una grabación con whisper.cpp,
//! que corre como sidecar. El audio no sale de la computadora; solo se baja el
//! modelo de voz la primera vez.
//!
//! El resultado queda en la carpeta de la grabación: `transcript.json` (para los
//! subtítulos y el conector de Claude), `transcript.srt` y `transcript.txt`.

use crate::ffmpeg;
use crate::mcp::{self, Rec, Seg};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MODEL: &str = "ggml-small-q5_1.bin";
const MODEL_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-small-q5_1.bin";
const MODEL_SIZE: u64 = 190_085_487;
const MODEL_SHA256: &str = "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb";
/// Largo máximo de cada tramo: entra en dos renglones de un subtítulo vertical.
const MAX_CHARS: &str = "42";
const CANCELLED: &str = "Transcripción cancelada.";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transcript {
    pub version: u32,
    pub language: String,
    /// mic | system | both
    pub audio: String,
    pub model: String,
    /// Tiempos en segundos de la grabación original.
    pub segments: Vec<Line>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Progress {
    pub dir: String,
    /// downloading | preparing | transcribing | done | failed | cancelled
    pub state: &'static str,
    pub percent: u32,
    pub error: Option<String>,
}

pub struct Options {
    /// Código de idioma (es, en…) o "auto".
    pub language: String,
    /// "mic", "system", "both" o vacío: micrófono y, si no hay, el sistema.
    pub audio: String,
}

impl Default for Options {
    fn default() -> Self {
        Options { language: "auto".into(), audio: String::new() }
    }
}

pub struct Job {
    progress: Mutex<Progress>,
    child: Mutex<Option<Child>>,
    cancelled: AtomicBool,
}

impl Job {
    pub fn progress(&self) -> Progress {
        self.progress.lock().unwrap().clone()
    }

    pub fn running(&self) -> bool {
        !matches!(self.progress().state, "done" | "failed" | "cancelled")
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Some(c) = self.child.lock().unwrap().as_mut() {
            let _ = c.kill();
        }
    }

    fn set(&self, state: &'static str, percent: u32) {
        let mut p = self.progress.lock().unwrap();
        p.state = state;
        p.percent = percent.min(100);
    }

    fn check(&self) -> Result<(), String> {
        if self.cancelled.load(Ordering::SeqCst) {
            Err(CANCELLED.into())
        } else {
            Ok(())
        }
    }
}

// ---------- Modelo ----------

fn models_dir() -> Result<PathBuf, String> {
    // DUALREC_MODELS_DIR permite usar otra carpeta en las pruebas.
    let base = match std::env::var_os("DUALREC_MODELS_DIR") {
        Some(d) => PathBuf::from(d),
        None => dirs::data_local_dir()
            .ok_or("No encontré la carpeta de datos del usuario.")?
            .join("com.malkadigital.dualrec")
            .join("models"),
    };
    std::fs::create_dir_all(&base).map_err(|e| format!("No se pudo crear la carpeta {}: {e}", base.display()))?;
    Ok(base)
}

/// El modelo se verifica al bajarlo; después alcanza con mirar el tamaño.
pub fn model_ready() -> bool {
    models_dir().is_ok_and(|d| std::fs::metadata(d.join(MODEL)).is_ok_and(|m| m.len() == MODEL_SIZE))
}

pub fn model_mb() -> u64 {
    MODEL_SIZE / 1_000_000
}

fn download_model(job: &Job, dir: &Path) -> Result<(), String> {
    job.set("downloading", 0);
    let part = dir.join(format!("{MODEL}.{}.part", std::process::id()));
    let res = fetch(job, &part).and_then(|_| {
        std::fs::rename(&part, dir.join(MODEL)).map_err(|e| format!("No se pudo guardar el modelo de voz: {e}"))
    });
    if res.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    res
}

fn fetch(job: &Job, part: &Path) -> Result<(), String> {
    let offline =
        |e: String| format!("No se pudo descargar el modelo de voz. Revisá la conexión y volvé a intentar ({e}).");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(30))
        .build();
    let resp = agent.get(MODEL_URL).call().map_err(|e| offline(e.to_string()))?;
    // Nunca se lee más que el tamaño esperado.
    let mut body = resp.into_reader().take(MODEL_SIZE + 1);
    let mut file = std::fs::File::create(part).map_err(|e| format!("No se pudo guardar el modelo de voz: {e}"))?;
    let mut hash = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut done = 0u64;
    loop {
        job.check()?;
        let n = body.read(&mut buf).map_err(|e| offline(e.to_string()))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("No se pudo guardar el modelo de voz: {e}"))?;
        hash.update(&buf[..n]);
        done += n as u64;
        job.set("downloading", (done * 100 / MODEL_SIZE) as u32);
    }
    let sum: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if sum != MODEL_SHA256 {
        return Err("El modelo de voz llegó incompleto o dañado. Volvé a intentar.".into());
    }
    Ok(())
}

// ---------- Transcripción ----------

fn cpu_ok() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::is_x86_feature_detected!("avx2")
            && std::is_x86_feature_detected!("fma")
            && std::is_x86_feature_detected!("f16c")
            && std::is_x86_feature_detected!("bmi2")
    }
    #[cfg(not(target_arch = "x86_64"))]
    true
}

/// Empieza a transcribir en segundo plano. Si falta el modelo, primero lo baja.
pub fn spawn(rec: Rec, opts: Options) -> Arc<Job> {
    let job = Arc::new(Job {
        progress: Mutex::new(Progress {
            dir: rec.dir.to_string_lossy().into_owned(),
            state: "preparing",
            percent: 0,
            error: None,
        }),
        child: Mutex::new(None),
        cancelled: AtomicBool::new(false),
    });
    let worker = job.clone();
    std::thread::spawn(move || {
        let res = run(&worker, &rec, &opts);
        let mut p = worker.progress.lock().unwrap();
        match res {
            Ok(()) => (p.state, p.percent) = ("done", 100),
            Err(_) if worker.cancelled.load(Ordering::SeqCst) => p.state = "cancelled",
            Err(e) => (p.state, p.error) = ("failed", Some(e)),
        }
    });
    job
}

/// Archivos temporales que se borran al terminar, salga bien o mal.
struct Temp(Vec<PathBuf>);

impl Drop for Temp {
    fn drop(&mut self) {
        for p in &self.0 {
            let _ = std::fs::remove_file(p);
        }
    }
}

fn run(job: &Job, rec: &Rec, opts: &Options) -> Result<(), String> {
    if !cpu_ok() {
        return Err("El procesador de esta computadora es muy antiguo para transcribir (necesita AVX2).".into());
    }
    let (audio, inputs) = pick_audio(rec, &opts.audio)?;
    let dir = models_dir()?;
    if !model_ready() {
        download_model(job, &dir)?;
    }
    job.set("preparing", 0);

    // Whisper recibe nombres relativos a su carpeta de trabajo: así no importa
    // si las rutas del usuario tienen acentos.
    static N: AtomicU32 = AtomicU32::new(0);
    let name = format!("tmp-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed));
    let wav = dir.join(format!("{name}.wav"));
    let out = dir.join(format!("{name}.json"));
    let _temp = Temp(vec![wav.clone(), out.clone()]);

    let dur = rec.duration();
    extract(&inputs, 0.0, &wav)?;
    let speech = mcp::speech_in(&wav, dur, -50.0)?;
    let Some(first) = speech.first() else {
        return Err("No se detectó voz en esta grabación.".into());
    };
    // El idioma se detecta con los primeros 30 segundos: se saltea el silencio inicial.
    let mut offset = (first.0 - 0.3).max(0.0);
    if offset > 1.0 {
        extract(&inputs, offset, &wav)?;
    } else {
        offset = 0.0;
    }
    job.check()?;
    whisper(job, &dir, &name, &opts.language)?;

    let raw = std::fs::read(&out).map_err(|e| format!("No se pudo leer la transcripción: {e}"))?;
    let (language, lines) = parse(&String::from_utf8_lossy(&raw), offset, dur)?;
    let segments = clean(lines, &speech);
    if segments.is_empty() {
        return Err("No se detectó voz en esta grabación.".into());
    }
    save(&rec.dir, &Transcript { version: 1, language, audio, model: MODEL.into(), segments })
}

fn pick_audio(rec: &Rec, wanted: &str) -> Result<(String, Vec<PathBuf>), String> {
    let (kind, files) = match (wanted, rec.track("mic"), rec.track("system")) {
        ("both", Some(m), Some(s)) => ("both", vec![m, s]),
        ("system", _, Some(s)) => ("system", vec![s]),
        ("system", _, None) => return Err("La grabación no tiene audio del sistema.".into()),
        (_, Some(m), _) => ("mic", vec![m]),
        (_, None, Some(s)) => ("system", vec![s]),
        _ => return Err("La grabación no tiene audio para transcribir.".into()),
    };
    Ok((kind.into(), files))
}

/// Deja el audio como lo pide Whisper: WAV mono de 16 kHz.
fn extract(inputs: &[PathBuf], from: f64, wav: &Path) -> Result<(), String> {
    let mut args: Vec<String> = ["-y", "-hide_banner", "-loglevel", "error"].map(String::from).to_vec();
    for p in inputs {
        args.extend(["-ss".into(), format!("{from:.3}"), "-i".into(), p.to_string_lossy().into_owned()]);
    }
    if inputs.len() > 1 {
        args.extend(["-filter_complex".into(), format!("amix=inputs={}:normalize=0:duration=longest", inputs.len())]);
    }
    args.extend(["-vn", "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le"].map(String::from));
    args.push(wav.to_string_lossy().into_owned());
    let out = mcp::ff_output(&args, None)?;
    if out.status.success() {
        return Ok(());
    }
    let log = String::from_utf8_lossy(&out.stderr);
    Err(format!("No se pudo leer el audio de la grabación: {}", log.lines().last().unwrap_or_default()))
}

fn whisper(job: &Job, dir: &Path, name: &str, language: &str) -> Result<(), String> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get() / 2).clamp(1, 8);
    let mut cmd = Command::new(ffmpeg::sidecar("whisper"));
    cmd.current_dir(dir)
        .args(["-m", MODEL, "-f", &format!("{name}.wav"), "-of", name, "-oj", "-l", language])
        // Tramos cortos, sin partir palabras, y sin arrastrar contexto: evita que
        // repita frases en bucle cuando hay silencios largos.
        .args(["-ml", MAX_CHARS, "-sow", "-mc", "0", "-sns", "-pp", "-t", &threads.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Sin consola y con prioridad baja: se puede seguir usando la compu.
        cmd.creation_flags(0x0800_0000 | 0x0000_4000);
    }
    job.set("transcribing", 0);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("No se encontró el motor de transcripción. Reinstalá Dualrec ({e})."))?;
    let stderr = child.stderr.take().expect("stderr en pipe");
    *job.child.lock().unwrap() = Some(child);
    if job.check().is_err() {
        job.cancel(); // se canceló justo mientras arrancaba
    }
    let mut last = String::new();
    for line in BufReader::new(stderr).split(b'\n').map_while(Result::ok) {
        let line = String::from_utf8_lossy(&line).trim().to_string();
        if let Some(p) = progress_of(&line) {
            job.set("transcribing", p.min(99));
        } else if !line.is_empty() {
            last = line;
        }
    }
    let mut child = job.child.lock().unwrap().take().expect("proceso en curso");
    let status = child.wait().map_err(|e| e.to_string())?;
    job.check()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("La transcripción falló: {last}"))
    }
}

fn progress_of(line: &str) -> Option<u32> {
    line.split_once("progress =")?.1.trim().trim_end_matches('%').parse().ok()
}

// ---------- Resultado ----------

/// Lee el JSON de whisper-cli y pasa los tiempos a segundos de la grabación.
fn parse(raw: &str, offset: f64, dur: f64) -> Result<(String, Vec<Line>), String> {
    let v: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("No se pudo leer la transcripción: {e}"))?;
    let lang = v["result"]["language"].as_str().unwrap_or("").to_string();
    let lines = v["transcription"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let at = |k: &str| Some((s["offsets"][k].as_f64()? / 1000.0 + offset).clamp(0.0, dur));
            Some(Line { start: at("from")?, end: at("to")?, text: s["text"].as_str()?.trim().to_string() })
        })
        .collect();
    Ok((lang, lines))
}

/// Saca lo que no es voz: rótulos como "[Música]" y frases que Whisper inventa
/// en los silencios.
fn clean(lines: Vec<Line>, speech: &[Seg]) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    for l in lines {
        let label = [('[', ']'), ('(', ')'), ('*', '*'), ('♪', '♪')]
            .iter()
            .any(|(a, b)| l.text.starts_with(*a) && l.text.ends_with(*b));
        if label || !l.text.chars().any(char::is_alphanumeric) {
            continue;
        }
        let len = l.end - l.start;
        let voiced: f64 = speech.iter().map(|s| (l.end.min(s.1) - l.start.max(s.0)).max(0.0)).sum();
        if len > 0.0 && voiced >= len * 0.25 {
            out.push(l);
        } else if let Some(p) = out.last_mut() {
            // Whisper a veces ubica el final de una frase un poco después de la voz.
            // Si completa la línea anterior no es un invento: se suma a esa línea.
            if !ends_sentence(&p.text) && l.start - p.end < 0.3 {
                p.text.push(' ');
                p.text.push_str(&l.text);
            }
        }
    }
    // Una palabra suelta al final de una frase dura lo suficiente para leerse.
    for i in 0..out.len() {
        let next = out.get(i + 1).map_or(f64::MAX, |n| n.start);
        out[i].end = out[i].end.max((out[i].start + 0.8).min(next));
    }
    out
}

fn clock(t: f64, ms: bool) -> String {
    let total = (t.max(0.0) * 1000.0).round() as u64;
    let (h, m, s) = (total / 3_600_000, total / 60_000 % 60, total / 1000 % 60);
    if ms {
        format!("{h:02}:{m:02}:{s:02},{:03}", total % 1000)
    } else {
        format!("{h:02}:{m:02}:{s:02}")
    }
}

fn to_srt(lines: &[Line]) -> String {
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| format!("{}\n{} --> {}\n{}\n\n", i + 1, clock(l.start, true), clock(l.end, true), l.text))
        .collect()
}

fn ends_sentence(text: &str) -> bool {
    text.ends_with(['.', '?', '!', '…'])
}

/// Une los tramos cortos en frases, para leerlos de corrido.
pub fn sentences(lines: &[Line]) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    for l in lines {
        match out.last_mut() {
            Some(p) if !ends_sentence(&p.text) && l.start - p.end < 1.5 && p.text.len() < 400 => {
                p.text.push(' ');
                p.text.push_str(&l.text);
                p.end = l.end;
            }
            _ => out.push(l.clone()),
        }
    }
    out
}

fn save(dir: &Path, t: &Transcript) -> Result<(), String> {
    let txt: String =
        sentences(&t.segments).iter().map(|l| format!("[{}] {}\r\n", clock(l.start, false), l.text)).collect();
    let json = serde_json::to_vec_pretty(t).map_err(|e| e.to_string())?;
    // El JSON va último: es el que indica que la transcripción está completa.
    let files = [
        ("transcript.txt", txt.into_bytes()),
        ("transcript.srt", to_srt(&t.segments).into_bytes()),
        ("transcript.json", json),
    ];
    for (file, data) in files {
        let tmp = dir.join(format!("{file}.tmp"));
        std::fs::write(&tmp, data)
            .and_then(|_| std::fs::rename(&tmp, dir.join(file)))
            .map_err(|e| format!("No se pudo guardar {file}: {e}"))?;
    }
    Ok(())
}

pub fn load(dir: &Path) -> Option<Transcript> {
    serde_json::from_slice(&std::fs::read(dir.join("transcript.json")).ok()?).ok()
}

pub fn exists(dir: &Path) -> bool {
    dir.join("transcript.json").is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(start: f64, end: f64, text: &str) -> Line {
        Line { start, end, text: text.into() }
    }

    #[test]
    fn reads_whisper_json_with_offset() {
        let raw = r#"{"result":{"language":"es"},"transcription":[{"offsets":{"from":500,"to":2000},"text":" Hola, ¿qué tal?"}]}"#;
        let (lang, lines) = parse(raw, 10.0, 11.5).unwrap();
        assert_eq!(lang, "es");
        assert_eq!(lines, vec![l(10.5, 11.5, "Hola, ¿qué tal?")]); // recortado a la duración
        assert!(parse("{ roto", 0.0, 1.0).is_err());
    }

    #[test]
    fn drops_labels_and_text_invented_in_silence() {
        let lines = vec![
            l(0.0, 2.0, "Hola a todos"),
            l(2.0, 3.0, "[Música]"),
            l(3.0, 3.5, "..."),
            l(20.0, 25.0, "Gracias por ver el video"),
        ];
        assert_eq!(clean(lines, &[(0.0, 4.0)]), vec![l(0.0, 2.0, "Hola a todos")]);
    }

    #[test]
    fn keeps_the_end_of_a_sentence_placed_after_the_voice() {
        let lines = vec![
            l(34.7, 39.56, "Depende de cuántos"),
            l(39.56, 41.06, "compran."),
            l(41.06, 44.0, "Gracias por ver el video."),
        ];
        assert_eq!(clean(lines, &[(35.5, 39.25)]), vec![l(34.7, 39.56, "Depende de cuántos compran.")]);
    }

    #[test]
    fn short_lines_stay_long_enough_to_read() {
        let out = clean(vec![l(0.0, 0.2, "Sí."), l(0.5, 2.0, "Claro que sí"), l(2.0, 2.2, "bueno.")], &[(0.0, 3.0)]);
        assert_eq!(out, vec![l(0.0, 0.5, "Sí."), l(0.5, 2.0, "Claro que sí"), l(2.0, 2.8, "bueno.")]);
    }

    #[test]
    fn joins_short_lines_into_sentences() {
        let s = sentences(&[
            l(0.0, 1.0, "El error más común"),
            l(1.0, 2.0, "es no probar."),
            l(2.0, 3.0, "Segundo tema"),
            l(9.0, 10.0, "después de una pausa"),
        ]);
        assert_eq!(
            s,
            vec![
                l(0.0, 2.0, "El error más común es no probar."),
                l(2.0, 3.0, "Segundo tema"),
                l(9.0, 10.0, "después de una pausa"),
            ]
        );
    }

    #[test]
    fn writes_srt_times_and_reads_progress() {
        assert_eq!(to_srt(&[l(3661.25, 3662.0, "Hola")]), "1\n01:01:01,250 --> 01:01:02,000\nHola\n\n");
        assert_eq!(progress_of("whisper_print_progress_callback: progress =  45%"), Some(45));
        assert_eq!(progress_of("otra línea"), None);
    }

    /// Con el modelo y una grabación reales:
    /// DUALREC_MODELS_DIR=… DUALREC_TEST_REC=… cargo test -- --ignored cancel
    #[test]
    #[ignore]
    fn cancel_stops_the_engine_and_cleans_up() {
        let rec = Rec::open(Path::new(&std::env::var("DUALREC_TEST_REC").unwrap())).unwrap();
        let job = spawn(rec, Options::default());
        while job.progress().state != "transcribing" {
            assert!(job.running(), "{:?}", job.progress());
            std::thread::sleep(Duration::from_millis(50));
        }
        std::thread::sleep(Duration::from_millis(1500));
        job.cancel();
        std::thread::sleep(Duration::from_millis(1500));
        assert_eq!(job.progress().state, "cancelled");
        let left = std::fs::read_dir(models_dir().unwrap()).unwrap().flatten();
        assert!(!left.into_iter().any(|e| e.file_name().to_string_lossy().starts_with("tmp-")));
    }
}
