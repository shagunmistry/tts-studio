use rodio::{OutputStream, OutputStreamHandle, Sink};

pub struct AudioPlayer {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
}

// Safety: AudioPlayer is only accessed behind a Mutex in AppState,
// ensuring single-threaded access.
unsafe impl Send for AudioPlayer {}
unsafe impl Sync for AudioPlayer {}

impl AudioPlayer {
    pub fn new() -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(e) => {
                eprintln!("Warning: Could not open audio output: {}", e);
                (None, None)
            }
        };
        Self {
            _stream: stream,
            stream_handle: handle,
            sink: None,
        }
    }

    /// Drops whatever is playing and gets ready for new audio.
    pub fn start(&mut self) -> Result<(), String> {
        self.stop();
        let handle = self
            .stream_handle
            .as_ref()
            .ok_or("No audio output available")?;
        let sink = Sink::try_new(handle).map_err(|e| format!("Failed to create sink: {}", e))?;
        self.sink = Some(sink);
        Ok(())
    }

    /// Queues more audio after what is already there.
    pub fn append(&mut self, samples: &[f32], sample_rate: u32) {
        if let Some(sink) = &self.sink {
            sink.append(rodio::buffer::SamplesBuffer::new(1, sample_rate, samples.to_vec()));
        }
    }

    pub fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
    }
}
