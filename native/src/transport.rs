use std::io::{BufReader, BufWriter, IsTerminal, Read, Stdin, Stdout, Write, stdin, stdout};

use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

pub struct Transport {
    reader: BufReader<Stdin>,
    writer: BufWriter<Stdout>,
}

impl Transport {
    pub fn connect() -> Option<Self> {
        let (stdin, stdout) = (stdin(), stdout());
        (!stdin.is_terminal() && !stdout.is_terminal()).then(|| Self {
            reader: BufReader::new(stdin),
            writer: BufWriter::new(stdout),
        })
    }

    pub fn receive(&mut self) -> Result<Value> {
        let mut length = [0; 4];
        self.reader.read_exact(&mut length)?;
        let length = u32::from_ne_bytes(length);

        let mut message = vec![0; length as usize];
        self.reader.read_exact(&mut message)?;
        let value = serde_json::from_slice(&message)?;

        Ok(value)
    }

    pub fn send(&mut self, data: impl Serialize) -> Result<()> {
        let data = serde_json::to_vec(&data)?;
        self.writer.write_all(&u32::to_ne_bytes(data.len() as _))?;
        self.writer.write_all(&data)?;
        self.writer.flush()?;
        Ok(())
    }
}
