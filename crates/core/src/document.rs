use crate::{DocumentUsage, Error};
use loro::{ExportMode, Frontiers, LoroDoc};

const MAX_SNAPSHOT: usize = 2 * 1024 * 1024;
const MAX_TEXT: usize = 256 * 1024;

pub(crate) struct Document(LoroDoc);

impl Document {
    pub fn new() -> Self {
        Self(LoroDoc::new())
    }

    pub fn restore(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > MAX_SNAPSHOT {
            return Err(Error::Limit);
        }
        LoroDoc::from_snapshot(bytes)
            .map(Self)
            .map_err(|_| Error::InvalidSnapshot)
    }

    pub fn contents(&self) -> String {
        self.0.get_text("body").to_string()
    }

    pub fn frontier(&self) -> Frontiers {
        self.0.oplog_frontiers()
    }

    pub fn contents_at(&self, frontier: &Frontiers) -> Result<String, Error> {
        self.0
            .checkout(frontier)
            .map_err(|_| Error::InvalidPending)?;
        Ok(self.contents())
    }

    pub fn usage(&self, snapshot_bytes: usize) -> DocumentUsage {
        DocumentUsage {
            logical_utf8_bytes: self.contents().len(),
            snapshot_bytes,
            retained_operations: self.0.len_ops(),
            frontier: self.0.oplog_frontiers(),
        }
    }

    pub fn replace(&self, value: &str) -> Result<(), Error> {
        if value.len() > MAX_TEXT {
            return Err(Error::Limit);
        }
        let body = self.0.get_text("body");
        body.delete(0, body.len_unicode())
            .map_err(|_| Error::Edit)?;
        body.insert(0, value).map_err(|_| Error::Edit)?;
        Ok(())
    }

    pub fn snapshot(&self) -> Result<Vec<u8>, Error> {
        let bytes = self
            .0
            .export(ExportMode::Snapshot)
            .map_err(|_| Error::Edit)?;
        if bytes.len() > MAX_SNAPSHOT {
            return Err(Error::Limit);
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_edits_survive_snapshot_roundtrip() {
        let doc = Document::new();
        doc.replace("Göteborg 🌲").unwrap();
        let reopened = Document::restore(&doc.snapshot().unwrap()).unwrap();
        assert_eq!(reopened.contents(), "Göteborg 🌲");
        reopened.replace("次").unwrap();
        assert_eq!(reopened.contents(), "次");
    }

    #[test]
    fn refuses_invalid_state_and_oversized_edits() {
        assert!(Document::restore(b"broken").is_err());
        let doc = Document::new();
        doc.replace("saved").unwrap();
        assert!(doc.replace(&"x".repeat(MAX_TEXT + 1)).is_err());
        assert_eq!(doc.contents(), "saved");
    }
}
