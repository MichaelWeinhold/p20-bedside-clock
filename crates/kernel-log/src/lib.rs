use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use alarm_core::hardware::{HardwareError, KernelLog, Pstore};
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
use pid1::linux::mounted;

pub const KMSG: &str = "/dev/kmsg";
pub const PSTORE: &str = "/sys/fs/pstore";

const KMSG_DEVICE: &str = "kmsg";
const PSTORE_DEVICE: &str = "pstore";
const RECORD_BYTES: usize = 8192;

#[cfg(target_os = "linux")]
const O_NONBLOCK: i32 = 0o4000;
#[cfg(not(target_os = "linux"))]
const O_NONBLOCK: i32 = 0x4;

fn failed(device: &'static str, error: &io::Error) -> HardwareError {
    if error.kind() == io::ErrorKind::NotFound {
        HardwareError::Absent(device)
    } else {
        HardwareError::Failed {
            device,
            reason: error.to_string(),
        }
    }
}

pub fn drained(source: &mut impl Read) -> io::Result<Vec<String>> {
    let mut records = Vec::new();
    let mut buffer = vec![0; RECORD_BYTES];
    loop {
        match source.read(&mut buffer) {
            Ok(0) => return Ok(records),
            Ok(length) => {
                let bytes = buffer.get(..length).unwrap_or_default();
                records.push(String::from_utf8_lossy(bytes).into_owned());
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(records),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::BrokenPipe | io::ErrorKind::Interrupted
                ) => {}
            Err(error) => return Err(error),
        }
    }
}

#[derive(Debug)]
pub struct Kmsg(File);

impl Kmsg {
    pub fn open() -> Result<Self, HardwareError> {
        Self::at(Path::new(KMSG))
    }

    pub fn at(path: &Path) -> Result<Self, HardwareError> {
        OpenOptions::new()
            .read(true)
            .custom_flags(O_NONBLOCK)
            .open(path)
            .map(Self)
            .map_err(|error| failed(KMSG_DEVICE, &error))
    }
}

impl KernelLog for Kmsg {
    fn read(&mut self) -> Result<Vec<String>, HardwareError> {
        drained(&mut self.0).map_err(|error| failed(KMSG_DEVICE, &error))
    }
}

#[derive(Debug)]
pub struct PstoreFiles(PathBuf);

impl PstoreFiles {
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    pub fn mount() -> Result<Self, HardwareError> {
        mounted(c"pstore", c"/sys/fs/pstore").map_err(|error| failed(PSTORE_DEVICE, &error))?;
        Ok(Self::at(Path::new(PSTORE)))
    }

    #[must_use]
    pub fn at(path: &Path) -> Self {
        Self(path.to_path_buf())
    }

    fn listed(&self) -> io::Result<Vec<(String, Vec<u8>)>> {
        let mut files = Vec::new();
        for entry in fs::read_dir(&self.0)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            files.push((name, fs::read(entry.path())?));
        }
        files.sort();
        Ok(files)
    }
}

impl Pstore for PstoreFiles {
    fn files(&mut self) -> Result<Vec<(String, Vec<u8>)>, HardwareError> {
        self.listed().map_err(|error| failed(PSTORE_DEVICE, &error))
    }

    fn remove(&mut self, name: &str) -> Result<(), HardwareError> {
        if name.contains('/') {
            return Err(HardwareError::Failed {
                device: PSTORE_DEVICE,
                reason: format!("{name:?} is not a file name"),
            });
        }
        fs::remove_file(self.0.join(name)).map_err(|error| failed(PSTORE_DEVICE, &error))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    struct Records(VecDeque<io::Result<Vec<u8>>>);

    impl Read for Records {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            match self.0.pop_front() {
                None => Err(io::ErrorKind::WouldBlock.into()),
                Some(Ok(bytes)) => {
                    buffer[..bytes.len()].copy_from_slice(&bytes);
                    Ok(bytes.len())
                }
                Some(Err(error)) => Err(error),
            }
        }
    }

    fn scratch(name: &str) -> io::Result<PathBuf> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let path =
            std::env::temp_dir().join(format!("kernel-log-{name}-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&path)?;
        Ok(path)
    }

    #[test]
    fn a_drain_reads_one_record_per_read_until_it_would_block() -> io::Result<()> {
        let mut source = Records(VecDeque::from([
            Ok(b"6,1,10,-;one\n".to_vec()),
            Ok(b"6,2,20,-;two\n SUBSYSTEM=usb\n".to_vec()),
        ]));
        assert_eq!(
            drained(&mut source)?,
            ["6,1,10,-;one\n", "6,2,20,-;two\n SUBSYSTEM=usb\n"]
        );
        assert_eq!(drained(&mut source)?, Vec::<String>::new());
        Ok(())
    }

    #[test]
    fn a_drain_reads_on_past_lines_the_kernel_overwrote() -> io::Result<()> {
        let mut source = Records(VecDeque::from([
            Err(io::ErrorKind::BrokenPipe.into()),
            Ok(b"6,9,90,-;nine\n".to_vec()),
        ]));
        assert_eq!(drained(&mut source)?, ["6,9,90,-;nine\n"]);
        Ok(())
    }

    #[test]
    fn a_drain_stops_on_any_other_error() {
        let mut source = Records(VecDeque::from([
            Ok(b"6,1,10,-;one\n".to_vec()),
            Err(io::ErrorKind::PermissionDenied.into()),
        ]));
        assert_eq!(
            drained(&mut source).map_err(|error| error.kind()),
            Err(io::ErrorKind::PermissionDenied)
        );
    }

    #[test]
    fn a_drain_ends_at_the_end_of_a_file() -> io::Result<()> {
        let mut source: &[u8] = b"6,1,10,-;one\n";
        assert_eq!(drained(&mut source)?, ["6,1,10,-;one\n"]);
        Ok(())
    }

    #[test]
    fn a_missing_kmsg_is_absent() -> io::Result<()> {
        let path = scratch("absent")?;
        assert_eq!(
            Kmsg::at(&path.join("kmsg")).map(|_| ()),
            Err(HardwareError::Absent(KMSG_DEVICE))
        );
        fs::remove_dir_all(path)
    }

    #[test]
    fn pstore_lists_its_files_by_name_and_removes_one() -> Result<(), Box<dyn std::error::Error>> {
        let path = scratch("pstore")?;
        fs::write(path.join("pmsg-ramoops-0"), b"pmsg")?;
        fs::write(path.join("console-ramoops-0"), [b'a', 0xff])?;
        fs::create_dir(path.join("nested"))?;
        let mut pstore = PstoreFiles::at(&path);
        assert_eq!(
            pstore.files()?,
            [
                ("console-ramoops-0".to_owned(), vec![b'a', 0xff]),
                ("pmsg-ramoops-0".to_owned(), b"pmsg".to_vec()),
            ]
        );
        pstore.remove("console-ramoops-0")?;
        assert_eq!(pstore.files()?.len(), 1);
        assert!(pstore.remove("../pmsg-ramoops-0").is_err());
        assert_eq!(
            pstore.remove("console-ramoops-0"),
            Err(HardwareError::Absent(PSTORE_DEVICE))
        );
        fs::remove_dir_all(path)?;
        Ok(())
    }

    #[test]
    fn an_unmounted_pstore_is_absent() -> io::Result<()> {
        let path = scratch("unmounted")?;
        let mut pstore = PstoreFiles::at(&path.join("pstore"));
        assert_eq!(pstore.files(), Err(HardwareError::Absent(PSTORE_DEVICE)));
        fs::remove_dir_all(path)
    }
}
