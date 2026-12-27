//! Curves on their way into another library.
use super::*;
use crate::mastering::own_curves::transfer::import;
use rusqlite::{types::Value, Connection};

const ID: &str = "4d2b6e0a-0000-4000-8000-000000000001";

fn flat(level: f64) -> String {
    serde_json::to_string(&Curve::from_fn(|frequency| {
        Some(if frequency > 3_000.0 { level } else { 0.0 })
    }))
    .unwrap()
}

/// The library of `studio` with an attached one that holds `curves`.
fn attached(state: &AppState, curves: &[[Value; 4]]) {
    let con = state.db.lock();
    con.execute_batch(
        "ATTACH ':memory:' AS legacy;
         CREATE TABLE legacy.master_curves(id,name,levels,created_at,side);",
    )
    .unwrap();
    for curve in curves {
        con.execute(
            "INSERT INTO legacy.master_curves(id,name,levels,created_at) VALUES(?1,?2,?3,?4)",
            rusqlite::params_from_iter(curve),
        )
        .unwrap();
    }
}

fn row(id: &str, name: &str, levels: &str) -> [Value; 4] {
    [id, name, levels, "2026-01-01"].map(|text| Value::Text(text.into()))
}

#[test]
fn damaged_curves_stay_behind_and_are_counted() {
    let (_root, state) = studio();
    let levels = flat(-6.0);
    let numbered = |last: u32| format!("4d2b6e0a-0000-4000-8000-0000000001{last:02}");
    let mut curves = vec![
        row(ID, "Good", &levels),
        row("broken", "Bad id", &levels),
        row(&numbered(1), "Two\nlines", &levels),
        row(&numbered(2), "Short", "[0.0]"),
        row(&numbered(3), "Extreme", &levels.replacen("0.0", "500.0", 1)),
        row(
            &numbered(4),
            "No body",
            &format!("[{}]", vec!["null"; BANDS].join(",")),
        ),
        row(&numbered(5), "No numbers", "{}"),
    ];
    // Every column can hold each of these in a damaged library.
    for (index, damage) in [
        Value::Null,
        Value::Integer(7),
        Value::Real(0.5),
        Value::Blob(vec![0xff, 0xfe]),
    ]
    .iter()
    .enumerate()
    {
        for column in 0..4 {
            let last = 10 + 4 * index as u32 + column as u32;
            let mut curve = row(&numbered(last), &format!("Damaged {last}"), &levels);
            curve[column] = damage.clone();
            curves.push(curve);
        }
    }
    let bad = curves.len() - 1;
    attached(&state, &curves);
    let con = state.db.lock();
    // Text that is not UTF-8.
    for column in ["id", "name", "levels", "created_at"] {
        let id = numbered(50 + column.len() as u32);
        con.execute(
            "INSERT INTO legacy.master_curves(id,name,levels,created_at) VALUES(?1,?1,?2,'2026-01-01')",
            [&id, &levels],
        )
        .unwrap();
        con.execute(
            &format!("UPDATE legacy.master_curves SET {column}=CAST(x'fffe' AS TEXT) WHERE id=?1"),
            [&id],
        )
        .unwrap();
    }
    assert_eq!(import(&con).unwrap(), bad + 4);
    drop(con);
    let kept = state.db.master_curves().unwrap();
    assert_eq!(
        kept.iter()
            .map(|curve| curve.name.as_str())
            .collect::<Vec<_>>(),
        ["Good"]
    );
}

#[test]
fn curves_in_use_stay_behind_unless_they_are_the_same() {
    let (_root, state) = studio();
    let here = state
        .db
        .add_master_curve("Here", &serde_json::from_str(&flat(-6.0)).unwrap(), None)
        .unwrap();
    let id = here.id.to_string();
    attached(
        &state,
        &[
            row(&id, "Same under an older name", &flat(-6.0)),
            row(&id, "Same number", &flat(9.0)),
            row(ID, "Here", &flat(9.0)),
        ],
    );
    assert_eq!(import(&state.db.lock()).unwrap(), 2);
    assert_eq!(state.db.master_curves().unwrap(), [here]);
}

#[test]
fn a_missing_table_is_an_error() {
    let (_root, state) = studio();
    let con: &Connection = &state.db.lock();
    con.execute_batch("ATTACH ':memory:' AS legacy").unwrap();
    assert!(import(con).is_err());
}

#[test]
fn an_imported_master_never_takes_another_curve_with_its_id() {
    let (_root, state) = studio();
    let levels: Curve = serde_json::from_str(&flat(-6.000_000_1)).unwrap();
    let here = state.db.add_master_curve("Here", &levels, None).unwrap().id;
    attached(&state, &[]);
    let add = |master: &str, levels: &str| {
        let options = format!(r#"{{"curve":{{"id":"{here}","levels":{levels}}},"tracks":false}}"#);
        let result = format!(r#"{{"options":{options}}}"#);
        state
            .db
            .lock()
            .execute(
                "INSERT INTO song_masters(id,song_id,source,options,status,result,created_at)
             VALUES(?1,'song',?1,?2,'done',?3,'2026-01-01')",
                [master, &options, &result],
            )
            .unwrap();
    };
    add("same", &serde_json::to_string(&levels).unwrap());
    add("other", &flat(9.0));
    add("twin", &flat(9.0));
    add("third", &flat(7.0));
    add("damaged", "[1]");
    state
        .db
        .lock()
        .execute(
            "INSERT INTO song_masters(id,song_id,source,options,status,created_at)
         VALUES('plain','song','plain','not json','done','2026-01-01')",
            [],
        )
        .unwrap();
    import(&state.db.lock()).unwrap();
    let ids = |master: &str| -> [String; 2] {
        state.db.lock().query_row(
            "SELECT json_extract(options,'$.curve.id'),json_extract(result,'$.options.curve.id')
             FROM song_masters WHERE id=?1", [master], |row| Ok([row.get(0)?, row.get(1)?])).unwrap()
    };
    assert_eq!(ids("same"), [here.to_string(), here.to_string()]);
    let [options, result] = ids("other");
    assert_eq!(options, result);
    assert_eq!(ids("twin"), [options.clone(), result]);
    assert_ne!(ids("third")[0], options);
    for master in ["other", "twin", "third", "damaged"] {
        for id in ids(master) {
            let id = Uuid::parse_str(&id).unwrap();
            assert_ne!(id, here);
            let error = state.db.resolve_curve(aiming_for(id)).unwrap_err();
            assert_eq!(error.to_string(), "master_curve_unknown");
        }
    }
}

#[test]
fn a_curve_brings_its_width_along_unless_it_is_damaged() {
    let (_root, state) = studio();
    let levels = flat(-6.0);
    let widths = [
        ("Wide", Value::Real(-4.5), Some(Some(-4.5))),
        ("Old", Value::Null, Some(None)),
        ("Far", Value::Real(500.0), None),
        ("Endless", Value::Real(f64::INFINITY), None),
        ("Text", Value::Text("wide".into()), None),
        ("Bytes", Value::Blob(vec![1]), None),
    ];
    let id = |index: usize| format!("4d2b6e0a-0000-4000-8000-00000000020{index}");
    attached(&state, &[]);
    for (index, (name, side, _)) in widths.iter().enumerate() {
        let sql = "INSERT INTO legacy.master_curves VALUES(?1,?2,?3,'2026-01-01',?4)";
        let row = rusqlite::params![id(index), name, levels, side];
        state.db.lock().execute(sql, row).unwrap();
    }
    assert_eq!(import(&state.db.lock()).unwrap(), 4);
    for (index, (name, _, expected)) in widths.into_iter().enumerate() {
        let options = aiming_for(Uuid::parse_str(&id(index)).unwrap());
        let side = state.db.resolve_curve(options).ok();
        assert_eq!(
            side.map(|options| options.curve.unwrap().side),
            expected,
            "{name}"
        );
    }
}
