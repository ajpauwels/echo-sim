use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::Path,
    sync::{Arc, Mutex},
};

use nexosim::ports::EventSinkWriter;

use crate::trace_record::TraceRecord;

#[derive(Clone)]
pub struct TraceFile(Arc<Mutex<BufWriter<File>>>);

impl TraceFile {
    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        Ok(Self(Arc::new(Mutex::new(BufWriter::new(File::create(
            path,
        )?)))))
    }

    pub fn flush(&self) -> io::Result<()> {
        self.0.lock().unwrap().flush()
    }
}

impl EventSinkWriter<TraceRecord> for TraceFile {
    fn write(&self, record: TraceRecord) {
        self.0
            .lock()
            .unwrap()
            .write_all(&record.to_bytes())
            .expect("could not write to the trace file");
    }
}
