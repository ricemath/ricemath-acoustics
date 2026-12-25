//! Numbered calls 63 to 83: levels of a recording and programme loudness (flat `f64` arguments).
use super::{Fault, bad, integer, one, rows, selected, uint, values};
use ricemath_acoustics::loudness::{self, Layout};
use ricemath_acoustics::recording::{self, Setup};
use ricemath_acoustics::{Error, Float};
use ricemath_acoustics_capi as capi;

type Names<'a> = &'a [&'a [&'a str]];

fn layout(x: f64) -> Result<Layout, Fault> {
    match integer(x)? {
        0 => Ok(Layout::Mono),
        1 => Ok(Layout::Stereo),
        2 => Ok(Layout::Surround51),
        _ => Err(Fault::Core(capi::fault_of(
            &Error::InvalidInput {
                name: "layout",
                reason: "the code is not 0, 1 or 2",
            },
            &[&["layout"]],
        ))),
    }
}

fn size(x: f64) -> Result<usize, Fault> {
    usize::try_from(uint(x)?).map_err(|_| bad())
}

fn flat<T: Float, const N: usize>(a: &[[T; N]]) -> impl Iterator<Item = f64> + '_ {
    a.iter().flatten().map(|v| v.to_f64())
}

fn list<T: Float>(a: &[T]) -> Vec<f64> {
    a.iter().map(|v| v.to_f64()).collect()
}

/// Run call `id` of 63 to 83. Other numbers are a bad call.
pub(super) fn call<T: Float>(id: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
    let f = T::from_f64;
    let (result, params): (Result<Vec<f64>, Error>, Names<'_>) = match (id, args) {
        (63, [fraction, rate]) => (
            recording::highest_band_index::<T>(uint(*fraction)?, f(*rate))
                .map(|i| vec![f64::from(i)]),
            &[&["fraction"], &["sample_rate"], &["out"]],
        ),
        (64, [known_rms, samples @ ..]) => (
            one(recording::calibration_factor(
                &values::<T>(samples),
                f(*known_rms),
            )),
            &[&["samples"], &["samples_len"], &["known_rms"], &["out"]],
        ),
        (65, [calibration, calibration_u]) => (
            one(recording::calibration_level_u(
                f(*calibration),
                f(*calibration_u),
            )),
            &[&["calibration"], &["calibration_u"], &["out"]],
        ),
        (66, [fraction, first, order, rate, bands]) => {
            let n = size(*order)?
                .checked_mul(size(*bands)?)
                .filter(|n| *n <= 1 << 20)
                .ok_or_else(bad)?;
            let mut sos = vec![[T::ZERO; 6]; n];
            (
                recording::band_bank_design(
                    uint(*fraction)?,
                    integer(*first)?,
                    uint(*order)?,
                    f(*rate),
                    &mut sos,
                )
                .map(|k| flat(&sos[..k * size(*order).unwrap_or(0)]).collect()),
                &[
                    &["fraction"],
                    &["first_index"],
                    &["order"],
                    &["sample_rate"],
                    &["sos"],
                    &["sos_len"],
                    &["out"],
                ],
            )
        }
        (67, [order, calibration, count, rest @ ..]) => {
            let n = size(*count)?;
            let o = size(*order)?;
            let bands = if o == 0 { 0 } else { n / o };
            let (coeff, rest) = rest
                .split_at_checked(n.checked_mul(6).ok_or_else(bad)?)
                .ok_or_else(bad)?;
            let (initial, rest) = rest
                .split_at_checked(n.checked_mul(2).ok_or_else(bad)?)
                .ok_or_else(bad)?;
            let (initial_energy, samples) = rest.split_at_checked(bands).ok_or_else(bad)?;
            let mut state = rows::<T, 2>(initial)?;
            let mut energy = values::<T>(initial_energy);
            (
                recording::band_bank_accumulate(
                    uint(*order)?,
                    &rows::<T, 6>(coeff)?,
                    &mut state,
                    &values::<T>(samples),
                    f(*calibration),
                    &mut energy,
                )
                .map(|()| list(&energy).into_iter().chain(flat(&state)).collect()),
                &[
                    &["order"],
                    &["sos"],
                    &["sos_len"],
                    &["state"],
                    &["state_len"],
                    &["samples"],
                    &["samples_len"],
                    &["calibration"],
                    &["energy"],
                    &["energy_len"],
                ],
            )
        }
        (68, [count, reference, energy @ ..]) => {
            let mut out = vec![T::ZERO; energy.len()];
            (
                recording::band_bank_levels(
                    &values::<T>(energy),
                    size(*count)?,
                    f(*reference),
                    &mut out,
                )
                .map(|()| list(&out)),
                &[
                    &["energy"],
                    &["energy_len"],
                    &["count"],
                    &["reference"],
                    &["out"],
                    &["out_len"],
                ],
            )
        }
        (
            69,
            [
                fraction,
                first,
                order,
                rate,
                calibration,
                reference,
                bands,
                samples @ ..,
            ],
        ) => {
            let n = size(*order)?
                .checked_mul(size(*bands)?)
                .filter(|n| *n <= 1 << 20)
                .ok_or_else(bad)?;
            let (mut sos, mut state) = (vec![[T::ZERO; 6]; n], vec![[T::ZERO; 2]; n]);
            let mut out = vec![T::ZERO; size(*bands)?];
            let setup = Setup {
                sample_rate: f(*rate),
                calibration: f(*calibration),
                reference: f(*reference),
            };
            (
                recording::recording_band_levels(
                    uint(*fraction)?,
                    integer(*first)?,
                    uint(*order)?,
                    &values::<T>(samples),
                    setup,
                    &mut sos,
                    &mut state,
                    &mut out,
                )
                .map(|()| list(&out)),
                &[
                    &["fraction"],
                    &["first_index"],
                    &["order"],
                    &["samples"],
                    &["samples_len"],
                    &["sample_rate"],
                    &["calibration"],
                    &["reference"],
                    &["sos"],
                    &["state"],
                    &["out"],
                    &["out_len"],
                ],
            )
        }
        (70, [calibration, energy, count, rest @ ..]) => {
            let n = size(*count)?;
            let (coeff, rest) = rest
                .split_at_checked(n.checked_mul(6).ok_or_else(bad)?)
                .ok_or_else(bad)?;
            let (initial, samples) = rest
                .split_at_checked(n.checked_mul(2).ok_or_else(bad)?)
                .ok_or_else(bad)?;
            let mut state = rows::<T, 2>(initial)?;
            let mut total = f(*energy);
            (
                recording::weighted_energy_accumulate(
                    &rows::<T, 6>(coeff)?,
                    &mut state,
                    &values::<T>(samples),
                    f(*calibration),
                    &mut total,
                )
                .map(|()| {
                    std::iter::once(total.to_f64())
                        .chain(flat(&state))
                        .collect()
                }),
                &[
                    &["sos"],
                    &["sos_len"],
                    &["state"],
                    &["state_len"],
                    &["samples"],
                    &["samples_len"],
                    &["calibration"],
                    &["energy"],
                ],
            )
        }
        (71, [w, rate, calibration, reference, samples @ ..]) => {
            let (mut sos, mut state) = ([[T::ZERO; 6]; 3], [[T::ZERO; 2]; 3]);
            let setup = Setup {
                sample_rate: f(*rate),
                calibration: f(*calibration),
                reference: f(*reference),
            };
            (
                one(recording::recording_total_level(
                    selected(*w)?,
                    &values::<T>(samples),
                    setup,
                    &mut sos,
                    &mut state,
                )),
                &[
                    &["weighting"],
                    &["samples"],
                    &["samples_len"],
                    &["sample_rate"],
                    &["calibration"],
                    &["reference"],
                    &["sos"],
                    &["state"],
                    &["out"],
                ],
            )
        }
        (72, [w, rate, calibration, reference, tau, samples @ ..]) => {
            let (mut sos, mut state) = ([[T::ZERO; 6]; 3], [[T::ZERO; 2]; 3]);
            let mut out = vec![T::ZERO; samples.len()];
            let setup = Setup {
                sample_rate: f(*rate),
                calibration: f(*calibration),
                reference: f(*reference),
            };
            (
                recording::recording_level_series(
                    selected(*w)?,
                    &values::<T>(samples),
                    setup,
                    f(*tau),
                    &mut sos,
                    &mut state,
                    &mut out,
                )
                .map(|()| list(&out)),
                &[
                    &["weighting"],
                    &["samples"],
                    &["samples_len"],
                    &["sample_rate"],
                    &["calibration"],
                    &["reference"],
                    &["time_constant"],
                    &["sos"],
                    &["state"],
                    &["out"],
                    &["out_len"],
                ],
            )
        }
        (73, [code]) => {
            let mut weights = [T::ZERO; 6];
            (
                loudness::channel_weights(layout(*code)?, &mut weights)
                    .map(|n| list(&weights[..n])),
                &[&["layout"], &["weights"], &["weights_len"]],
            )
        }
        (74, [rate]) => (
            loudness::k_weighting_design::<T>(f(*rate)).map(|s| flat(&s).collect()),
            &[&["sample_rate"], &["out"]],
        ),
        (75, [rate]) => (
            loudness::segment_length::<T>(f(*rate)).map(|n| vec![n as f64]),
            &[&["sample_rate"], &["out"]],
        ),
        (76, [code, rate, rest @ ..]) => {
            let kind = layout(*code)?;
            let channels = kind.channels();
            let (initial, samples) = rest.split_at_checked(channels * 4).ok_or_else(bad)?;
            if samples.len() % channels != 0 {
                return Err(bad());
            }
            let mut state: Vec<[[T; 2]; 2]> = rows::<T, 4>(initial)?
                .into_iter()
                .map(|s| [[s[0], s[1]], [s[2], s[3]]])
                .collect();
            let data = values::<T>(samples);
            let views: Vec<&[T]> = data.chunks(samples.len() / channels).collect();
            let mut weights = [T::ZERO; 6];
            let mut out = vec![T::ZERO; samples.len() / channels];
            (
                loudness::channel_weights(kind, &mut weights)
                    .and_then(|n| {
                        loudness::segment_powers(
                            &views,
                            &weights[..n],
                            f(*rate),
                            &mut state,
                            &mut out,
                        )
                    })
                    .map(|k| {
                        list(&out[..k])
                            .into_iter()
                            .chain(state.iter().flatten().flatten().map(|v| v.to_f64()))
                            .collect()
                    }),
                &[
                    &["channels"],
                    &["weights"],
                    &["sample_rate"],
                    &["state"],
                    &["out"],
                    &["out_len"],
                ],
            )
        }
        (77, [power]) => (
            one(loudness::loudness_from_power(f(*power))),
            &[&["power"], &["out"]],
        ),
        (78, [power, power_u]) => (
            one(loudness::loudness_from_power_u(f(*power), f(*power_u))),
            &[&["power"], &["power_u"], &["out"]],
        ),
        (79, [window, segments @ ..]) => {
            let mut out = vec![T::ZERO; segments.len()];
            (
                loudness::windowed_loudness(&values::<T>(segments), size(*window)?, &mut out)
                    .map(|k| list(&out[..k])),
                &[
                    &["segments"],
                    &["segments_len"],
                    &["window"],
                    &["out"],
                    &["out_len"],
                ],
            )
        }
        (80 | 81, segments) => {
            let mut out = vec![T::ZERO; segments.len()];
            let input = values::<T>(segments);
            let r = if id == 80 {
                loudness::momentary_loudness_series(&input, &mut out)
            } else {
                loudness::short_term_loudness_series(&input, &mut out)
            };
            (
                r.map(|k| list(&out[..k])),
                &[&["segments"], &["segments_len"], &["out"], &["out_len"]],
            )
        }
        (82, segments) => (
            one(loudness::integrated_loudness(&values::<T>(segments))),
            &[&["segments"], &["segments_len"], &["out"]],
        ),
        (83, [code, rate, samples @ ..]) => {
            let kind = layout(*code)?;
            let channels = kind.channels();
            if samples.len() % channels != 0 {
                return Err(bad());
            }
            let data = values::<T>(samples);
            let views: Vec<&[T]> = data.chunks(samples.len() / channels).collect();
            let mut segments = vec![T::ZERO; samples.len() / channels];
            (
                one(loudness::programme_loudness(
                    &views,
                    kind,
                    f(*rate),
                    &mut segments,
                )),
                &[
                    &["channels"],
                    &["layout"],
                    &["sample_rate"],
                    &["segments"],
                    &["out"],
                ],
            )
        }
        _ => return Err(bad()),
    };
    result.map_err(|e| Fault::Core(capi::fault_of(&e, params)))
}
