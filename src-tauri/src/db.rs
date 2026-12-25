use crate::{
    configuration::SettingsPatch,
    error::{message, Result},
    flash::{DitPrecision, DIT_PRECISION},
    mastering::store::Master,
    types::{
        id, now, GenerateRequest, OutputKind, Settings, Song, SongFilter, SongPage, UpdateStream,
    },
};
use rusqlite::{params, Connection, ErrorCode, OptionalExtension, Transaction};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

mod migrations;

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

pub struct Database {
    connection: Mutex<Connection>,
    pub root: PathBuf,
}

const SONG_FILTER: &str = "FROM songs WHERE (?1='' OR title LIKE ?2 OR caption LIKE ?2 OR lyrics LIKE ?2)
    AND (?3=0 OR favorite=1) AND (?4='' OR group_id=?4)
    AND (?5='' OR (?5='none' AND (folder_id IS NULL OR folder_id NOT IN (SELECT id FROM folders))) OR folder_id=?5)
    AND (?6='' OR id=?6)
    AND (?7=0 OR (status='done' AND output_kind='audio' AND audio_missing=0 AND file IS NOT NULL))";

impl Database {
    pub fn open(root: &Path) -> Result<Self> {
        std::fs::create_dir_all(root)?;
        let path = root.join("music.db");
        let mut con = Connection::open(&path)?;
        con.busy_timeout(BUSY_TIMEOUT)?;
        migrations::upgrade(&mut con, &path, root)?;
        enable_wal(&con)?;
        con.execute(
            "UPDATE songs SET status='queued', message=NULL WHERE status='running'",
            [],
        )?;
        con.execute_batch(
            "UPDATE song_renditions SET status='queued' WHERE status='running';
             UPDATE song_masters SET status='queued' WHERE status IN ('separating','rendering');",
        )?;
        let db = Self {
            connection: Mutex::new(con),
            root: root.into(),
        };
        crate::stems::recover(&db)?;
        crate::training::recover(&db)?;
        Ok(db)
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().expect("database mutex poisoned")
    }

    pub fn settings(&self) -> Result<Settings> {
        let mut value = serde_json::to_value(Settings::default())?;
        let mut explicit_stream = false;
        let con = self.lock();
        let mut statement = con.prepare("SELECT key,value FROM settings")?;
        for row in
            statement.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        {
            let (key, text) = row?;
            if key == "update_stream_explicit" {
                explicit_stream = text == "true";
            } else if value.get(&key).is_some() {
                value[&key] = serde_json::from_str(&text)?;
            }
        }
        let mut settings: Settings = serde_json::from_value(value)?;
        // Older builds included their Stable default in every full settings write.
        if !explicit_stream && settings.update_stream == UpdateStream::Stable {
            settings.update_stream = crate::updates::bundled_stream();
        }
        crate::catalog::restore_supported_profile(&mut settings)?;
        if settings.models_dir.is_empty() {
            settings.models_dir = self.root.join("models").to_string_lossy().into();
        }
        if settings.songs_dir.is_empty() {
            settings.songs_dir = self.root.join("songs").to_string_lossy().into();
        }
        Ok(settings)
    }

    /// Update only this preference; callers serialize admission with configuration writers.
    pub fn set_expert_mode(&self, enabled: bool) -> Result<()> {
        self.set_preferences(&SettingsPatch {
            expert_mode: Some(enabled),
            ..Default::default()
        })
    }

    /// Only the desktop model manager can grant image analysis consent.
    pub(crate) fn set_vision_enabled(&self, enabled: bool) -> Result<()> {
        self.lock().execute(
            "INSERT INTO settings(key,value) VALUES('vision_enabled',?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [enabled.to_string()],
        )?;
        Ok(())
    }

    /// Update only provided preferences atomically, preserving unrelated configuration.
    pub fn set_preferences(&self, values: &SettingsPatch) -> Result<()> {
        let mut con = self.lock();
        let tx = con.transaction()?;
        for (key, value) in [
            ("expert_mode", values.expert_mode.map(serde_json::to_value)),
            (
                "cpu_iteration_behavior",
                values.cpu_iteration_behavior.map(serde_json::to_value),
            ),
            (
                "generate_cover_art",
                values.generate_cover_art.map(serde_json::to_value),
            ),
            (
                "labs_new_lyrics",
                values.labs_new_lyrics.map(serde_json::to_value),
            ),
            (
                "labs_older_gpus",
                values.labs_older_gpus.map(serde_json::to_value),
            ),
            (
                "labs_flash_vulkan",
                values.labs_flash_vulkan.map(serde_json::to_value),
            ),
            (
                "labs_acemusic_cpp",
                values.labs_acemusic_cpp.map(serde_json::to_value),
            ),
            ("stem_engine", values.stem_engine.map(serde_json::to_value)),
            (
                "flash_dit_precision",
                values.flash_dit_precision.map(serde_json::to_value),
            ),
            (
                "flash_low_vram",
                values.flash_low_vram.map(serde_json::to_value),
            ),
        ] {
            if let Some(value) = value {
                tx.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![key, value?.to_string()])?;
            }
        }
        if let Some(stream) = values.update_stream {
            Self::write_update_stream(&tx, stream)?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        self.save_settings_with_stream(settings, None)
    }

    pub(crate) fn save_settings_with_stream(
        &self,
        settings: &Settings,
        stream: Option<UpdateStream>,
    ) -> Result<()> {
        let mut con = self.lock();
        let tx = con.transaction()?;
        for (key, value) in serde_json::to_value(settings)?.as_object().unwrap() {
            if matches!(key.as_str(), "update_stream" | "vision_enabled") {
                continue;
            }
            tx.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![key, value.to_string()])?;
        }
        if let Some(stream) = stream {
            Self::write_update_stream(&tx, stream)?;
        }
        tx.commit()?;
        Ok(())
    }

    fn write_update_stream(tx: &Transaction<'_>, stream: UpdateStream) -> Result<()> {
        tx.execute(
            "INSERT INTO settings(key,value) VALUES('update_stream',?1),('update_stream_explicit','true')
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [serde_json::to_string(&stream)?],
        )?;
        Ok(())
    }

    pub fn songs(&self, filter: &SongFilter) -> Result<Vec<Song>> {
        let songs_dir = self.settings()?.songs_dir;
        let mut songs = Self::read_songs(&self.lock(), filter, &songs_dir, 500, 0)?;
        Self::enrich_songs(&mut songs);
        Ok(songs)
    }

    /// Count and read a page from the same snapshot, including when the offset is past the end.
    pub fn song_page(&self, filter: &SongFilter, offset: u32, limit: u32) -> Result<SongPage> {
        if !(1..=100).contains(&limit) {
            return Err(message("Song page size must be between 1 and 100"));
        }
        let songs_dir = self.settings()?.songs_dir;
        let (total, mut songs) = {
            let mut con = self.lock();
            let tx = con.transaction()?;
            let search = format!("%{}%", filter.q);
            let total = tx.query_row(
                &format!("SELECT COUNT(*) {SONG_FILTER}"),
                Self::song_filter_params(filter, &search),
                |row| row.get(0),
            )?;
            let songs = Self::read_songs(&tx, filter, &songs_dir, limit, offset)?;
            tx.commit()?;
            (total, songs)
        };
        Self::enrich_songs(&mut songs);
        Ok(SongPage { songs, total })
    }

    fn song_filter_params<'a>(
        filter: &'a SongFilter,
        search: &'a dyn rusqlite::ToSql,
    ) -> [&'a dyn rusqlite::ToSql; 7] {
        [
            &filter.q,
            search,
            &filter.favorites,
            &filter.group,
            &filter.folder,
            &filter.id,
            &filter.recorded,
        ]
    }

    fn read_songs(
        con: &Connection,
        filter: &SongFilter,
        songs_dir: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Song>> {
        let mut stmt = con.prepare_cached(&format!(
            "SELECT *,
                (SELECT COUNT(*) FROM songs older WHERE older.group_id=songs.group_id AND older.rowid<songs.rowid) AS variant_index,
                (SELECT COUNT(*) FROM songs siblings WHERE siblings.group_id=songs.group_id) AS variant_count,
                (SELECT COUNT(*) FROM stem_jobs j JOIN stem_sources s ON s.id=j.source_id WHERE s.song_id=songs.id AND j.status='done' AND json_extract(j.request,'$.preview')=0) AS stem_project_count,
                (SELECT COUNT(*) FROM stem_mixes m JOIN stem_jobs j ON j.id=m.project_id JOIN stem_sources s ON s.id=j.source_id WHERE s.song_id=songs.id) AS stem_mix_count,
                (SELECT j.status FROM stem_jobs j JOIN stem_sources s ON s.id=j.source_id WHERE s.song_id=songs.id AND json_extract(j.request,'$.preview')=0 ORDER BY j.created_at DESC LIMIT 1) AS stem_status,
                (SELECT json_group_array(json_object({rendition})) FROM (SELECT * FROM song_renditions WHERE song_id=songs.id ORDER BY steps)) AS renditions,
                (SELECT {master} FROM song_masters WHERE song_id=songs.id AND source=songs.file) AS master
             {SONG_FILTER} ORDER BY created_at DESC,rowid DESC LIMIT ?8 OFFSET ?9",
            rendition = crate::renditions::SUMMARY,
            master = crate::mastering::store::SUMMARY,
        ))?;
        let search = format!("%{}%", filter.q);
        let [q, pattern, favorites, group, folder, id, recorded] =
            Self::song_filter_params(filter, &search);
        let rows = stmt.query_map(
            params![q, pattern, favorites, group, folder, id, recorded, limit, offset],
            |row| {
                let file: Option<String> = row.get("file")?;
                let audio_missing: bool = row.get("audio_missing")?;
                let meta: Option<String> = row.get("result_meta")?;
                let result_meta: Option<Value> = meta.map(parse_json).transpose()?;
                let id: String = row.get("id")?;
                let has_cover = result_meta
                    .as_ref()
                    .is_some_and(|meta| meta["cover_art"].is_object());
                let mut master: Option<Master> = row
                    .get::<_, Option<String>>("master")?
                    .map(parse_json)
                    .transpose()?;
                let index: u32 = row.get("variant_index")?;
                let count: u32 = row.get("variant_count")?;
                Ok(Song {
                    cover_path: crate::cover_art::output_path(Path::new(songs_dir), &id, has_cover)
                        .map(|path| path.to_string_lossy().into()),
                    id,
                    stem_project_count: row.get("stem_project_count")?,
                    stem_mix_count: row.get("stem_mix_count")?,
                    stem_status: row.get("stem_status")?,
                    renditions: parse_json(row.get("renditions")?)?,
                    master_path: master
                        .as_mut()
                        .and_then(|master| master.locate(Path::new(songs_dir))),
                    master,
                    master_active: row.get("master_active")?,
                    group_id: row.get("group_id")?,
                    created_at: row.get("created_at")?,
                    started_at: row.get("started_at")?,
                    finished_at: row.get("finished_at")?,
                    status: row.get("status")?,
                    message: row.get("message")?,
                    title: row.get("title")?,
                    caption: row.get("caption")?,
                    lyrics: row.get("lyrics")?,
                    seed: row.get("seed")?,
                    params: parse_json(row.get("params")?)?,
                    result_meta,
                    engine: row.get("engine")?,
                    output_kind: row.get("output_kind")?,
                    path: file
                        .as_ref()
                        .filter(|_| !audio_missing)
                        .and_then(|f| safe_song_path(Path::new(songs_dir), f).ok())
                        .map(|p| p.to_string_lossy().into()),
                    audio_missing,
                    file,
                    favorite: row.get::<_, bool>("favorite")?,
                    folder_id: row.get("folder_id")?,
                    letter: if count > 1 && index < 26 {
                        char::from_u32(65 + index).unwrap().to_string()
                    } else {
                        String::new()
                    },
                })
            },
        )?;
        let mut songs = rows.collect::<std::result::Result<Vec<_>, _>>()?;
        for song in &mut songs {
            crate::remix_origin::RemixOrigin::restore(con, &mut song.params)?;
        }
        Ok(songs)
    }

    fn enrich_songs(songs: &mut [Song]) {
        for song in songs {
            if song.status != "done" || !song.output_kind.is_audio() {
                continue;
            }
            let mut metadata = song.result_meta.clone().unwrap_or_else(|| json!({}));
            if let Some(path) = song.path.as_deref() {
                let _ = crate::audio_facts::enrich_metadata(
                    Path::new(path),
                    &song.params,
                    &mut metadata,
                );
            } else {
                crate::audio_facts::unknown_duration(&song.params, &mut metadata);
            }
            if song.engine.as_deref() == Some("acestep_cpp") {
                crate::generation_limits::enrich_metadata(&song.params, &mut metadata);
            }
            song.result_meta = Some(metadata);
        }
    }

    /// One song by its ID. An empty ID names no song, although an empty filter matches all of them.
    pub fn song(&self, sid: &str) -> Result<Song> {
        if sid.is_empty() {
            return Err(message("Song not found"));
        }
        self.songs(&SongFilter {
            id: sid.into(),
            ..Default::default()
        })?
        .into_iter()
        .next()
        .ok_or_else(|| message("Song not found"))
    }

    pub fn enqueue(&self, req: &GenerateRequest) -> Result<Vec<String>> {
        self.enqueue_with_profile(req, None)
    }

    pub(crate) fn enqueue_with_profile(
        &self,
        req: &GenerateRequest,
        profile: Option<&crate::catalog::GenerationProfile>,
    ) -> Result<Vec<String>> {
        if req.remix.is_some() {
            let mut req = req.clone();
            self.prepare_generation(&mut req, None)?;
            self.enqueue_prepared(&req, profile)
        } else {
            self.enqueue_prepared(req, profile)
        }
    }

    /// Snapshot the remix source without holding the runtime admission lock.
    pub(crate) fn prepare_generation(
        &self,
        req: &mut GenerateRequest,
        codec: Option<&std::path::Path>,
    ) -> Result<()> {
        if req.remix.is_some() {
            let selection = self.request_selection(req)?;
            if selection.provider != "ace-step" {
                return Err(message("remix_ace_required"));
            }
            crate::reference_audio::prepare_remix(self, req, codec)?;
        }
        Ok(())
    }

    /// The model of a request, or the active one if it names none.
    pub(crate) fn request_selection(
        &self,
        req: &GenerateRequest,
    ) -> Result<crate::catalog::Selection> {
        if let Some(selection) = &req.model_selection {
            crate::catalog::required(selection)?;
            Ok(selection.clone())
        } else {
            Ok(crate::catalog::Selection::from_settings(&self.settings()?))
        }
    }

    pub(crate) fn enqueue_prepared(
        &self,
        req: &GenerateRequest,
        profile: Option<&crate::catalog::GenerationProfile>,
    ) -> Result<Vec<String>> {
        let selection = self.request_selection(req)?;
        if req.remix.is_some() && selection.provider != "ace-step" {
            return Err(message("remix_ace_required"));
        }
        let capabilities = crate::catalog::capabilities(&selection)?;
        let caption = crate::model_conditioning::caption(req, &selection.provider);
        let model_input = crate::model_conditioning::runner_input(req, &selection, &caption);
        let duration =
            crate::generation_limits::validate_effective_request(req, &capabilities, &model_input)?;
        if let Some(reference) = &req.reference_audio {
            crate::reference_audio::resolve(&self.root, reference)?;
        }
        if req.inference_steps > crate::generation_limits::MAX_INFERENCE_STEPS
            || req.bpm > 300
            || req.seed.checked_add(req.variants as i64).is_none()
            || req
                .lm_temperature
                .is_some_and(|n| !n.is_finite() || !(0.0..=3.0).contains(&n))
        {
            return Err(message("Invalid generation parameters"));
        }
        if model_input.is_empty() {
            return Err(message("Please enter a prompt or style"));
        }
        let group = req.group_id.clone().unwrap_or_else(id);
        let lyrics = if !capabilities.output_kind.is_audio() {
            None
        } else if req.instrumental && capabilities.lyrics {
            Some("[Instrumental]")
        } else {
            Some(req.lyrics.trim())
        };
        let mut params = serde_json::to_value(req)?;
        if let Some(requested) = &req.lora {
            let settings = self.settings()?;
            let adapter = crate::lora::resolve(
                &self.root,
                std::path::Path::new(&settings.models_dir),
                &selection,
                requested,
            )?;
            params["lora_adapter"] = serde_json::to_value(adapter)?;
        } else if params["ace"]["adapter"]
            .as_str()
            .is_some_and(|adapter| !adapter.trim().is_empty())
        {
            return Err(message("lora_missing"));
        }
        if let Some(requested) = &req.yue2_nar_lora {
            let settings = self.settings()?;
            crate::lora::store_nar(
                &self.root,
                std::path::Path::new(&settings.models_dir),
                &selection,
                &mut params,
                requested,
            )?;
        }
        params["duration"] = json!(duration);
        if let Some(profile) = profile {
            params["generation_profile"] = serde_json::to_value(profile)?;
        }
        if capabilities.advanced {
            params["inference_steps"] = json!(crate::generation_limits::effective_steps(
                Some(u64::from(req.inference_steps)),
                &selection.synthesis,
            ));
            params["use_cot_caption"] = json!(!req.keep_caption);
        }
        if let Some(range) = capabilities.step_range() {
            params["inference_steps"] = json!(
                crate::generation_limits::effective_configured_steps(req.inference_steps, range,)
            );
        }
        if let Some(range) = capabilities.cfg_range() {
            params["cfg_scale"] = json!(crate::generation_limits::effective_cfg_scale(
                req.cfg_scale,
                range,
            ));
        }
        let precision = DitPrecision::for_new_song(self, &selection, req.flash.as_ref())?;
        if let Some(precision) = precision {
            params[DIT_PRECISION] = json!(precision);
        }
        params["caption"] = json!(caption);
        params["model_input"] = json!(model_input);
        params["lyrics"] = json!(lyrics.unwrap_or_default());
        req.inference_options.validate(&selection, &params)?;
        let mut con = self.lock();
        let tx = con.transaction()?;
        let folder = req.folder_id.as_ref().filter(|f| {
            tx.query_row("SELECT COUNT(*) FROM folders WHERE id=?1", [f], |r| {
                r.get::<_, u32>(0)
            })
            .unwrap_or(0)
                > 0
        });
        let mut ids = Vec::new();
        let random_seed_range = capabilities
            .max_seed
            .map_or(i32::MAX as u128, |maximum| u128::from(maximum) + 1);
        for i in 0..req.variants {
            let sid = id();
            let seed = if req.seed < 0 {
                (uuid::Uuid::new_v4().as_u128() % random_seed_range) as i64
            } else {
                req.seed + i as i64
            };
            params["seed"] = json!(seed);
            crate::inference_options::store_effective(&selection, &mut params)?;
            if req.yue2.as_ref().and_then(|options| options.lm_seed) == Some(-1) {
                params["yue2"]["lm_seed"] = json!(uuid::Uuid::new_v4().as_u128() as u32);
            }
            tx.execute("INSERT INTO songs(id,group_id,created_at,status,title,caption,lyrics,seed,params,folder_id,output_kind) VALUES(?1,?2,?3,'queued',?4,?5,?6,?7,?8,?9,?10)", params![sid,group,now(),nonempty(&req.title),caption,lyrics,seed,params.to_string(),folder,capabilities.output_kind.as_str()])?;
            ids.push(sid);
        }
        tx.commit()?;
        Ok(ids)
    }

    pub fn claim_next(&self) -> Result<Option<(String, Value)>> {
        let mut con = self.lock();
        let tx = con.transaction()?;
        let next = {
            let mut stmt = tx.prepare("SELECT id,params FROM songs WHERE status='queued' ORDER BY created_at,rowid LIMIT 1")?;
            let mut rows = stmt.query([])?;
            rows.next()?
                .map(|r| Ok::<_, rusqlite::Error>((r.get::<_, String>(0)?, parse_json(r.get(1)?)?)))
                .transpose()?
        };
        if let Some((sid, _)) = &next {
            tx.execute(
                "UPDATE songs SET status='running',message='0:00',started_at=?2 WHERE id=?1",
                params![sid, now()],
            )?;
        }
        tx.commit()?;
        Ok(next)
    }

    pub fn busy(&self) -> Result<bool> {
        Ok(self.lock().query_row(
            "SELECT (SELECT COUNT(*) FROM songs WHERE status IN ('running','queued'))
                + (SELECT COUNT(*) FROM song_renditions WHERE status IN ('running','queued'))",
            [],
            |r| r.get::<_, u32>(0),
        )? > 0)
    }

    pub(crate) fn pending_song_params(&self) -> Result<Vec<Value>> {
        let con = self.lock();
        let mut stmt = con.prepare(
            "SELECT params FROM songs WHERE status IN ('running','queued')
                 OR id IN (SELECT song_id FROM song_renditions WHERE status IN ('running','queued'))",
        )?;
        let rows = stmt.query_map([], |row| parse_json(row.get(0)?))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn progress(&self, sid: &str, text: &str) -> Result<()> {
        self.lock().execute(
            "UPDATE songs SET message=?1 WHERE id=?2 AND status='running'",
            params![text, sid],
        )?;
        Ok(())
    }

    pub fn finish(&self, sid: &str, file: &str, meta: &Value) -> Result<bool> {
        self.finish_with_engine(sid, file, meta, "acestep_cpp")
    }

    pub fn finish_with_engine(
        &self,
        sid: &str,
        file: &str,
        meta: &Value,
        engine: &str,
    ) -> Result<bool> {
        self.finish_output(sid, file, meta, engine, OutputKind::Audio)
    }

    pub fn finish_output(
        &self,
        sid: &str,
        file: &str,
        meta: &Value,
        engine: &str,
        output_kind: OutputKind,
    ) -> Result<bool> {
        let mut meta = meta.clone();
        if meta["generated_title"]
            .as_str()
            .and_then(nonempty)
            .is_none()
            && meta["title_generation_error"].as_str().is_some()
        {
            meta["generated_title"] = crate::random_titles::random_title().into();
        }
        Ok(self.lock().execute("UPDATE songs SET status='done',message=NULL,audio_missing=0,file=?1,result_meta=?2,engine=?5,finished_at=?3,output_kind=?7,title=CASE WHEN title IS NULL OR trim(title)='' THEN COALESCE(?6,title) ELSE title END WHERE id=?4 AND status='running'", params![file, meta.to_string(), now(), sid, engine, meta["generated_title"].as_str().and_then(nonempty), output_kind.as_str()])? == 1)
    }

    pub fn fail(&self, sid: &str, error: &str) -> Result<()> {
        self.lock().execute("UPDATE songs SET status='error',message=?1,finished_at=?2 WHERE id=?3 AND status='running'", params![error, now(), sid])?;
        Ok(())
    }

    pub fn retry(&self, sid: &str) -> Result<()> {
        self.lock().execute("UPDATE songs SET status='queued',message=NULL WHERE id=?1 AND status IN ('error','cancelled')", [sid])?;
        Ok(())
    }

    /// Cancel only pending work, even if completion races with the caller.
    pub fn cancel_song(&self, id: &str) -> Result<bool> {
        let mut con = self.lock();
        let tx = con.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let status: String = tx
            .query_row("SELECT status FROM songs WHERE id=?1", [id], |r| r.get(0))
            .optional()?
            .ok_or_else(|| message("Song not found"))?;
        let cancelled = matches!(status.as_str(), "queued" | "running");
        if cancelled {
            tx.execute(
                "UPDATE songs SET status='cancelled',message=NULL,finished_at=?2 WHERE id=?1 AND status IN ('queued','running')",
                params![id, now()],
            )?;
        }
        tx.commit()?;
        Ok(cancelled)
    }

    /// Delete terminal songs under the same lock used by retries and worker completion.
    pub fn delete_song(&self, id: &str) -> Result<()> {
        let songs_dir = self.settings()?.songs_dir;
        let mut con = self.lock();
        let tx = con.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let (status, file, audio_missing, has_cover): (String, Option<String>, bool, bool) = tx
            .query_row(
                "SELECT status,file,audio_missing,COALESCE(json_type(result_meta,'$.cover_art')='object',0) FROM songs WHERE id=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?
            .ok_or_else(|| message("Song not found"))?;
        if matches!(status.as_str(), "queued" | "running") {
            return Err(message("Cancel the song before deleting it"));
        }
        let mut files = crate::renditions::remove(&tx, id)?;
        files.extend(crate::mastering::store::remove(&tx, id)?);
        tx.execute("DELETE FROM songs WHERE id=?1", [id])?;
        files.extend(file.filter(|_| !audio_missing));
        for file in files {
            let path = safe_song_path(Path::new(&songs_dir), &file)?;
            match std::fs::remove_file(path) {
                Ok(()) => (),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                Err(error) => return Err(error.into()),
            }
        }
        tx.commit()?;
        drop(con);
        if let Some(cover) = crate::cover_art::output_path(Path::new(&songs_dir), id, has_cover) {
            if let Err(error) = std::fs::remove_file(cover) {
                tracing::warn!(%error, "Could not remove deleted song's cover art");
            }
        }
        crate::audio_export::remove_cached(&self.root, id);
        crate::mastering::separation::discard_unused(self)
    }

    pub fn patch(&self, sid: &str, patch: &Value) -> Result<()> {
        let mut con = self.lock();
        let tx = con.transaction()?;
        if let Some(v) = patch.get("title").and_then(Value::as_str) {
            tx.execute(
                "UPDATE songs SET title=?1 WHERE id=?2",
                params![nonempty(v), sid],
            )?;
        }
        if let Some(v) = patch.get("favorite").and_then(Value::as_bool) {
            tx.execute("UPDATE songs SET favorite=?1 WHERE id=?2", params![v, sid])?;
        }
        if let Some(v) = patch.get("folder_id") {
            let folder = v.as_str().filter(|s| !s.is_empty());
            if let Some(fid) = folder {
                if tx.query_row("SELECT COUNT(*) FROM folders WHERE id=?1", [fid], |r| {
                    r.get::<_, u32>(0)
                })? == 0
                {
                    return Err(message("Folder not found"));
                }
            }
            tx.execute(
                "UPDATE songs SET folder_id=?1 WHERE id=?2",
                params![folder, sid],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
}

/// Retry the journal mode switch when another opener briefly holds a SQLite lock.
fn enable_wal(con: &Connection) -> rusqlite::Result<()> {
    let deadline = Instant::now() + BUSY_TIMEOUT;
    loop {
        match con.pragma_update(None, "journal_mode", "WAL") {
            Err(error)
                if error.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
                    && Instant::now() < deadline =>
            {
                thread::sleep(Duration::from_millis(10));
            }
            result => return result,
        }
    }
}

pub fn safe_song_path(root: &Path, file: &str) -> Result<PathBuf> {
    if file.is_empty()
        || file.contains(['/', '\\'])
        || file == "."
        || file == ".."
        || file.contains(':')
    {
        return Err(message("Invalid song filename"));
    }
    let path = root.join(file);
    if path.exists() && !path.canonicalize()?.starts_with(root.canonicalize()?) {
        return Err(message("Song is outside its library"));
    }
    Ok(path)
}

fn nonempty(s: &str) -> Option<&str> {
    if s.trim().is_empty() {
        None
    } else {
        Some(s.trim())
    }
}
pub(crate) fn parse_json<T: serde::de::DeserializeOwned>(s: String) -> rusqlite::Result<T> {
    serde_json::from_str(&s).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}
