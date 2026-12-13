use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use alarm_core::hardware::{HardwareError, LogStore};
use alarm_core::log_ring::BLOCK_BYTES;
use pid1::block::BLOCKS;

use super::{DEVICES, failed_on, opened, uncached};

pub const LOG_PARTITION: &str = "reserved9";
pub const LOG_SIZE: u64 = 14_680_064;

#[derive(Debug)]
pub struct LogPartition(File);

fn offset(block: u64) -> io::Result<u64> {
    u64::try_from(BLOCK_BYTES)
        .ok()
        .and_then(|bytes| block.checked_mul(bytes))
        .ok_or_else(|| io::Error::other(format!("block {block}")))
}

fn inside(block: u64, length: usize) -> io::Result<u64> {
    let start = offset(block)?;
    let end = u64::try_from(length)
        .ok()
        .and_then(|length| start.checked_add(length))
        .ok_or_else(|| io::Error::other(format!("{length} bytes at block {block}")))?;
    if end > LOG_SIZE {
        return Err(io::Error::other(format!(
            "{length} bytes at block {block} run past {LOG_SIZE}"
        )));
    }
    Ok(start)
}

impl LogPartition {
    pub fn open() -> Result<Self, HardwareError> {
        Self::find(Path::new(BLOCKS), Path::new(DEVICES))
    }

    pub fn find(blocks: &Path, devices: &Path) -> Result<Self, HardwareError> {
        opened(blocks, devices, LOG_PARTITION, LOG_SIZE).map(Self)
    }

    fn read_at(&mut self, block: u64, bytes: &mut [u8]) -> io::Result<()> {
        self.0.seek(SeekFrom::Start(inside(block, bytes.len())?))?;
        self.0.read_exact(bytes)
    }

    fn write_at(&mut self, block: u64, bytes: &[u8]) -> io::Result<()> {
        self.0.seek(SeekFrom::Start(inside(block, bytes.len())?))?;
        self.0.write_all(bytes)?;
        self.0.sync_all()?;
        uncached(&self.0)
    }
}

impl LogStore for LogPartition {
    fn blocks(&self) -> u64 {
        offset(1).map_or(0, |bytes| LOG_SIZE / bytes)
    }

    fn read(&mut self, block: u64, bytes: &mut [u8]) -> Result<(), HardwareError> {
        self.read_at(block, bytes)
            .map_err(|error| failed_on(LOG_PARTITION, &error))
    }

    fn write(&mut self, block: u64, bytes: &[u8]) -> Result<(), HardwareError> {
        self.write_at(block, bytes)
            .map_err(|error| failed_on(LOG_PARTITION, &error))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use alarm_core::log_ring::{Head, Kind, append, head, records};

    use super::*;

    const RESERVED9: &str = "DEVNAME=mmcblk0p51\nDEVTYPE=partition\nPARTN=51\nPARTNAME=reserved9\n";
    const RESERVED4: &str = "DEVNAME=mmcblk0p14\nDEVTYPE=partition\nPARTN=14\nPARTNAME=reserved4\n";

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(test: &str) -> io::Result<Self> {
            let path = std::env::temp_dir().join(format!("log-{}-{test}", std::process::id()));
            fs::create_dir_all(path.join("blocks"))?;
            fs::create_dir_all(path.join("dev"))?;
            Ok(Self(path))
        }

        fn block(&self, name: &str, uevent: &str, size: u64) -> io::Result<()> {
            let directory = self.0.join("blocks").join(name);
            fs::create_dir_all(&directory)?;
            fs::write(directory.join("uevent"), uevent)?;
            File::create(self.0.join("dev").join(name))?.set_len(size)
        }

        fn find(&self) -> Result<LogPartition, HardwareError> {
            LogPartition::find(&self.0.join("blocks"), &self.0.join("dev"))
        }

        fn device(&self, name: &str) -> io::Result<Vec<u8>> {
            fs::read(self.0.join("dev").join(name))
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn reserved9_is_found_by_its_name_and_holds_3584_blocks()
    -> Result<(), Box<dyn std::error::Error>> {
        let scratch = Scratch::new("found")?;
        scratch.block("mmcblk0p14", RESERVED4, 2_097_152)?;
        scratch.block("mmcblk0p51", RESERVED9, LOG_SIZE)?;
        let mut partition = scratch.find()?;
        assert_eq!(partition.blocks(), 3_584);
        assert_eq!(head(&mut partition)?, Head::EMPTY);
        Ok(())
    }

    #[test]
    fn records_land_on_their_blocks_and_a_reopened_ring_finds_its_head()
    -> Result<(), Box<dyn std::error::Error>> {
        let scratch = Scratch::new("records")?;
        scratch.block("mmcblk0p14", RESERVED4, 2_097_152)?;
        scratch.block("mmcblk0p51", RESERVED9, LOG_SIZE)?;
        let mut partition = scratch.find()?;
        let written = append(&mut partition, Head::EMPTY, Kind::Boot, None, "boot")?;
        let written = append(
            &mut partition,
            written,
            Kind::Kernel,
            None,
            &"x".repeat(5_000),
        )?;
        assert_eq!(
            written,
            Head {
                block: 3,
                sequence: 3
            }
        );
        let device = scratch.device("mmcblk0p51")?;
        assert_eq!(&device[..8], b"P20CLOG\0");
        assert_eq!(&device[BLOCK_BYTES..BLOCK_BYTES + 8], b"P20CLOG\0");
        assert!(device[3 * BLOCK_BYTES..].iter().all(|&byte| byte == 0));
        assert!(scratch.device("mmcblk0p14")?.iter().all(|&byte| byte == 0));
        let mut reopened = scratch.find()?;
        assert_eq!(head(&mut reopened)?, written);
        assert_eq!(records(&device).len(), 2);
        Ok(())
    }

    #[test]
    fn a_read_or_write_past_the_end_is_refused() -> Result<(), Box<dyn std::error::Error>> {
        let scratch = Scratch::new("end")?;
        scratch.block("mmcblk0p51", RESERVED9, LOG_SIZE)?;
        let mut partition = scratch.find()?;
        let mut two = vec![0; 2 * BLOCK_BYTES];
        assert!(partition.read(3_583, &mut two).is_err());
        assert!(partition.write(3_583, &two).is_err());
        assert!(partition.write(3_583, &two[..BLOCK_BYTES]).is_ok());
        assert_eq!(
            u64::try_from(scratch.device("mmcblk0p51")?.len())?,
            LOG_SIZE
        );
        Ok(())
    }

    #[test]
    fn a_reserved9_of_another_size_is_never_written() -> Result<(), Box<dyn std::error::Error>> {
        let scratch = Scratch::new("size")?;
        scratch.block("mmcblk0p51", RESERVED9, LOG_SIZE / 2)?;
        assert!(matches!(
            scratch.find(),
            Err(HardwareError::Failed {
                device: LOG_PARTITION,
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn no_partition_named_reserved9_is_absent() -> Result<(), Box<dyn std::error::Error>> {
        let scratch = Scratch::new("absent")?;
        scratch.block("mmcblk0p14", RESERVED4, 2_097_152)?;
        assert_eq!(
            scratch.find().err(),
            Some(HardwareError::Absent(LOG_PARTITION))
        );
        Ok(())
    }
}
