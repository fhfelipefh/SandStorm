# SandStorm no Horizon: ponto de retomada (2026-12-21)

Objetivo: equivalência de 100% com o mod Java, que continua intocado. O PR é a última coisa, só depois de tudo portado e testado no jogo.

## Onde está

- Worktree: `C:\Users\fhgam\Documents\GitHub\SandStorm-horizon`
- Branch: `feat/horizon-compat`. Commits apenas locais: nada foi enviado ao remoto e não há PR.
- Crate Rust: `horizon/`. SDK do Horizon: `horizon/.horizon/` (ignorado pelo git, precisa existir na máquina).
- `horizon/data` e `horizon/assets` também não são versionados. Regenere com `python tools/horizon_sync.py`.

## Como verificar

```powershell
python tools/horizon_sync.py
```

```powershell
cd horizon; cargo test; cargo horizon-mod check; cd ..
```

```powershell
./gradlew test build
```

Última verificação: `cargo test` 1226 passam, 0 falham, 118 ignorados. `./gradlew test` e `./gradlew build` passam.

## O que já está pronto

- Declarações geradas pelo sync: 188 blocos, 236 itens, 39 tipos de entidade, 2 fluidos, 113 receitas de máquina, aba criativa.
- Block entities nativas (6): `ChemicalRefineryBlockEntity`, `DesalinationFilterBlockEntity`, `HydroponicChamberBlockEntity`, `MaterialDeconstructorBlockEntity`, `NaniteFabricatorBlockEntity`, `Printer3DBlockEntity`.
- Gerador de chunks do planeta desértico (aproximação: o Horizon não carrega o `noise_settings` do mod).
- Ruínas e dungeons por `chunk_load`, baús do outpost e do bunker e spawns por fila de comandos.
- Nave caída: apenas o template perto de (0,4).
- Receitas vanilla sobrescritas copiadas pelo sync (falta confirmar no jogo que o Horizon as aplica).

## Testes: o que os números não dizem

- Todas as classes de teste Java fora de `architecture/` têm arquivo Rust, mas isso **não é paridade**.
- 210 arquivos têm módulo `_rules` (espelho parcial). Muitos apenas leem o código Java ou os recursos, sem executar lógica Rust.
- 118 testes `#[ignore]` em 31 arquivos, a maioria com corpo vazio. Cada um é uma lacuna.

  - `cybernetic_golem_companion_rules.rs`: 3
  - `cybernetic_golem_sand_escape_rules.rs`: 2
  - `deep_core_drill_rules.rs`: 3
  - `deepslate_tools_rules.rs`: 2
  - `desalination_filter_block_entity_rules.rs`: 1
  - `desalination_filter_mechanisms_model_rules.rs`: 2
  - `dew_condenser_block_rules.rs`: 2
  - `dimension_travel_and_phantom_suppression_rules.rs`: 6
  - `dungeon_pipe_integrity_and_ground_connection_rules.rs`: 3
  - `electric_furnace_and_carbon_rules.rs`: 2
  - `emp_paralysis_handler_rules.rs`: 1
  - `enemy_damage_integration_rules.rs`: 3
  - `excavator_vehicle_entity_rules.rs`: 5
  - `exhibition_gallery_manager_rules.rs`: 3
  - `extended_machine_menu_rules.rs`: 6
  - `fase16_biomes_and_features_rules.rs`: 2
  - `fase17_logistics_and_industry_rules.rs`: 2
  - `fase18_spike_fortifications_rules.rs`: 2
  - `fase19_megastructure_rules.rs`: 7
  - `fase21_extremophile_mycology_rules.rs`: 3
  - `fase22_bio_pharmacology_rules.rs`: 4
  - `fase23_molecular_modifier_test.rs`: 2
  - `fase24_med_bay_and_magic_suppression_test.rs`: 9
  - `fase25_bio_cybernetics_test.rs`: 11
  - `fase26_autonomous_cyborgs_rules.rs`: 6
  - `fase27_swarm_and_docking_rules.rs`: 7
  - `fase28_holo_tactical_spire_rules.rs`: 3
  - `fase29_quantum_cloning_rules.rs`: 2
  - `fase30_plasma_defense_rules.rs`: 5
  - `fase32_megazord_upgrades_rules.rs`: 4
  - `fase33_orbital_satellites_rules.rs`: 5

## O que falta

A API do Horizon tem hooks para quase tudo (interação com blocos e itens, ticks e dano de entidades, comandos, menus, spawn, respawn). A lista está em `horizon/target/debug/build/horizon-mod-vocab-*/out/mod_api_generated.rs`, em `trait Hooks`. O mod hoje implementa só `register`, `server_tick` e `chunk_load`.

### 1. Lógica escrita e ainda não ligada ao jogo

Estes módulos não são alcançados por nenhum registro ou hook: `brackish`, `chip`, `clone_network_saved_data`, `colossal_castle`, `combat_rebalance`, `config`, `dew_condenser`, `dew_condenser_block_entity`, `electric_fence_pylon`, `energy`, `flashlight_focal_model`, `fuel_silo`, `geothermal`, `ion_sandstorm`, `irrigation`, `metrics`, `molecular`, `number_format`, `player_suit_saved_data`, `procedural_ruins_manager`, `processor`, `radar`, `ruins_saved_data`, `sandstorm_weather_component`, `sandworm_ai`, `sandworm_state`, `seismic`, `specs`, `suit`, `suit_survival`, `suit_upgrade`, `terraforming`, `thermal`, `thermal_generator`, `vec3`, `vibration`, `weather`, `wireless`, `wireless_solar_receiver`.

### 2. Block entities (64 de 70)

- [ ] `AcousticDefensePylonBlockEntity`
- [ ] `AmnioticIncubatorBlockEntity`
- [ ] `AtmosphericCarbonExtractorBlockEntity`
- [ ] `AtmosphericTerraformerBlockEntity`
- [ ] `AutoAssemblyLineBlockEntity`
- [ ] `AutonomousSonicTurretBlockEntity`
- [ ] `BasicThermalGeneratorBlockEntity`
- [ ] `BioRegenerationPodBlockEntity`
- [ ] `BioreactorVatBlockEntity`
- [ ] `BiosphereDoorBlockEntity`
- [ ] `CompactSlabPistonBlockEntity`
- [ ] `CrushingSpikeGateBlockEntity`
- [ ] `CryoRevivalVatBlockEntity`
- [ ] `CryogenicAtmosphericChillerBlockEntity`
- [ ] `CryostasisPodBlockEntity`
- [ ] `CyborgDockingStationBlockEntity`
- [ ] `CyborgIncubatorVatBlockEntity`
- [ ] `DeepCoreBoreholeBlockEntity`
- [ ] `DeepCoreDrillBlockEntity`
- [ ] `DewCondenserBlockEntity`
- [ ] `ElectricArcFurnaceBlockEntity`
- [ ] `ElectricFencePylonBlockEntity`
- [ ] `FiberglassChemicalPipeBlockEntity`
- [ ] `GridMonitorConsoleBlockEntity`
- [ ] `HandCrankedGeneratorBlockEntity`
- [ ] `HeavyKineticPistonBlockEntity`
- [ ] `HoloTacticalSpireBlockEntity`
- [ ] `InsulatedFurnaceBlockEntity`
- [ ] `IrrigationPumpBlockEntity`
- [ ] `IrrigationSprinklerBlockEntity`
- [ ] `KineticRailgunBlockEntity`
- [ ] `KineticShieldGeneratorBlockEntity`
- [ ] `LithoPlasmaExtractorBlockEntity`
- [ ] `MegastructureConstructorBlockEntity`
- [ ] `MobWardEmitterBlockEntity`
- [ ] `MolecularModifierBlockEntity`
- [ ] `MorphingFluidTransitionBlockEntity`
- [ ] `MorphingMatrixCoreBlockEntity`
- [ ] `NeuralOverdriveModuleBlockEntity`
- [ ] `OrbitalGroundStationBlockEntity`
- [ ] `OrbitalMassDriverBlockEntity`
- [ ] `PlasmaShieldGeneratorBlockEntity`
- [ ] `QuantumSleeperPodBlockEntity`
- [ ] `RadioactiveWasteBarrelBlockEntity`
- [ ] `RappelAnchorBlockEntity`
- [ ] `SandSuctionQuarryBlockEntity`
- [ ] `SandstoneCrateBlockEntity`
- [ ] `SandstoneFurnaceBlockEntity`
- [ ] `SmartFluidPipeBlockEntity`
- [ ] `SolidStateAccumulatorBlockEntity`
- [ ] `SpectralSurveyTelescopeBlockEntity`
- [ ] `SteelFurnaceBlockEntity`
- [ ] `StellarSingularityReactorBlockEntity`
- [ ] `StormWindTurbineBlockEntity`
- [ ] `SubspaceGatewayBlockEntity`
- [ ] `SupercriticalHeatExchangerBlockEntity`
- [ ] `SynapticCondenserBlockEntity`
- [ ] `SynapticRepairerBlockEntity`
- [ ] `TectonicKineticPistonBlockEntity`
- [ ] `ThermalGeneratorBlockEntity`
- [ ] `VaultDoorControllerBlockEntity`
- [ ] `WirelessSolarReceiverBlockEntity`
- [ ] `WptRelayTowerBlockEntity`
- [ ] `XpVacuumBlockEntity`

### 3. Entidades (comportamento, IA, montaria)

Os tipos são declarados por template; não há comportamento nativo. `GravitonSphereEntity` e `MedBaySeatEntity` nem são declaradas (precisam de código nativo).

- [ ] `ApexSandwormEntity`
- [ ] `AquiferBeetleEntity`
- [ ] `BuilderDroneEntity`
- [ ] `CargoDroneEntity`
- [ ] `CrawlerDroneEntity`
- [ ] `CuratorSentinelEntity`
- [ ] `CyberHoundEntity`
- [ ] `CyberMoleEntity`
- [ ] `CyberSteedEntity`
- [ ] `CyberneticGolemEntity`
- [ ] `CyborgBuilderEntity`
- [ ] `CyborgEntity`
- [ ] `CyborgExcavatorEntity`
- [ ] `CyborgHarvesterEntity`
- [ ] `DefectiveSentinelEntity`
- [ ] `DerelictAutomatonEntity`
- [ ] `ExcavatorVehicleEntity`
- [ ] `FanghornEntity`
- [ ] `FiberglassSpearEntity`
- [ ] `FrostclawEntity`
- [ ] `GlinthawkEntity`
- [ ] `GravitonSphereEntity`
- [ ] `GrazerEntity`
- [ ] `LaborerUnitEntity`
- [ ] `MedBaySeatEntity`
- [ ] `MegazordEntity`
- [ ] `MiniNukeProjectileEntity`
- [ ] `MirageDecoyEntity`
- [ ] `NomadScavengerEntity`
- [ ] `NutrientBombEntity`
- [ ] `ParalyticToxinDartEntity`
- [ ] `RappelHarnessEntity`
- [ ] `SandboardEntity`
- [ ] `SandwormEntity`
- [ ] `ScavengerVultureEntity`
- [ ] `ScoutDroneEntity`
- [ ] `ScrapSentinelEntity`
- [ ] `SeismicScorpionEntity`
- [ ] `SmokeGrenadeEntity`
- [ ] `StunGrenadeEntity`
- [ ] `WardenAndroidEntity`
- [ ] `WaterwingEntity`

### 4. Handlers, managers e trackers Java

Conferir um a um; alguns já têm regras em Rust, mas não ligadas.

- [ ] `AcousticDefenseTracker`
- [ ] `AutoModeManager`
- [ ] `BasicThermalGeneratorManager`
- [ ] `BedRestrictionHandler`
- [ ] `CompanionProtectionHandler`
- [ ] `CryoVaultReactorManager`
- [ ] `CryogenicChillerManager`
- [ ] `CyberneticGolemRecallHandler`
- [ ] `CyborgSwarmManager`
- [ ] `DesertMobSpawnManager`
- [ ] `DesertPredationHandler`
- [ ] `DimensionPortalRestrictionHandler`
- [ ] `EmpParalysisHandler`
- [ ] `ExhibitionGalleryManager`
- [ ] `FusedSpaceSuitHandler`
- [ ] `GameMetricsTracker`
- [ ] `HandCrankedGeneratorManager`
- [ ] `KineticShieldTracker`
- [ ] `MagicSuppressionHandler`
- [ ] `MegazordPilotReachHandler`
- [ ] `MobWardTracker`
- [ ] `MugenInfinityHandler`
- [ ] `MultiplayerSpawnHandler`
- [ ] `NutrientTerraformingManager`
- [ ] `ProceduralRuinsManager`
- [ ] `QuestRewardHandler`
- [ ] `RecipeUnlockHandler`
- [ ] `RustMigrationManager`
- [ ] `SandstormWeatherHandler`
- [ ] `SatelliteNetworkManager`
- [ ] `SeismicSurvivalHandler`
- [ ] `ShowcaseCinematicManager`
- [ ] `SolidStateAccumulatorManager`
- [ ] `SpaceshipLandingManager`
- [ ] `SuitSurvivalHandler`
- [ ] `SupercriticalHeatExchangerManager`
- [ ] `TacticalDodgeHandler`
- [ ] `TechnologyToolRestrictionHandler`
- [ ] `ThermalGeneratorManager`
- [ ] `VanillaMonsterSuppressionHandler`
- [ ] `WirelessSolarReceiverManager`
- [ ] `WptRelayTowerManager`

### 5. Comandos (nenhum registrado)

- [ ] `SandstormAutoCommand`
- [ ] `SandstormBuildCommand`
- [ ] `SandstormClaimCommand`
- [ ] `SandstormDebugCommand`
- [ ] `SandstormMorphingCastleCommand`
- [ ] `SandstormPlantCommand`
- [ ] `SandstormTerraformerCommand`
- [ ] `SandstormWeatherCommand`
- [ ] `SandwormShowcaseCommand`

### 6. Menus e telas

- Menus (49): `AmnioticIncubatorMenu`, `AtmosphericCarbonExtractorMenu`, `AtmosphericTerraformerMenu`, `AutoAssemblyLineMenu`, `AutonomousSonicTurretMenu`, `BasicThermalGeneratorMenu`, `BioRegenerationPodMenu`, `BioreactorVatMenu`, `ChemicalRefineryMenu`, `CryoRevivalVatMenu`, `CryogenicAtmosphericChillerMenu`, `CyborgDockingStationMenu`, `CyborgIncubatorMenu`, `CyborgTelemetryMenu`, `DeepCoreBoreholeMenu`, `DeepCoreDrillMenu`, `DesalinationFilterMenu`, `DewCondenserMenu`, `ElectricArcFurnaceMenu`, `ElectricFencePylonMenu`, `GridMonitorConsoleMenu`, `HoloTacticalSpireMenu`, `HydroponicChamberMenu`, `IrrigationPumpMenu`, `KineticRailgunMenu`, `KineticShieldMenu`, `LithoPlasmaExtractorMenu`, `MachineMenu`, `MaterialDeconstructorMenu`, `MegastructureConstructorMenu`, `MolecularModifierMenu`, `MorphingMatrixCoreMenu`, `NaniteFabricatorMenu`, `NomadScavengerMenu`, `OrbitalGroundStationMenu`, `OrbitalMassDriverMenu`, `PlasmaShieldMenu`, `Printer3DMenu`, `QuantumControllerMenu`, `QuantumDiskDriveMenu`, `QuantumSleeperMenu`, `QuantumTerminalMenu`, `SandSuctionQuarryMenu`, `SandstoneWorkbenchMenu`, `SolidStateAccumulatorMenu`, `SpectralSurveyTelescopeMenu`, `StellarSingularityReactorMenu`, `SupercriticalHeatExchangerMenu`, `ThermalGeneratorMenu`
- Telas (50): `AmnioticIncubatorScreen`, `AnomalyRadarScreen`, `AtmosphericCarbonExtractorScreen`, `AtmosphericTerraformerScreen`, `AutoAssemblyLineScreen`, `AutonomousSonicTurretScreen`, `BaseMachineScreen`, `BasicThermalGeneratorScreen`, `BioRegenerationPodScreen`, `BioreactorVatScreen`, `ChemicalRefineryScreen`, `CryoRevivalVatScreen`, `CryogenicAtmosphericChillerScreen`, `CyborgDockingStationScreen`, `CyborgIncubatorScreen`, `CyborgTelemetryScreen`, `DeepCoreBoreholeScreen`, `DeepCoreDrillScreen`, `DesalinationFilterScreen`, `DewCondenserScreen`, `ElectricArcFurnaceScreen`, `ElectricFencePylonScreen`, `GridMonitorConsoleScreen`, `HoloTacticalSpireScreen`, `HydroponicChamberScreen`, `IrrigationPumpScreen`, `KineticRailgunScreen`, `KineticShieldScreen`, `LithoPlasmaExtractorScreen`, `MaterialDeconstructorScreen`, `MegastructureConstructorScreen`, `MolecularModifierScreen`, `MorphingMatrixCoreScreen`, `NaniteFabricatorScreen`, `NomadScavengerScreen`, `OrbitalGroundStationScreen`, `OrbitalMassDriverScreen`, `PlasmaShieldScreen`, `Printer3DScreen`, `QuantumControllerScreen`, `QuantumDiskDriveScreen`, `QuantumSleeperScreen`, `QuantumTerminalScreen`, `SandSuctionQuarryScreen`, `SolidStateAccumulatorScreen`, `SpectralSurveyTelescopeScreen`, `StellarSingularityReactorScreen`, `SupercriticalHeatExchangerScreen`, `SurvivalDatapadScreen`, `ThermalGeneratorScreen`

### 7. Blocos, itens e outros sistemas

- Interações das classes em `content/block` e `content/item` (clique, pisar, redstone, pistões, portas, trilhos, tubulações).
- Rede/payloads, quests e datapad, satélites, clonagem, armazenamento quântico, sons e renderização do cliente.

### 8. Estruturas

- Castelo colossal: módulo existe, não é gerado no jogo.
- Silo de combustível: módulo existe, não ligado (o Java também nunca o sorteia).
- Baús e mobília do castelo e das dungeons.
- Nave: fundação, cabine, estações de trabalho, conteúdo dos baús, respawn.

### 9. Entrega, nesta ordem

1. Instalar o `.hmod` na instância `sandstorm-dev` (`mod.sandstorm:true` em `horizon-mods.txt`) e compilar com `horizon-launcher native-build --instance sandstorm-dev --trust-native-code`.
2. Testar no jogo.
3. `./gradlew test build` verde, `git status` limpo, um único push e CI verde.
4. PR, só com aprovação explícita.

## Retomando pela Orca

- A worktree já aparece no Orca (`path:C:/Users/fhgam/Documents/GitHub/SandStorm-horizon`).
- **Antes de abrir workers, confira que o agente Claude do Orca responde.** Em 2026-12-21 o modelo padrão `Free Stack` falhou com `ECONNREFUSED` e os workers com `--model sonnet` ficaram em retry ("temporary problem") até serem parados. A causa não foi confirmada.
- Os 8 workers da run `run_23af5a300dff` foram parados e não alteraram arquivos.
- As 4 tarefas prontas estão em `docs/horizon/tarefas/` (estruturas, block entities, entidades, eventos e comandos). Elas dividem arquivos para rodar em paralelo na mesma worktree.

Prompt para colar no coordenador:

```text
/orchestration Leia docs/horizon/RETOMADA.md. Rode os 4 workers com os specs de docs/horizon/tarefas, integre, valide cargo test e ./gradlew test build, commite cada etapa e atualize o ADR-076 no Obsidian. Não faça push nem PR sem minha aprovação.
```

## Regras que continuam valendo

- `AGENTS.md`: Java sem comentários, sem imports inline ou não usados; nada de push sem testes verdes.
- Nunca tocar em `C:\Users\fhgam\curseforge\`.
- Não contar teste vazio, ignorado ou de literal como equivalência.
