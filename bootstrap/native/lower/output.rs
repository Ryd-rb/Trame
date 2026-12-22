//! Publish only completely lowered Rust. Cargo owns this private output directory.
use std::{
    fmt,
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
};

const BUFFER_BYTES: usize = 16 * 1024;

pub(crate) struct Output {
    // Drop the open file before removing its path, including on unwind.
    writer: BufWriter<File>,
    pending: Pending,
}

struct Pending(Option<PathBuf>);

impl Drop for Pending {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = fs::remove_file(path);
        }
    }
}

impl Output {
    pub(crate) fn create(dir: &Path) -> io::Result<Self> {
        let path = dir.join(format!(".installed-{}.tmp", std::process::id()));
        let file = File::create_new(&path)?;
        Ok(Self {
            writer: BufWriter::with_capacity(BUFFER_BYTES, file),
            pending: Pending(Some(path)),
        })
    }

    pub(crate) fn push_str(&mut self, text: &str) {
        // A build error must keep the original I/O diagnostic, which fmt::Error loses.
        self.writer
            .write_all(text.as_bytes())
            .expect("write generated Rust");
    }

    #[cfg(test)]
    pub(crate) fn buffer_capacity(&self) -> usize {
        self.writer.capacity()
    }

    pub(crate) fn finish(mut self) -> io::Result<()> {
        self.writer.flush()?;
        drop(self.writer);
        let path = self.pending.0.as_ref().unwrap();
        fs::rename(path, path.with_file_name("installed.rs"))?;
        self.pending.0 = None;
        Ok(())
    }
}

impl fmt::Write for Output {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.push_str(text);
        Ok(())
    }
}
