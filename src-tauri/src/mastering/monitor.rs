//! An audition holds the measurements of one recording. The webview gets the four verified
//! inputs once and can then turn the knobs without decoding, separating or rendering again.
use super::{
    ending::Ending, excerpt, exciter, latest_request::LatestRequest, level, maximizer,
    memo::measured, plan, profile::Profile, song_tracks::with_song, track_plan::ROLES,
    width::Width, work::Work, Options, Transients,
};
use crate::{
    error::{message, Error, Result},
    state::AppState,
};
use serde::Serialize;
use std::{collections::BTreeMap, fs::File, io::Read, path::Path, sync::Arc};
use tauri::{ipc::Response, State};

type Desktop<'a> = State<'a, Arc<AppState>>;

#[derive(Default)]
pub(crate) struct Monitor {
    requests: LatestRequest,
    session: Option<Session>,
}

struct Session {
    request: u64,
    song: String,
    profile: Profile,
    inputs: BTreeMap<&'static str, File>,
}

#[derive(Serialize)]
pub(crate) struct Recordings {
    start: u64,
    seconds: u64,
    /// When the song was last heard, in seconds.
    end: f64,
    loudness: Option<f64>,
    tracks: BTreeMap<&'static str, Option<f64>>,
}

/// Keep handles, not paths. A temporary link to a stem project only exists inside `with_song`.
fn prepare(
    song: String,
    request: u64,
    audio: &Path,
    folder: Option<&Path>,
    work: &Work,
) -> Result<(Session, Recordings)> {
    let profile = measured(audio, work)?;
    let mut tracks = BTreeMap::new();
    let mut inputs = BTreeMap::new();
    if let Some(folder) = folder {
        for role in ROLES {
            work.check()?;
            let file = role.file(folder);
            tracks.insert(role.name(), measured(&file, work)?.loudness);
            inputs.insert(role.name(), File::open(file)?);
        }
    }
    let recordings = Recordings {
        start: excerpt::loudest(audio, work)?,
        seconds: excerpt::SECONDS,
        end: Ending::of(audio, work)?.seconds(),
        loudness: profile.loudness,
        tracks,
    };
    Ok((
        Session {
            request,
            song,
            profile,
            inputs,
        },
        recordings,
    ))
}

#[tauri::command]
pub(crate) async fn open_master_monitor(
    state: Desktop<'_>,
    id: String,
    request: u64,
    tracks: bool,
) -> Result<Recordings> {
    let cancel = state.runtime.cancellation();
    {
        let mut monitor = state.master_monitor.lock().unwrap();
        if !monitor.requests.begin(request, cancel.clone()) {
            return Err(Error::Cancelled);
        }
        monitor.session = None;
    }
    let song = id.clone();
    let (session, recordings) = with_song(
        &state,
        &id,
        tracks,
        cancel.clone(),
        move |audio, folder, _, work| prepare(song, request, audio, folder, work),
    )
    .await?;
    let mut monitor = state.master_monitor.lock().unwrap();
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    monitor.session = Some(session);
    Ok(recordings)
}

/// Transfer one stem at a time to keep only one additional encoded WAV in memory.
#[tauri::command]
pub(crate) async fn master_monitor_track(
    state: Desktop<'_>,
    request: u64,
    track: String,
) -> Result<Response> {
    let mut file = state
        .master_monitor
        .lock()
        .unwrap()
        .session
        .as_mut()
        .filter(|s| s.request == request)
        .and_then(|s| s.inputs.remove(track.as_str()))
        .ok_or_else(|| message("master_tracks_missing"))?;
    tokio::task::spawn_blocking(move || {
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(Response::new(bytes))
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

#[derive(Serialize)]
pub(crate) struct Plan {
    balance: [f64; 4],
    width: f64,
    threshold: f64,
    ratio: f64,
    impact: Transients,
    exciter: f64,
    gain: f64,
    ceiling: f64,
}

/// Use the same song, preset and resolved reference curve as the render. Live gain is an
/// estimate from the input. The final limiter measures the shaped song and iterates its gain.
fn plan(profile: &Profile, options: Options) -> Plan {
    let target = options.preset.target();
    let level = options.loudness.level();
    let ceiling = maximizer::ceiling(level.map_or(maximizer::PEAK_DB, |l| l.peak));
    let gain = match (level, profile.loudness) {
        (Some(level), Some(loudness)) => {
            (level.loudness - loudness).min(ceiling + level::MOST_LIMITING_DB - profile.usual_peak)
        }
        _ => level::gain(profile, options),
    };
    Plan {
        balance: plan::balance(profile, options.preset, &options.goal(profile)),
        width: Width::gain(options.side().gain(profile.side), profile),
        threshold: profile.loudness.unwrap_or_default() + target.threshold,
        ratio: if plan::compresses(profile) {
            target.ratio
        } else {
            1.0
        },
        impact: plan::hits(profile, options),
        exciter: exciter::gain(profile, options.exciter),
        gain,
        ceiling,
    }
}

#[tauri::command]
pub(crate) fn master_monitor_plan(
    state: Desktop<'_>,
    request: u64,
    options: Options,
) -> Result<Plan> {
    let monitor = state.master_monitor.lock().unwrap();
    let session = monitor
        .session
        .as_ref()
        .filter(|s| s.request == request)
        .ok_or(Error::Cancelled)?;
    let options = state.db.master_options(&session.song, options)?;
    Ok(plan(&session.profile, options))
}

#[tauri::command]
pub(crate) fn close_master_monitor(state: Desktop<'_>, request: u64) {
    let mut monitor = state.master_monitor.lock().unwrap();
    monitor.requests.cancel(request);
    if monitor
        .session
        .as_ref()
        .is_some_and(|s| s.request == request)
    {
        monitor.session = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mastering::{
        curve::Curve,
        tests::{music, separate, write, Studio, RATE},
        LoudnessTarget, OwnCurve, Preset,
    };
    use crate::stems::wave::WaveFormat;

    #[test]
    fn keeps_only_the_available_stems_and_reuses_the_song_measurement() {
        let studio = Studio::new();
        let audio = music(1.0, RATE, 0.1, 0.2);
        write(&studio.source(), WaveFormat::Float32, RATE, 2, &audio);
        let tracks = separate(&studio, "drums", &audio);
        let (session, info) =
            prepare("s".into(), 1, &studio.source(), Some(&tracks), &studio.work).unwrap();
        assert_eq!(info.start, 0);
        assert_eq!(session.inputs.len(), 4);
        assert_eq!(info.tracks["drums"], info.loudness);
        assert_eq!(info.tracks["bass"], None);
        let warm = plan(
            &session.profile,
            Options {
                preset: Preset::Warm,
                ..Options::default()
            },
        );
        let clear = plan(
            &session.profile,
            Options {
                preset: Preset::Clear,
                ..Options::default()
            },
        );
        assert_ne!(warm.balance, clear.balance);
        let stereo = prepare("s".into(), 2, &studio.source(), None, &studio.work).unwrap();
        assert!(stereo.0.inputs.is_empty() && stereo.1.tracks.is_empty());
        assert_eq!(stereo.1.loudness, info.loudness);
    }

    #[test]
    fn listening_live_is_as_wide_as_the_reference() {
        let song = Profile {
            side: -10.0,
            widest: -10.0,
            ..Profile::default()
        };
        let width = |side| {
            let curve = OwnCurve {
                id: uuid::Uuid::nil(),
                levels: Curve::default(),
                side,
            };
            let options = Options {
                curve: Some(curve),
                ..Options::default()
            };
            plan(&song, options).width
        };
        assert_eq!([Some(-7.0), Some(-12.0), None].map(width), [3.0, 0.0, 2.5]);
    }

    #[test]
    fn estimates_the_requested_gain_and_reserves_peak_headroom() {
        let song = Profile {
            loudness: Some(-18.0),
            usual_peak: -5.0,
            ..Profile::default()
        };
        let options = Options {
            loudness: LoudnessTarget::Loud,
            ..Options::default()
        };
        let loud = plan(&song, options);
        assert_eq!((loud.gain, loud.ceiling), (9.0, -2.2));
        let quiet = Profile {
            loudness: Some(-45.0),
            usual_peak: -1.0,
            ..song
        };
        assert!(plan(&quiet, options).gain <= 11.0);
        let silence = plan(&Profile::default(), options);
        assert_eq!((silence.gain, silence.ratio), (0.0, 1.0));
    }
}
