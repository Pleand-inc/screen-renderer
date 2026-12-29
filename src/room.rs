use std::num::NonZeroUsize;
use std::thread;
use std::time::Duration;

use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

const BYTES_FOR_AN_ENGINE: u64 = 1_000_000_000;

const BYTES_IN_A_TENTH_OF_A_GB: u64 = 100_000_000;

const FEWEST_BY_THE_CORES: usize = 2;

const SPAN_OF_THE_LOOK_AT_THE_CORES: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub cores: NonZeroUsize,
    pub idle_cores: f64,
    pub free_bytes: u64,
}

impl Room {
    #[must_use]
    pub fn now() -> Self {
        let cores = thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
        let kinds = RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::nothing().with_usage())
            .with_memory(MemoryRefreshKind::nothing().with_ram());
        let Ok(mut system) = System::new_with_specifics(kinds) else {
            return Self {
                cores,
                idle_cores: 0.0,
                free_bytes: 0,
            };
        };
        thread::sleep(SPAN_OF_THE_LOOK_AT_THE_CORES);
        system.refresh_cpu_usage();
        let idle = system
            .cpus()
            .iter()
            .map(|core| 1.0 - f64::from(core.usage()) / 100.0);
        Self {
            cores,
            idle_cores: idle.sum(),
            free_bytes: system.total_memory().saturating_sub(system.used_memory()),
        }
    }

    fn engines_by_the_cores(&self) -> usize {
        let cores = self.cores.get();
        (FEWEST_BY_THE_CORES..cores)
            .zip(2_u32..)
            .find(|(_, number)| f64::from(*number) >= self.idle_cores)
            .map_or(cores, |(engines, _)| engines)
    }

    #[must_use]
    pub fn engines(&self) -> NonZeroUsize {
        (1..=self.engines_by_the_cores())
            .zip(1_u64..)
            .take_while(|(_, number)| number * BYTES_FOR_AN_ENGINE <= self.free_bytes)
            .filter_map(|(engines, _)| NonZeroUsize::new(engines))
            .last()
            .unwrap_or(NonZeroUsize::MIN)
    }

    #[must_use]
    pub fn line_when_it_is_short(&self) -> Option<String> {
        let engines = self.engines();
        let tenths = self.free_bytes / BYTES_IN_A_TENTH_OF_A_GB;
        (engines < self.cores).then(|| {
            format!(
                "engines at once: {engines}, for {} cores of which {:.1} are idle and {}.{} GB of free memory",
                self.cores,
                self.idle_cores,
                tenths / 10,
                tenths % 10
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{NonZeroUsize, Room};

    fn room(cores: usize, (idle_cores, free_bytes): (f64, u64)) -> Room {
        Room {
            cores: NonZeroUsize::new(cores).unwrap(),
            idle_cores,
            free_bytes,
        }
    }

    fn engines(cores: usize, free: (f64, u64)) -> usize {
        room(cores, free).engines().get()
    }

    #[test]
    fn an_idle_computer_has_room_for_an_engine_for_each_core() {
        assert_eq!(engines(10, (9.4, 20_000_000_000)), 10);
    }

    #[test]
    fn a_part_of_an_idle_core_counts_as_one() {
        assert_eq!(engines(10, (3.2, 20_000_000_000)), 4);
    }

    #[test]
    fn a_computer_without_an_idle_core_has_room_for_two_engines() {
        assert_eq!(engines(10, (0.0, 20_000_000_000)), 2);
    }

    #[test]
    fn there_is_room_for_no_more_engines_than_the_cores_that_the_run_may_use() {
        assert_eq!(engines(2, (60.0, 200_000_000_000)), 2);
    }

    #[test]
    fn a_computer_with_one_core_has_room_for_one_engine() {
        assert_eq!(engines(1, (0.0, 20_000_000_000)), 1);
    }

    #[test]
    fn little_memory_has_room_for_an_engine_for_each_whole_gb() {
        assert_eq!(engines(10, (9.4, 3_100_000_000)), 3);
    }

    #[test]
    fn a_computer_without_the_memory_for_an_engine_has_room_for_one() {
        assert_eq!(engines(10, (9.4, 600_000_000)), 1);
    }

    #[test]
    fn a_computer_that_cannot_be_read_has_room_for_one_engine() {
        assert_eq!(engines(10, (0.0, 0)), 1);
    }

    #[test]
    fn room_that_the_cores_limit_is_told() {
        assert_eq!(
            room(10, (3.2, 20_000_000_000))
                .line_when_it_is_short()
                .unwrap(),
            "engines at once: 4, for 10 cores of which 3.2 are idle and 20.0 GB of free memory"
        );
    }

    #[test]
    fn room_that_the_memory_limits_is_told() {
        assert_eq!(
            room(10, (9.4, 3_100_000_000))
                .line_when_it_is_short()
                .unwrap(),
            "engines at once: 3, for 10 cores of which 9.4 are idle and 3.1 GB of free memory"
        );
    }

    #[test]
    fn room_for_as_many_engines_as_cores_is_not_told() {
        assert_eq!(
            room(10, (9.4, 20_000_000_000)).line_when_it_is_short(),
            None
        );
    }
}
