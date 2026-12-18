const DAYS_FROM_MARCH_OF_0000_TO_1970: u64 = 719_468;

const DAYS_OF_400_YEARS: u64 = 146_097;

pub fn written_out(milliseconds: u64) -> String {
    let seconds = milliseconds / 1000;
    let days = seconds / 86_400 + DAYS_FROM_MARCH_OF_0000_TO_1970;
    let era = days / DAYS_OF_400_YEARS;
    let day_of_the_era = days % DAYS_OF_400_YEARS;
    let year_of_the_era = (day_of_the_era - day_of_the_era / 1460 + day_of_the_era / 36_524
        - day_of_the_era / 146_096)
        / 365;
    let day_of_the_year =
        day_of_the_era - (365 * year_of_the_era + year_of_the_era / 4 - year_of_the_era / 100);
    let months_from_march = (5 * day_of_the_year + 2) / 153;
    let day = day_of_the_year - (153 * months_from_march + 2) / 5 + 1;
    let month = (months_from_march + 2) % 12 + 1;
    let year = year_of_the_era + era * 400 + u64::from(month <= 2);
    let (hour, minute, second) = (seconds / 3600 % 24, seconds / 60 % 60, seconds % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

#[cfg(test)]
mod tests {
    use super::written_out;

    #[test]
    fn a_time_is_written_out_in_utc() {
        for (seconds, text) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_399, "2000-02-28T23:59:59Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (951_868_800, "2000-03-01T00:00:00Z"),
            (1_735_689_599, "2024-12-31T23:59:59Z"),
            (1_735_689_600, "2025-01-01T00:00:00Z"),
            (1_797_638_461, "2026-12-19T00:01:01Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
        ] {
            assert_eq!(written_out(seconds * 1000 + 999), text);
        }
    }
}
