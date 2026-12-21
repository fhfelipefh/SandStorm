package com.fhfelipefh.sandstorm.content.block;

import com.fhfelipefh.sandstorm.content.block.entity.AcousticDefensePylonBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.AmnioticIncubatorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.AtmosphericTerraformerBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.AutoAssemblyLineBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.AutonomousSonicTurretBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.CryogenicAtmosphericChillerBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.CryostasisPodBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.CryoRevivalVatBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.BasicThermalGeneratorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.HandCrankedGeneratorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.BioRegenerationPodBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.BioreactorVatBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.BiosphereDoorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.ChemicalRefineryBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.CompactSlabPistonBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.CrushingSpikeGateBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.CyborgDockingStationBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.CyborgIncubatorVatBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.DeepCoreBoreholeBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.DeepCoreDrillBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.DesalinationFilterBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.DewCondenserBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.ElectricArcFurnaceBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.AtmosphericCarbonExtractorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.ElectricFencePylonBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.FiberglassChemicalPipeBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.GridMonitorConsoleBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.HeavyKineticPistonBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.HoloTacticalSpireBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.HydroponicChamberBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.InsulatedFurnaceBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.IrrigationPumpBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.IrrigationSprinklerBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.StormWindTurbineBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.KineticRailgunBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.KineticShieldGeneratorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.LithoPlasmaExtractorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.MaterialDeconstructorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.MegastructureConstructorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.MobWardEmitterBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.MolecularModifierBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.MorphingFluidTransitionBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.MorphingMatrixCoreBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.NaniteFabricatorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.OrbitalGroundStationBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.OrbitalMassDriverBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.PlasmaShieldGeneratorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.Printer3DBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.QuantumSleeperPodBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.RadioactiveWasteBarrelBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.RappelAnchorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.VaultDoorControllerBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.SpectralSurveyTelescopeBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.StellarSingularityReactorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.SandstoneCrateBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.SandstoneFurnaceBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.SandSuctionQuarryBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.SteelFurnaceBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.SynapticCondenserBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.XpVacuumBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.SynapticRepairerBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.TectonicKineticPistonBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.NeuralOverdriveModuleBlockEntity;
import com.fhfelipefh.sandstorm.content.defense.MobWardTracker;
import com.fhfelipefh.sandstorm.content.defense.MobWardType;
import com.fhfelipefh.sandstorm.content.fluid.RadioactiveSludgeBlock;
import com.fhfelipefh.sandstorm.content.fluid.SandStormFluids;
import com.fhfelipefh.sandstorm.content.fluid.SynapticFluidBlock;
import com.fhfelipefh.sandstorm.content.block.entity.SmartFluidPipeBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.SolidStateAccumulatorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.SupercriticalHeatExchangerBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.SubspaceGatewayBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.ThermalGeneratorBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.WirelessSolarReceiverBlockEntity;
import com.fhfelipefh.sandstorm.content.block.entity.WptRelayTowerBlockEntity;
import com.fhfelipefh.sandstorm.content.storage.QuantumAccessTerminalBlock;
import com.fhfelipefh.sandstorm.content.storage.QuantumAccessTerminalBlockEntity;
import com.fhfelipefh.sandstorm.content.storage.QuantumDiskDriveBlock;
import com.fhfelipefh.sandstorm.content.storage.QuantumDiskDriveBlockEntity;
import com.fhfelipefh.sandstorm.content.storage.QuantumNetworkCableBlock;
import com.fhfelipefh.sandstorm.content.storage.QuantumNetworkControllerBlock;
import com.fhfelipefh.sandstorm.content.storage.QuantumNetworkControllerBlockEntity;

import com.fhfelipefh.sandstorm.content.item.MobWardEmitterItem;
import com.fhfelipefh.sandstorm.content.item.SandStormItems;
import com.fhfelipefh.sandstorm.core.SandStormMod;
import net.fabricmc.fabric.api.transfer.v1.fluid.FluidStorage;
import net.fabricmc.fabric.api.transfer.v1.item.ContainerStorage;
import net.fabricmc.fabric.api.transfer.v1.item.ItemStorage;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.DoubleHighBlockItem;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.DoorBlock;
import net.minecraft.world.level.block.FenceBlock;
import net.minecraft.world.level.block.FenceGateBlock;
import net.minecraft.world.level.block.RotatedPillarBlock;
import net.minecraft.world.level.block.SlabBlock;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.block.StairBlock;
import net.minecraft.world.level.block.WallBlock;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.level.block.state.properties.WoodType;
import net.minecraft.world.level.material.MapColor;
import net.minecraft.world.level.material.PushReaction;

import java.util.Set;

public class SandStormBlocks {
    public static final SandstoneWorkbenchBlock SANDSTONE_WORKBENCH = register("sandstone_workbench",
            new SandstoneWorkbenchBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("sandstone_workbench")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(0.8f)
                    .sound(SoundType.STONE)));
    public static final SandstoneFurnaceBlock SANDSTONE_FURNACE = register("sandstone_furnace",
            new SandstoneFurnaceBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("sandstone_furnace")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(1.5f)
                    .lightLevel(state -> state.getValue(BlockStateProperties.LIT) ? 13 : 0)
                    .sound(SoundType.STONE)));
    public static final SandstoneCrateBlock SANDSTONE_CRATE = register("sandstone_crate",
            new SandstoneCrateBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("sandstone_crate")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(2.0f, 6.0f)
                    .sound(SoundType.STONE)
                    .requiresCorrectToolForDrops()));
    public static final TerracottaAmphoraBlock TERRACOTTA_AMPHORA = register("terracotta_amphora",
            new TerracottaAmphoraBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("terracotta_amphora")))
                    .mapColor(MapColor.TERRACOTTA_ORANGE)
                    .strength(0.3f)
                    .sound(SoundType.DECORATED_POT)
                    .noOcclusion()));
    public static final ClayUrnBlock CLAY_URN = register("clay_urn",
            new ClayUrnBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("clay_urn")))
                    .mapColor(MapColor.TERRACOTTA_RED)
                    .strength(0.4f)
                    .sound(SoundType.DECORATED_POT)
                    .noOcclusion()));
    public static final SandstoneStatueBlock SANDSTONE_STATUE = register("sandstone_statue",
            new SandstoneStatueBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("sandstone_statue")))
                    .mapColor(MapColor.COLOR_RED)
                    .strength(1.8f)
                    .sound(SoundType.STONE)
                    .requiresCorrectToolForDrops()
                    .noOcclusion()));
    public static final InsulatedFurnaceBlock INSULATED_FURNACE = register("insulated_furnace",
            new InsulatedFurnaceBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("insulated_furnace")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(3.5f)
                    .lightLevel(state -> state.getValue(BlockStateProperties.LIT) ? 13 : 0)
                    .sound(SoundType.STONE)
                    .requiresCorrectToolForDrops()));
    public static final SteelFurnaceBlock STEEL_FURNACE = register("steel_furnace",
            new SteelFurnaceBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("steel_furnace")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(5.0f, 1200.0f)
                    .lightLevel(state -> state.getValue(BlockStateProperties.LIT) ? 14 : 0)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final ElectricArcFurnaceBlock ELECTRIC_ARC_FURNACE = register("electric_arc_furnace",
            new ElectricArcFurnaceBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("electric_arc_furnace")))
                    .mapColor(MapColor.COLOR_LIGHT_GRAY)
                    .strength(4.0f, 6.0f)
                    .lightLevel(state -> state.getValue(BlockStateProperties.LIT) ? 13 : 0)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final AtmosphericCarbonExtractorBlock ATMOSPHERIC_CARBON_EXTRACTOR = register("atmospheric_carbon_extractor",
            new AtmosphericCarbonExtractorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("atmospheric_carbon_extractor")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.5f, 6.0f)
                    .lightLevel(state -> state.getValue(BlockStateProperties.LIT) ? 7 : 0)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final BrackishWaterBlock BRACKISH_AQUIFER = register("brackish_aquifer",
            new BrackishWaterBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("brackish_aquifer")))
                    .mapColor(MapColor.COLOR_BLUE)
                    .strength(0.6f)
                    .sound(SoundType.MUD)));
    public static final RadioactiveSludgeBlock RADIOACTIVE_SLUDGE = Registry.register(
            BuiltInRegistries.BLOCK,
            SandStormMod.id("radioactive_sludge"),
            new RadioactiveSludgeBlock(SandStormFluids.RADIOACTIVE_SLUDGE, BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("radioactive_sludge")))
                    .mapColor(MapColor.COLOR_LIGHT_GREEN)
                    .replaceable()
                    .noCollision()
                    .strength(100.0f)
                    .noLootTable()
                    .liquid()
                    .sound(SoundType.EMPTY))
    );
    public static final SynapticFluidBlock SYNAPTIC_FLUID = Registry.register(
            BuiltInRegistries.BLOCK,
            SandStormMod.id("synaptic_fluid"),
            new SynapticFluidBlock(SandStormFluids.SYNAPTIC_FLUID, BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("synaptic_fluid")))
                    .mapColor(MapColor.COLOR_LIGHT_GREEN)
                    .replaceable()
                    .noCollision()
                    .strength(100.0f)
                    .noLootTable()
                    .liquid()
                    .sound(SoundType.EMPTY))
    );
    public static final SynapticCondenserBlock SYNAPTIC_CONDENSER = register("synaptic_condenser",
            new SynapticCondenserBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("synaptic_condenser")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.METAL)));
    public static final XpVacuumBlock XP_VACUUM = register("xp_vacuum",
            new XpVacuumBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("xp_vacuum")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(3.0f, 6.0f)
                    .sound(SoundType.NETHERITE_BLOCK)));
    public static final SynapticRepairerBlock SYNAPTIC_REPAIRER = register("synaptic_repairer",
            new SynapticRepairerBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("synaptic_repairer")))
                    .mapColor(MapColor.COLOR_BLUE)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.ANVIL)));
    public static final NeuralOverdriveModuleBlock NEURAL_OVERDRIVE_MODULE = register("neural_overdrive_module",
            new NeuralOverdriveModuleBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("neural_overdrive_module")))
                    .mapColor(MapColor.COLOR_PURPLE)
                    .strength(3.0f, 6.0f)
                    .sound(SoundType.METAL)));
    public static final RadioactiveWasteBarrelBlock RADIOACTIVE_WASTE_BARREL = register("radioactive_waste_barrel",
            new RadioactiveWasteBarrelBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("radioactive_waste_barrel")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(2.5f, 6.0f)
                    .sound(SoundType.METAL)));
    public static final ThumperBlock THUMPER = register("thumper",
            new ThumperBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("thumper")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.0f)
                    .sound(SoundType.ANVIL)));
    public static final Printer3DBlock PRINTER_3D = register("printer_3d",
            new Printer3DBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("printer_3d")))
                    .mapColor(MapColor.COLOR_LIGHT_GRAY)
                    .strength(3.5f)
                    .sound(SoundType.METAL)
                    .noOcclusion()));
    public static final DesalinationFilterBlock DESALINATION_FILTER = register("desalination_filter",
            new DesalinationFilterBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("desalination_filter")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(3.0f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()));
    public static final DewCondenserBlock DEW_CONDENSER = register("dew_condenser",
            new DewCondenserBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("dew_condenser")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(2.5f)
                    .sound(SoundType.METAL)
                    .randomTicks()
                    .noOcclusion()));
    public static final NaniteFabricatorBlock NANITE_FABRICATOR = register("nanite_fabricator",
            new NaniteFabricatorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("nanite_fabricator")))
                    .mapColor(MapColor.COLOR_PURPLE)
                    .strength(4.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final ChemicalRefineryBlock CHEMICAL_REFINERY = register("chemical_refinery",
            new ChemicalRefineryBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("chemical_refinery")))
                    .mapColor(MapColor.COLOR_ORANGE)
                    .strength(3.5f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final FluidPipeBlock FLUID_PIPE = register("fluid_pipe",
            new FluidPipeBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("fluid_pipe")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(1.5f)
                    .sound(SoundType.METAL)
                    .noOcclusion()));
    public static final VultureNestBlock VULTURE_NEST = register("vulture_nest",
            new VultureNestBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("vulture_nest")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(1.2f, 3.0f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()));
    public static final Block WPC_PLANKS = register("wpc_planks",
            new RotatedPillarBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("wpc_planks")))
                    .mapColor(MapColor.COLOR_BROWN)
                    .strength(2.0f, 3.0f)
                    .sound(SoundType.WOOD)));
    public static final BuriedTechRuinsBlock BURIED_TECH_RUINS = register("buried_tech_ruins",
            new BuriedTechRuinsBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("buried_tech_ruins")))
                    .mapColor(MapColor.COLOR_BROWN)
                    .strength(3.0f, 6.0f)
                    .sound(SoundType.NETHER_BRICKS)));
    public static final AncientDataCoreBlock ANCIENT_DATA_CORE = register("ancient_data_core",
            new AncientDataCoreBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("ancient_data_core")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(2.5f, 4.0f)
                    .lightLevel(state -> 7)
                    .sound(SoundType.AMETHYST)));
    public static final DroneDockBlock DRONE_DOCK = register("drone_dock",
            new DroneDockBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("drone_dock")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.5f)
                    .sound(SoundType.HEAVY_CORE)));
    public static final AssemblyBayBlock ASSEMBLY_BAY = register("assembly_bay",
            new AssemblyBayBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("assembly_bay")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(4.5f)
                    .sound(SoundType.NETHERITE_BLOCK)));
    public static final AtmosphericTerraformerBlock ATMOSPHERIC_TERRAFORMER = register("atmospheric_terraformer",
            new AtmosphericTerraformerBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("atmospheric_terraformer")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(5.0f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final WirelessSolarReceiverBlock WIRELESS_SOLAR_RECEIVER = register("wireless_solar_receiver",
            new WirelessSolarReceiverBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("wireless_solar_receiver")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(3.5f)
                    .lightLevel(state -> 4)
                    .sound(SoundType.COPPER), 1));
    public static final WirelessSolarReceiverBlock WIRELESS_SOLAR_RECEIVER_TIER2 = register("wireless_solar_receiver_tier2",
            new WirelessSolarReceiverBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("wireless_solar_receiver_tier2")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(4.5f)
                    .lightLevel(state -> 8)
                    .sound(SoundType.HEAVY_CORE), 2));
    public static final WirelessSolarReceiverBlock WIRELESS_SOLAR_RECEIVER_TIER3 = register("wireless_solar_receiver_tier3",
            new WirelessSolarReceiverBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("wireless_solar_receiver_tier3")))
                    .mapColor(MapColor.GOLD)
                    .strength(5.0f)
                    .lightLevel(state -> 10)
                    .sound(SoundType.HEAVY_CORE), 3));
    public static final WirelessSolarReceiverBlock WIRELESS_SOLAR_RECEIVER_TIER4 = register("wireless_solar_receiver_tier4",
            new WirelessSolarReceiverBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("wireless_solar_receiver_tier4")))
                    .mapColor(MapColor.COLOR_PURPLE)
                    .strength(5.5f)
                    .lightLevel(state -> 12)
                    .sound(SoundType.HEAVY_CORE), 4));
    public static final WirelessSolarReceiverBlock WIRELESS_SOLAR_RECEIVER_TIER5 = register("wireless_solar_receiver_tier5",
            new WirelessSolarReceiverBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("wireless_solar_receiver_tier5")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(6.0f)
                    .lightLevel(state -> 15)
                    .sound(SoundType.NETHERITE_BLOCK), 5));
    public static final BasicThermalGeneratorBlock BASIC_THERMAL_GENERATOR = register("basic_thermal_generator",
            new BasicThermalGeneratorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("basic_thermal_generator")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.0f)
                    .lightLevel(state -> state.getValue(BasicThermalGeneratorBlock.LIT) ? 12 : 0)
                    .sound(SoundType.COPPER)));
    public static final HandCrankedGeneratorBlock HAND_CRANKED_GENERATOR = register("hand_cranked_generator",
            new HandCrankedGeneratorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("hand_cranked_generator")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(2.0f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()
                    .requiresCorrectToolForDrops()));
    public static final MaterialDeconstructorBlock MATERIAL_DECONSTRUCTOR = register("material_deconstructor",
            new MaterialDeconstructorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("material_deconstructor")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(4.0f)
                    .lightLevel(state -> state.getValue(MaterialDeconstructorBlock.LIT) ? 10 : 0)
                    .sound(SoundType.NETHERITE_BLOCK)));
    public static final ThermalGeneratorBlock THERMAL_GENERATOR = register("thermal_generator",
            new ThermalGeneratorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("thermal_generator")))
                    .mapColor(MapColor.COLOR_RED)
                    .strength(4.0f)
                    .lightLevel(state -> state.getValue(ThermalGeneratorBlock.LIT) ? 14 : 0)
                    .sound(SoundType.NETHERITE_BLOCK)));
    public static final HydroponicChamberBlock HYDROPONIC_CHAMBER = register("hydroponic_chamber",
            new HydroponicChamberBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("hydroponic_chamber")))
                    .mapColor(MapColor.COLOR_PURPLE)
                    .strength(3.5f)
                    .lightLevel(state -> state.getValue(HydroponicChamberBlock.LIT) ? 12 : 0)
                    .sound(SoundType.METAL)
                    .noOcclusion()));
    public static final XenoGrassBlock XENO_GRASS_BLOCK = register("xeno_grass_block",
            new XenoGrassBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("xeno_grass_block")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(0.6f)
                    .sound(SoundType.GRASS)));
    public static final HeavySapCactusBlock HEAVY_SAP_CACTUS = register("heavy_sap_cactus",
            new HeavySapCactusBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("heavy_sap_cactus")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(1.2f)
                    .sound(SoundType.WOOL)
                    .noOcclusion()));
    public static final SalinizedSandBlock SALINIZED_SAND = register("salinized_sand",
            new SalinizedSandBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("salinized_sand")))
                    .mapColor(MapColor.COLOR_LIGHT_GRAY)
                    .strength(0.7f)
                    .sound(SoundType.SAND)));
    public static final HalophytePlantBlock HALOPHYTE_PLANT = register("halophyte_plant",
            new HalophytePlantBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("halophyte_plant")))
                    .mapColor(MapColor.COLOR_LIGHT_GREEN)
                    .strength(0.3f)
                    .sound(SoundType.GRASS)
                    .noOcclusion()));
    public static final AutonomousSonicTurretBlock AUTONOMOUS_SONIC_TURRET = register("autonomous_sonic_turret",
            new AutonomousSonicTurretBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("autonomous_sonic_turret")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(4.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final WptRelayTowerBlock WPT_RELAY_TOWER = register("wpt_relay_tower",
            new WptRelayTowerBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("wpt_relay_tower")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(3.5f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final SolidStateAccumulatorBlock SOLID_STATE_ACCUMULATOR = register("solid_state_accumulator",
            new SolidStateAccumulatorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("solid_state_accumulator")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(4.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final SmartFluidPipeBlock SMART_FLUID_PIPE = register("smart_fluid_pipe",
            new SmartFluidPipeBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("smart_fluid_pipe")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(2.0f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()));
    public static final GridMonitorConsoleBlock GRID_MONITOR_CONSOLE = register("grid_monitor_console",
            new GridMonitorConsoleBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("grid_monitor_console")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.0f)
                    .sound(SoundType.METAL)
                    .noOcclusion()));
    public static final PiezoQuartzBlock PIEZO_QUARTZ_BLOCK = register("piezo_quartz_block",
            new PiezoQuartzBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("piezo_quartz_block")))
                    .mapColor(MapColor.COLOR_PURPLE)
                    .strength(2.5f, 4.0f)
                    .sound(SoundType.AMETHYST)
                    .requiresCorrectToolForDrops()));
    public static final BuddingPiezoQuartzBlock BUDDING_PIEZO_QUARTZ = register("budding_piezo_quartz",
            new BuddingPiezoQuartzBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("budding_piezo_quartz")))
                    .randomTicks()
                    .mapColor(MapColor.COLOR_MAGENTA)
                    .strength(3.0f, 5.0f)
                    .sound(SoundType.AMETHYST)
                    .requiresCorrectToolForDrops()));
    public static final PiezoQuartzClusterBlock PIEZO_QUARTZ_CLUSTER = register("piezo_quartz_cluster",
            new PiezoQuartzClusterBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("piezo_quartz_cluster")))
                    .mapColor(MapColor.COLOR_PURPLE)
                    .forceSolidOn()
                    .noOcclusion()
                    .randomTicks()
                    .sound(SoundType.AMETHYST_CLUSTER)
                    .strength(1.5f)
                    .lightLevel(state -> 5)
                    .pushReaction(PushReaction.POPPED)));
    public static final DeepCoreDrillBlock DEEP_CORE_DRILL = register("deep_core_drill",
            new DeepCoreDrillBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("deep_core_drill")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(5.0f, 12.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final SandSuctionQuarryBlock SAND_SUCTION_QUARRY = register("sand_suction_quarry",
            new SandSuctionQuarryBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("sand_suction_quarry")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(5.0f, 12.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final ThermalSpringStoneBlock THERMAL_SPRING_STONE = register("thermal_spring_stone",
            new ThermalSpringStoneBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("thermal_spring_stone")))
                    .mapColor(MapColor.COLOR_ORANGE)
                    .strength(1.5f)
                    .sound(SoundType.STONE)
                    .lightLevel(state -> 4)));
    public static final ElectrifiedSandBlock ELECTRIFIED_SAND = register("electrified_sand",
            new ElectrifiedSandBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("electrified_sand")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(0.6f)
                    .sound(SoundType.SAND)));
    public static final FossilizedAmberBlock FOSSILIZED_AMBER = register("fossilized_amber",
            new FossilizedAmberBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("fossilized_amber")))
                    .mapColor(MapColor.COLOR_ORANGE)
                    .strength(2.0f)
                    .sound(SoundType.GLASS)
                    .lightLevel(state -> 6)
                    .noOcclusion()));
    public static final FulguriteGlassBlock FULGURITE_GLASS = register("fulgurite_glass",
            new FulguriteGlassBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("fulgurite_glass")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(1.0f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final BiosphereDoorBlock BIOSPHERE_DOOR = register("biosphere_door",
            new BiosphereDoorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("biosphere_door")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(1.5f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final FenceBlock BIOSPHERE_FENCE = register("biosphere_fence",
            new FenceBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("biosphere_fence")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(1.5f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final FenceGateBlock BIOSPHERE_FENCE_GATE = register("biosphere_fence_gate",
            new FenceGateBlock(WoodType.OAK, BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("biosphere_fence_gate")))
                    .mapColor(MapColor.COLOR_PURPLE)
                    .strength(1.5f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final AncientReedBlock ANCIENT_REED_BLOCK = register("ancient_reed_block",
            new AncientReedBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("ancient_reed_block")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(0.3f)
                    .sound(SoundType.GRASS)
                    .noOcclusion()));
    public static final KineticShieldGeneratorBlock KINETIC_SHIELD_GENERATOR = register("kinetic_shield_generator",
            new KineticShieldGeneratorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("kinetic_shield_generator")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(4.5f, 9.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final SandMaglevRailBlock SAND_MAGLEV_RAIL = register("sand_maglev_rail",
            new SandMaglevRailBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("sand_maglev_rail")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .noCollision()
                    .strength(0.7f)
                    .sound(SoundType.METAL)
                    .noOcclusion()));
    public static final HabitatDomeBlock HABITAT_DOME = register("habitat_dome",
            new HabitatDomeBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("habitat_dome")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(3.5f)
                    .lightLevel(state -> 8)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final AutoAssemblyLineBlock AUTO_ASSEMBLY_LINE = register("auto_assembly_line",
            new AutoAssemblyLineBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("auto_assembly_line")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(4.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final TitaniumSpikeWallBlock TITANIUM_SPIKE_WALL = register("titanium_spike_wall",
            new TitaniumSpikeWallBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("titanium_spike_wall")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final RetractableSpikeWallBlock RETRACTABLE_SPIKE_WALL = register("retractable_spike_wall",
            new RetractableSpikeWallBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("retractable_spike_wall")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.METAL)
                    .noOcclusion()));
    public static final ElectrifiedSpikeBarrierBlock ELECTRIFIED_SPIKE_BARRIER = register("electrified_spike_barrier",
            new ElectrifiedSpikeBarrierBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("electrified_spike_barrier")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(3.0f, 5.0f)
                    .sound(SoundType.COPPER)
                    .lightLevel(state -> 4)
                    .noOcclusion()));
    public static final CorrosiveChitinSpikeWallBlock CORROSIVE_CHITIN_SPIKE_WALL = register("corrosive_chitin_spike_wall",
            new CorrosiveChitinSpikeWallBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("corrosive_chitin_spike_wall")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(3.0f, 5.0f)
                    .sound(SoundType.BONE_BLOCK)
                    .noOcclusion()));
    public static final KineticFloorSpikesBlock KINETIC_FLOOR_SPIKES = register("kinetic_floor_spikes",
            new KineticFloorSpikesBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("kinetic_floor_spikes")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(2.5f, 4.0f)
                    .sound(SoundType.ANVIL)
                    .noOcclusion()));
    public static final CrushingSpikeGateBlock CRUSHING_SPIKE_GATE = register("crushing_spike_gate",
            new CrushingSpikeGateBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("crushing_spike_gate")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final FiberglassSpikesBlock FIBERGLASS_SPIKES = register("fiberglass_spikes",
            new FiberglassSpikesBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("fiberglass_spikes")))
                    .mapColor(MapColor.COLOR_LIGHT_GRAY)
                    .strength(0.8f, 1.5f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final SerratedJawTrapBlock SERRATED_JAW_TRAP = register("serrated_jaw_trap",
            new SerratedJawTrapBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("serrated_jaw_trap")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(2.0f, 3.5f)
                    .sound(SoundType.ANVIL)
                    .noOcclusion()));
    public static final PiezoShockTrapBlock PIEZO_SHOCK_TRAP = register("piezo_shock_trap",
            new PiezoShockTrapBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("piezo_shock_trap")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(2.5f, 4.0f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()));
    public static final CollapsibleTrapdoorBlock COLLAPSIBLE_TRAPDOOR = register("collapsible_trapdoor",
            new CollapsibleTrapdoorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("collapsible_trapdoor")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(3.0f, 6.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final KineticEjectorTrapBlock KINETIC_EJECTOR_TRAP = register("kinetic_ejector_trap",
            new KineticEjectorTrapBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("kinetic_ejector_trap")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.ANVIL)
                    .noOcclusion()));
    public static final ThermalVentTrapBlock THERMAL_VENT_TRAP = register("thermal_vent_trap",
            new ThermalVentTrapBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("thermal_vent_trap")))
                    .mapColor(MapColor.COLOR_RED)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final MicroSingularityTrapBlock MICRO_SINGULARITY_TRAP = register("micro_singularity_trap",
            new MicroSingularityTrapBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("micro_singularity_trap")))
                    .mapColor(MapColor.COLOR_PURPLE)
                    .strength(3.5f, 8.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final NaniteQuicksandBlock NANITE_QUICKSAND = register("nanite_quicksand",
            new NaniteQuicksandBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("nanite_quicksand")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(1.5f, 2.0f)
                    .sound(SoundType.SAND)
                    .noOcclusion()));
    public static final HoloLaserTripwireBlock HOLO_LASER_TRIPWIRE = register("holo_laser_tripwire",
            new HoloLaserTripwireBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("holo_laser_tripwire")))
                    .mapColor(MapColor.COLOR_RED)
                    .strength(1.5f, 3.0f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()));
    public static final SeismicDecoyTrapBlock SEISMIC_DECOY_TRAP = register("seismic_decoy_trap",
            new SeismicDecoyTrapBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("seismic_decoy_trap")))
                    .mapColor(MapColor.COLOR_BROWN)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.ANVIL)
                    .noOcclusion()));
    public static final CryoFreezeMineBlock CRYO_FREEZE_MINE = register("cryo_freeze_mine",
            new CryoFreezeMineBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cryo_freeze_mine")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(2.0f, 4.0f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final MirageHologramTrapBlock MIRAGE_HOLOGRAM_TRAP = register("mirage_hologram_trap",
            new MirageHologramTrapBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("mirage_hologram_trap")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(2.0f, 4.0f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()));
    public static final NaniteWebSnareBlock NANITE_WEB_SNARE = register("nanite_web_snare",
            new NaniteWebSnareBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("nanite_web_snare")))
                    .mapColor(MapColor.SNOW)
                    .strength(1.5f, 3.0f)
                    .sound(SoundType.WOOL)
                    .noOcclusion()));
    public static final NeurotoxicSpikesBlock NEUROTOXIC_SPIKES = register("neurotoxic_spikes",
            new NeurotoxicSpikesBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("neurotoxic_spikes")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(2.0f, 3.5f)
                    .sound(SoundType.ANVIL)
                    .noOcclusion()));
    public static final MegastructureConstructorBlock MEGASTRUCTURE_CONSTRUCTOR = register("megastructure_constructor",
            new MegastructureConstructorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("megastructure_constructor")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(5.0f, 10.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final RadiotrophicMyceliumBlock RADIOTROPHIC_MYCELIUM = register("radiotrophic_mycelium",
            new RadiotrophicMyceliumBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("radiotrophic_mycelium")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .instabreak()
                    .sound(SoundType.SCULK)));
    public static final ChitinolyticFungusBlock CHITINOLYTIC_FUNGUS = register("chitinolytic_fungus",
            new ChitinolyticFungusBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("chitinolytic_fungus")))
                    .mapColor(MapColor.COLOR_ORANGE)
                    .instabreak()
                    .sound(SoundType.GRASS)
                    .noOcclusion()));
    public static final CryoXerophilicLichenBlock CRYO_XEROPHILIC_LICHEN = register("cryo_xerophilic_lichen",
            new CryoXerophilicLichenBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cryo_xerophilic_lichen")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .instabreak()
                    .sound(SoundType.LILY_PAD)
                    .noOcclusion()));
    public static final HalophyteSucculentBlock HALOPHYTE_SUCCULENT = register("halophyte_succulent",
            new HalophyteSucculentBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("halophyte_succulent")))
                    .mapColor(MapColor.COLOR_LIGHT_GREEN)
                    .instabreak()
                    .sound(SoundType.GRASS)
                    .noOcclusion()));
    public static final DuneEphedraBlock DUNE_EPHEDRA = register("dune_ephedra",
            new DuneEphedraBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("dune_ephedra")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .instabreak()
                    .sound(SoundType.GRASS)
                    .noOcclusion()));
    public static final BioreactorVatBlock BIOREACTOR_VAT = register("bioreactor_vat",
            new BioreactorVatBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("bioreactor_vat")))
                    .mapColor(MapColor.COLOR_LIGHT_GREEN)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.METAL)
                    .noOcclusion()));
    public static final MolecularModifierBlock MOLECULAR_MODIFIER = register("molecular_modifier",
            new MolecularModifierBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("molecular_modifier")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.METAL)
                    .noOcclusion()));
    public static final BioRegenerationPodBlock BIO_REGENERATION_POD = register("bio_regeneration_pod",
            new BioRegenerationPodBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("bio_regeneration_pod")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.METAL)
                    .noOcclusion()));
    public static final CyborgIncubatorVatBlock CYBORG_INCUBATOR_VAT = register("cyborg_incubator_vat",
            new CyborgIncubatorVatBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cyborg_incubator_vat")))
                    .mapColor(MapColor.COLOR_BLUE)
                    .strength(4.5f, 8.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final CyborgDockingStationBlock CYBORG_DOCKING_STATION = register("cyborg_docking_station",
            new CyborgDockingStationBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cyborg_docking_station")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(4.0f, 7.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final HoloTacticalSpireBlock HOLO_TACTICAL_SPIRE = register("holo_tactical_spire",
            new HoloTacticalSpireBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("holo_tactical_spire")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(5.0f, 9.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .lightLevel(state -> state.getValue(HoloTacticalSpireBlock.ACTIVE) ? 12 : 0)
                    .noOcclusion()));
    public static final QuantumSleeperPodBlock QUANTUM_SLEEPER_POD = register("quantum_sleeper_pod",
            new QuantumSleeperPodBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("quantum_sleeper_pod")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(4.5f, 9.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .lightLevel(state -> state.getValue(QuantumSleeperPodBlock.ACTIVE) ? 8 : 0)
                    .noOcclusion()));
    public static final PlasmaShieldGeneratorBlock PLASMA_SHIELD_GENERATOR = register("plasma_shield_generator",
            new PlasmaShieldGeneratorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("plasma_shield_generator")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(5.0f, 12.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .lightLevel(state -> state.getValue(PlasmaShieldGeneratorBlock.ACTIVE) ? 14 : 0)
                    .noOcclusion()));
    public static final KineticRailgunBlock KINETIC_RAILGUN = register("kinetic_railgun",
            new KineticRailgunBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("kinetic_railgun")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(6.0f, 15.0f)
                    .sound(SoundType.HEAVY_CORE)
                    .lightLevel(state -> state.getValue(KineticRailgunBlock.LIT) ? 10 : 0)
                    .noOcclusion()));
    public static final AcousticDefensePylonBlock ACOUSTIC_DEFENSE_PYLON = register("acoustic_defense_pylon",
            new AcousticDefensePylonBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("acoustic_defense_pylon")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.COPPER)
                    .lightLevel(state -> state.getValue(AcousticDefensePylonBlock.ACTIVE) ? 8 : 0)
                    .noOcclusion()));
    public static final ElectricFencePylonBlock ELECTRIC_FENCE_PYLON = register("electric_fence_pylon",
            new ElectricFencePylonBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("electric_fence_pylon")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .lightLevel(state -> state.getValue(ElectricFencePylonBlock.CONNECTED) ? 12 : (state.getValue(ElectricFencePylonBlock.LIT) ? 6 : 0))
                    .noOcclusion()));
    public static final MobWardEmitterBlock SONIC_WALL_EMITTER = register("sonic_wall_emitter",
            new MobWardEmitterBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("sonic_wall_emitter")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.COPPER)
                    .lightLevel(state -> state.getValue(MobWardEmitterBlock.ACTIVE) ? 9 : 0)
                    .noOcclusion(), MobWardType.SONIC_WALL));
    public static final MobWardEmitterBlock EXCLUSION_BEACON = register("exclusion_beacon",
            new MobWardEmitterBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("exclusion_beacon")))
                    .mapColor(MapColor.COLOR_ORANGE)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.COPPER)
                    .lightLevel(state -> state.getValue(MobWardEmitterBlock.ACTIVE) ? 9 : 0)
                    .noOcclusion(), MobWardType.EXCLUSION_BEACON));
    public static final MobWardEmitterBlock PRESSURE_DOME_EMITTER = register("pressure_dome_emitter",
            new MobWardEmitterBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("pressure_dome_emitter")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.COPPER)
                    .lightLevel(state -> state.getValue(MobWardEmitterBlock.ACTIVE) ? 9 : 0)
                    .noOcclusion(), MobWardType.PRESSURE_DOME));
    public static final MobWardEmitterBlock SALT_IRON_FENCE_EMITTER = register("salt_iron_fence_emitter",
            new MobWardEmitterBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("salt_iron_fence_emitter")))
                    .mapColor(MapColor.SNOW)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.COPPER)
                    .lightLevel(state -> state.getValue(MobWardEmitterBlock.ACTIVE) ? 9 : 0)
                    .noOcclusion(), MobWardType.SALT_IRON_FENCE));
    public static final MobWardEmitterBlock IONIC_PERIMETER_POST = register("ionic_perimeter_post",
            new MobWardEmitterBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("ionic_perimeter_post")))
                    .mapColor(MapColor.COLOR_PURPLE)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.COPPER)
                    .lightLevel(state -> state.getValue(MobWardEmitterBlock.ACTIVE) ? 9 : 0)
                    .noOcclusion(), MobWardType.IONIC_PERIMETER));
    public static final MobWardEmitterBlock EMP_NET_EMITTER = register("emp_net_emitter",
            new MobWardEmitterBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("emp_net_emitter")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.COPPER)
                    .lightLevel(state -> state.getValue(MobWardEmitterBlock.ACTIVE) ? 9 : 0)
                    .noOcclusion(), MobWardType.EMP_NET));
    public static final DeepCoreBoreholeBlock DEEP_CORE_BOREHOLE = register("deep_core_borehole",
            new DeepCoreBoreholeBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("deep_core_borehole")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(5.0f, 12.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .lightLevel(state -> state.getValue(DeepCoreBoreholeBlock.LIT) ? 10 : 0)
                    .noOcclusion()));
    public static final LithoPlasmaExtractorBlock LITHO_PLASMA_EXTRACTOR = register("litho_plasma_extractor",
            new LithoPlasmaExtractorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("litho_plasma_extractor")))
                    .mapColor(MapColor.COLOR_ORANGE)
                    .strength(4.5f, 10.0f)
                    .sound(SoundType.HEAVY_CORE)
                    .lightLevel(state -> state.getValue(LithoPlasmaExtractorBlock.LIT) ? 8 : 0)
                    .noOcclusion()));
    public static final SupercriticalHeatExchangerBlock SUPERCRITICAL_HEAT_EXCHANGER = register("supercritical_heat_exchanger",
            new SupercriticalHeatExchangerBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("supercritical_heat_exchanger")))
                    .mapColor(MapColor.COLOR_RED)
                    .strength(4.0f, 9.0f)
                    .sound(SoundType.METAL)
                    .lightLevel(state -> state.getValue(SupercriticalHeatExchangerBlock.LIT) ? 12 : 0)
                    .noOcclusion()));
    public static final OrbitalMassDriverBlock ORBITAL_MASS_DRIVER = register("orbital_mass_driver",
            new OrbitalMassDriverBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("orbital_mass_driver")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(5.0f, 12.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final OrbitalGroundStationBlock ORBITAL_GROUND_STATION = register("orbital_ground_station",
            new OrbitalGroundStationBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("orbital_ground_station")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(4.5f, 10.0f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()));
    public static final SpectralSurveyTelescopeBlock SPECTRAL_SURVEY_TELESCOPE = register("spectral_survey_telescope",
            new SpectralSurveyTelescopeBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("spectral_survey_telescope")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.HEAVY_CORE)
                    .noOcclusion()));
    public static final SubspaceGatewayBlock SUBSPACE_GATEWAY = register("subspace_gateway",
            new SubspaceGatewayBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("subspace_gateway")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(5.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .lightLevel(state -> state.getValue(SubspaceGatewayBlock.LIT) ? 14 : 0)
                    .noOcclusion()));
    public static final SeismicDampenerPavingBlock SEISMIC_DAMPENER_PAVING = register("seismic_dampener_paving",
            new SeismicDampenerPavingBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("seismic_dampener_paving")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(0.2f)
                    .sound(SoundType.WOOL)
                    .noOcclusion()));
    public static final Block SALT_BRICKS = register("salt_bricks",
            new Block(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("salt_bricks")))
                    .mapColor(MapColor.SNOW)
                    .strength(1.5f, 6.0f)
                    .sound(SoundType.STONE)
                    .lightLevel(state -> 2)));
    public static final StairBlock SALT_BRICK_STAIRS = register("salt_brick_stairs",
            new StairBlock(SALT_BRICKS.defaultBlockState(), BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("salt_brick_stairs")))
                    .mapColor(MapColor.SNOW)
                    .strength(1.5f, 6.0f)
                    .sound(SoundType.STONE)
                    .noOcclusion()));
    public static final SlabBlock SALT_BRICK_SLAB = register("salt_brick_slab",
            new SlabBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("salt_brick_slab")))
                    .mapColor(MapColor.SNOW)
                    .strength(1.5f, 6.0f)
                    .sound(SoundType.STONE)
                    .noOcclusion()));
    public static final WallBlock SALT_BRICK_WALL = register("salt_brick_wall",
            new WallBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("salt_brick_wall")))
                    .mapColor(MapColor.SNOW)
                    .strength(1.5f, 6.0f)
                    .sound(SoundType.STONE)
                    .noOcclusion()));
    public static final QuantumNetworkControllerBlock QUANTUM_NETWORK_CONTROLLER = register("quantum_network_controller",
            new QuantumNetworkControllerBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("quantum_network_controller")))
                    .mapColor(MapColor.COLOR_BLUE)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final QuantumDiskDriveBlock QUANTUM_DISK_DRIVE = register("quantum_disk_drive",
            new QuantumDiskDriveBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("quantum_disk_drive")))
                    .mapColor(MapColor.COLOR_BLUE)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final QuantumAccessTerminalBlock QUANTUM_ACCESS_TERMINAL = register("quantum_access_terminal",
            new QuantumAccessTerminalBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("quantum_access_terminal")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(3.0f, 6.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final QuantumNetworkCableBlock QUANTUM_NETWORK_CABLE = register("quantum_network_cable",
            new QuantumNetworkCableBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("quantum_network_cable")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(1.0f, 3.0f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()));
    public static final CyberneticGolemHeadBlock CYBERNETIC_GOLEM_HEAD = register("cybernetic_golem_head",
            new CyberneticGolemHeadBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cybernetic_golem_head")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(1.5f)
                    .lightLevel(state -> 8)
                    .sound(SoundType.METAL)));
    public static final Block DEEPSLATE_GALLIUM_ORE = register("deepslate_gallium_ore",
            new Block(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("deepslate_gallium_ore")))
                    .mapColor(MapColor.DEEPSLATE)
                    .strength(4.5f, 3.0f)
                    .sound(SoundType.DEEPSLATE)
                    .requiresCorrectToolForDrops()));
    public static final MorphingAlloyBlock MORPHING_ALLOY_BLOCK = register("morphing_alloy_block",
            new MorphingAlloyBlock(MorphingAlloyBlock.createProperties()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("morphing_alloy_block")))));
    public static final MorphingAlloyDoorBlock MORPHING_ALLOY_DOOR = register("morphing_alloy_door",
            new MorphingAlloyDoorBlock(MorphingAlloyDoorBlock.createProperties()
                    .noOcclusion()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("morphing_alloy_door")))));
    public static final MorphingAlloyWindowBlock MORPHING_ALLOY_WINDOW = register("morphing_alloy_window",
            new MorphingAlloyWindowBlock(MorphingAlloyWindowBlock.createProperties()
                    .noOcclusion()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("morphing_alloy_window")))));
    public static final MorphingMatrixCoreBlock MORPHING_MATRIX_CORE = register("morphing_matrix_core",
            new MorphingMatrixCoreBlock(MorphingMatrixCoreBlock.createProperties()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("morphing_matrix_core")))));
    public static final MorphingFluidTransitionBlock MORPHING_FLUID_TRANSITION = register("morphing_fluid_transition",
            new MorphingFluidTransitionBlock(MorphingFluidTransitionBlock.createProperties()
                    .noOcclusion()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("morphing_fluid_transition")))));
    public static final CryogenicAtmosphericChillerBlock CRYOGENIC_ATMOSPHERIC_CHILLER = register("cryogenic_atmospheric_chiller",
            new CryogenicAtmosphericChillerBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cryogenic_atmospheric_chiller")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(4.0f, 8.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final AmnioticIncubatorBlock AMNIOTIC_INCUBATOR = register("amniotic_incubator",
            new AmnioticIncubatorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("amniotic_incubator")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(4.5f, 9.0f)
                    .sound(SoundType.HEAVY_CORE)
                    .noOcclusion()));
    public static final RappelAnchorBlock RAPPEL_ANCHOR = register("rappel_anchor",
            new RappelAnchorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("rappel_anchor")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(2.0f, 6.0f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()));
    public static final RappelAnchorBlock GLOWING_RAPPEL_ANCHOR = register("glowing_rappel_anchor",
            new RappelAnchorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("glowing_rappel_anchor")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(2.0f, 6.0f)
                    .sound(SoundType.COPPER)
                    .lightLevel(state -> 10)
                    .noOcclusion()));
    public static final RappelRopeBlock RAPPEL_ROPE = register("rappel_rope",
            new RappelRopeBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("rappel_rope")))
                    .mapColor(MapColor.COLOR_BROWN)
                    .strength(0.4f)
                    .sound(SoundType.WOOL)
                    .noOcclusion()
                    .noCollision()));
    public static final RappelRopeBlock GLOWING_RAPPEL_ROPE = register("glowing_rappel_rope",
            new RappelRopeBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("glowing_rappel_rope")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(0.4f)
                    .sound(SoundType.WOOL)
                    .lightLevel(state -> 15)
                    .noOcclusion()
                    .noCollision(), true));
    public static final IrrigationPumpBlock IRRIGATION_PUMP = register("irrigation_pump",
            new IrrigationPumpBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("irrigation_pump")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.0f, 6.0f)
                    .sound(SoundType.METAL)));
    public static final IrrigationHoseBlock IRRIGATION_HOSE = register("irrigation_hose",
            new IrrigationHoseBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("irrigation_hose")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(0.4f)
                    .sound(SoundType.SLIME_BLOCK)
                    .noOcclusion()));
    public static final IrrigationSprinklerBlock IRRIGATION_SPRINKLER = register("irrigation_sprinkler",
            new IrrigationSprinklerBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("irrigation_sprinkler")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(1.2f)
                    .sound(SoundType.COPPER)
                    .noOcclusion()));
    public static final StormWindTurbineBlock STORM_WIND_TURBINE = register("storm_wind_turbine",
            new StormWindTurbineBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("storm_wind_turbine")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.5f, 6.0f)
                    .sound(SoundType.METAL)
                    .noOcclusion()));
    public static final FiberglassSheetBlock FIBERGLASS_CORRUGATED_SHEET = register("fiberglass_corrugated_sheet",
            new FiberglassSheetBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("fiberglass_corrugated_sheet")))
                    .mapColor(MapColor.COLOR_LIGHT_GRAY)
                    .strength(1.2f, 8.0f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final FiberglassSlabBlock FIBERGLASS_CORRUGATED_SLAB = register("fiberglass_corrugated_slab",
            new FiberglassSlabBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("fiberglass_corrugated_slab")))
                    .mapColor(MapColor.COLOR_LIGHT_GRAY)
                    .strength(1.2f, 8.0f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final FiberglassPaneBlock FIBERGLASS_CORRUGATED_PANE = register("fiberglass_corrugated_pane",
            new FiberglassPaneBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("fiberglass_corrugated_pane")))
                    .mapColor(MapColor.COLOR_LIGHT_GRAY)
                    .strength(1.2f, 8.0f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final FiberglassChemicalPipeBlock FIBERGLASS_CHEMICAL_PIPE = register("fiberglass_chemical_pipe",
            new FiberglassChemicalPipeBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("fiberglass_chemical_pipe")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(1.8f, 10.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final Block REINFORCED_CONCRETE = register("reinforced_concrete",
            new Block(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("reinforced_concrete")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(55.0f, 1500.0f)
                    .sound(SoundType.DEEPSLATE)
                    .requiresCorrectToolForDrops()));
    public static final Block WEATHERED_REINFORCED_CONCRETE = register("weathered_reinforced_concrete",
            new Block(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("weathered_reinforced_concrete")))
                    .mapColor(MapColor.DEEPSLATE)
                    .strength(50.0f, 1200.0f)
                    .sound(SoundType.DEEPSLATE)
                    .requiresCorrectToolForDrops()));
    public static final Block LEAD_BLOCK = register("lead_block",
            new Block(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("lead_block")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(5.0f, 12.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final Block LEAD_SHIELDING_BLOCK = register("lead_shielding_block",
            new RotatedPillarBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("lead_shielding_block")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(8.0f, 45.0f)
                    .sound(SoundType.HEAVY_CORE)
                    .requiresCorrectToolForDrops()));
    public static final Block MILITARY_ARMOR_PLATE = register("military_armor_plate",
            new RustingBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("military_armor_plate")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(60.0f, 1800.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final Block HAZARD_STRIPE_BLOCK = register("hazard_stripe_block",
            new RustingBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("hazard_stripe_block")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(30.0f, 600.0f)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final Block STEEL_VENT_GRATE = register("steel_vent_grate",
            new RustingBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("steel_vent_grate")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(15.0f, 100.0f)
                    .sound(SoundType.COPPER_GRATE)
                    .requiresCorrectToolForDrops()));
    public static final Block TACTICAL_RADAR_CONSOLE = register("tactical_radar_console",
            new HorizontalFacingBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("tactical_radar_console")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(10.0f, 50.0f)
                    .lightLevel(state -> 9)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final Block MILITARY_MUNITIONS_CRATE = register("military_munitions_crate",
            new HorizontalFacingBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("military_munitions_crate")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(8.0f, 40.0f)
                    .sound(SoundType.WOOD)
                    .requiresCorrectToolForDrops()));
    public static final Block REINFORCED_VENT_DUCT = register("reinforced_vent_duct",
            new RustingBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("reinforced_vent_duct")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(25.0f, 300.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final Block RUSTED_MILITARY_PLATE = registerLegacy("rusted_military_plate",
            new LegacyRustBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("rusted_military_plate")))
                    .mapColor(MapColor.COLOR_BROWN)
                    .strength(50.0f, 1500.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final Block WEATHERED_HAZARD_STRIPE = registerLegacy("weathered_hazard_stripe",
            new LegacyRustBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("weathered_hazard_stripe")))
                    .mapColor(MapColor.COLOR_YELLOW)
                    .strength(25.0f, 500.0f)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final Block WEATHERED_MILITARY_PLATE = registerLegacy("weathered_military_plate",
            new LegacyRustBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("weathered_military_plate")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(55.0f, 1600.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final Block FRACTURED_MILITARY_PLATE = registerLegacy("fractured_military_plate",
            new LegacyRustBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("fractured_military_plate")))
                    .mapColor(MapColor.COLOR_BROWN)
                    .strength(40.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final Block CORRODED_HAZARD_STRIPE = registerLegacy("corroded_hazard_stripe",
            new LegacyRustBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("corroded_hazard_stripe")))
                    .mapColor(MapColor.COLOR_ORANGE)
                    .strength(20.0f, 400.0f)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final Block RUSTED_VENT_DUCT = registerLegacy("rusted_vent_duct",
            new LegacyRustBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("rusted_vent_duct")))
                    .mapColor(MapColor.COLOR_BROWN)
                    .strength(20.0f, 250.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final Block DAMAGED_VENT_DUCT = registerLegacy("damaged_vent_duct",
            new LegacyRustBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("damaged_vent_duct")))
                    .mapColor(MapColor.COLOR_BROWN)
                    .strength(15.0f, 180.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()));
    public static final Block RUSTED_STEEL_VENT_GRATE = registerLegacy("rusted_steel_vent_grate",
            new LegacyRustBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("rusted_steel_vent_grate")))
                    .mapColor(MapColor.COLOR_BROWN)
                    .strength(12.0f, 80.0f)
                    .sound(SoundType.COPPER_GRATE)
                    .requiresCorrectToolForDrops()));
    public static final Block BROKEN_STEEL_VENT_GRATE = registerLegacy("broken_steel_vent_grate",
            new LegacyRustBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("broken_steel_vent_grate")))
                    .mapColor(MapColor.COLOR_BROWN)
                    .strength(8.0f, 50.0f)
                    .sound(SoundType.COPPER_GRATE)
                    .requiresCorrectToolForDrops()));
    public static final Block DAMAGED_MUNITIONS_CRATE = register("damaged_munitions_crate",
            new HorizontalFacingBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("damaged_munitions_crate")))
                    .mapColor(MapColor.COLOR_GREEN)
                    .strength(5.0f, 20.0f)
                    .sound(SoundType.WOOD)
                    .requiresCorrectToolForDrops()));
    public static final Block BROKEN_RADAR_CONSOLE = register("broken_radar_console",
            new HorizontalFacingBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("broken_radar_console")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(6.0f, 30.0f)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final VaultDoorControllerBlock VAULT_DOOR_CONTROLLER = register("vault_door_controller",
            new VaultDoorControllerBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("vault_door_controller")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(50.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final VaultDoorDummyBlock VAULT_DOOR_DUMMY = Registry.register(
            BuiltInRegistries.BLOCK,
            SandStormMod.id("vault_door_dummy"),
            new VaultDoorDummyBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("vault_door_dummy")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(50.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noLootTable()
                    .noOcclusion())
    );
    public static final VaultWallPanelBlock VAULT_WALL_PANEL = register("vault_wall_panel",
            new VaultWallPanelBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("vault_wall_panel")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(50.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final VaultWallSeamBlock VAULT_WALL_SEAM = register("vault_wall_seam",
            new VaultWallSeamBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("vault_wall_seam")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(50.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK)));
    public static final CryoSprayerBlock CRYO_SPRAYER = register("cryo_sprayer",
            new CryoSprayerBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cryo_sprayer")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(4.0f, 20.0f)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final CryostasisPodBlock CRYOSTASIS_POD = register("cryostasis_pod",
            new CryostasisPodBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cryostasis_pod")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(5.0f, 25.0f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final BrittlePermafrostBlock BRITTLE_PERMAFROST = register("brittle_permafrost",
            new BrittlePermafrostBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("brittle_permafrost")))
                    .mapColor(MapColor.ICE)
                    .strength(0.6f, 0.6f)
                    .sound(SoundType.GLASS)));
    public static final SubglacialIceSpikeBlock SUBGLACIAL_ICE_SPIKE = register("subglacial_ice_spike",
            new SubglacialIceSpikeBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("subglacial_ice_spike")))
                    .mapColor(MapColor.ICE)
                    .strength(1.2f, 2.0f)
                    .sound(SoundType.GLASS)
                    .noOcclusion()));
    public static final Block CRYO_INSULATION = register("cryo_insulation",
            new Block(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cryo_insulation")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(3.5f, 15.0f)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final Block CHISELED_CRYO_INSULATION = register("chiseled_cryo_insulation",
            new HorizontalFacingBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("chiseled_cryo_insulation")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(3.5f, 15.0f)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final CryoReactorCoreBlock CRYO_REACTOR_CORE = register("cryo_reactor_core",
            new CryoReactorCoreBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cryo_reactor_core")))
                    .mapColor(MapColor.COLOR_CYAN)
                    .strength(6.0f, 30.0f)
                    .sound(SoundType.HEAVY_CORE)
                    .requiresCorrectToolForDrops()));
    public static final CryoRevivalVatBlock CRYO_REVIVAL_VAT = register("cryo_revival_vat",
            new CryoRevivalVatBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("cryo_revival_vat")))
                    .mapColor(MapColor.COLOR_LIGHT_BLUE)
                    .strength(4.0f, 15.0f)
                    .sound(SoundType.GLASS)
                    .requiresCorrectToolForDrops()));
    public static final MaglevConveyorBlock MAGLEV_CONVEYOR = register("maglev_conveyor",
            new MaglevConveyorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("maglev_conveyor")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.0f, 10.0f)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()));
    public static final HeavyKineticPistonBlock HEAVY_KINETIC_PISTON = register("heavy_kinetic_piston",
            new HeavyKineticPistonBlock(false, BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("heavy_kinetic_piston")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.5f, 15.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()
                    .noOcclusion()));
    public static final HeavyKineticPistonBlock HEAVY_STICKY_KINETIC_PISTON = register("heavy_sticky_kinetic_piston",
            new HeavyKineticPistonBlock(true, BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("heavy_sticky_kinetic_piston")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.5f, 15.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()
                    .noOcclusion()));
    public static final HeavyKineticPistonHeadBlock HEAVY_KINETIC_PISTON_HEAD = Registry.register(
            BuiltInRegistries.BLOCK,
            SandStormMod.id("heavy_kinetic_piston_head"),
            new HeavyKineticPistonHeadBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("heavy_kinetic_piston_head")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(3.5f, 15.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final TectonicKineticPistonBlock TECTONIC_KINETIC_PISTON = register("tectonic_kinetic_piston",
            new TectonicKineticPistonBlock(false, BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("tectonic_kinetic_piston")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(50.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()
                    .noOcclusion()));
    public static final TectonicKineticPistonBlock TECTONIC_STICKY_KINETIC_PISTON = register("tectonic_sticky_kinetic_piston",
            new TectonicKineticPistonBlock(true, BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("tectonic_sticky_kinetic_piston")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(50.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .requiresCorrectToolForDrops()
                    .noOcclusion()));
    public static final TectonicKineticPistonHeadBlock TECTONIC_KINETIC_PISTON_HEAD = Registry.register(
            BuiltInRegistries.BLOCK,
            SandStormMod.id("tectonic_kinetic_piston_head"),
            new TectonicKineticPistonHeadBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("tectonic_kinetic_piston_head")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(50.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .noOcclusion()));
    public static final CompactSlabPistonBlock COMPACT_SLAB_PISTON = register("compact_slab_piston",
            new CompactSlabPistonBlock(false, BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("compact_slab_piston")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(2.0f, 10.0f)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()
                    .noOcclusion()));
    public static final CompactSlabPistonBlock COMPACT_STICKY_SLAB_PISTON = register("compact_sticky_slab_piston",
            new CompactSlabPistonBlock(true, BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("compact_sticky_slab_piston")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(2.0f, 10.0f)
                    .sound(SoundType.METAL)
                    .requiresCorrectToolForDrops()
                    .noOcclusion()));
    public static final CompactSlabPistonHeadBlock COMPACT_SLAB_PISTON_HEAD = Registry.register(
            BuiltInRegistries.BLOCK,
            SandStormMod.id("compact_slab_piston_head"),
            new CompactSlabPistonHeadBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("compact_slab_piston_head")))
                    .mapColor(MapColor.COLOR_GRAY)
                    .strength(2.0f, 10.0f)
                    .sound(SoundType.METAL)
                    .noOcclusion()));

    public static final BlockEntityType<BiosphereDoorBlockEntity> BIOSPHERE_DOOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("biosphere_door"),
            new BlockEntityType<>(BiosphereDoorBlockEntity::new, Set.of(BIOSPHERE_DOOR))
    );
    public static final BlockEntityType<Printer3DBlockEntity> PRINTER_3D_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("printer_3d"),
            new BlockEntityType<>(Printer3DBlockEntity::new, Set.of(PRINTER_3D))
    );
    public static final BlockEntityType<NaniteFabricatorBlockEntity> NANITE_FABRICATOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("nanite_fabricator"),
            new BlockEntityType<>(NaniteFabricatorBlockEntity::new, Set.of(NANITE_FABRICATOR))
    );
    public static final BlockEntityType<DesalinationFilterBlockEntity> DESALINATION_FILTER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("desalination_filter"),
            new BlockEntityType<>(DesalinationFilterBlockEntity::new, Set.of(DESALINATION_FILTER))
    );
    public static final BlockEntityType<DewCondenserBlockEntity> DEW_CONDENSER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("dew_condenser"),
            new BlockEntityType<>(DewCondenserBlockEntity::new, Set.of(DEW_CONDENSER))
    );
    public static final BlockEntityType<ThermalGeneratorBlockEntity> THERMAL_GENERATOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("thermal_generator"),
            new BlockEntityType<>(ThermalGeneratorBlockEntity::new, Set.of(THERMAL_GENERATOR))
    );
    public static final BlockEntityType<BasicThermalGeneratorBlockEntity> BASIC_THERMAL_GENERATOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("basic_thermal_generator"),
            new BlockEntityType<>(BasicThermalGeneratorBlockEntity::new, Set.of(BASIC_THERMAL_GENERATOR))
    );
    public static final BlockEntityType<HandCrankedGeneratorBlockEntity> HAND_CRANKED_GENERATOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("hand_cranked_generator"),
            new BlockEntityType<>(HandCrankedGeneratorBlockEntity::new, Set.of(HAND_CRANKED_GENERATOR))
    );
    public static final BlockEntityType<MaterialDeconstructorBlockEntity> MATERIAL_DECONSTRUCTOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("material_deconstructor"),
            new BlockEntityType<>(MaterialDeconstructorBlockEntity::new, Set.of(MATERIAL_DECONSTRUCTOR))
    );
    public static final BlockEntityType<WirelessSolarReceiverBlockEntity> WIRELESS_SOLAR_RECEIVER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("wireless_solar_receiver"),
            new BlockEntityType<>(WirelessSolarReceiverBlockEntity::new, Set.of(
                    WIRELESS_SOLAR_RECEIVER,
                    WIRELESS_SOLAR_RECEIVER_TIER2,
                    WIRELESS_SOLAR_RECEIVER_TIER3,
                    WIRELESS_SOLAR_RECEIVER_TIER4,
                    WIRELESS_SOLAR_RECEIVER_TIER5
            ))
    );
    public static final BlockEntityType<ChemicalRefineryBlockEntity> CHEMICAL_REFINERY_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("chemical_refinery"),
            new BlockEntityType<>(ChemicalRefineryBlockEntity::new, Set.of(CHEMICAL_REFINERY))
    );
    public static final BlockEntityType<SandstoneFurnaceBlockEntity> SANDSTONE_FURNACE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("sandstone_furnace"),
            new BlockEntityType<>(SandstoneFurnaceBlockEntity::new, Set.of(SANDSTONE_FURNACE))
    );
    public static final BlockEntityType<SandstoneCrateBlockEntity> SANDSTONE_CRATE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("sandstone_crate"),
            new BlockEntityType<>(SandstoneCrateBlockEntity::new, Set.of(SANDSTONE_CRATE))
    );
    public static final BlockEntityType<InsulatedFurnaceBlockEntity> INSULATED_FURNACE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("insulated_furnace"),
            new BlockEntityType<>(InsulatedFurnaceBlockEntity::new, Set.of(INSULATED_FURNACE))
    );
    public static final BlockEntityType<SteelFurnaceBlockEntity> STEEL_FURNACE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("steel_furnace"),
            new BlockEntityType<>(SteelFurnaceBlockEntity::new, Set.of(STEEL_FURNACE))
    );
    public static final BlockEntityType<ElectricArcFurnaceBlockEntity> ELECTRIC_ARC_FURNACE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("electric_arc_furnace"),
            new BlockEntityType<>(ElectricArcFurnaceBlockEntity::new, Set.of(ELECTRIC_ARC_FURNACE))
    );
    public static final BlockEntityType<AtmosphericCarbonExtractorBlockEntity> ATMOSPHERIC_CARBON_EXTRACTOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("atmospheric_carbon_extractor"),
            new BlockEntityType<>(AtmosphericCarbonExtractorBlockEntity::new, Set.of(ATMOSPHERIC_CARBON_EXTRACTOR))
    );
    public static final BlockEntityType<SynapticCondenserBlockEntity> SYNAPTIC_CONDENSER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("synaptic_condenser"),
            new BlockEntityType<>(SynapticCondenserBlockEntity::new, Set.of(SYNAPTIC_CONDENSER))
    );
    public static final BlockEntityType<XpVacuumBlockEntity> XP_VACUUM_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("xp_vacuum"),
            new BlockEntityType<>(XpVacuumBlockEntity::new, Set.of(XP_VACUUM))
    );
    public static final BlockEntityType<SynapticRepairerBlockEntity> SYNAPTIC_REPAIRER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("synaptic_repairer"),
            new BlockEntityType<>(SynapticRepairerBlockEntity::new, Set.of(SYNAPTIC_REPAIRER))
    );
    public static final BlockEntityType<NeuralOverdriveModuleBlockEntity> NEURAL_OVERDRIVE_MODULE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("neural_overdrive_module"),
            new BlockEntityType<>(NeuralOverdriveModuleBlockEntity::new, Set.of(NEURAL_OVERDRIVE_MODULE))
    );
    public static final BlockEntityType<HydroponicChamberBlockEntity> HYDROPONIC_CHAMBER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("hydroponic_chamber"),
            new BlockEntityType<>(HydroponicChamberBlockEntity::new, Set.of(HYDROPONIC_CHAMBER))
    );
    public static final BlockEntityType<AutonomousSonicTurretBlockEntity> AUTONOMOUS_SONIC_TURRET_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("autonomous_sonic_turret"),
            new BlockEntityType<>(AutonomousSonicTurretBlockEntity::new, Set.of(AUTONOMOUS_SONIC_TURRET))
    );
    public static final BlockEntityType<WptRelayTowerBlockEntity> WPT_RELAY_TOWER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("wpt_relay_tower"),
            new BlockEntityType<>(WptRelayTowerBlockEntity::new, Set.of(WPT_RELAY_TOWER))
    );
    public static final BlockEntityType<SolidStateAccumulatorBlockEntity> SOLID_STATE_ACCUMULATOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("solid_state_accumulator"),
            new BlockEntityType<>(SolidStateAccumulatorBlockEntity::new, Set.of(SOLID_STATE_ACCUMULATOR))
    );
    public static final BlockEntityType<SmartFluidPipeBlockEntity> SMART_FLUID_PIPE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("smart_fluid_pipe"),
            new BlockEntityType<>(SmartFluidPipeBlockEntity::new, Set.of(SMART_FLUID_PIPE))
    );
    public static final BlockEntityType<GridMonitorConsoleBlockEntity> GRID_MONITOR_CONSOLE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("grid_monitor_console"),
            new BlockEntityType<>(GridMonitorConsoleBlockEntity::new, Set.of(GRID_MONITOR_CONSOLE))
    );
    public static final BlockEntityType<DeepCoreDrillBlockEntity> DEEP_CORE_DRILL_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("deep_core_drill"),
            new BlockEntityType<>(DeepCoreDrillBlockEntity::new, Set.of(DEEP_CORE_DRILL))
    );
    public static final BlockEntityType<SandSuctionQuarryBlockEntity> SAND_SUCTION_QUARRY_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("sand_suction_quarry"),
            new BlockEntityType<>(SandSuctionQuarryBlockEntity::new, Set.of(SAND_SUCTION_QUARRY))
    );
    public static final BlockEntityType<KineticShieldGeneratorBlockEntity> KINETIC_SHIELD_GENERATOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("kinetic_shield_generator"),
            new BlockEntityType<>(KineticShieldGeneratorBlockEntity::new, Set.of(KINETIC_SHIELD_GENERATOR))
    );
    public static final BlockEntityType<AutoAssemblyLineBlockEntity> AUTO_ASSEMBLY_LINE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("auto_assembly_line"),
            new BlockEntityType<>(AutoAssemblyLineBlockEntity::new, Set.of(AUTO_ASSEMBLY_LINE))
    );
    public static final BlockEntityType<MegastructureConstructorBlockEntity> MEGASTRUCTURE_CONSTRUCTOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("megastructure_constructor"),
            new BlockEntityType<>(MegastructureConstructorBlockEntity::new, Set.of(MEGASTRUCTURE_CONSTRUCTOR))
    );
    public static final BlockEntityType<BioreactorVatBlockEntity> BIOREACTOR_VAT_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("bioreactor_vat"),
            new BlockEntityType<>(BioreactorVatBlockEntity::new, Set.of(BIOREACTOR_VAT))
    );
    public static final BlockEntityType<MolecularModifierBlockEntity> MOLECULAR_MODIFIER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("molecular_modifier"),
            new BlockEntityType<>(MolecularModifierBlockEntity::new, Set.of(MOLECULAR_MODIFIER))
    );
    public static final BlockEntityType<BioRegenerationPodBlockEntity> BIO_REGENERATION_POD_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("bio_regeneration_pod"),
            new BlockEntityType<>(BioRegenerationPodBlockEntity::new, Set.of(BIO_REGENERATION_POD))
    );
    public static final BlockEntityType<CyborgIncubatorVatBlockEntity> CYBORG_INCUBATOR_VAT_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("cyborg_incubator_vat"),
            new BlockEntityType<>(CyborgIncubatorVatBlockEntity::new, Set.of(CYBORG_INCUBATOR_VAT))
    );
    public static final BlockEntityType<CyborgDockingStationBlockEntity> CYBORG_DOCKING_STATION_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("cyborg_docking_station"),
            new BlockEntityType<>(CyborgDockingStationBlockEntity::new, Set.of(CYBORG_DOCKING_STATION))
    );
    public static final BlockEntityType<HoloTacticalSpireBlockEntity> HOLO_TACTICAL_SPIRE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("holo_tactical_spire"),
            new BlockEntityType<>(HoloTacticalSpireBlockEntity::new, Set.of(HOLO_TACTICAL_SPIRE))
    );
    public static final BlockEntityType<QuantumSleeperPodBlockEntity> QUANTUM_SLEEPER_POD_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("quantum_sleeper_pod"),
            new BlockEntityType<>(QuantumSleeperPodBlockEntity::new, Set.of(QUANTUM_SLEEPER_POD))
    );
    public static final BlockEntityType<PlasmaShieldGeneratorBlockEntity> PLASMA_SHIELD_GENERATOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("plasma_shield_generator"),
            new BlockEntityType<>(PlasmaShieldGeneratorBlockEntity::new, Set.of(PLASMA_SHIELD_GENERATOR))
    );
    public static final BlockEntityType<KineticRailgunBlockEntity> KINETIC_RAILGUN_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("kinetic_railgun"),
            new BlockEntityType<>(KineticRailgunBlockEntity::new, Set.of(KINETIC_RAILGUN))
    );
    public static final BlockEntityType<AcousticDefensePylonBlockEntity> ACOUSTIC_DEFENSE_PYLON_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("acoustic_defense_pylon"),
            new BlockEntityType<>(AcousticDefensePylonBlockEntity::new, Set.of(ACOUSTIC_DEFENSE_PYLON))
    );
    public static final BlockEntityType<MobWardEmitterBlockEntity> MOB_WARD_EMITTER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("sonic_wall_emitter"),
            new BlockEntityType<>(MobWardEmitterBlockEntity::new, Set.of(SONIC_WALL_EMITTER, EXCLUSION_BEACON, PRESSURE_DOME_EMITTER, SALT_IRON_FENCE_EMITTER, IONIC_PERIMETER_POST, EMP_NET_EMITTER))
    );
    public static final BlockEntityType<DeepCoreBoreholeBlockEntity> DEEP_CORE_BOREHOLE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("deep_core_borehole"),
            new BlockEntityType<>(DeepCoreBoreholeBlockEntity::new, Set.of(DEEP_CORE_BOREHOLE))
    );
    public static final BlockEntityType<LithoPlasmaExtractorBlockEntity> LITHO_PLASMA_EXTRACTOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("litho_plasma_extractor"),
            new BlockEntityType<>(LithoPlasmaExtractorBlockEntity::new, Set.of(LITHO_PLASMA_EXTRACTOR))
    );
    public static final BlockEntityType<SupercriticalHeatExchangerBlockEntity> SUPERCRITICAL_HEAT_EXCHANGER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("supercritical_heat_exchanger"),
            new BlockEntityType<>(SupercriticalHeatExchangerBlockEntity::new, Set.of(SUPERCRITICAL_HEAT_EXCHANGER))
    );
    public static final BlockEntityType<OrbitalMassDriverBlockEntity> ORBITAL_MASS_DRIVER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("orbital_mass_driver"),
            new BlockEntityType<>(OrbitalMassDriverBlockEntity::new, Set.of(ORBITAL_MASS_DRIVER))
    );
    public static final BlockEntityType<OrbitalGroundStationBlockEntity> ORBITAL_GROUND_STATION_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("orbital_ground_station"),
            new BlockEntityType<>(OrbitalGroundStationBlockEntity::new, Set.of(ORBITAL_GROUND_STATION))
    );
    public static final BlockEntityType<SpectralSurveyTelescopeBlockEntity> SPECTRAL_SURVEY_TELESCOPE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("spectral_survey_telescope"),
            new BlockEntityType<>(SpectralSurveyTelescopeBlockEntity::new, Set.of(SPECTRAL_SURVEY_TELESCOPE))
    );
    public static final BlockEntityType<CrushingSpikeGateBlockEntity> CRUSHING_SPIKE_GATE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("crushing_spike_gate"),
            new BlockEntityType<>(CrushingSpikeGateBlockEntity::new, Set.of(CRUSHING_SPIKE_GATE))
    );
    public static final BlockEntityType<AtmosphericTerraformerBlockEntity> ATMOSPHERIC_TERRAFORMER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("atmospheric_terraformer"),
            new BlockEntityType<>(AtmosphericTerraformerBlockEntity::new, Set.of(ATMOSPHERIC_TERRAFORMER))
    );
    public static final BlockEntityType<SubspaceGatewayBlockEntity> SUBSPACE_GATEWAY_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("subspace_gateway"),
            new BlockEntityType<>(SubspaceGatewayBlockEntity::new, Set.of(SUBSPACE_GATEWAY))
    );
    public static final BlockEntityType<ElectricFencePylonBlockEntity> ELECTRIC_FENCE_PYLON_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("electric_fence_pylon"),
            new BlockEntityType<>(ElectricFencePylonBlockEntity::new, Set.of(ELECTRIC_FENCE_PYLON))
    );
    public static final BlockEntityType<QuantumNetworkControllerBlockEntity> QUANTUM_NETWORK_CONTROLLER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("quantum_network_controller"),
            new BlockEntityType<>(QuantumNetworkControllerBlockEntity::new, Set.of(QUANTUM_NETWORK_CONTROLLER))
    );
    public static final BlockEntityType<QuantumDiskDriveBlockEntity> QUANTUM_DISK_DRIVE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("quantum_disk_drive"),
            new BlockEntityType<>(QuantumDiskDriveBlockEntity::new, Set.of(QUANTUM_DISK_DRIVE))
    );
    public static final BlockEntityType<QuantumAccessTerminalBlockEntity> QUANTUM_ACCESS_TERMINAL_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("quantum_access_terminal"),
            new BlockEntityType<>(QuantumAccessTerminalBlockEntity::new, Set.of(QUANTUM_ACCESS_TERMINAL))
    );
    public static final BlockEntityType<MorphingMatrixCoreBlockEntity> MORPHING_MATRIX_CORE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("morphing_matrix_core"),
            new BlockEntityType<>(MorphingMatrixCoreBlockEntity::new, Set.of(MORPHING_MATRIX_CORE))
    );
    public static final BlockEntityType<MorphingFluidTransitionBlockEntity> MORPHING_FLUID_TRANSITION_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("morphing_fluid_transition"),
            new BlockEntityType<>(MorphingFluidTransitionBlockEntity::new, Set.of(MORPHING_FLUID_TRANSITION))
    );
    public static final BlockEntityType<CryogenicAtmosphericChillerBlockEntity> CRYOGENIC_ATMOSPHERIC_CHILLER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("cryogenic_atmospheric_chiller"),
            new BlockEntityType<>(CryogenicAtmosphericChillerBlockEntity::new, Set.of(CRYOGENIC_ATMOSPHERIC_CHILLER))
    );
    public static final BlockEntityType<AmnioticIncubatorBlockEntity> AMNIOTIC_INCUBATOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("amniotic_incubator"),
            new BlockEntityType<>(AmnioticIncubatorBlockEntity::new, Set.of(AMNIOTIC_INCUBATOR))
    );
    public static final BlockEntityType<RappelAnchorBlockEntity> RAPPEL_ANCHOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("rappel_anchor"),
            new BlockEntityType<>(RappelAnchorBlockEntity::new, Set.of(RAPPEL_ANCHOR, GLOWING_RAPPEL_ANCHOR))
    );
    public static final BlockEntityType<IrrigationPumpBlockEntity> IRRIGATION_PUMP_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("irrigation_pump"),
            new BlockEntityType<>(IrrigationPumpBlockEntity::new, Set.of(IRRIGATION_PUMP))
    );
    public static final BlockEntityType<IrrigationSprinklerBlockEntity> IRRIGATION_SPRINKLER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("irrigation_sprinkler"),
            new BlockEntityType<>(IrrigationSprinklerBlockEntity::new, Set.of(IRRIGATION_SPRINKLER))
    );
    public static final BlockEntityType<StormWindTurbineBlockEntity> STORM_WIND_TURBINE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("storm_wind_turbine"),
            new BlockEntityType<>(StormWindTurbineBlockEntity::new, Set.of(STORM_WIND_TURBINE))
    );
    public static final BlockEntityType<FiberglassChemicalPipeBlockEntity> FIBERGLASS_CHEMICAL_PIPE_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("fiberglass_chemical_pipe"),
            new BlockEntityType<>(FiberglassChemicalPipeBlockEntity::new, Set.of(FIBERGLASS_CHEMICAL_PIPE))
    );
    public static final BlockEntityType<RadioactiveWasteBarrelBlockEntity> RADIOACTIVE_WASTE_BARREL_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("radioactive_waste_barrel"),
            new BlockEntityType<>(RadioactiveWasteBarrelBlockEntity::new, Set.of(RADIOACTIVE_WASTE_BARREL))
    );
    public static final BlockEntityType<VaultDoorControllerBlockEntity> VAULT_DOOR_CONTROLLER_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("vault_door_controller"),
            new BlockEntityType<>(VaultDoorControllerBlockEntity::new, Set.of(VAULT_DOOR_CONTROLLER))
    );
    public static final BlockEntityType<CryostasisPodBlockEntity> CRYOSTASIS_POD_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("cryostasis_pod"),
            new BlockEntityType<>(CryostasisPodBlockEntity::new, Set.of(CRYOSTASIS_POD))
    );
    public static final BlockEntityType<CryoRevivalVatBlockEntity> CRYO_REVIVAL_VAT_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("cryo_revival_vat"),
            new BlockEntityType<>(CryoRevivalVatBlockEntity::new, Set.of(CRYO_REVIVAL_VAT))
    );
    public static final BlockEntityType<HeavyKineticPistonBlockEntity> HEAVY_KINETIC_PISTON_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("heavy_kinetic_piston"),
            new BlockEntityType<>(HeavyKineticPistonBlockEntity::new, Set.of(HEAVY_KINETIC_PISTON, HEAVY_STICKY_KINETIC_PISTON))
    );
    public static final BlockEntityType<TectonicKineticPistonBlockEntity> TECTONIC_KINETIC_PISTON_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("tectonic_kinetic_piston"),
            new BlockEntityType<>(TectonicKineticPistonBlockEntity::new, Set.of(TECTONIC_KINETIC_PISTON, TECTONIC_STICKY_KINETIC_PISTON))
    );
    public static final BlockEntityType<CompactSlabPistonBlockEntity> COMPACT_SLAB_PISTON_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("compact_slab_piston"),
            new BlockEntityType<>(CompactSlabPistonBlockEntity::new, Set.of(COMPACT_SLAB_PISTON, COMPACT_STICKY_SLAB_PISTON))
    );
    public static final StellarSingularityReactorBlock STELLAR_SINGULARITY_REACTOR = register("stellar_singularity_reactor",
            new StellarSingularityReactorBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("stellar_singularity_reactor")))
                    .mapColor(MapColor.COLOR_BLACK)
                    .strength(8.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK)
                    .lightLevel(state -> state.getValue(StellarSingularityReactorBlock.LIT) ? 15 : 0)
                    .requiresCorrectToolForDrops())
    );
    public static final BlockEntityType<StellarSingularityReactorBlockEntity> STELLAR_SINGULARITY_REACTOR_BE = Registry.register(
            BuiltInRegistries.BLOCK_ENTITY_TYPE,
            SandStormMod.id("stellar_singularity_reactor"),
            new BlockEntityType<>(StellarSingularityReactorBlockEntity::new, Set.of(STELLAR_SINGULARITY_REACTOR))
    );

    public static final HydroponicTrayBlock HYDROPONIC_TRAY = register("hydroponic_tray",
            new HydroponicTrayBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("hydroponic_tray")))
                    .strength(2.5f)
                    .sound(SoundType.METAL)
                    .randomTicks())
    );
    public static final SeismicResonanceCatalystBlock SEISMIC_RESONANCE_CATALYST = register("seismic_resonance_catalyst",
            new SeismicResonanceCatalystBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("seismic_resonance_catalyst")))
                    .strength(5.0f, 1200.0f)
                    .sound(SoundType.NETHERITE_BLOCK))
    );
    public static final XenoWheatCropBlock XENO_WHEAT_CROP = registerWithoutItem("xeno_wheat_crop",
            new XenoWheatCropBlock(BlockBehaviour.Properties.of()
                    .setId(ResourceKey.create(Registries.BLOCK, SandStormMod.id("xeno_wheat_crop")))
                    .noCollision()
                    .randomTicks()
                    .instabreak()
                    .sound(SoundType.CROP))
    );

    public static <T extends Block> T registerLegacy(String path, T block) {
        return register(path, block);
    }

    public static MobWardEmitterBlock register(String path, MobWardEmitterBlock block) {
        MobWardEmitterBlock registeredBlock = Registry.register(BuiltInRegistries.BLOCK, SandStormMod.id(path), block);
        SandStormItems.register(path, new MobWardEmitterItem(registeredBlock, SandStormItems.properties(path).useBlockDescriptionPrefix()));
        return registeredBlock;
    }

    public static <T extends Block> T registerWithoutItem(String path, T block) {
        return Registry.register(BuiltInRegistries.BLOCK, SandStormMod.id(path), block);
    }

    public static <T extends Block> T register(String path, T block) {
        T registeredBlock = Registry.register(BuiltInRegistries.BLOCK, SandStormMod.id(path), block);
        Item item = (registeredBlock instanceof DoorBlock)
                ? new DoubleHighBlockItem(registeredBlock, SandStormItems.properties(path).useBlockDescriptionPrefix())
                : new BlockItem(registeredBlock, SandStormItems.properties(path).useBlockDescriptionPrefix());
        SandStormItems.register(path, item);
        return registeredBlock;
    }

    public static void initialize() {
        MobWardTracker.initialize();
        RustMigrationManager.initialize();
        WirelessSolarReceiverManager.initialize();
        ThermalGeneratorManager.initialize();
        BasicThermalGeneratorManager.initialize();
        HandCrankedGeneratorManager.initialize();
        SupercriticalHeatExchangerManager.initialize();
        registerTransferApi();
    }

    private static void registerTransferApi() {
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, MATERIAL_DECONSTRUCTOR_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, BASIC_THERMAL_GENERATOR_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, PRINTER_3D_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, NANITE_FABRICATOR_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, DESALINATION_FILTER_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, CHEMICAL_REFINERY_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, SANDSTONE_FURNACE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, SANDSTONE_CRATE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, INSULATED_FURNACE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, STEEL_FURNACE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, ELECTRIC_ARC_FURNACE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, ATMOSPHERIC_CARBON_EXTRACTOR_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, THERMAL_GENERATOR_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, HYDROPONIC_CHAMBER_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, AUTONOMOUS_SONIC_TURRET_BE);
        FluidStorage.SIDED.registerForBlockEntity(DesalinationFilterBlockEntity::getFluidStorage, DESALINATION_FILTER_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, DEW_CONDENSER_BE);
        FluidStorage.SIDED.registerForBlockEntity(DewCondenserBlockEntity::getFluidStorage, DEW_CONDENSER_BE);
        FluidStorage.SIDED.registerForBlockEntity(ThermalGeneratorBlockEntity::getFluidStorage, THERMAL_GENERATOR_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, SOLID_STATE_ACCUMULATOR_BE);
        FluidStorage.SIDED.registerForBlockEntity(SmartFluidPipeBlockEntity::getFluidStorage, SMART_FLUID_PIPE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, DEEP_CORE_DRILL_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, SAND_SUCTION_QUARRY_BE);
        FluidStorage.SIDED.registerForBlockEntity(DeepCoreDrillBlockEntity::getFluidStorage, DEEP_CORE_DRILL_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, KINETIC_SHIELD_GENERATOR_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, AUTO_ASSEMBLY_LINE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, MEGASTRUCTURE_CONSTRUCTOR_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, BIOREACTOR_VAT_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, MOLECULAR_MODIFIER_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, BIO_REGENERATION_POD_BE);
        FluidStorage.SIDED.registerForBlockEntity(BioRegenerationPodBlockEntity::getFluidStorage, BIO_REGENERATION_POD_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, CYBORG_INCUBATOR_VAT_BE);
        FluidStorage.SIDED.registerForBlockEntity(CyborgIncubatorVatBlockEntity::getFluidStorage, CYBORG_INCUBATOR_VAT_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, HOLO_TACTICAL_SPIRE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, QUANTUM_SLEEPER_POD_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, KINETIC_RAILGUN_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, DEEP_CORE_BOREHOLE_BE);
        FluidStorage.SIDED.registerForBlockEntity(DeepCoreBoreholeBlockEntity::getFluidStorage, DEEP_CORE_BOREHOLE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, LITHO_PLASMA_EXTRACTOR_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, SUPERCRITICAL_HEAT_EXCHANGER_BE);
        FluidStorage.SIDED.registerForBlockEntity(SupercriticalHeatExchangerBlockEntity::getFluidStorage, SUPERCRITICAL_HEAT_EXCHANGER_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, ORBITAL_MASS_DRIVER_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, ORBITAL_GROUND_STATION_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, ATMOSPHERIC_TERRAFORMER_BE);
        FluidStorage.SIDED.registerForBlockEntity(AtmosphericTerraformerBlockEntity::getFluidStorage, ATMOSPHERIC_TERRAFORMER_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, ELECTRIC_FENCE_PYLON_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, QUANTUM_DISK_DRIVE_BE);
        FluidStorage.SIDED.registerForBlockEntity(AmnioticIncubatorBlockEntity::getFluidStorage, AMNIOTIC_INCUBATOR_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, IRRIGATION_PUMP_BE);
        FluidStorage.SIDED.registerForBlockEntity(IrrigationPumpBlockEntity::getFluidStorage, IRRIGATION_PUMP_BE);
        FluidStorage.SIDED.registerForBlockEntity(FiberglassChemicalPipeBlockEntity::getFluidStorage, FIBERGLASS_CHEMICAL_PIPE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, CRYO_REVIVAL_VAT_BE);
        FluidStorage.SIDED.registerForBlockEntity(CryoRevivalVatBlockEntity::getFluidStorage, CRYO_REVIVAL_VAT_BE);
        FluidStorage.SIDED.registerForBlockEntity(SynapticCondenserBlockEntity::getFluidStorage, SYNAPTIC_CONDENSER_BE);
        FluidStorage.SIDED.registerForBlockEntity(XpVacuumBlockEntity::getFluidStorage, XP_VACUUM_BE);
        FluidStorage.SIDED.registerForBlockEntity(SynapticRepairerBlockEntity::getFluidStorage, SYNAPTIC_REPAIRER_BE);
        FluidStorage.SIDED.registerForBlockEntity(NeuralOverdriveModuleBlockEntity::getFluidStorage, NEURAL_OVERDRIVE_MODULE_BE);
        ItemStorage.SIDED.registerForBlockEntity(ContainerStorage::of, STELLAR_SINGULARITY_REACTOR_BE);
    }
}
