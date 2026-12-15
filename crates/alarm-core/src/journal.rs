use std::fmt::Write;

use crate::hardware::{HardwareError, KernelLog, LogStore, Pstore};
use crate::log_ring::{Head, Kind, append, head};
use crate::time::UnixSeconds;

const BOOT_WORDS: [&str; 2] = ["reboot_reason=", "normal_reset_type="];

#[must_use]
pub fn boot_text(cmdline: &str) -> String {
    cmdline
        .split_whitespace()
        .filter(|word| BOOT_WORDS.iter().any(|prefix| word.starts_with(prefix)))
        .fold(String::new(), |mut text, word| {
            let _ = writeln!(text, "{word}");
            text
        })
}

#[must_use]
pub fn pstore_text(files: &[(String, Vec<u8>)]) -> String {
    files.iter().fold(String::new(), |mut text, (name, bytes)| {
        let contents = String::from_utf8_lossy(bytes);
        let end = if contents.ends_with('\n') { "" } else { "\n" };
        let _ = write!(text, "== {name}, {} bytes ==\n{contents}{end}", bytes.len());
        text
    })
}

fn sequence(record: &str) -> Option<u64> {
    let (prefix, _) = record.split_once(';')?;
    prefix.split(',').nth(1)?.parse().ok()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kernel {
    last: Option<u64>,
}

impl Kernel {
    pub fn text(&mut self, records: &[String]) -> String {
        let mut text = String::new();
        for record in records {
            if let Some(sequence) = sequence(record) {
                if let Some(last) = self.last
                    && sequence > last.saturating_add(1)
                {
                    let lost = sequence - last - 1;
                    let _ = writeln!(text, "== {lost} lines lost ==");
                }
                self.last = Some(sequence);
            }
            text.push_str(record);
            if !record.ends_with('\n') {
                text.push('\n');
            }
        }
        text
    }
}

#[derive(Debug)]
pub struct Journal<S, K> {
    store: S,
    kernel: K,
    head: Head,
    seen: Kernel,
}

impl<S: LogStore, K: KernelLog> Journal<S, K> {
    pub fn open(mut store: S, kernel: K) -> Result<Self, HardwareError> {
        let head = head(&mut store)?;
        Ok(Self {
            store,
            kernel,
            head,
            seen: Kernel::default(),
        })
    }

    #[must_use]
    pub fn head(&self) -> Head {
        self.head
    }

    fn written(
        &mut self,
        kind: Kind,
        now: Option<UnixSeconds>,
        text: &str,
    ) -> Result<(), HardwareError> {
        self.head = append(&mut self.store, self.head, kind, now, text)?;
        Ok(())
    }

    pub fn boot(&mut self, now: Option<UnixSeconds>, cmdline: &str) -> Result<(), HardwareError> {
        self.written(Kind::Boot, now, &boot_text(cmdline))
    }

    pub fn pstore(
        &mut self,
        now: Option<UnixSeconds>,
        pstore: &mut impl Pstore,
    ) -> Result<usize, HardwareError> {
        let files = pstore.files()?;
        if files.is_empty() {
            return Ok(0);
        }
        self.written(Kind::Pstore, now, &pstore_text(&files))?;
        for (name, _) in &files {
            pstore.remove(name)?;
        }
        Ok(files.len())
    }

    pub fn flush(&mut self, now: Option<UnixSeconds>) -> Result<bool, HardwareError> {
        let records = self.kernel.read()?;
        let text = self.seen.text(&records);
        if text.is_empty() {
            return Ok(false);
        }
        self.written(Kind::Kernel, now, &text)?;
        Ok(true)
    }

    pub fn panicked(
        &mut self,
        now: Option<UnixSeconds>,
        message: &str,
    ) -> Result<(), HardwareError> {
        self.written(Kind::Panic, now, message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log_ring::{BLOCK_BYTES, Record, records};

    const CMDLINE: &str = "console=ttyAMA6 androidboot.serialno=ABC123 reboot_reason=AP_S_COLDBOOT normal_reset_type=BR_PRESS_1S loglevel=4\n";
    const NOW: Option<UnixSeconds> = Some(UnixSeconds(1_765_700_000));

    #[derive(Default)]
    struct FakeRing {
        bytes: Vec<u8>,
        broken: bool,
    }

    impl FakeRing {
        fn new(blocks: usize) -> Self {
            Self {
                bytes: vec![0; blocks * BLOCK_BYTES],
                broken: false,
            }
        }

        fn found(&self) -> Vec<Record> {
            records(&self.bytes)
                .into_iter()
                .map(|(_, record)| record)
                .collect()
        }
    }

    fn start(block: u64) -> usize {
        usize::try_from(block).unwrap_or(usize::MAX) * BLOCK_BYTES
    }

    impl LogStore for &mut FakeRing {
        fn blocks(&self) -> u64 {
            u64::try_from(self.bytes.len() / BLOCK_BYTES).unwrap_or(0)
        }

        fn read(&mut self, block: u64, bytes: &mut [u8]) -> Result<(), HardwareError> {
            let at = start(block);
            bytes.copy_from_slice(&self.bytes[at..at + bytes.len()]);
            Ok(())
        }

        fn write(&mut self, block: u64, bytes: &[u8]) -> Result<(), HardwareError> {
            if self.broken {
                return Err(HardwareError::Absent("reserved9"));
            }
            let at = start(block);
            self.bytes[at..at + bytes.len()].copy_from_slice(bytes);
            Ok(())
        }
    }

    #[derive(Default)]
    struct FakeKmsg {
        waiting: Vec<Vec<String>>,
        broken: bool,
    }

    impl KernelLog for &mut FakeKmsg {
        fn read(&mut self) -> Result<Vec<String>, HardwareError> {
            if self.broken {
                return Err(HardwareError::Absent("kmsg"));
            }
            Ok(if self.waiting.is_empty() {
                Vec::new()
            } else {
                self.waiting.remove(0)
            })
        }
    }

    #[derive(Default)]
    struct FakePstore {
        files: Vec<(String, Vec<u8>)>,
        removed: Vec<String>,
    }

    impl Pstore for FakePstore {
        fn files(&mut self) -> Result<Vec<(String, Vec<u8>)>, HardwareError> {
            Ok(self.files.clone())
        }

        fn remove(&mut self, name: &str) -> Result<(), HardwareError> {
            self.removed.push(name.to_owned());
            Ok(())
        }
    }

    fn kmsg(sequence: u64, text: &str) -> String {
        format!("6,{sequence},{},-;{text}\n", sequence * 1_000)
    }

    #[test]
    fn the_boot_record_keeps_the_two_reasons_and_nothing_else_of_the_cmdline() {
        assert_eq!(
            boot_text(CMDLINE),
            "reboot_reason=AP_S_COLDBOOT\nnormal_reset_type=BR_PRESS_1S\n"
        );
        assert_eq!(boot_text("console=ttyAMA6\n"), "");
    }

    #[test]
    fn pstore_files_are_kept_under_their_names_and_sizes() {
        let files = vec![
            ("console-ramoops-0".to_owned(), b"[ 1.0] booted\n".to_vec()),
            ("pmsg-ramoops-0".to_owned(), vec![b'a', 0xff]),
        ];
        assert_eq!(
            pstore_text(&files),
            "== console-ramoops-0, 14 bytes ==\n[ 1.0] booted\n== pmsg-ramoops-0, 2 bytes ==\na\u{fffd}\n"
        );
    }

    #[test]
    fn the_kernel_text_names_the_lines_lost_between_two_reads() {
        let mut kernel = Kernel::default();
        assert_eq!(
            kernel.text(&[kmsg(1, "one"), kmsg(2, "two")]),
            "6,1,1000,-;one\n6,2,2000,-;two\n"
        );
        assert_eq!(
            kernel.text(&[kmsg(7, "seven")]),
            "== 4 lines lost ==\n6,7,7000,-;seven\n"
        );
        assert_eq!(kernel.text(&["no header".to_owned()]), "no header\n");
        assert_eq!(kernel.text(&[]), "");
    }

    #[test]
    fn a_boot_writes_its_reasons_then_copies_and_clears_pstore() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(16);
        let mut kmsg_log = FakeKmsg::default();
        let mut pstore = FakePstore {
            files: vec![("dmesg-ramoops-0".to_owned(), b"Kernel panic\n".to_vec())],
            removed: Vec::new(),
        };
        let mut journal = Journal::open(&mut ring, &mut kmsg_log)?;
        journal.boot(NOW, CMDLINE)?;
        assert_eq!(journal.pstore(NOW, &mut pstore)?, 1);
        assert_eq!(pstore.removed, ["dmesg-ramoops-0"]);
        let found = ring.found();
        assert_eq!(
            found.iter().map(|record| record.kind).collect::<Vec<_>>(),
            [Kind::Boot, Kind::Pstore]
        );
        assert_eq!(found[0].written, NOW);
        assert!(!found[0].text.contains("serialno"));
        assert!(found[1].text.contains("Kernel panic"));
        Ok(())
    }

    #[test]
    fn an_empty_pstore_writes_nothing() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(4);
        let mut kmsg_log = FakeKmsg::default();
        let mut journal = Journal::open(&mut ring, &mut kmsg_log)?;
        assert_eq!(journal.pstore(NOW, &mut FakePstore::default())?, 0);
        assert_eq!(journal.head(), Head::EMPTY);
        Ok(())
    }

    #[test]
    fn pstore_is_kept_when_its_record_cannot_be_written() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(4);
        ring.broken = true;
        let mut kmsg_log = FakeKmsg::default();
        let mut pstore = FakePstore {
            files: vec![("console-ramoops-0".to_owned(), b"x".to_vec())],
            removed: Vec::new(),
        };
        let mut journal = Journal::open(&mut ring, &mut kmsg_log)?;
        assert!(journal.pstore(NOW, &mut pstore).is_err());
        assert_eq!(pstore.removed, Vec::<String>::new());
        Ok(())
    }

    #[test]
    fn each_flush_writes_the_kernel_log_since_the_last_and_nothing_when_quiet()
    -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(16);
        let mut kmsg_log = FakeKmsg {
            waiting: vec![
                vec![
                    kmsg(0, "Booting Linux"),
                    kmsg(1, "<3>p20-bedside-clock: alarmd started"),
                ],
                Vec::new(),
                vec![kmsg(5, "PM: suspend entry")],
            ],
            broken: false,
        };
        let mut journal = Journal::open(&mut ring, &mut kmsg_log)?;
        assert!(journal.flush(NOW)?);
        assert!(!journal.flush(NOW)?);
        assert!(journal.flush(None)?);
        let found = ring.found();
        assert_eq!(found.len(), 2);
        assert!(found[0].text.ends_with("alarmd started\n"));
        assert_eq!(
            found[1].text,
            "== 3 lines lost ==\n6,5,5000,-;PM: suspend entry\n"
        );
        assert_eq!(found[1].written, None);
        Ok(())
    }

    #[test]
    fn a_reopened_journal_writes_after_the_last_boot() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(16);
        let mut kmsg_log = FakeKmsg::default();
        let mut first = Journal::open(&mut ring, &mut kmsg_log)?;
        first.boot(NOW, CMDLINE)?;
        first.panicked(NOW, "panicked at src/lib.rs:1:1: boom")?;
        let left = first.head();
        let mut kmsg_log = FakeKmsg::default();
        let second = Journal::open(&mut ring, &mut kmsg_log)?;
        assert_eq!(second.head(), left);
        assert_eq!(ring.found()[1].kind, Kind::Panic);
        Ok(())
    }

    #[test]
    fn a_kernel_log_that_cannot_be_read_is_an_error() -> Result<(), HardwareError> {
        let mut ring = FakeRing::new(4);
        let mut kmsg_log = FakeKmsg {
            waiting: Vec::new(),
            broken: true,
        };
        let mut journal = Journal::open(&mut ring, &mut kmsg_log)?;
        assert_eq!(journal.flush(NOW), Err(HardwareError::Absent("kmsg")));
        Ok(())
    }
}

#[cfg(test)]
mod fixture {
    use super::*;
    use crate::log_ring::{BLOCK_BYTES, Record, encode, records};

    const RING_BLOCKS: usize = 16;
    const FIXTURE: &[u8] = include_bytes!("../../../tests/fixtures/log-ring/ring.bin");
    const WRITE: &str = "WRITE_LOG_RING_FIXTURE";
    const EVENING: Option<UnixSeconds> = Some(UnixSeconds(1_797_199_200));
    const PANICKED: Option<UnixSeconds> = Some(UnixSeconds(1_797_227_880));
    const MORNING: Option<UnixSeconds> = Some(UnixSeconds(1_797_228_600));

    struct Ring(Vec<u8>);

    fn offset(block: u64) -> usize {
        usize::try_from(block).unwrap_or(usize::MAX) * BLOCK_BYTES
    }

    impl LogStore for &mut Ring {
        fn blocks(&self) -> u64 {
            u64::try_from(self.0.len() / BLOCK_BYTES).unwrap_or(0)
        }

        fn read(&mut self, block: u64, bytes: &mut [u8]) -> Result<(), HardwareError> {
            let at = offset(block);
            bytes.copy_from_slice(&self.0[at..at + bytes.len()]);
            Ok(())
        }

        fn write(&mut self, block: u64, bytes: &[u8]) -> Result<(), HardwareError> {
            let at = offset(block);
            self.0[at..at + bytes.len()].copy_from_slice(bytes);
            Ok(())
        }
    }

    struct Lines(Vec<Vec<String>>);

    impl KernelLog for Lines {
        fn read(&mut self) -> Result<Vec<String>, HardwareError> {
            Ok(if self.0.is_empty() {
                Vec::new()
            } else {
                self.0.remove(0)
            })
        }
    }

    struct Files(Vec<(String, Vec<u8>)>);

    impl Pstore for Files {
        fn files(&mut self) -> Result<Vec<(String, Vec<u8>)>, HardwareError> {
            Ok(self.0.clone())
        }

        fn remove(&mut self, _: &str) -> Result<(), HardwareError> {
            Ok(())
        }
    }

    fn line(level: u8, sequence: u64, text: &str) -> String {
        format!("{level},{sequence},{},-;{text}\n", sequence * 12_345)
    }

    fn ours(sequence: u64, text: &str) -> String {
        line(3, sequence, &format!("p20-bedside-clock: {text}"))
    }

    fn busy(from: u64, count: u64) -> Vec<String> {
        (from..from + count)
            .map(|sequence| {
                line(
                    6,
                    sequence,
                    &format!("dwc3 ff100000.dwc3: event {sequence}"),
                )
            })
            .collect()
    }

    fn evening(ring: &mut Ring) -> Result<Head, HardwareError> {
        let mut journal = Journal::open(
            ring,
            Lines(vec![
                vec![
                    line(5, 0, "Booting Linux on physical CPU 0x0"),
                    ours(1, "alarmd started"),
                    line(6, 2, "PM: suspend entry (deep)"),
                ],
                vec![
                    ours(9, "reading input failed: Absent(\"touch\")"),
                    ours(10, "powering off until 06:00"),
                ],
            ]),
        )?;
        journal.boot(
            EVENING,
            "console=ttyAMA6 reboot_reason=AP_S_COLDBOOT normal_reset_type=BR_PRESS_1S",
        )?;
        journal.flush(EVENING)?;
        journal.flush(EVENING)?;
        Ok(journal.head())
    }

    fn panicked(ring: &mut Ring) -> Result<Head, HardwareError> {
        let mut journal = Journal::open(
            ring,
            Lines(vec![vec![
                line(5, 0, "Booting Linux on physical CPU 0x0"),
                line(
                    6,
                    1,
                    "power_supply battery: uevent\n SUBSYSTEM=power_supply\n DEVICE=+power_supply:battery",
                ),
                ours(2, "alarmd started"),
            ]]),
        )?;
        journal.boot(
            PANICKED,
            "reboot_reason=AP_S_PANIC normal_reset_type=AP_S_PANIC",
        )?;
        journal.pstore(
            PANICKED,
            &mut Files(vec![
                (
                    "console-ramoops-0".to_owned(),
                    b"[   75.812345] p20-bedside-clock: ringing 06:00\n[   80.100000] Unable to handle kernel NULL pointer dereference at virtual address 00000008\n[   80.200000] Kernel panic - not syncing: Fatal exception\n".to_vec(),
                ),
                (
                    "dmesg-ramoops-0".to_owned(),
                    b"Panic#1 Part1\n<0>[   80.200000] Kernel panic - not syncing: Fatal exception\n"
                        .to_vec(),
                ),
            ]),
        )?;
        journal.flush(PANICKED)?;
        journal.panicked(
            PANICKED,
            "panicked at crates/alarmd/src/lib.rs:812:9: a frame outside the panel",
        )?;
        Ok(journal.head())
    }

    fn morning(ring: &mut Ring) -> Result<Head, HardwareError> {
        let mut journal = Journal::open(
            ring,
            Lines(vec![
                [
                    vec![
                        line(5, 0, "Booting Linux on physical CPU 0x0"),
                        ours(1, "alarmd started"),
                    ],
                    busy(2, 700),
                    vec![ours(702, "ringing 06:10")],
                ]
                .concat(),
                vec![
                    ours(703, "alarm stopped"),
                    line(6, 704, "PM: suspend entry (deep)"),
                ],
            ]),
        )?;
        journal.boot(
            MORNING,
            "reboot_reason=AP_S_COLDBOOT normal_reset_type=RTC_ALARM",
        )?;
        journal.flush(MORNING)?;
        journal.flush(None)?;
        Ok(journal.head())
    }

    fn written() -> Result<Vec<u8>, HardwareError> {
        let mut ring = Ring(vec![0; RING_BLOCKS * BLOCK_BYTES]);
        assert_eq!(
            evening(&mut ring)?,
            Head {
                block: 3,
                sequence: 4
            }
        );
        assert_eq!(
            panicked(&mut ring)?,
            Head {
                block: 7,
                sequence: 8
            }
        );
        assert_eq!(
            morning(&mut ring)?,
            Head {
                block: 1,
                sequence: 11
            }
        );
        let torn = encode(&Record {
            kind: Kind::Kernel,
            sequence: 11,
            written: MORNING,
            text: busy(705, 100).concat(),
        })?;
        ring.0[BLOCK_BYTES..BLOCK_BYTES + 1000].copy_from_slice(&torn[..1000]);
        Ok(ring.0)
    }

    #[test]
    fn the_fixture_ring_is_what_the_encoder_writes() -> Result<(), HardwareError> {
        let ring = written()?;
        if std::env::var_os(WRITE).is_some() {
            std::fs::write(
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../tests/fixtures/log-ring/ring.bin"
                ),
                &ring,
            )
            .map_err(|error| HardwareError::Failed {
                device: "fixture",
                reason: error.to_string(),
            })?;
        }
        assert!(
            ring == FIXTURE,
            "tests/fixtures/log-ring/ring.bin is not what the encoder writes; {WRITE}=1 writes it again"
        );
        let found: Vec<(u64, u64)> = records(&ring)
            .into_iter()
            .map(|(block, record)| (block, record.sequence))
            .collect();
        assert_eq!(
            found,
            [
                (2, 3),
                (3, 4),
                (4, 5),
                (5, 6),
                (6, 7),
                (7, 8),
                (8, 9),
                (0, 10)
            ]
        );
        Ok(())
    }
}
