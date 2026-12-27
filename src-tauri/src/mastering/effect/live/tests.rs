use super::*;
use std::path::PathBuf;
use vst3_host_client::{check, Check};

#[test]
fn neither_an_old_packet_nor_a_late_stop_can_reach_another_insert() {
    let mut insert = Insert::default();
    let first = CancellationToken::new();
    let _a = insert.start(1, first.clone()).unwrap();
    let b = insert.start(2, CancellationToken::new()).unwrap();
    assert!(first.is_cancelled());
    insert.stop(1);
    assert!(insert.send(1, Command::Window(false)).is_err());
    insert.send(2, Command::Window(true)).unwrap();
    assert!(matches!(b.try_recv(), Ok(Command::Window(true))));
    insert.stop(3);
    assert!(insert.start(3, CancellationToken::new()).is_err());
}

#[test]
#[ignore = "needs the host next to the app"]
fn real_live_effect_processes_stereo_while_its_window_is_open_and_closed() {
    let bundle = PathBuf::from(std::env::var("VST3_PLUGINS").unwrap()).join("test-effects.vst3");
    let found = check(
        &Check {
            bundle: &bundle,
            hidden: true,
        },
        || false,
    )
    .unwrap();
    let plugin = found
        .effects
        .iter()
        .find(|p| p.name == "Delayed Gain")
        .unwrap();
    let mut insert = Insert::default();
    let cancel = CancellationToken::new();
    let commands = insert.start(1, cancel.clone()).unwrap();
    let (events, changes) = mpsc::channel();
    let next = || changes.recv_timeout(Duration::from_secs(8)).unwrap();
    let plugin_id = plugin.id.clone();
    let host = std::thread::spawn(move || {
        let job = Live {
            plugin: &plugin_id,
            state: None,
            title: "Test",
            hidden: true,
            tempo: 108.0,
            rate: 48000,
            patience: Duration::from_secs(5),
        };
        run(&job, &cancel, commands, |change| {
            events.send(change).unwrap()
        })
    });
    assert_eq!(next(), LiveChange::Ready(1234));
    let play = |frame: u32| {
        let (reply, result) = oneshot::channel();
        let data = (0..2048)
            .map(|i| (frame + i % 1024 + (i / 1024) * 10000) as f32 / 65536.0)
            .flat_map(f32::to_le_bytes)
            .collect();
        insert
            .send(
                1,
                Command::Audio {
                    position: frame,
                    reset: frame == 0,
                    data,
                    reply,
                },
            )
            .unwrap();
        let bytes = result.blocking_recv().unwrap().unwrap();
        assert_eq!(bytes.len(), 2048 * size_of::<f32>());
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(f32::from_le_bytes)
            .collect::<Vec<_>>()
    };
    assert_eq!(play(0), vec![0.0; 2048]);
    insert.send(1, Command::Window(true)).unwrap();
    assert_eq!(next(), LiveChange::Opened);
    assert_eq!(play(1024)[211], 1.0 / 65536.0);
    let (reply, result) = oneshot::channel();
    insert.send(1, Command::Settings(reply)).unwrap();
    let saved = result.blocking_recv().unwrap().unwrap();
    assert!(!saved.0.is_empty());
    insert.send(1, Command::Window(false)).unwrap();
    assert_eq!(next(), LiveChange::Settings(saved));
    assert_eq!(next(), LiveChange::Closed);
    assert_eq!(play(2048)[1024], (2048.0 - 1234.0 + 10000.0) / 65536.0);
    let start = std::time::Instant::now();
    for block in 3..103 {
        let frame = block * 1024;
        let samples = play(frame);
        assert_eq!(samples[0], (frame - 1234) as f32 / 65536.0);
        assert_eq!(samples[2047], (frame - 1234 + 11023) as f32 / 65536.0);
    }
    println!(
        "100 live stereo packets through the host in {:?}",
        start.elapsed()
    );
    insert.stop(1);
    assert!(matches!(
        host.join().unwrap(),
        Ok(()) | Err(Error::Cancelled)
    ));
}
