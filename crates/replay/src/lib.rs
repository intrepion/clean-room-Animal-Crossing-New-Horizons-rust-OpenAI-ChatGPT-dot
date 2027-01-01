//! Native deterministic replay adapter. No renderer, new simulation, or external dependencies.
use driftwillow_world::{World, calendar::CivilTime};
pub const MAX_INPUT: usize = 65_536;
pub const MAX_STEPS: u32 = 36_000;
const HEX: &[u8; 16] = b"0123456789abcdef";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayError {
    InputLimit,
    Header,
    Command,
    StepLimit,
    Snapshot,
    Io,
}

fn number<T: std::str::FromStr>(value: &str) -> Result<T, ReplayError> {
    value.parse().map_err(|_| ReplayError::Command)
}
fn decode(value: &str) -> Result<World, ReplayError> {
    if value.len() > 8192 || !value.len().is_multiple_of(2) || !value.is_ascii() {
        return Err(ReplayError::Snapshot);
    }
    let mut bytes = Vec::with_capacity(value.len() / 2);
    for chunk in value.as_bytes().as_chunks::<2>().0 {
        let pair = std::str::from_utf8(chunk).expect("checked ASCII");
        bytes.push(u8::from_str_radix(pair, 16).map_err(|_| ReplayError::Snapshot)?);
    }
    World::load(&bytes).map_err(|_| ReplayError::Snapshot)
}
fn encode(world: &World) -> String {
    let bytes = world.save();
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(HEX[usize::from(byte >> 4)]));
        out.push(char::from(HEX[usize::from(byte & 15)]));
    }
    out
}
/// Header is `seed N` or `snapshot HEX`. Commands are exact and bounded.
/// All state comes from the shared engine, with the same save bytes as WASM.
pub fn replay(input: &str) -> Result<String, ReplayError> {
    if input.len() > MAX_INPUT {
        return Err(ReplayError::InputLimit);
    }
    let mut lines = input.lines();
    let header = lines.next().ok_or(ReplayError::Header)?;
    let fields = header.split_ascii_whitespace().collect::<Vec<_>>();
    let mut world = match fields.as_slice() {
        ["seed", seed] => World::new(number(seed)?),
        ["snapshot", hex] => decode(hex)?,
        _ => return Err(ReplayError::Header),
    };
    let mut steps = 0u32;
    for line in lines {
        let fields = line.split_ascii_whitespace().collect::<Vec<_>>();
        match fields.as_slice() {
            [] => {}
            ["step", dx, dz, run, ticks] => {
                let (dx, dz, ticks) = (
                    number::<i32>(dx)?,
                    number::<i32>(dz)?,
                    number::<u32>(ticks)?,
                );
                if !(-100..=100).contains(&dx) || !(-100..=100).contains(&dz) {
                    return Err(ReplayError::Command);
                }
                let run = match *run {
                    "0" => false,
                    "1" => true,
                    _ => return Err(ReplayError::Command),
                };
                steps = steps
                    .checked_add(ticks)
                    .filter(|&n| n <= MAX_STEPS)
                    .ok_or(ReplayError::StepLimit)?;
                for _ in 0..ticks {
                    world.step(dx, dz, run);
                }
            }
            ["day", year, month, day, hour, minute] => {
                let clock = CivilTime::new(
                    number(year)?,
                    number(month)?,
                    number(day)?,
                    number(hour)?,
                    number(minute)?,
                )
                .ok_or(ReplayError::Command)?;
                world.refresh_day(clock);
            }
            ["pickup"] => {
                world.pickup();
            }
            _ => return Err(ReplayError::Command),
        }
    }
    Ok(encode(&world))
}
/// Bounded standard-stream adapter. No filesystem paths, writes, or network.
pub fn run_io(
    input: &mut dyn std::io::Read,
    output: &mut dyn std::io::Write,
    errors: &mut dyn std::io::Write,
) -> i32 {
    use std::io::Read;
    let mut text = String::new();
    let result = input
        .take(MAX_INPUT as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|_| ReplayError::Io)
        .and_then(|_| replay(&text));
    match result {
        Ok(snapshot) => {
            if writeln!(output, "{snapshot}").is_ok() {
                0
            } else {
                1
            }
        }
        Err(error) => {
            let _ = writeln!(errors, "Replay rejected: {error:?}");
            2
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_replay_is_byte_exact_and_roundtrips() {
        let input = "seed 42
day 2027 1 1 5 0
step 100 0 1 10
step 0 -100 0 20

pickup
";
        let mut w = World::new(42);
        w.refresh_day(CivilTime::new(2027, 1, 1, 5, 0).unwrap());
        for _ in 0..10 {
            w.step(100, 0, true);
        }
        for _ in 0..20 {
            w.step(0, -100, false);
        }
        w.pickup();
        let hex = replay(input).unwrap();
        assert_eq!(hex, encode(&w));
        assert_eq!(
            replay(&format!(
                "snapshot {hex}
"
            ))
            .unwrap(),
            hex
        );
        assert!(
            replay(
                "seed 42
step 0 0 0 36000
"
            )
            .is_ok()
        );
    }
    #[test]
    fn malformed_and_unbounded_requests_are_rejected() {
        for (input, error) in [
            ("", ReplayError::Header),
            ("seed", ReplayError::Header),
            ("seed NaN", ReplayError::Command),
            ("snapshot 0", ReplayError::Snapshot),
            ("snapshot é", ReplayError::Snapshot),
            ("snapshot zz", ReplayError::Snapshot),
            ("snapshot 00", ReplayError::Snapshot),
            (
                "seed 42
step 101 0 0 1",
                ReplayError::Command,
            ),
            (
                "seed 42
step 0 -101 0 1",
                ReplayError::Command,
            ),
            (
                "seed 42
step 0 0 true 1",
                ReplayError::Command,
            ),
            (
                "seed 42
step 0 0 0 36001",
                ReplayError::StepLimit,
            ),
            (
                "seed 42
step 0 0 0 1
step 0 0 0 4294967295",
                ReplayError::StepLimit,
            ),
            (
                "seed 42
day 2027 2 30 5 0",
                ReplayError::Command,
            ),
            (
                "seed 42
warp",
                ReplayError::Command,
            ),
        ] {
            assert_eq!(replay(input), Err(error));
        }
        for command in [
            "step x 0 0 1",
            "step 0 x 0 1",
            "step 0 0 0 x",
            "day x 1 1 5 0",
            "day 2027 x 1 5 0",
            "day 2027 1 x 5 0",
            "day 2027 1 1 x 0",
            "day 2027 1 1 5 x",
        ] {
            assert_eq!(
                replay(&format!("seed 42\n{command}")),
                Err(ReplayError::Command)
            );
        }
        assert_eq!(
            replay(&" ".repeat(MAX_INPUT + 1)),
            Err(ReplayError::InputLimit)
        );
        assert_eq!(
            replay(&format!("snapshot {}", "00".repeat(4097))),
            Err(ReplayError::Snapshot)
        );
    }
    #[test]
    fn streams_have_explicit_success_and_failure_status() {
        let mut out = Vec::new();
        let mut errors = Vec::new();
        assert_eq!(run_io(&mut "seed 42".as_bytes(), &mut out, &mut errors), 0);
        assert_eq!(
            String::from_utf8(out).unwrap().trim(),
            replay("seed 42").unwrap()
        );
        let mut out = Vec::new();
        assert_eq!(run_io(&mut "bad".as_bytes(), &mut out, &mut errors), 2);
        assert!(out.is_empty());
        assert_eq!(run_io(&mut &[255u8][..], &mut out, &mut errors), 2);
        struct Fail;
        impl std::io::Write for Fail {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("test"))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        assert_eq!(run_io(&mut "seed 42".as_bytes(), &mut Fail, &mut Fail), 1);
        assert!(std::io::Write::flush(&mut Fail).is_ok());
        assert_eq!(run_io(&mut "bad".as_bytes(), &mut Fail, &mut Fail), 2);
        assert_eq!(
            run_io(&mut "seed 42".as_bytes(), &mut Vec::new(), &mut Fail),
            0
        );
        assert_eq!(run_io(&mut "bad".as_bytes(), &mut Vec::new(), &mut Fail), 2);
    }
}
