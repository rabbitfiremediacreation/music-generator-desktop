pub mod admission;
mod analysis_format;
mod appimage;
mod audio_decode;
pub mod audio_export;
pub mod audio_facts;
pub mod audio_import;
mod audio_provenance;
mod audio_upload;
pub mod catalog;
mod commands;
pub mod configuration;
mod cover_art;
pub mod cuda_runtime;
pub mod db;
pub mod download;
pub mod engine;
pub mod engine_packages;
pub mod error;
pub mod exports;
mod flash;
pub mod folder_grants;
mod folder_move;
pub mod form_preferences;
pub mod generation_limits;
pub mod hardware;
mod hugging_face_token;
pub mod import;
pub mod inference_options;
mod install_staging;
mod jobs;
pub mod labs;
mod lan_tls;
mod launch_location;
mod leftovers;
pub mod library;
mod lora;
pub mod magnet;
pub mod manifest;
pub mod mastering;
pub mod mcp;
pub mod media_folder;
mod menu;
mod mlx_build;
mod model_commands;
mod model_conditioning;
mod model_runs;
pub mod models_folder;
pub mod paths;
pub mod phone_access;
pub mod power;
mod problem_report;
mod process_output;
mod random_titles;
pub mod redirection_guard;
mod reference_audio;
mod remix_origin;
pub mod renditions;
pub mod runtime;
pub mod sandbox;
pub mod setup;
mod signal;
mod startup;
mod startup_windows;
pub mod state;
pub mod stems;
pub mod synthesis_policy;
mod text_budget;
pub mod titles;
pub mod training;
pub mod trash;
pub mod types;
mod updates;
pub mod verification;
mod vision;
mod windows;
mod work_folder;

use std::sync::Arc;
use tauri::{Emitter, Manager};

pub fn run() {
    let started = std::time::Instant::now();
    #[cfg(windows)]
    windows::configure_runtime();
    let app = tauri::Builder::default()
        .manage(vision::DesktopRequest::default())
        .register_asynchronous_uri_scheme_protocol("cover-thumb", cover_art::thumbnail::handle)
        .register_asynchronous_uri_scheme_protocol("audio-analysis", audio_upload::handle)
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app
                .get_webview_window("splash")
                .or_else(|| app.get_webview_window("main"))
            {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .on_window_event(|window, event| {
            if window.label() == "splash"
                && matches!(
                    event,
                    tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed
                )
                && window
                    .try_state::<startup::Startup>()
                    .is_none_or(|startup| startup.should_exit_on_splash_close())
            {
                window.app_handle().exit(0);
            }
        })
        .plugin(
            {
                let builder = tauri_plugin_window_state::Builder::default();
                #[cfg(windows)]
                let builder = builder.skip_initial_state("main");
                builder
            }
            .with_denylist(&["splash"])
            .with_state_flags(
                tauri_plugin_window_state::StateFlags::all()
                    - tauri_plugin_window_state::StateFlags::DECORATIONS
                    - tauri_plugin_window_state::StateFlags::VISIBLE,
            )
            .build(),
        )
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            {
                use tauri::Listener;
                menu::install(app)?;
                let handle = app.handle().clone();
                app.listen("settings-changed", move |_| {
                    updates::macos::configure(&handle)
                });
            }
            #[cfg(target_os = "macos")]
            let root = sandbox::data_root();
            #[cfg(not(target_os = "macos"))]
            let root = app.path().app_local_data_dir()?;
            #[cfg(debug_assertions)]
            let root = std::env::var_os("MUSIC_GENERATOR_DEV_DATA_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or(root);
            let resources = resource_directory(app)?;
            startup_windows::initialize(app, root, resources, started)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            stems::desktop::stem_models,
            stems::desktop::stem_search,
            stems::desktop::stem_cancel_search,
            stems::desktop::stem_hf_check,
            stems::desktop::stem_check_update,
            stems::desktop::stem_install_engine,
            stems::desktop::stem_install_model,
            stems::desktop::stem_pause_transfer,
            stems::desktop::stem_discard_partial,
            stems::desktop::stem_model_removal,
            stems::desktop::stem_remove_model,
            stems::desktop::stem_activate_model,
            stems::desktop::stem_song_source,
            stems::desktop::stem_pick_sources,
            stems::desktop::stem_source_audio,
            stems::desktop::stem_project_audio,
            stems::desktop::stem_add_track,
            stems::desktop::stem_merge_tracks,
            stems::desktop::stem_generate_track,
            stems::desktop::stem_prepare_track_model,
            stems::desktop::stem_cancel_track_generation,
            stems::voice::commands::stem_voices,
            stems::voice::commands::stem_voice_install_model,
            stems::voice::commands::stem_voice_import,
            stems::voice::commands::stem_voice_remove,
            stems::voice::commands::stem_voice_convert,
            stems::desktop::stem_spectral_preview,
            stems::desktop::stem_spectral_scan,
            stems::desktop::stem_spectral_audition,
            stems::desktop::stem_repair_spectrum,
            stems::desktop::stem_relink_source,
            stems::effect::commands::stem_track_effects,
            stems::effect::commands::stem_open_effect,
            stems::effect::commands::stem_apply_effect,
            stems::effect::commands::stem_clean_effects,
            stems::desktop::stem_preflight,
            stems::desktop::stem_start,
            stems::desktop::stem_jobs,
            stems::desktop::stem_job,
            stems::desktop::stem_latest_project,
            stems::desktop::stem_remove_project,
            stems::desktop::stem_cancel,
            stems::desktop::stem_retry,
            stems::desktop::stem_mixes,
            stems::desktop::stem_save_mix,
            stems::desktop::stem_start_export,
            stems::desktop::stem_exports,
            stems::desktop::stem_cancel_export,
            stems::desktop::stem_save_export,
            stems::desktop::stem_open_export,
            training::desktop::training_datasets,
            training::desktop::training_dataset,
            training::desktop::training_create_dataset,
            training::desktop::training_update_dataset,
            training::desktop::training_delete_dataset,
            training::desktop::training_pick,
            training::desktop::training_import_file,
            training::desktop::training_import_song,
            training::desktop::training_update_recording,
            training::desktop::training_remove_recording,
            training::desktop::training_recording_audio,
            training::desktop::training_add_clip,
            training::desktop::training_update_clip,
            training::desktop::training_remove_clip,
            training::desktop::training_split_clip,
            training::jobs::desktop::training_trainers,
            training::jobs::desktop::training_check,
            training::jobs::desktop::training_jobs,
            training::jobs::desktop::training_start,
            training::jobs::desktop::training_stop,
            training::jobs::desktop::training_resume,
            training::jobs::desktop::training_restart,
            training::jobs::desktop::training_download_weights,
            training::jobs::desktop::training_delete_job,
            training::take_over::training_take_over,
            training::comparison::desktop::training_comparison_offer,
            training::comparison::desktop::training_compare,
            training::comparison::desktop::training_stop_samples,
            training::comparison::desktop::training_delete_comparison,
            training::comparison::desktop::training_sample_audio,
            startup::startup_status,
            startup::startup_splash_progress,
            startup::startup_allowed,
            startup::splash_ready,
            startup::startup_error,
            startup::runtime_error,
            startup::retry_startup,
            startup::startup_show_main,
            startup::startup_complete,
            commands::setup_models,
            commands::setup_library,
            engine_packages::engine_package_status,
            engine_packages::install_engine_package,
            engine_packages::remove_engine_package,
            commands::setup_estimate,
            commands::cancel_setup,
            commands::cuda_status,
            commands::install_cuda_runtime,
            commands::import_library,
            commands::preview_import,
            commands::preview_library_move,
            commands::list_songs,
            commands::list_song_page,
            commands::get_song,
            cover_art::desktop::generate_song_cover,
            cover_art::batch::missing_cover_count,
            cover_art::batch::generate_missing_covers,
            cover_art::batch::cancel_missing_covers,
            cover_art::desktop::cancel_song_cover,
            cover_art::desktop::install_cover_art,
            commands::read_song_audio,
            commands::generate,
            commands::patch_song,
            commands::cancel_song,
            trash::commands::delete_song,
            trash::commands::list_trash,
            trash::commands::restore_song,
            trash::commands::purge_songs,
            commands::retry_song,
            commands::list_folders,
            commands::save_folder,
            commands::delete_folder,
            commands::queue,
            commands::work_queue,
            commands::completed_work,
            commands::cancel_download,
            commands::get_settings,
            menu::configure_app_menu,
            mcp::settings::get_mcp_settings,
            mcp::settings::get_mcp_http_connection,
            mcp::settings::save_mcp_settings,
            commands::open_songs_folder,
            commands::save_settings,
            commands::get_generation_form_preferences,
            commands::generation_policy,
            text_budget::song_text_budget,
            commands::save_generation_form_preferences,
            commands::health,
            commands::export_file,
            commands::check_update,
            commands::exit_app,
            paths::dialog_directory,
            paths::pick_folder,
            phone_access::phone_access_status,
            phone_access::set_phone_access,
            audio_import::pick_and_analyze_audio,
            reference_audio::pick_reference_audio,
            model_commands::model_catalog,
            model_runs::desktop::model_runs,
            model_runs::desktop::model_run_report,
            lora::commands::list_lora_suggestions,
            lora::commands::search_loras,
            lora::commands::install_lora,
            lora::commands::install_curated_lora,
            lora::commands::remove_lora,
            lora::local::import_lora,
            model_commands::preview_models_folder,
            model_commands::change_models_folder,
            media_folder::commands::preview_media_folder,
            media_folder::commands::change_media_folder,
            model_commands::hugging_face_token_status,
            model_commands::set_hugging_face_token,
            model_commands::discover_hugging_face_models,
            model_commands::adopt_hugging_face_model,
            model_commands::use_models,
            model_commands::verify_imported_models,
            model_commands::verify_installed_model,
            model_commands::select_models,
            model_commands::remove_model,
            model_commands::download_title_model,
            mastering::commands::master_song,
            mastering::commands::cancel_master,
            mastering::commands::remove_master,
            mastering::commands::select_master,
            mastering::commands::preview_master,
            mastering::commands::cancel_master_preview,
            mastering::monitor::open_master_monitor,
            mastering::monitor::master_monitor_track,
            mastering::monitor::master_monitor_plan,
            mastering::monitor::close_master_monitor,
            mastering::commands::propose_master,
            mastering::commands::has_master_tracks,
            mastering::commands::master_style,
            mastering::effect::commands::master_effects,
            mastering::effect::commands::search_master_effects,
            mastering::effect::commands::check_master_effect,
            mastering::effect::commands::open_master_effect,
            mastering::effect::commands::stop_master_effect,
            mastering::effect::commands::chosen_master_effect,
            mastering::effect::live::start_master_insert,
            mastering::effect::live::process_master_insert,
            mastering::effect::live::master_insert_window,
            mastering::effect::live::master_insert_settings,
            mastering::effect::live::stop_master_insert,
            mastering::own_curves::commands::master_curves,
            mastering::own_curves::commands::pick_master_curve_files,
            mastering::own_curves::commands::create_master_curve,
            mastering::own_curves::commands::cancel_master_curve,
            mastering::own_curves::commands::release_master_curve_files,
            mastering::own_curves::commands::rename_master_curve,
            mastering::own_curves::commands::delete_master_curve,
            flash::commands::flash_terms,
            flash::commands::flash_accept_terms,
            flash::commands::flash_reset_consent,
            flash::commands::flash_status,
            flash::commands::flash_install_runtime,
            flash::commands::flash_verify_runtime,
            flash::commands::flash_remove_runtime,
            flash::commands::flash_clear_sessions,
            flash::commands::flash_live,
            flash::commands::flash_pcm,
            flash::commands::flash_control,
            flash::commands::flash_rerender,
            flash::commands::flash_cancel_rerender,
            flash::commands::flash_select_quality,
            flash::commands::flash_sections,
            flash::commands::flash_chord_sheet,
            flash::commands::flash_lead_sheet,
            flash::commands::flash_continuation,
            flash::commands::flash_score_parts,
            flash::commands::flash_score_seconds,
            flash::commands::flash_arrange_score,
            labs::flash_vulkan::commands::labs_flash_vulkan_status,
            labs::flash_vulkan::commands::labs_flash_vulkan_download,
            labs::flash_vulkan::commands::labs_flash_vulkan_report,
            labs::acemusic_cpp::commands::labs_acemusic_cpp_status,
            labs::acemusic_cpp::commands::labs_acemusic_cpp_download,
            labs::acemusic_cpp::commands::labs_acemusic_cpp_report,
            vision::install::download_vision_model,
            vision::install::disable_vision_model,
            vision::suggest_music_from_images,
            vision::cancel_image_analysis,
            model_commands::cancel_model_download,
            problem_report::problem_report,
            problem_report::archive::save_problem_logs
        ])
        .build(tauri::generate_context!())
        .expect("Unable to start Music Generator");
    app.run(|app, event| {
        if let tauri::RunEvent::ExitRequested {
            code: None, api, ..
        } = &event
        {
            api.prevent_exit();
            if app.get_webview_window("splash").is_some() {
                app.exit(0);
            } else {
                let _ = app.emit("request-exit", ());
            }
        }
        if let tauri::RunEvent::Exit = event {
            mcp::transport::stop(app);
            if let Some(state) = app.try_state::<Arc<state::AppState>>() {
                state.begin_shutdown();
                training::jobs::wait_for_last_checkpoint(&state);
                state.stop_engine();
            }
            #[cfg(target_os = "macos")]
            sandbox::shutdown();
        }
    });
}

fn resource_directory<R: tauri::Runtime>(app: &tauri::App<R>) -> tauri::Result<std::path::PathBuf> {
    if cfg!(debug_assertions) {
        if let Some(path) = std::env::var_os("MUSIC_GENERATOR_DEV_RESOURCES_DIR") {
            return Ok(path.into());
        }
        #[cfg(target_os = "macos")]
        if launch_location::inside_app_bundle() {
            return app.path().resource_dir();
        }
        return Ok(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources"));
    }
    app.path().resource_dir()
}
