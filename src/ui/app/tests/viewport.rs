use super::*;

#[test]
fn opening_each_search_tab_preserves_running_frame1_and_target_checks() {
    use crate::domain::timeleap::{
        CourierConfig, TimeleapConfig, TimeleapFrame1Preparation, TimeleapMode,
        TimeleapTimelineStart,
    };
    for tab in 0..4 {
        for is_boy in [false, true] {
            let mut app = app_with_empty_field_timeline();
            app.field.timeleap_enabled = true;
            app.field.timeleap_mode = TimeleapMode::Dialogue;
            app.field.timeleap_is_boy = is_boy;
            app.field.timeleap_frame1_input = "1000".into();
            app.field.target_consumption = "2000".into();
            app.field.commit_target_input().unwrap();
            app.field.select_timeleap_frame1_timer();
            let generation = app.field.timeleap_frame1_preview_generation();
            let config = TimeleapConfig {
                seed: 1,
                start_frame: 0,
                target_frame: 1000,
                models: 1,
                min_frame1_elapsed_ticks: 0,
                max_frame1_elapsed_ticks: 0,
                mode: TimeleapMode::Dialogue,
                is_boy,
                handoff_range_frames: 98,
                courier: CourierConfig::default(),
            };
            app.field.set_timeleap_frame1_preview(
                generation,
                config,
                1000,
                Some(2000),
                TimeleapTimelineStart::initial(0, 1),
                Instant::now(),
                TimeleapFrame1Preparation {
                    nominal_frame1: 1000,
                    nominal_tick: 3000,
                    candidates: vec![],
                },
                app.state.fps_value(),
            );
            app.field
                .apply_timeleap_target_check(generation, 2000, true);
            assert!(app.field.timer_is_running());
            let timer_start = app.field.timer_start_time();
            app.field.timeleap_search_tab = tab;
            app.field.timeleap_search_window_open = true;
            let ctx = egui::Context::default();
            for _ in 0..3 {
                let _ = ctx.run(egui::RawInput::default(), |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let actions = field_ui(
                            ui,
                            &mut app.field,
                            FieldUiWorkerState::default(),
                            ctx,
                            app.state.fps_value(),
                            false,
                            false,
                            ColorScheme::Standard,
                            &Texts::new(Language::Japanese),
                            false,
                        );
                        app.dispatch_timeleap_search_actions(ctx, &actions);
                    });
                });
                app.ensure_field_timeleap_frame1_preview(&ctx);
                assert_eq!(
                    app.field.timer_start_time(),
                    timer_start,
                    "tab {tab}, boy {is_boy}"
                );
                assert_eq!(
                    app.field.timeleap_frame1_reachable,
                    Some(true),
                    "tab {tab}, boy {is_boy}"
                );
                assert_eq!(
                    app.field.target_reachability_for_display(Some(true)),
                    Some(true),
                    "tab {tab}, boy {is_boy}"
                );
            }
        }
    }
}

#[test]
fn controller_enabling_timeleap_selects_frame1_timer() {
    let mut app = UiApp::default();
    app.field.timeleap_enabled = true;
    let mut actions = crate::ui::field_view::FieldUiActions::default();
    actions.timeleap_enabled_changed = true;
    actions.timeleap_frame1_preview_requested = true;
    app.dispatch_timeleap_search_actions(&egui::Context::default(), &actions);
    assert_eq!(app.field.timer_kind(), FieldTimerKind::Target);
}

#[test]
fn rejected_search_request_does_not_clear_execution_reachability() {
    let mut app = app_with_empty_field_timeline();
    app.field.timeleap_enabled = true;
    app.field.timeleap_frame1_reachable = Some(true);
    app.field.timeleap_generation_start_frame.clear();
    app.request_field_timeleap_candidate_search(&egui::Context::default());
    assert_eq!(app.field.timeleap_frame1_reachable, Some(true));
    assert_eq!(app.field.results.len(), 1);
}

#[test]
fn wide_seconds_frame1_search_starts_a_cancellable_worker() {
    let mut app = UiApp::default();
    app.field.timeleap_enabled = true;
    app.field.timeleap_consider_delay_enabled = false;
    app.field.timeleap_source_inputs_initialized = true;
    app.field.timeleap_source_seed = "12345678".into();
    app.field.timeleap_source_starting_frame = "480".into();
    app.field.timeleap_source_npc_count = "1".into();
    app.field.timeleap_mode = crate::domain::timeleap::TimeleapMode::Dialogue;
    app.field.timeleap_generation_start_frame = "10000".into();
    app.field.timeleap_seconds_min = "30".into();
    app.field.timeleap_seconds_max = "60".into();

    assert!(app
        .field
        .timeleap_candidate_search_inputs_ready(app.state.fps_value()));
    app.request_field_timeleap_candidate_search(&egui::Context::default());
    assert!(app.jobs.field_timeleap_candidates.is_running());

    app.jobs.field_timeleap_candidates.cancel();
    let deadline = Instant::now() + std::time::Duration::from_secs(3);
    while !app.jobs.field_timeleap_candidates.is_finished() {
        assert!(
            Instant::now() < deadline,
            "cancelled worker should finish promptly"
        );
        std::thread::yield_now();
    }
    assert!(app.jobs.field_timeleap_candidates.take_finished().is_some());
    assert!(!app.jobs.field_timeleap_candidates.is_running());
}

#[test]
fn target_row_set_from_other_tab_starts_and_completes_target_research() {
    let config = crate::application::field::FieldConfig {
        seed: 1,
        range_start: 0,
        range_end: 10,
        models: 1,
        target_model: 0,
        observed_intervals: vec![1],
        tolerance: 1000,
        target_consumption: None,
    };
    let result = crate::application::field::search(&config)
        .unwrap()
        .remove(0);
    let mut app = UiApp::default();
    app.field.seed = "00000001".into();
    app.field.results = vec![result];
    let cache =
        crate::domain::rng::generate_observation_cache(1, 0..=2000, 2000, app.state.fps_value())
            .unwrap();
    app.field.set_observation_cache(cache);
    let row = crate::domain::timeleap::ConfirmedTargetSearchRow {
        frame1: 480,
        target_frame: 998,
        drift_frames: -2,
        grace_frames: 2,
        generation_start_frame: Some(900),
    };
    app.field.confirmed_target_search_form.status =
        crate::application::field::ConfirmedTargetSearchStatus::Results(vec![row.clone()]);
    let mut actions = crate::ui::field_view::FieldUiActions::default();
    actions.confirmed_target_search_row = Some(row);
    let context = egui::Context::default();
    app.dispatch_keepalive_window_actions(&context, actions);
    assert!(
        app.jobs.field_target_generation.is_running(),
        "Target research must start"
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    while app.jobs.field_target_generation.is_running() && Instant::now() < deadline {
        app.poll_field_target_generation(&context);
        std::thread::yield_now();
    }
    assert!(!app.field.target_research_pending);
    assert!(app.field.results[0].target_exact.is_some());
}

#[test]
fn frame1_row_set_uses_npc_five_timeline_and_refreshes_both_checks() {
    let seed = 0x587A_9B89;
    let config = crate::application::field::FieldConfig {
        seed,
        range_start: 486,
        range_end: 2000,
        models: 6,
        target_model: 5,
        observed_intervals: vec![110, 776, 72],
        tolerance: 0,
        target_consumption: None,
    };
    let pool = crate::application::field::prepare_search_pool(&config).unwrap();
    let results = crate::application::field::search_with_npc_range_with_pool_cancelable_and_span(
        &[config],
        &pool,
        crate::application::field::FieldTargetMode::Known,
        30,
        None,
    )
    .unwrap()
    .results;
    let result = results
        .into_iter()
        .find(|result| result.start_consumption == 505 && result.observed_model == 5)
        .expect("independently matched NPC5 candidate");
    let mut app = UiApp::default();
    app.field.seed = format!("{seed:08X}");
    app.field.npc_count = "5".into();
    app.field.target_model = "5".into();
    app.field.results = vec![result];
    app.field.observed = vec![Instant::now()];
    app.field.timeleap_enabled = true;
    app.field.timeleap_mode = crate::domain::timeleap::TimeleapMode::Dialogue;
    let cache = crate::domain::rng::generate_observation_cache(
        seed,
        0..=80_000,
        80_000,
        app.state.fps_value(),
    )
    .unwrap();
    app.field.set_observation_cache(cache);
    app.field
        .start_blink_timer(app.state.fps_value())
        .expect("identified Timeline starts the blink timer");
    app.ensure_field_beep_schedule();
    let blink_timer_start = app.field.timer_start_time();
    assert!(
        !app.beeps.field.is_empty(),
        "blink sound should be scheduled"
    );
    let context = egui::Context::default();
    let mut actions = crate::ui::field_view::FieldUiActions::default();
    actions.timeleap_candidate_to_set = Some((25_507, 67_372));
    app.dispatch_keepalive_window_actions(&context, actions);
    assert_eq!(app.field.timeleap_frame1_input, "25507");
    assert_eq!(app.field.committed_target_frame(), Some(67_372));
    assert!(app.jobs.field_target_generation.is_running());
    assert!(app.jobs.field_timeleap_frame1_preview.is_running());
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        app.poll_field_target_generation(&context);
        app.poll_field_timeleap_frame1_preview(&context);
        app.poll_field_timeleap_target_check(&context);
        if !app.jobs.field_target_generation.is_running()
            && !app.jobs.field_timeleap_frame1_preview.is_running()
            && !app.jobs.field_timeleap_target_check.is_running()
        {
            break;
        }
        std::thread::yield_now();
    }
    assert!(!app.field.target_research_pending);
    assert_eq!(app.field.timeleap_frame1_reachable, Some(true));
    assert!(app.field.results[0].target_exact.is_some());
    assert!(app
        .field
        .target_reachability_for_display(app.field.results[0].target_exact)
        .is_some());
    assert_eq!(app.field.timer_start_time(), blink_timer_start);
    assert!(
        app.field.timer_is_running(),
        "Frame1 search Set must keep the blink timer running"
    );
    app.ensure_field_beep_schedule();
    assert!(
        !app.beeps.field.is_empty(),
        "Frame1 search Set must keep a blink sound scheduled"
    );
}

#[test]
fn timeleap_window_viewport_is_kept_alive_on_other_main_tabs_only_when_open() {
    assert!(keep_timeleap_window_viewport(AppTab::Hatch, true));
    assert!(keep_timeleap_window_viewport(AppTab::NormalTimer, true));
    assert!(keep_timeleap_window_viewport(AppTab::Settings, true));
    assert!(!keep_timeleap_window_viewport(AppTab::Field, true));
    assert!(!keep_timeleap_window_viewport(AppTab::Hatch, false));
}

#[test]
fn keepalive_viewport_dispatches_target_search_request_to_app() {
    let mut app = UiApp::default();
    let context = egui::Context::default();
    let actions = crate::ui::field_view::FieldUiActions::default();
    app.dispatch_keepalive_window_actions(&context, actions);
    assert!(matches!(
        app.field.confirmed_target_search_form.status,
        crate::application::field::ConfirmedTargetSearchStatus::Idle
    ));

    let mut actions = crate::ui::field_view::FieldUiActions::default();
    actions.confirmed_target_search_requested = true;
    app.dispatch_keepalive_window_actions(&context, actions);
    assert!(matches!(
        app.field.confirmed_target_search_form.status,
        crate::application::field::ConfirmedTargetSearchStatus::Failed(_)
    ));
}

#[test]
fn keepalive_viewport_dispatches_unlocked_target_row_actions() {
    let mut app = UiApp::default();
    let row = crate::domain::timeleap::ConfirmedTargetSearchRow {
        frame1: 480,
        target_frame: 998,
        drift_frames: -2,
        grace_frames: 2,
        generation_start_frame: Some(900),
    };
    app.field.confirmed_target_search_form.status =
        crate::application::field::ConfirmedTargetSearchStatus::Results(vec![row.clone()]);
    assert!(!app.field.timeleap_timeline_adopted());

    let mut actions = crate::ui::field_view::FieldUiActions::default();
    actions.confirmed_target_search_row = Some(row.clone());
    app.dispatch_keepalive_window_actions(&egui::Context::default(), actions);
    assert_eq!(app.field.committed_target_frame(), Some(998));

    app.field.encounter_offset = "20".into();
    let mut actions = crate::ui::field_view::FieldUiActions::default();
    actions.confirmed_target_offset_drift_frames = Some(-2);
    app.dispatch_keepalive_window_actions(&egui::Context::default(), actions);
    assert_eq!(app.field.encounter_offset, "22");
    assert!(app.field.use_offset);
}
