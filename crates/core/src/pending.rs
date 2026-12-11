use crate::Error;
use loro::Frontiers;

const VERSION: &[u8] = b"VSP1";
const TOKEN_BYTES: usize = 16;
const MAX_RECORD_BYTES: usize = 256 * 1024;

#[derive(Default)]
pub(crate) struct PendingRevisions(Vec<Frontiers>);

impl PendingRevisions {
    pub fn decode(mut bytes: &[u8], legacy: Frontiers) -> Result<Self, Error> {
        if bytes.len() == TOKEN_BYTES {
            return Ok(Self(vec![legacy]));
        }
        if bytes.len() > MAX_RECORD_BYTES {
            return Err(Error::InvalidPending);
        }
        bytes = bytes.strip_prefix(VERSION).ok_or(Error::InvalidPending)?;
        let (_, mut frames) = bytes
            .split_at_checked(TOKEN_BYTES)
            .ok_or(Error::InvalidPending)?;
        let mut revisions = Vec::new();
        while !frames.is_empty() {
            let (len, rest) = frames
                .split_first_chunk::<2>()
                .ok_or(Error::InvalidPending)?;
            let (encoded, remaining) = rest
                .split_at_checked(u16::from_le_bytes(*len).into())
                .ok_or(Error::InvalidPending)?;
            revisions.push(Frontiers::decode(encoded).map_err(|_| Error::InvalidPending)?);
            frames = remaining;
        }
        if revisions.last() != Some(&legacy) {
            return Err(Error::InvalidPending);
        }
        Ok(Self(revisions))
    }

    pub fn encode(mut self, token: &[u8], frontier: Frontiers) -> Result<Vec<u8>, Error> {
        if self.0.last() != Some(&frontier) {
            self.0.push(frontier);
        }
        let mut bytes = VERSION.to_vec();
        bytes.extend_from_slice(token);
        for frontier in self.0 {
            let encoded = frontier.encode();
            let len = u16::try_from(encoded.len()).map_err(|_| Error::Limit)?;
            if bytes.len() + 2 + encoded.len() > MAX_RECORD_BYTES {
                return Err(Error::Limit);
            }
            bytes.extend_from_slice(&len.to_le_bytes());
            bytes.extend_from_slice(&encoded);
        }
        Ok(bytes)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn get(&self, index: usize) -> Option<&Frontiers> {
        self.0.get(index)
    }
}
