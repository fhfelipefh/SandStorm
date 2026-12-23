#[allow(dead_code)]
mod energy;
mod hydroponic;
mod chemical_refinery;
#[allow(dead_code)]
mod processor;
#[allow(dead_code)]
mod wireless;
#[allow(dead_code)]
mod thermal;
#[allow(dead_code)]
mod chip;
#[allow(dead_code)]
mod suit;
#[allow(dead_code)]
mod brackish;
#[allow(dead_code)]
mod vibration;
#[allow(dead_code)]
mod radar;
#[allow(dead_code)]
mod seismic;
#[allow(dead_code)]
mod weather;
#[allow(dead_code)]
mod terraforming;
#[allow(dead_code)]
mod desalination;
#[allow(dead_code)]
mod dew_condenser;
#[allow(dead_code)]
mod molecular;
#[allow(dead_code)]
mod number_format;
#[allow(dead_code)]
mod metrics;
mod ion_sandstorm;
#[allow(dead_code)]
mod config;
#[allow(dead_code)]
mod suit_upgrade;
#[allow(dead_code)]
mod player_suit_saved_data;
#[allow(dead_code)]
mod suit_survival;
mod combat_rebalance;
#[allow(dead_code)]
mod specs;
#[allow(dead_code)]
mod thermal_generator;
mod ancient_bunker;
mod bunker_catalog;
mod wfc;
mod terrain;
mod asset_integrity_rules;
mod sand_storm_bonus_chest_rules;
mod sandworm_model_rules;
mod sand_maglev_rail_block_rules;
mod cyber_steed_mount_usability_rules;
mod atmospheric_terraformer_block_entity_rules;
mod fase25_bio_cybernetics_rules;
mod fase24_med_bay_and_magic_suppression_rules;
mod fase23_molecular_modifier_rules;
mod showcase_vulture_and_glider_rules;
mod technology_tool_restriction_handler_rules;
mod vault_door_redstone_and_interaction_rules;
mod clone_network_saved_data;
mod sandstorm_weather_component;
mod anti_crash_runtime_battery_rules;
mod adaptive_text_test;
mod wireless_solar_receiver;
mod electric_fence_pylon;
mod electric_fence_pylon_test;
mod dew_condenser_block_entity;
mod ruins_saved_data;
mod procedural_ruins_manager;
mod geothermal;
mod irrigation;
mod loot;
mod petra_dungeon;
mod mountain_cliff;
mod petra_facade;
mod dungeon_shell;
mod petra_catalog;
mod military_lab_catalog;
mod excavation_hive_catalog;
mod cryo_vault_catalog;
mod millennial_repository_catalog;
mod colossal_castle;
mod fuel_silo;
mod ruins;
mod spaceship;
mod struct_dungeon;
mod struct_plan;
mod struct_rooms;
mod struct_rooms_data;
mod struct_commands;
mod machine;
mod containers;
mod recipe;
mod recipes_data;
mod runtime;
mod item_fx;
mod item_weapons;
mod item_sim;
mod item_suit;
mod item_consumables;
mod item_tools;
mod block_contact;
mod block_interact;
mod block_menu;
mod entity_sizes;
mod entity_voices;
mod growth;
mod vanilla_tweaks;
mod neural_lance;
mod proc_common;
mod proc_power;
mod proc_furnace;
mod proc_machines;
mod proc_water;
mod proc_life;
mod proc_synaptic;
mod proc_excavation;
mod proc_register;
mod energy_grid;
mod energy_machines;
mod energy_nbt;
mod energy_parts;
mod energy_suit;

mod ent2_common;
mod ent2_companions;
mod ent2_models;
mod ent2_pose;
mod ent2_renderers;
mod ent2_view;
mod ent2_wild;
mod ent2_workers;
mod entity_hooks;
mod entity_hostiles;
mod entity_input;
mod entity_interact;
mod entity_mobs;
mod entity_mounts;
mod entity_projectiles;
mod entity_rules;
mod entity_sandworm;
mod entity_world;
mod event_world;
mod event_emp;
mod event_weather;
mod event_seismic;
mod event_suit;
mod event_fused_suit;
mod event_restrictions;
mod event_fauna;
mod command_sandstorm;
mod more_capsule;
mod more_common;
mod more_devices;
mod more_gateway;
mod more_hooks;
mod more_inventory;
mod more_piston_structure;
mod more_pistons;
mod more_pipes;
mod more_plants;
mod more_trap_tools;
mod more_traps;
mod more_transponder;
mod more_uplink;
mod more_vault;
mod more_weapons;
use mod_api::{self, ChunkLoadEvent, DataPackFilesEvent, Hooks, RegistrationContext, Registrar, ServerHost, ServerTickEvent};
use runtime::{ChemicalRefineryPart, DesalinationPart, HydroponicPart, MachineConfig, MachinePart};

const MACHINES: &[MachineConfig] = &[
    MachineConfig { name: "printer_3d", max_progress: 100, input0: 0, input1: Some(1), output: 2, battery: 3, energy_cost: 10 },
    MachineConfig { name: "nanite_fabricator", max_progress: 120, input0: 0, input1: Some(1), output: 2, battery: 3, energy_cost: 10 },
    MachineConfig { name: "material_deconstructor", max_progress: 50, input0: 0, input1: None, output: 1, battery: 2, energy_cost: 20 },
];

mod sys_clone;
mod tooltips;
mod tooltips_data;
mod ui2_canvas;
mod ui2_cryo;
mod ui2_cyborg;
mod ui2_driver;
mod ui2_radar;
mod ui2_devices;
mod ui2_drive;
mod ui2_shield;
mod ui2_sleeper;
mod ui2_storm;
mod ui2_telescope;
mod ui2_terraformer;
mod ui2_turret;
mod ui2_views;
mod ui_console;
mod datapad_blueprints;
mod steed_cargo;
mod ui_labels;
mod ui_layout;
mod ui_machines;
mod ui_sync;
mod ui_terminal;
mod sys_megastructure;
mod sys_morphing;
mod sys_quest;
mod sys_satellite;
mod sys_storage;
mod sys_util;
mod gap_builders;
mod gap_commands;
mod gap_debug_kits;
mod gap_defense;
mod gap_furnace;
mod gap_terraformer;
mod gap_zones;
mod gap2_biospheres;
mod gap2_cyborg;
mod gap2_devices;
mod gap2_facilities;
mod gap2_overlay;
mod gap2_rappel;
mod gap2_recall;
mod gap2_survival;
mod gap2_world;
mod gap3_common;
mod gap3_cyber;
mod gap3_grid;
mod gap3_weapons;
mod selftest_content;
mod selftest_core;
mod selftest_machines;
mod selftest_recipe_ids;
mod selftest_world;

#[derive(Default)]
struct SandStorm;

#[mod_api::horizon_mod]
impl Hooks for SandStorm {
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, mod_api::ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        if let Some(now) = event_world::overworld(host).and_then(|level| level.game_time(host)) {
            gap_zones::advance(now);
        }
        spaceship::tick(host);
        steed_cargo::tick(host);
        ui_console::tick(host);
        vanilla_tweaks::restore_sneak(host);
        if let Some(now) = event_world::overworld(host).and_then(|level| level.game_time(host)) {
            datapad_blueprints::tick(host, now);
        }
        item_sim::tick(host);
        block_contact::tick(host);
        block_interact::tick(host);
        event_restrictions::apply_game_rules(host);
        event_weather::tick(host);
        event_seismic::tick(host);
        event_fused_suit::tick(host);
        event_suit::tick(host);
        ui_sync::server_tick(host);
        ui_terminal::server_tick(host);
        event_fauna::tick(host);
        event_emp::tick(host);
        sys_quest::server_tick(host);
        gap_commands::tick(host);
        gap2_recall::tick(host);
        gap2_rappel::tick(host);
        gap2_world::tick(host);
        gap2_survival::tick(host);
        more_hooks::tick(host);
        selftest_core::tick(host);
        for (command, attempts) in loot::drain_batch() {
            if !host.commands().run_command(&command) {
                loot::requeue(command, attempts);
            }
        }
    }

    fn block_step_on(&self, event: &mut mod_api::BlockStepOnEvent<'_>) {
        block_contact::stepped(event.dimension, event.entity, event.position);
        more_hooks::stepped(event.dimension, event.entity, event.position);
    }

    fn living_entity_use_item_finish(&self, host: mod_api::HostSide, event: &mut mod_api::LivingEntityUseItemFinishEvent<'_>) {
        item_consumables::finish(host, event);
    }

    fn data_pack_files(&self, _: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        event.files.extend(vanilla_recipes::pack_files());
    }

    fn level_load(&self, host: &mut dyn ServerHost, event: &mut mod_api::LevelLoadEvent<'_>) {
        spaceship::on_level_load(host, event.dimension);
    }

    fn entity_size(&self, host: &dyn mod_api::Host, event: &mut mod_api::EntitySizeEvent<'_>) {
        let Some(kind) = event.entity.kind(host).map(|key| key.id(host)) else { return };
        if let Some((_, width, height)) = entity_sizes::SIZES.iter().find(|(id, _, _)| *id == kind) {
            *event.size = [*width, *height, *height * 0.85];
        }
    }

    fn entity_leave_level(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityLeaveLevelEvent<'_>) {
        if matches!(event.kind, "sandstorm:apex_sandworm" | "sandstorm:warden_android") {
            if let Some(entity) = host.entity(event.entity) {
                entity_sandworm::remove_boss_bar(host, entity);
            }
        }
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut mod_api::ServerStartedEvent) {
        spaceship::on_server_started(host);
    }

    fn player_respawn_position(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerRespawnPositionEvent<'_>) {
        spaceship::on_respawn_position(host, event);
        sys_clone::respawn_position(host, event);
    }

    fn player_spawn_location(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerSpawnLocationEvent<'_>) {
        spaceship::on_spawn_location(host, event);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut mod_api::RegisterCommandsEvent<'_>) {
        event.commands.extend(struct_commands::usages());
        event.commands.extend(command_sandstorm::commands());
        event.commands.extend(gap_commands::commands());
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
        if command_sandstorm::run(host, event.source, event.command) || gap_commands::run(host, event.source, event.command) {
            return mod_api::Flow::Cancel;
        }
        if struct_commands::run(host, event.command) {
            mod_api::Flow::Cancel
        } else {
            mod_api::Flow::Continue
        }
    }

    fn chunk_load(&self, host: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
        ruins::on_chunk_load(host, event);
    }

    fn mob_killed(&self, host: &mut dyn ServerHost, event: &mut mod_api::MobKilledEvent<'_>) {
        sys_quest::mob_killed(host, event.player, event.kind);
    }

    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for config in MACHINES {
            let kind = r.block_entity_type(config.name).blocks(&[config.name]).build();
            r.block_entity_part(&kind, MachinePart::new(*config))
                .expect("native machine block entity");
        }
        let refinery = r.block_entity_type("chemical_refinery").blocks(&["chemical_refinery"]).build();
        r.block_entity_part(&refinery, ChemicalRefineryPart::new())
            .expect("native chemical refinery block entity");
        let hydroponic = r.block_entity_type("hydroponic_chamber").blocks(&["hydroponic_chamber"]).build();
        r.block_entity_part(&hydroponic, HydroponicPart::new())
            .expect("native hydroponic block entity");
        let desalination = r.block_entity_type("desalination_filter").blocks(&["desalination_filter"]).build();
        r.block_entity_part(&desalination, DesalinationPart::new())
            .expect("native desalination block entity");
        containers::register(r);
        item_fx::register(r);
        item_weapons::register(r);
        item_suit::register(r);
        item_consumables::register(r);
        item_tools::register(r);
        block_contact::register(r);
        block_interact::register(r);
        proc_register::register(r);
        energy_parts::register(r);
        let generator = terrain::DesertPlanet {
            sand: r.block_key("minecraft:sand"),
            sandstone: r.block_key("minecraft:sandstone"),
            stone: r.block_key("minecraft:stone"),
            deepslate: r.block_key("minecraft:deepslate"),
            bedrock: r.block_key("minecraft:bedrock"),
        };
        r.register_chunk_generator("desert_planet", generator);
        sys_quest::register(r);
        sys_clone::register(r);
        sys_satellite::register(r);
        sys_storage::register(r);
        sys_megastructure::register(r);
        sys_morphing::register(r);
        entity_hooks::register(r);
        more_hooks::register(r);
        gap_defense::register(r);
        gap3_cyber::register(r);
        gap3_grid::register(r);
        gap3_weapons::register(r);
        gap_terraformer::register(r);
        gap_furnace::register(r);
        gap2_devices::register(r);
        gap2_overlay::register(r);
        gap2_recall::register(r);
        gap2_survival::register(r);
        ui_machines::register(r);
        ui_console::register(r);
        ui_sync::register(r);
        ui_terminal::register(r);
        ui2_cryo::register(r);
        ui2_driver::register(r);
        ui2_telescope::register(r);
        ui2_turret::register(r);
        ui2_radar::register(r);
        ui2_cyborg::register(r);
        ui2_storm::register(r);
        tooltips::register(r);
        growth::register(r);
        neural_lance::register(r);
        steed_cargo::register(r);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut mod_api::ServerStoppedEvent) {
        event_weather::reset();
        entity_voices::reset();
        neural_lance::reset();
        steed_cargo::reset();
        datapad_blueprints::reset();
        ui_console::reset();
        event_seismic::reset();
        event_suit::reset();
        item_sim::reset();
        block_contact::reset();
        block_interact::reset();
        event_fused_suit::reset();
        event_restrictions::reset();
        ui_terminal::reset();
        event_fauna::reset();
        event_emp::reset();
        gap_zones::reset();
        gap3_weapons::reset();
        gap_commands::reset();
        gap2_cyborg::reset();
        gap2_overlay::reset();
        gap2_rappel::reset();
        gap2_recall::reset();
        gap2_survival::reset();
        gap2_world::reset();
        more_hooks::reset();
        selftest_core::reset();
        entity_hooks::reset();
        ui_machines::reset();
        ui_sync::reset();
        vanilla_tweaks::reset();
    }

    fn menu_slot_take(&self, host: &mut dyn ServerHost, event: &mut mod_api::MenuSlotTakeEvent<'_>) {
        gap_furnace::result_taken(host, event);
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut mod_api::MenuClickedEvent) {
        more_capsule::clicked(host, event);
        steed_cargo::clicked(host, event);
    }

    fn menu_closed(&self, _: &mut dyn ServerHost, event: &mut mod_api::MenuClosedEvent) {
        more_capsule::closed(event);
        steed_cargo::closed(event);
        ui_console::closed(event);
        ui_terminal::closed(event.uuid, event.window);
    }

    fn right_click_block(&self, host: mod_api::HostSide, event: &mut mod_api::RightClickBlockEvent<'_>) -> mod_api::Flow {
        if let mod_api::HostSide::Server(host) = host {
            if event_restrictions::refuse_block_use(host, event.click.player, event.click.pos, event.click.stack) {
                *event.cancellation_result = mod_api::InteractionResult::Fail;
                return mod_api::Flow::Cancel;
            }
            sys_quest::right_click_block(host, event.click);
            if proc_water::click_condenser(host, event.click) || block_menu::open(host, event.click) {
                *event.cancellation_result = mod_api::InteractionResult::Success;
                return mod_api::Flow::Cancel;
            }
        }
        mod_api::Flow::Continue
    }

    fn right_click_item(&self, host: mod_api::HostSide, event: &mut mod_api::RightClickItemEvent<'_>) -> mod_api::Flow {
        if let mod_api::HostSide::Server(host) = host {
            if event_restrictions::refuse_item_use(host, event.click.player, event.click.stack) {
                *event.cancellation_result = mod_api::InteractionResult::Fail;
                return mod_api::Flow::Cancel;
            }
        }
        mod_api::Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut mod_api::BreakBlockEvent<'_>) -> mod_api::Flow {
        more_hooks::broke(host, event);
        if let Some(block) = mod_api::prelude::BlockStatesHost::block_state_string(host, event.state) {
            let name = block.split('[').next().unwrap_or_default();
            event_restrictions::drop_sand_for_creative(host, event.pos, name);
        }
        mod_api::Flow::Continue
    }

    fn finalize_spawn(&self, host: &dyn mod_api::Host, event: &mut mod_api::FinalizeSpawnEvent<'_>) -> mod_api::Flow {
        if event_restrictions::suppresses_spawn(event.dimension, event.kind, event.reason)
            && event_world::is_sandstorm_host(host)
        {
            event.spawn_cancelled = true;
        }
        if spaceship::invites(event.reason) {
            let _ = event.edits.add_tag(event.mob, spaceship::INVITED_TAG);
        }
        if spaceship::refuses_spawn(event.dimension, event.kind, event.reason, event.pos)
            && event_world::is_sandstorm_host(host)
        {
            event.spawn_cancelled = true;
        }
        if gap_zones::blocks_natural_spawn(event.dimension, event.kind, event.reason, event.pos) {
            event.spawn_cancelled = true;
        }
        mod_api::Flow::Continue
    }

    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityJoinLevelEvent<'_>) -> mod_api::Flow {
        if event_restrictions::suppresses_join(event.kind) && event_world::is_sandstorm_world(host) {
            return mod_api::Flow::Cancel;
        }
        if spaceship::refuses_join(host, event) {
            return mod_api::Flow::Cancel;
        }
        vanilla_tweaks::hardy_horse(host, event);
        entity_mobs::on_join(host, event);
        mod_api::Flow::Continue
    }

    fn entity_mount(&self, _: &mut dyn ServerHost, event: &mut mod_api::EntityMountEvent<'_>) -> mod_api::Flow {
        vanilla_tweaks::track_rider(event);
        mod_api::Flow::Continue
    }

    fn living_fall(&self, _: &dyn mod_api::LoopContext, event: &mut mod_api::LivingFallEvent<'_>) -> mod_api::Flow {
        vanilla_tweaks::soften_rider_fall(event);
        mod_api::Flow::Continue
    }

    fn living_change_target(&self, host: &dyn mod_api::Host, event: &mut mod_api::LivingChangeTargetEvent<'_>) -> mod_api::Flow {
        if vanilla_tweaks::spare_companions(host, event) {
            return mod_api::Flow::Cancel;
        }
        mod_api::Flow::Continue
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut mod_api::EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_post(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityTickPostEvent<'_>) {
        entity_hooks::on_tick(host, event.kind, event.entity);
    }

    fn entity_interact(&self, host: mod_api::HostSide, event: &mut mod_api::EntityInteractEvent<'_>) -> Option<mod_api::InteractionResult> {
        let host = match host {
            mod_api::HostSide::Server(server) => {
                if let Some(result) = vanilla_tweaks::sprint_mount(&mut *server, event) {
                    return Some(result);
                }
                if let Some(result) = vanilla_tweaks::quiet_mount(&mut *server, event) {
                    return Some(result);
                }
                if let Some(result) = more_hooks::entity_interact(&mut *server, event) {
                    return Some(result);
                }
                mod_api::HostSide::Server(server)
            }
            other => other,
        };
        entity_interact::on_interact(host, event)
    }

    fn living_incoming_damage(&self, _: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingIncomingDamageEvent<'_>) -> mod_api::Flow {
        if gap2_survival::incoming_damage(event) || entity_mobs::on_incoming_damage(event) {
            return mod_api::Flow::Cancel;
        }
        mod_api::Flow::Continue
    }

    fn living_knockback(&self, _: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingKnockbackEvent<'_>) -> mod_api::Flow {
        if gap2_survival::knockback(event.entity) {
            return mod_api::Flow::Cancel;
        }
        mod_api::Flow::Continue
    }

    fn explosion_knockback(&self, host: &mut dyn ServerHost, event: &mut mod_api::ExplosionKnockbackEvent<'_>) {
        if let Some(entity) = event.entity.and_then(|id| host.entity(id))
            && gap2_survival::shields(host, entity)
        {
            *event.knockback_velocity = [0.0; 3];
        }
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDeathEvent<'_>) -> mod_api::Flow {
        entity_mobs::on_death(host, event);
        mod_api::Flow::Continue
    }

    fn living_death_post(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDeathPostEvent<'_>) {
        steed_cargo::on_death(host, event.entity);
    }

    fn key_mapping_pre(&self, host: &mut dyn mod_api::ClientHost, event: &mut mod_api::KeyMappingPreEvent<'_>) -> mod_api::Flow {
        if steed_cargo::key_pressed(host, event) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDropsEvent<'_>) -> mod_api::Flow {
        entity_mobs::on_drops(host, event);
        mod_api::Flow::Continue
    }

    fn hears_projectile_impacts(&self, _: &dyn mod_api::Host, event: &mut mod_api::HearsProjectileImpactsEvent) {
        event.hears = true;
    }

    fn projectile_impact(&self, host: &mut dyn ServerHost, event: &mut mod_api::ProjectileImpactEvent<'_>) -> mod_api::Flow {
        entity_projectiles::on_impact(host, event);
        more_hooks::projectile_impact(host, event);
        mod_api::Flow::Continue
    }

    fn screen_render_post(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ScreenRenderPostEvent<'_>) {
        ui_terminal::render_tooltip(host, event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        _: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> mod_api::Flow {
        ui_terminal::mouse_pressed(event);
        mod_api::Flow::Continue
    }

    fn container_mouse_input_pre(
        &self,
        host: &mut dyn mod_api::ClientHost,
        event: &mut mod_api::ContainerMouseInputPreEvent,
    ) -> mod_api::Flow {
        if ui_terminal::mouse_input(host, event) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenMouseScrolledPreEvent<'_>,
    ) -> mod_api::Flow {
        if ui_terminal::mouse_scrolled(host, event) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenCharTypedPreEvent<'_>,
    ) -> mod_api::Flow {
        if ui_terminal::char_typed(host, event) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenKeyPressedPreEvent<'_>,
    ) -> mod_api::Flow {
        if ui_terminal::key_pressed(host, event) || ui_console::key_pressed(host, event) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

    fn register_entity_renderers(&self, _: &RegistrationContext, event: &mut mod_api::RegisterEntityRenderersEvent<'_>) {
        ent2_renderers::register(&mut *event.renderers);
    }

    fn client_tick_post(&self, host: &mut dyn mod_api::ClientHost, _: &mut mod_api::ClientTickPostEvent) {
        entity_input::on_client_tick(host);
        gap2_recall::client_tick(host);
        gap2_overlay::client_tick(host);
        ui_sync::client_tick(host);
        ui_console::client_tick(host);
    }

    fn submit_custom_geometry(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::SubmitCustomGeometryEvent<'_>) {
        gap2_overlay::draw(host, event);
    }

    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut mod_api::RegisterGuiLayersEvent<'_>) {
        ui_sync::gui_layers(event.layers);
    }

    fn gui_layer_draw(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::GuiLayerDrawEvent<'_>) {
        ui_sync::draw_hud(host, event);
    }

    fn compute_fog_color(&self, _: &dyn mod_api::ClientHost, event: &mut mod_api::ComputeFogColorEvent<'_>) {
        ui_sync::fog_color(event);
    }

    fn render_fog(&self, _: &dyn mod_api::ClientHost, event: &mut mod_api::RenderFogEvent<'_>) {
        ui_sync::fog_distance(event);
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerLoggedInEvent<'_>) {
        event_fused_suit::logged_in(event.player);
        sys_quest::player_logged_in(host, event.player);
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut mod_api::PlayerLoggedOutEvent<'_>) {
        event_fused_suit::logged_out(event.player);
        datapad_blueprints::forget(event.player);
        sys_quest::player_logged_out(event.player);
    }

    fn player_died(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerDiedEvent<'_>) {
        event_fused_suit::died(host, event.player);
        sys_clone::player_died(host, event.player);
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerRespawnedEvent<'_>) {
        event_fused_suit::respawned(host, event.player);
        sys_clone::player_respawned(host, event.player);
    }

    fn player_changed_dimension(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerChangedDimensionEvent<'_>) {
        event_restrictions::changed_dimension(host, event.player, event.to);
    }

    fn player_bed_enter(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerBedEnterEvent<'_>) -> mod_api::Flow {
        if event_restrictions::refuse_sleep(host, event.player) {
            return mod_api::Flow::Cancel;
        }
        mod_api::Flow::Continue
    }
}
mod abandoned_excavation_hive_dungeon_test;
mod abandoned_military_lab_dungeon_test;
mod abandoned_outpost_generator_test;
mod acoustic_defense_tracker_test;
mod ancient_bunker_generator_test;
mod android_intelligence_and_order_test;
mod anti_crash_runtime_battery_test;
mod aquifer_beetle_test;
mod asset_integrity_test;
mod atmospheric_terraformer_block_entity_test;
mod atmospheric_terraformer_block_test;
mod atmospheric_terraformer_menu_test;
mod autonomous_sonic_turret_model_test;
mod autonomous_sonic_turret_test;
mod base_machine_item_persistence_test;
mod bed_restriction_handler_test;
mod biosphere_system_test;
mod brackish_water_block_test;
mod cargo_drone_entity_test;
mod chemical_refinery_block_entity_test;
mod chemical_refinery_block_test;
mod colossal_castle_generator_test;
mod crushing_spike_gate_block_entity_test;
mod crushing_spike_gate_block_test;
mod cryo_and_cybernetics_features_test;
mod cryo_reactor_mechanic_test;
mod cryo_revival_vat_gui_and_transfer_api_test;
mod cyber_mole_entity_test;
mod cyber_steed_fall_resistance_test;
mod cyber_steed_mount_usability_test;
mod cyber_steed_sprint_mount_and_no_inventory_test;
mod cybernetic_command_uplink_item_test;
mod cybernetic_golem_companion_rules;
mod cybernetic_golem_sand_escape_rules;
mod deep_core_drill_rules;
mod deepslate_tools_rules;
mod desalination_filter_block_entity_rules;
mod desalination_filter_mechanisms_model_rules;
mod dew_condenser_block_rules;
mod dimension_travel_and_phantom_suppression_rules;
mod dungeon_chest_orientation_rules;
mod dungeon_pipe_integrity_and_ground_connection_rules;
mod electric_furnace_and_carbon_rules;
mod emp_paralysis_handler_rules;
mod enemy_damage_integration_rules;
mod excavator_vehicle_entity_rules;
mod exhibition_gallery_manager_rules;
mod extended_machine_menu_rules;
mod fase16_biomes_and_features_rules;
mod fase17_logistics_and_industry_rules;
mod fase18_spike_fortifications_rules;
mod fase19_megastructure_rules;
mod fase21_extremophile_mycology_rules;
mod fase22_bio_pharmacology_rules;
mod fase23_molecular_modifier_test;
mod fase24_med_bay_and_magic_suppression_test;
mod fase25_bio_cybernetics_test;
mod fase26_autonomous_cyborgs_rules;
mod fase27_swarm_and_docking_rules;
mod fase28_holo_tactical_spire_rules;
mod fase29_quantum_cloning_rules;
mod fase30_plasma_defense_rules;
mod fase32_megazord_upgrades_rules;
mod fase33_orbital_satellites_rules;
mod fiberglass_chemical_pipe_rules;
mod fiberglass_spear_item_rules;
mod fiberglass_tools_rules;
mod first_person_suit_arm_rules;
mod flashlight_and_survival_item_rules;
mod flashlight_focal_model;
mod flashlight_focal_model_test;
mod furnace_tiers_and_crate_rules;
mod fused_space_suit_handler_rules;
mod grid_monitor_console_rules;
mod hand_cranked_generator_rules;
mod heavy_kinetic_piston_rules;
mod heavy_machinery_camera_handler_rules;
mod holographic_projection_rules;
mod horizon_machine_recipe_parity_rules;
mod hot_path_performance_rules;
mod hydroponic_chamber_rules;
mod infinite_water_suppression_rules;
mod jei_compatibility_rules;
mod kinetic_shield_generator_rules;
mod kinetic_shield_tracker_rules;
mod machine_completion_feedback_rules;
mod machine_menu_rules;
mod material_deconstructor_rules;
mod megazord_entity_rules;
mod military_lab_block_stages_rules;
mod millennial_repository_dungeon_test;
mod mob_ward_zone_rules;
mod molecular_cargo_capsule_rules;
mod morphing_matrix_system_rules;
mod multiplayer_spawn_handler_rules;
mod nanite_fabricator_block_entity_rules;
mod nanite_fabricator_mechanisms_model_rules;
mod nbt_dungeon_component_rules;
mod new_expansion_blocks_test;
mod nomad_scavenger_test;
mod non_sand_storm_world_compatibility_test;
mod nutrient_terraforming_test;
mod orbital_satellite_test;
mod petra_cliff_dungeon_test;
mod phase15_registry_test;
mod piezo_quartz_test;
mod player_quest_saved_data_test;
mod pneumatic_sand_blaster_test;
mod printer3d_block_entity_test;
mod printer3d_mechanisms_model_test;
mod quantum_cloning_chamber_test;
mod quantum_cloning_hardcore_life_guarantee_test;
mod quantum_disk_drive_block_entity_renderer_test;
mod quantum_disk_storage_test;
mod quantum_sleeper_pod_model_symmetry_test;
mod quantum_terminal_menu_test;
mod quest_claim_integration_test;
mod quest_payload_test;
mod quest_reward_handler_logic_test;
mod questline_progression_graph_test;
mod sand_drop_handler_test;
mod sand_maglev_rail_block_test;
mod sand_storm_blocks_test;
mod sand_storm_bonus_chest_test;
mod sand_storm_items_test;
mod sand_storm_jei_plugin_test;
mod sand_storm_performance_benchmark_test;
mod sand_storm_sound_events_test;
mod sand_storm_world_gen_test;
mod sand_storm_world_helper_test;
mod sand_storm_world_preset_rules;
mod sand_suction_quarry_rules;
mod sandboard_entity_rules;
mod sandstone_furnace_block_rules;
mod sandstone_workbench_block_rules;
mod sandstorm_build_command_rules;
mod sandstorm_claim_command_rules;
mod sandstorm_debug_rules;
mod sandstorm_plant_command_rules;
mod sandstorm_terraformer_command_rules;
mod sandstorm_weather_command_rules;
mod sandstorm_weather_handler_rules;
mod sandstorm_weather_payload_rules;
mod sandworm_ai;
mod sandworm_ai_rules;
mod sandworm_ai_test;
mod sandworm_entity_rules;
mod sandworm_model_test;
mod sandworm_size_scaling_rules;
mod sandworm_state;
mod scavenger_vulture_entity_rules;
mod scrap_sentinel_rules;
mod seismic_scorpion_entity_rules;
mod seismic_survival_handler_rules;
mod shelter_detection_helper_rules;
mod showcase_computer_and_blocks_rules;
mod showcase_layout_geometry_test;
mod showcase_piston_power_architecture_test;
mod showcase_quantum_cloning_test;
mod showcase_vulture_and_glider_test;
mod showcase_world_setup_rules;
mod smart_fluid_pipe_rules;
mod solid_state_accumulator_block_entity_rules;
mod solid_state_accumulator_rules;
mod sonic_blast_visual_effect_test;
mod space_suit_armor_model_rules;
mod space_suit_item_rules;
mod spaceship_landing_manager_rules;
mod spaceship_saved_data_rules;
mod spaceship_structure_generator_rules;
mod spawn_safety_rules;
mod spectral_survey_telescope_gui_rules;
mod storm_wind_turbine_rules;
mod subspace_gateway_rules;
mod subspace_warp_progression_rules;
mod suit_sync_payload_rules;
mod supercritical_heat_exchanger_block_entity_rules;
mod survival_datapad_screen_logic_rules;
mod synaptic_ecosystem_rules;
mod tactical_ordnance_traps_rules;
mod technical_specification_registry_rules;
mod thermal_generator_block_entity_rules;
mod transfer_api_compatibility_rules;
mod transponder_telemetry_rules;
mod trial_chamber_technological_integration_test;
mod vanilla_monster_suppression_handler_rules;
mod vault_door_model_rules;
mod vanilla_recipes;
mod vec3;
mod vehicle_models_rules;
mod vulture_nest_block_rules;
mod weapon_energy_and_combat_rules;
mod weapon_pose_rules;
mod worldgen_json_validation_test;
mod wpc_and_piston_early_game_rules;
mod wpt_relay_tower_rules;
mod xenobotany_integration_rules;
