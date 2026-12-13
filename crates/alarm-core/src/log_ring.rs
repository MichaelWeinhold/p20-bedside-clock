use crate::hardware::{HardwareError, LogStore};
use crate::settings::crc32;
use crate::time::UnixSeconds;

pub const BLOCK_BYTES: usize = 4096;
pub const MAGIC: [u8; 8] = *b"P20CLOG\0";
pub const VERSION: u32 = 1;
pub const HEADER_BYTES: usize = 36;
pub const CRC_BYTES: usize = 4;

const DEVICE: &str = "log ring";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Boot,
    Pstore,
    Kernel,
    Panic,
}

impl Kind {
    #[must_use]
    pub fn code(self) -> u32 {
        match self {
            Self::Boot => 1,
            Self::Pstore => 2,
            Self::Kernel => 3,
            Self::Panic => 4,
        }
    }

    #[must_use]
    pub fn from_code(code: u32) -> Option<Self> {
        match code {
            1 => Some(Self::Boot),
            2 => Some(Self::Pstore),
            3 => Some(Self::Kernel),
            4 => Some(Self::Panic),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub kind: Kind,
    pub sequence: u64,
    pub written: Option<UnixSeconds>,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Head {
    pub block: u64,
    pub sequence: u64,
}

impl Head {
    pub const EMPTY: Self = Self {
        block: 0,
        sequence: 1,
    };
}

fn refused(reason: String) -> HardwareError {
    HardwareError::Failed {
        device: DEVICE,
        reason,
    }
}

#[must_use]
pub fn blocks_for(payload: usize) -> u64 {
    let bytes = HEADER_BYTES + payload + CRC_BYTES;
    u64::try_from(bytes.div_ceil(BLOCK_BYTES)).unwrap_or(u64::MAX)
}

pub fn encode(record: &Record) -> Result<Vec<u8>, HardwareError> {
    let length = u32::try_from(record.text.len())
        .map_err(|_| refused(format!("a payload of {} bytes", record.text.len())))?;
    let seconds = match record.written {
        None => 0,
        Some(UnixSeconds(seconds)) => u64::try_from(seconds)
            .ok()
            .filter(|&seconds| seconds > 0)
            .ok_or_else(|| refused(format!("a write time of {seconds}")))?,
    };
    let end = HEADER_BYTES + record.text.len();
    let total = (end + CRC_BYTES).div_ceil(BLOCK_BYTES) * BLOCK_BYTES;
    let mut bytes = Vec::with_capacity(total);
    bytes.extend_from_slice(&MAGIC);
    bytes.extend_from_slice(&VERSION.to_le_bytes());
    bytes.extend_from_slice(&record.kind.code().to_le_bytes());
    bytes.extend_from_slice(&record.sequence.to_le_bytes());
    bytes.extend_from_slice(&seconds.to_le_bytes());
    bytes.extend_from_slice(&length.to_le_bytes());
    bytes.extend_from_slice(record.text.as_bytes());
    let crc = crc32(&bytes);
    bytes.extend_from_slice(&crc.to_le_bytes());
    bytes.resize(total, 0);
    Ok(bytes)
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn long(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
}

fn payload_length(header: &[u8]) -> Option<usize> {
    if header.get(..8)? != MAGIC || word(header, 8)? != VERSION {
        return None;
    }
    Kind::from_code(word(header, 12)?)?;
    usize::try_from(word(header, 32)?).ok()
}

#[must_use]
pub fn decode(bytes: &[u8]) -> Option<Record> {
    let length = payload_length(bytes)?;
    let end = HEADER_BYTES.checked_add(length)?;
    if crc32(bytes.get(..end)?) != word(bytes, end)? {
        return None;
    }
    let seconds = long(bytes, 24)?;
    let written = if seconds == 0 {
        None
    } else {
        Some(UnixSeconds(i64::try_from(seconds).ok()?))
    };
    Some(Record {
        kind: Kind::from_code(word(bytes, 12)?)?,
        sequence: long(bytes, 16)?,
        written,
        text: String::from_utf8(bytes.get(HEADER_BYTES..end)?.to_vec()).ok()?,
    })
}

fn at(store: &mut impl LogStore, block: u64) -> Result<Option<Record>, HardwareError> {
    let mut first = vec![0; BLOCK_BYTES];
    store.read(block, &mut first)?;
    let Some(length) = payload_length(&first) else {
        return Ok(None);
    };
    let blocks = blocks_for(length);
    if blocks > store.blocks().saturating_sub(block) {
        return Ok(None);
    }
    let mut whole =
        vec![0; usize::try_from(blocks).map_err(|error| refused(error.to_string()))? * BLOCK_BYTES];
    store.read(block, &mut whole)?;
    Ok(decode(&whole))
}

pub fn head(store: &mut impl LogStore) -> Result<Head, HardwareError> {
    let mut newest: Option<Head> = None;
    let mut block = 0;
    while block < store.blocks() {
        match at(store, block)? {
            Some(record) => {
                let after = block + blocks_for(record.text.len());
                match newest {
                    Some(head) if record.sequence < head.sequence => break,
                    _ => {
                        newest = Some(Head {
                            block: after,
                            sequence: record.sequence.saturating_add(1),
                        });
                    }
                }
                block = after;
            }
            None => block += 1,
        }
    }
    Ok(newest.unwrap_or(Head::EMPTY))
}

pub fn append(
    store: &mut impl LogStore,
    head: Head,
    kind: Kind,
    written: Option<UnixSeconds>,
    text: &str,
) -> Result<Head, HardwareError> {
    let blocks = blocks_for(text.len());
    if blocks > store.blocks() {
        return Err(refused(format!("a payload of {} bytes", text.len())));
    }
    let block = if blocks > store.blocks().saturating_sub(head.block) {
        0
    } else {
        head.block
    };
    let bytes = encode(&Record {
        kind,
        sequence: head.sequence,
        written,
        text: text.to_owned(),
    })?;
    store.write(block, &bytes)?;
    let mut back = vec![0; bytes.len()];
    store.read(block, &mut back)?;
    if back != bytes {
        return Err(refused(format!(
            "block {block} read back other than written"
        )));
    }
    Ok(Head {
        block: block + blocks,
        sequence: head.sequence.saturating_add(1),
    })
}

#[must_use]
pub fn records(ring: &[u8]) -> Vec<(u64, Record)> {
    let mut found = Vec::new();
    let mut block = 0_usize;
    while block * BLOCK_BYTES < ring.len() {
        let rest = ring.get(block * BLOCK_BYTES..).unwrap_or_default();
        match decode(rest) {
            Some(record) => {
                let blocks = (HEADER_BYTES + record.text.len() + CRC_BYTES).div_ceil(BLOCK_BYTES);
                found.push((u64::try_from(block).unwrap_or(u64::MAX), record));
                block += blocks;
            }
            None => block += 1,
        }
    }
    found.sort_by_key(|(_, record)| record.sequence);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeRing {
        bytes: Vec<u8>,
        tear_after: Option<usize>,
        broken: bool,
        writes: Vec<u64>,
    }

    impl FakeRing {
        fn new(blocks: usize) -> Self {
            Self {
                bytes: vec![0; blocks * BLOCK_BYTES],
                tear_after: None,
                broken: false,
                writes: Vec::new(),
            }
        }

        fn span(&self, block: u64, length: usize) -> Result<std::ops::Range<usize>, HardwareError> {
            let start =
                usize::try_from(block).map_err(|error| refused(error.to_string()))? * BLOCK_BYTES;
            let end = start + length;
            if end > self.bytes.len() {
                return Err(refused(format!("{end} past the end")));
            }
            Ok(start..end)
        }
    }

    impl LogStore for FakeRing {
        fn blocks(&self) -> u64 {
            u64::try_from(self.bytes.len() / BLOCK_BYTES).unwrap_or(0)
        }

        fn read(&mut self, block: u64, bytes: &mut [u8]) -> Result<(), HardwareError> {
            if self.broken {
                return Err(HardwareError::Absent("reserved9"));
            }
            let span = self.span(block, bytes.len())?;
            bytes.copy_from_slice(&self.bytes[span]);
            Ok(())
        }

        fn write(&mut self, block: u64, bytes: &[u8]) -> Result<(), HardwareError> {
            if self.broken {
                return Err(HardwareError::Absent("reserved9"));
            }
            let span = self.span(block, bytes.len())?;
            let kept = self
                .tear_after
                .take()
                .unwrap_or(bytes.len())
                .min(bytes.len());
            let start = span.start;
            self.bytes[start..start + kept].copy_from_slice(&bytes[..kept]);
            self.writes.push(block);
            Ok(())
        }
    }

    fn texts(ring: &FakeRing) -> Vec<(u64, u64, String)> {
        records(&ring.bytes)
            .into_iter()
            .map(|(block, record)| (block, record.sequence, record.text))
            .collect()
    }

    fn sequences(ring: &FakeRing) -> Vec<(u64, u64)> {
        texts(ring)
            .into_iter()
            .map(|(block, sequence, _)| (block, sequence))
            .collect()
    }

    fn text_of(blocks: usize) -> String {
        "x".repeat(blocks * BLOCK_BYTES - HEADER_BYTES - CRC_BYTES)
    }

    fn record(kind: Kind, sequence: u64, text: String) -> Record {
        Record {
            kind,
            sequence,
            written: None,
            text,
        }
    }

    #[test]
    fn a_record_is_laid_out_as_adr_0019_d2_says() -> Result<(), HardwareError> {
        let bytes = encode(&Record {
            written: Some(UnixSeconds(1_765_600_000)),
            ..record(
                Kind::Kernel,
                7,
                "<3>p20-bedside-clock: failure\n".to_owned(),
            )
        })?;
        assert_eq!(bytes.len(), BLOCK_BYTES);
        assert_eq!(&bytes[..8], b"P20CLOG\0");
        assert_eq!(bytes[8..12], 1_u32.to_le_bytes());
        assert_eq!(bytes[12..16], 3_u32.to_le_bytes());
        assert_eq!(bytes[16..24], 7_u64.to_le_bytes());
        assert_eq!(bytes[24..32], 1_765_600_000_u64.to_le_bytes());
        assert_eq!(bytes[32..36], 30_u32.to_le_bytes());
        assert_eq!(&bytes[36..66], b"<3>p20-bedside-clock: failure\n");
        assert_eq!(bytes[66..70], crc32(&bytes[..66]).to_le_bytes());
        assert!(bytes[70..].iter().all(|&byte| byte == 0));
        Ok(())
    }

    #[test]
    fn the_kinds_have_the_codes_of_d2() {
        let kinds = [Kind::Boot, Kind::Pstore, Kind::Kernel, Kind::Panic];
        assert_eq!(kinds.map(Kind::code), [1, 2, 3, 4]);
        assert!(
            kinds
                .iter()
                .all(|&kind| Kind::from_code(kind.code()) == Some(kind))
        );
        assert_eq!(Kind::from_code(0), None);
        assert_eq!(Kind::from_code(5), None);
    }

    #[test]
    fn an_unread_clock_is_written_as_zero_and_read_as_none() -> Result<(), HardwareError> {
        let boot = record(Kind::Boot, 1, "reboot_reason=AP_S_COLDBOOT".to_owned());
        let bytes = encode(&boot)?;
        assert_eq!(bytes[24..32], [0; 8]);
        assert_eq!(decode(&bytes), Some(boot.clone()));
        for seconds in [0, -1] {
            let before = Record {
                written: Some(UnixSeconds(seconds)),
                ..boot.clone()
            };
            assert!(encode(&before).is_err());
        }
        Ok(())
    }

    #[test]
    fn a_record_runs_on_over_as_many_blocks_as_it_needs() -> Result<(), HardwareError> {
        assert_eq!(blocks_for(0), 1);
        assert_eq!(blocks_for(BLOCK_BYTES - HEADER_BYTES - CRC_BYTES), 1);
        assert_eq!(blocks_for(BLOCK_BYTES - HEADER_BYTES - CRC_BYTES + 1), 2);
        let mut ring = FakeRing::new(8);
        let head = append(&mut ring, Head::EMPTY, Kind::Pstore, None, &text_of(3))?;
        assert_eq!(
            head,
            Head {
                block: 3,
                sequence: 2
            }
        );
        let head = append(&mut ring, head, Kind::Boot, None, "short")?;
        assert_eq!(
            head,
            Head {
                block: 4,
                sequence: 3
            }
        );
        assert_eq!(texts(&ring)[1], (3, 2, "short".to_owned()));
        let padding = 3 * BLOCK_BYTES + HEADER_BYTES + 5 + CRC_BYTES;
        assert!(ring.bytes[padding..].iter().all(|&byte| byte == 0));
        Ok(())
    }

    #[test]
    fn an_all_zero_ring_is_empty() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(16);
        assert_eq!(head(&mut ring)?, Head::EMPTY);
        assert_eq!(records(&ring.bytes), []);
        Ok(())
    }

    #[test]
    fn a_boot_finds_the_head_where_the_last_one_left_it() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(16);
        let mut written = Head::EMPTY;
        for (kind, text) in [
            (Kind::Boot, "one".to_owned()),
            (Kind::Kernel, text_of(2)),
            (Kind::Panic, "three".to_owned()),
        ] {
            written = append(
                &mut ring,
                written,
                kind,
                Some(UnixSeconds(1_765_600_000)),
                &text,
            )?;
        }
        assert_eq!(
            written,
            Head {
                block: 4,
                sequence: 4
            }
        );
        assert_eq!(head(&mut ring)?, written);
        Ok(())
    }

    #[test]
    fn a_torn_record_is_skipped_and_written_over() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(16);
        let written = append(&mut ring, Head::EMPTY, Kind::Boot, None, "one")?;
        let written = append(&mut ring, written, Kind::Kernel, None, "two")?;
        ring.tear_after = Some(BLOCK_BYTES + 100);
        assert!(append(&mut ring, written, Kind::Kernel, None, &text_of(3)).is_err());
        assert_eq!(sequences(&ring), [(0, 1), (1, 2)]);
        assert_eq!(head(&mut ring)?, written);
        append(&mut ring, written, Kind::Kernel, None, "three")?;
        assert_eq!(sequences(&ring), [(0, 1), (1, 2), (2, 3)]);
        Ok(())
    }

    #[test]
    fn the_ring_wraps_to_block_0_when_a_record_does_not_fit_before_the_end()
    -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(8);
        let mut written = Head::EMPTY;
        for _ in 0..3 {
            written = append(&mut ring, written, Kind::Kernel, None, &text_of(3))?;
        }
        assert_eq!(ring.writes, [0, 3, 0]);
        assert_eq!(
            written,
            Head {
                block: 3,
                sequence: 4
            }
        );
        assert_eq!(head(&mut ring)?, written);
        assert_eq!(sequences(&ring), [(3, 2), (0, 3)]);
        Ok(())
    }

    #[test]
    fn a_record_torn_at_the_wrap_leaves_the_head_at_the_end() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(8);
        let mut written = Head::EMPTY;
        for _ in 0..2 {
            written = append(&mut ring, written, Kind::Kernel, None, &text_of(3))?;
        }
        ring.tear_after = Some(10);
        assert!(append(&mut ring, written, Kind::Kernel, None, &text_of(3)).is_err());
        assert_eq!(head(&mut ring)?, written);
        let next = append(&mut ring, written, Kind::Boot, None, &text_of(3))?;
        assert_eq!(
            next,
            Head {
                block: 3,
                sequence: 4
            }
        );
        Ok(())
    }

    #[test]
    fn a_ring_written_for_laps_keeps_the_newest_and_finds_it() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(32);
        let mut written = Head::EMPTY;
        for lap in 0..200_usize {
            written = append(
                &mut ring,
                written,
                Kind::Kernel,
                None,
                &text_of(1 + lap % 5),
            )?;
            assert_eq!(head(&mut ring)?, written);
        }
        let found: Vec<u64> = sequences(&ring)
            .iter()
            .map(|&(_, sequence)| sequence)
            .collect();
        assert_eq!(found.last(), Some(&200));
        assert!(found.windows(2).all(|pair| pair[0] < pair[1]));
        Ok(())
    }

    #[test]
    fn garbage_and_a_length_past_the_end_are_not_records() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(8);
        ring.bytes[..BLOCK_BYTES].fill(0xff);
        let mut long = encode(&record(Kind::Kernel, 9, text_of(3)))?;
        long.truncate(2 * BLOCK_BYTES);
        ring.bytes[6 * BLOCK_BYTES..].copy_from_slice(&long);
        let start = Head {
            block: 1,
            sequence: 1,
        };
        let written = append(&mut ring, start, Kind::Boot, None, "after garbage")?;
        assert_eq!(head(&mut ring)?, written);
        assert_eq!(texts(&ring), [(1, 1, "after garbage".to_owned())]);
        Ok(())
    }

    #[test]
    fn a_wrong_crc_version_kind_or_text_is_not_a_record() -> Result<(), HardwareError> {
        let good = encode(&record(Kind::Boot, 1, "boot".to_owned()))?;
        assert!(decode(&good).is_some());
        for (at, value) in [(36, b'B'), (8, 2), (12, 5), (40, 0)] {
            let mut bad = good.clone();
            bad[at] = value;
            assert_eq!(decode(&bad), None, "byte {at}");
        }
        let mut unreadable = good.clone();
        unreadable[36] = 0xff;
        let crc = crc32(&unreadable[..40]);
        unreadable[40..44].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(decode(&unreadable), None);
        Ok(())
    }

    #[test]
    fn a_record_larger_than_the_ring_is_refused_and_nothing_written() {
        let mut ring = FakeRing::new(4);
        assert!(append(&mut ring, Head::EMPTY, Kind::Kernel, None, &text_of(5)).is_err());
        assert_eq!(ring.writes, []);
    }

    #[test]
    fn a_store_that_fails_is_an_error_not_an_empty_ring() {
        let mut ring = FakeRing::new(4);
        ring.broken = true;
        assert_eq!(head(&mut ring), Err(HardwareError::Absent("reserved9")));
        assert!(append(&mut ring, Head::EMPTY, Kind::Boot, None, "boot").is_err());
    }
}
