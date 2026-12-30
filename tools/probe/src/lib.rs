//! Tables and the arithmetic a measurement report needs.

/// How many times faster than real time `bytes` arrived in `elapsed_ms`, for a stream of `bitrate_bps`.
pub fn times_faster(bytes: u64, elapsed_ms: u64, bitrate_bps: u64) -> Option<f64> {
    if elapsed_ms == 0 || bitrate_bps == 0 {
        return None;
    }
    let bits = bytes as f64 * 8.0;
    let seconds = elapsed_ms as f64 / 1000.0;
    Some((bits / seconds) / bitrate_bps as f64)
}

/// Gaps between full pictures, in milliseconds, from their times.
pub fn key_gaps_ms(times: &[i64]) -> Vec<i64> {
    times.windows(2).map(|pair| pair[1] - pair[0]).collect()
}

pub fn markdown_table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    out.push('|');
    for header in headers {
        out.push(' ');
        out.push_str(header);
        out.push_str(" |");
    }
    out.push('\n');
    out.push('|');
    for _ in headers {
        out.push_str(" --- |");
    }
    out.push('\n');
    for row in rows {
        out.push('|');
        for cell in row {
            out.push(' ');
            out.push_str(cell);
            out.push_str(" |");
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_download_at_the_stream_rate_is_one_times_real_time() {
        // 1 second of a 1 Mbit/s stream is 125_000 bytes.
        let times = times_faster(125_000, 1_000, 1_000_000).unwrap();
        assert!((times - 1.0).abs() < 0.001);
    }

    #[test]
    fn ten_seconds_of_video_in_one_second_is_ten_times() {
        let times = times_faster(1_250_000, 1_000, 1_000_000).unwrap();
        assert!((times - 10.0).abs() < 0.001);
    }

    #[test]
    fn a_zero_duration_has_no_speed() {
        assert_eq!(times_faster(100, 0, 1_000_000), None);
    }

    #[test]
    fn key_gaps_are_the_steps_between_full_pictures() {
        assert_eq!(key_gaps_ms(&[0, 2_000, 4_000]), vec![2_000, 2_000]);
    }

    #[test]
    fn a_table_is_markdown() {
        let table = markdown_table(&["camera", "codec"], &[vec!["1".into(), "H264".into()]]);
        assert_eq!(table, "| camera | codec |\n| --- | --- |\n| 1 | H264 |\n");
    }
}
