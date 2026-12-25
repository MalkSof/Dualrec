//! Audio con cpal: micrófono (entrada) y audio del sistema (WASAPI loopback,
//! que cpal activa al abrir un stream de entrada sobre un dispositivo de salida).

use anyhow::{anyhow, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;
use crossbeam_channel::Sender;
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

fn device_name(d: &cpal::Device) -> Option<String> {
    d.description().ok().map(|x| x.name().to_string())
}

pub fn list_inputs() -> Vec<String> {
    cpal::default_host()
        .input_devices()
        .map(|it| it.filter_map(|d| device_name(&d)).collect())
        .unwrap_or_default()
}

pub fn default_input_name() -> Option<String> {
    cpal::default_host()
        .default_input_device()
        .and_then(|d| device_name(&d))
}

pub fn default_output_name() -> Option<String> {
    cpal::default_host()
        .default_output_device()
        .and_then(|d| device_name(&d))
}

#[derive(Clone, Debug)]
pub enum AudioSource {
    /// Micrófono por nombre; `None` usa el predeterminado.
    Input(Option<String>),
    /// Lo que suena por la salida predeterminada.
    SystemLoopback,
}

/// Por debajo de este pico (unos -54 dB) se considera que no llega sonido: un
/// micrófono prendido capta más que eso aunque nadie hable.
const SILENCE_PEAK: f32 = 0.002;

/// Nivel de una fuente de audio, compartido entre el hilo de captura y la interfaz.
struct Meter {
    /// Pico reciente (0..1) como bits de f32. Uno por lector: leer lo reinicia.
    main: AtomicU32,
    bar: AtomicU32,
    opened: Instant,
    /// Último momento con sonido, en ms desde `opened`.
    last_sound_ms: AtomicU64,
}

impl Meter {
    fn new() -> Self {
        Self {
            main: AtomicU32::new(0),
            bar: AtomicU32::new(0),
            opened: Instant::now(),
            last_sound_ms: AtomicU64::new(0),
        }
    }

    fn push(&self, max: f32) {
        for peak in [&self.main, &self.bar] {
            if max > f32::from_bits(peak.load(Ordering::Relaxed)) {
                peak.store(max.to_bits(), Ordering::Relaxed);
            }
        }
        if max > SILENCE_PEAK {
            self.last_sound_ms.store(self.now_ms(), Ordering::Relaxed);
        }
    }

    fn now_ms(&self) -> u64 {
        self.opened.elapsed().as_millis() as u64
    }

    fn silent_ms(&self) -> u64 {
        self.now_ms().saturating_sub(self.last_sound_ms.load(Ordering::Relaxed))
    }
}

type Sink = Arc<Mutex<Option<Sender<Vec<f32>>>>>;

pub struct AudioCapture {
    pub name: String,
    pub rate: u32,
    pub channels: u16,
    meter: Arc<Meter>,
    sink: Sink,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl AudioCapture {
    pub fn open(source: AudioSource) -> Result<Self> {
        let meter = Arc::new(Meter::new());
        let sink: Sink = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let (ready_tx, ready_rx) = crossbeam_channel::bounded::<Result<(String, u32, u16)>>(1);
        let (meter_t, sink_t, stop_t) = (meter.clone(), sink.clone(), stop.clone());

        // El stream de cpal no es `Send`: vive entero dentro de este hilo.
        let thread = std::thread::Builder::new()
            .name("dualrec-audio".into())
            .spawn(move || {
                let built = build_stream(&source, meter_t, sink_t);
                let stream = match built {
                    Ok((stream, name, rate, channels)) => {
                        let _ = ready_tx.send(Ok((name, rate, channels)));
                        stream
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                        return;
                    }
                };
                while !stop_t.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(50));
                }
                drop(stream);
            })?;

        match ready_rx.recv_timeout(Duration::from_secs(8)) {
            Ok(Ok((name, rate, channels))) => Ok(Self {
                name,
                rate,
                channels,
                meter,
                sink,
                stop,
                thread: Some(thread),
            }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => {
                stop.store(true, Ordering::SeqCst);
                Err(anyhow!("El dispositivo de audio no respondió a tiempo."))
            }
        }
    }

    /// Empieza a enviar los bloques de audio (f32 intercalado) a `tx`.
    pub fn attach(&self, tx: Sender<Vec<f32>>) {
        *self.sink.lock() = Some(tx);
    }

    pub fn detach(&self) {
        *self.sink.lock() = None;
    }

    /// Devuelve el pico acumulado desde la última lectura y lo reinicia.
    pub fn take_peak(&self) -> f32 {
        f32::from_bits(self.meter.main.swap(0, Ordering::Relaxed))
    }

    /// Igual que `take_peak`, para la barra flotante (cada ventana lee el suyo).
    pub fn take_bar_peak(&self) -> f32 {
        f32::from_bits(self.meter.bar.swap(0, Ordering::Relaxed))
    }

    /// Cuánto hace que no llega sonido (también cuenta si el dispositivo dejó de entregar).
    pub fn silent_ms(&self) -> u64 {
        self.meter.silent_ms()
    }
}

impl Drop for AudioCapture {
    fn drop(&mut self) {
        self.detach();
        self.stop.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn deliver(data: &[f32], meter: &Meter, sink: &Sink) {
    let mut max = 0f32;
    for s in data {
        let a = s.abs();
        if a > max {
            max = a;
        }
    }
    meter.push(max);
    if let Some(tx) = sink.lock().as_ref() {
        let _ = tx.try_send(data.to_vec());
    }
}

fn build_stream(
    source: &AudioSource,
    meter: Arc<Meter>,
    sink: Sink,
) -> Result<(cpal::Stream, String, u32, u16)> {
    let host = cpal::default_host();
    let (device, supported) = match source {
        AudioSource::Input(wanted) => {
            let device = match wanted {
                Some(name) => host
                    .input_devices()
                    .map_err(|e| anyhow!("No se pudieron listar los micrófonos: {e}"))?
                    .find(|d| device_name(d).as_deref() == Some(name.as_str()))
                    .or_else(|| host.default_input_device()),
                None => host.default_input_device(),
            }
            .ok_or_else(|| anyhow!("No hay ningún micrófono conectado."))?;
            let cfg = device.default_input_config().map_err(|e| {
                anyhow!(
                    "No se pudo abrir el micrófono ({e}). Revisá Configuración → Privacidad y \
                     seguridad → Micrófono."
                )
            })?;
            (device, cfg)
        }
        AudioSource::SystemLoopback => {
            let device = host
                .default_output_device()
                .ok_or_else(|| anyhow!("No hay un dispositivo de salida de audio."))?;
            let cfg = device
                .default_output_config()
                .map_err(|e| anyhow!("No se pudo leer el audio del sistema: {e}"))?;
            (device, cfg)
        }
    };

    let name = device_name(&device).unwrap_or_else(|| "Audio".into());
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let rate: u32 = config.sample_rate;
    let channels = config.channels;
    let on_error = |e| eprintln!("[dualrec] error de audio: {e}");

    let stream = match format {
        SampleFormat::F32 => device.build_input_stream(
            config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| deliver(data, &meter, &sink),
            on_error,
            None,
        ),
        SampleFormat::I16 => {
            let mut buf: Vec<f32> = Vec::new();
            device.build_input_stream(
                config,
                move |data: &[i16], _: &cpal::InputCallbackInfo| {
                    buf.clear();
                    buf.extend(data.iter().map(|s| *s as f32 / 32768.0));
                    deliver(&buf, &meter, &sink);
                },
                on_error,
                None,
            )
        }
        other => return Err(anyhow!("Formato de audio no soportado: {other:?}")),
    }
    .map_err(|e| anyhow!("No se pudo abrir el audio de «{name}»: {e}"))?;

    stream
        .play()
        .map_err(|e| anyhow!("No se pudo iniciar el audio de «{name}»: {e}"))?;
    Ok((stream, name, rate, channels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_window_reads_its_own_peak() {
        let m = Meter::new();
        m.push(0.5);
        m.push(0.2);
        assert_eq!(f32::from_bits(m.main.swap(0, Ordering::Relaxed)), 0.5);
        assert_eq!(f32::from_bits(m.bar.load(Ordering::Relaxed)), 0.5);
    }

    #[test]
    fn only_real_sound_resets_the_silence() {
        let m = Meter::new();
        std::thread::sleep(Duration::from_millis(40));
        m.push(0.0005);
        assert!(m.silent_ms() >= 40);
        m.push(0.1);
        assert!(m.silent_ms() < 40);
    }
}
