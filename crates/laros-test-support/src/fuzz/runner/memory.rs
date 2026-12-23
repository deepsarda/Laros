//! How much memory this process takes, as the system's own tool says it. The standard library has no
//! way to ask, and counting what's allocated needs unsafe code, which the workspace forbids.

use std::process::{self, Command};
use std::sync::atomic::{AtomicU64, Ordering};

/// The most memory the program may take, in bytes. Nothing says which of its threads takes how
/// much, so the memory of every test that runs meanwhile counts too, and the more processors a
/// machine has, the more of them there are: the parser's own take 1 GB together on 12 threads. A
/// false alarm cuts all of them off, so only a loop that goes on taking memory reaches this limit.
static LIMIT: AtomicU64 = AtomicU64::new(6 << 30);

pub(super) fn memory_limit() -> u64 {
    LIMIT.load(Ordering::Relaxed)
}

/// Lowers the limit for this process: for the tests, which don't take a gigabyte.
#[cfg(test)]
pub(super) fn limit_memory_to(bytes: u64) {
    LIMIT.store(bytes, Ordering::Relaxed);
}

/// The memory this process takes, in bytes; `None` if the system doesn't say.
pub(super) fn memory_taken() -> Option<u64> {
    let id = process::id();
    let output = if cfg!(windows) {
        let only_this = format!("PID eq {id}");
        let arguments = ["/FI", &only_this, "/FO", "CSV", "/NH"];
        Command::new("tasklist").args(arguments).output()
    } else {
        let arguments = ["-o", "rss=", "-p", &id.to_string()];
        Command::new("ps").args(arguments).output()
    };
    kilobytes_in(&String::from_utf8_lossy(&output.ok()?.stdout)).map(|kilobytes| kilobytes << 10)
}

/// The number that `ps` prints alone, and `tasklist` as the last of its values, in quotes and with
/// what the machine's language puts between its digits: `"a.exe","12","Console","1","10,240 K"`.
fn kilobytes_in(printed: &str) -> Option<u64> {
    let last = printed.trim().rsplit("\",\"").next()?;
    let digits: String = last.chars().filter(char::is_ascii_digit).collect();
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use super::{kilobytes_in, memory_limit, memory_taken};

    #[test]
    fn the_memory_the_process_takes_is_read_from_the_systems_tool() {
        let held = black_box(vec![1_u8; 48 << 20]);
        let taken = memory_taken().expect("the system's tool answers");
        assert!((48 << 20..memory_limit()).contains(&taken), "{taken}");
        drop(held);
    }

    #[test]
    fn a_number_of_kilobytes_is_read_in_any_language() {
        let row = |number: &str| format!("\"a-1.exe\",\"12\",\"Console\",\"1\",\"{number}\"\r\n");
        for number in ["10,240 K", "10.240 K", "10\u{a0}240 Ko", "10240 K"] {
            assert_eq!(kilobytes_in(&row(number)), Some(10_240), "{number}");
        }
        assert_eq!(kilobytes_in(" 10240\n"), Some(10_240));
        assert_eq!(kilobytes_in("INFO: No tasks are running.\r\n"), None);
    }
}
