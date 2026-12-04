//! Diagnostic for replaying a fixture with caller-owned output capacity.
use ricemath_acoustics_wasm::{FUNCTION_NAMES, call};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let fixture = include_str!("../../tests/data/band_filters.tsv");
    let row = fixture.lines().find(|line| line.starts_with("band_filter\tshort\t"))
        .ok_or_else(|| io::Error::other("short-output fixture missing"))?;
    let fields: Vec<_> = row.split('\t').collect();
    let encoded = fields.get(2).ok_or_else(|| io::Error::other("arguments missing"))?;
    let args: Vec<f64> = encoded.split(';').map(str::parse).collect::<Result<_, _>>()
        .map_err(io::Error::other)?;
    let function = FUNCTION_NAMES.iter().position(|name| name.to_bytes() == b"band_filter")
        .and_then(|id| u32::try_from(id).ok()).ok_or_else(|| io::Error::other("function missing"))?;
    let mut out = Vec::new();
    let result = call::<f64>(function, args.get(..4).unwrap_or_default(), &mut out);
    writeln!(io::stdout(), "fixture: {row}")?;
    writeln!(io::stdout(), "numbered call: {result:?}; result slots: {}", out.len())?;
    if result.is_ok() { return Err(io::Error::other("fixture requires InvalidInput:sos, dispatch returned Ok")); }
    Ok(())
}
