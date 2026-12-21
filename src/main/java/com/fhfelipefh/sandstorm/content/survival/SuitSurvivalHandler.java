package com.fhfelipefh.sandstorm.content.survival;

import com.fhfelipefh.sandstorm.component.SandstormWeatherComponent;
import com.fhfelipefh.sandstorm.component.SuitPowerComponent;
import com.fhfelipefh.sandstorm.content.block.CryogenicChillerManager;
import com.fhfelipefh.sandstorm.content.block.SandStormBlocks;
import com.fhfelipefh.sandstorm.content.item.PortableEnergyPackItem;
import com.fhfelipefh.sandstorm.content.item.SandStormItems;
import com.fhfelipefh.sandstorm.content.network.SuitSyncPayload;
import com.fhfelipefh.sandstorm.content.quest.PlayerQuestSavedData;
import com.fhfelipefh.sandstorm.content.quest.QuestRewardHandler;
import com.fhfelipefh.sandstorm.content.sound.SandStormSoundEvents;
import com.fhfelipefh.sandstorm.content.world.SandStormWorldHelper;
import com.fhfelipefh.sandstorm.content.world.SandstormWeatherHandler;
import com.fhfelipefh.sandstorm.content.world.ShelterDetectionHelper;
import com.fhfelipefh.sandstorm.content.survival.FlashlightStateServer;
import net.fabricmc.fabric.api.event.lifecycle.v1.ServerLifecycleEvents;
import net.fabricmc.fabric.api.event.lifecycle.v1.ServerTickEvents;
import net.fabricmc.fabric.api.networking.v1.ServerPlayConnectionEvents;
import net.fabricmc.fabric.api.networking.v1.ServerPlayNetworking;
import net.minecraft.core.BlockPos;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundSource;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.network.chat.Component;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.effect.MobEffects;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.phys.Vec3;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;
import com.fhfelipefh.sandstorm.component.ExoSuitChipComponent;
import net.minecraft.world.entity.ExperienceOrb;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.item.ItemEntity;
import net.minecraft.world.phys.AABB;

public class SuitSurvivalHandler {
    private record LastSyncState(long energy, long capacity, double temperature, int armorCount, int tick) {}
    private record PlayerThermalCache(BlockPos pos, int tick, boolean sheltered, double localHeatBonus, boolean insideSaltRoom) {}
    private static final Map<UUID, SuitPowerComponent> PLAYER_SUIT_MAP = new ConcurrentHashMap<>();
    private static final Map<UUID, LastSyncState> LAST_SYNC_MAP = new ConcurrentHashMap<>();
    private static final Map<UUID, Integer> PROPELLANT_TICKS_MAP = new ConcurrentHashMap<>();
    private static final Map<UUID, PlayerThermalCache> THERMAL_CACHE_MAP = new ConcurrentHashMap<>();
    private static final int THERMAL_RECOMPUTE_INTERVAL_TICKS = 10;
    private static final int SUIT_PERSIST_INTERVAL_TICKS = 100;
    private static MinecraftServer currentServer;

    public static void initialize() {
        ServerLifecycleEvents.SERVER_STARTING.register(server -> currentServer = server);

        ServerTickEvents.END_SERVER_TICK.register(server -> {
            currentServer = server;
            for (ServerPlayer player : server.getPlayerList().getPlayers()) {
                handlePlayerTick(player);
            }
        });

        ServerPlayConnectionEvents.JOIN.register((handler, sender, server) -> {
            currentServer = server;
            ServerPlayer player = handler.getPlayer();
            if (player != null) {
                SuitPowerComponent suit = getOrCreateSuit(player);
                int armorCount = countEquippedSuitPieces(player);
                suit.updateEquippedArmorCount(armorCount);
                long currentEnergy = suit.getEnergyStorage().getStoredEnergy();
                long currentCapacity = suit.getEnergyStorage().getCapacity();
                double currentTemp = suit.getThermal().getCurrentTemperature();
                LAST_SYNC_MAP.put(player.getUUID(), new LastSyncState(currentEnergy, currentCapacity, currentTemp, armorCount, player.tickCount));
                ServerPlayNetworking.send(
                        player,
                        new SuitSyncPayload(
                                currentEnergy,
                                currentCapacity,
                                currentTemp,
                                armorCount
                        )
                );
            }
        });

        ServerPlayConnectionEvents.DISCONNECT.register((handler, server) -> {
            ServerPlayer player = handler.getPlayer();
            if (player != null) {
                FlashlightStateServer.removePlayer(player.getUUID());
                savePlayerSuit(player, server);
                removePlayer(player.getUUID());
            }
        });

        ServerLifecycleEvents.SERVER_STOPPING.register(server -> {
            for (ServerPlayer player : server.getPlayerList().getPlayers()) {
                savePlayerSuit(player, server);
            }
            PLAYER_SUIT_MAP.clear();
            LAST_SYNC_MAP.clear();
            THERMAL_CACHE_MAP.clear();
            currentServer = null;
        });
    }

    public static void handlePlayerTick(ServerPlayer player) {
        boolean sandStormWorld = SandStormWorldHelper.isSandStormWorld(player.level());
        if (sandStormWorld) {
            FusedSpaceSuitHandler.enforceFusedSuit(player);
        }
        SuitPowerComponent suit = getOrCreateSuit(player);
        int armorCount = countEquippedSuitPieces(player);
        suit.updateEquippedArmorCount(armorCount);

        PlayerSuitSavedData suitData = PlayerSuitSavedData.get((ServerLevel) player.level());
        int batteryCount = suitData.getUpgradeCount(player.getUUID(), "battery");
        suit.setCapacity(100000L + (batteryCount * 50000L));
        suit.setInfiniteEnergy(player.isCreative());

        if (suitData.hasUpgrade(player.getUUID(), "jetpack")) {
            handleJetpackFlight(player);
        } else if (!player.isCreative() && !player.isSpectator() && player.getAbilities().mayfly) {
            player.getAbilities().mayfly = false;
            player.getAbilities().flying = false;
            player.onUpdateAbilities();
        }

        boolean isOverworld = player.level().dimension() == Level.OVERWORLD;
        BlockPos pos = player.blockPosition();
        PlayerThermalCache cachedThermal = THERMAL_CACHE_MAP.get(player.getUUID());
        boolean recomputeThermal = cachedThermal == null
                || (player.tickCount - cachedThermal.tick() >= THERMAL_RECOMPUTE_INTERVAL_TICKS);

        boolean sheltered;
        double localHeatBonus;
        boolean insideSaltRoom;

        if (recomputeThermal) {
            sheltered = ShelterDetectionHelper.isSheltered(player.level(), pos);
            localHeatBonus = calculateLocalHeatSourceBonus((ServerLevel) player.level(), pos);
            insideSaltRoom = isInsideSaltBrickRoom(player);
            THERMAL_CACHE_MAP.put(player.getUUID(), new PlayerThermalCache(pos.immutable(), player.tickCount, sheltered, localHeatBonus, insideSaltRoom));
        } else {
            sheltered = cachedThermal.sheltered();
            localHeatBonus = cachedThermal.localHeatBonus();
            insideSaltRoom = cachedThermal.insideSaltRoom();
        }

        boolean canSeeSky = !sheltered && ((player.tickCount % 10 == 0)
                ? player.level().canSeeSkyFromBelowWater(pos)
                : player.level().canSeeSky(pos));
        boolean isDay = player.level().getSkyDarken() < 4;
        boolean exposedToSunlight = isOverworld && isDay && canSeeSky && pos.getY() >= 50;
        boolean underground = (isOverworld && pos.getY() < 50) || sheltered;

        double ambientTemperature = calculateAmbientTemperature(player, pos.getY(), canSeeSky, isDay);
        if (localHeatBonus > 0.0) {
            ambientTemperature = Math.max(ambientTemperature, Math.min(48.0, ambientTemperature + localHeatBonus));
        }
        if (suitData.hasUpgrade(player.getUUID(), "thermal")) {
            ambientTemperature = 37.0 + (ambientTemperature - 37.0) * 0.5;
        }
        if (insideSaltRoom) {
            ambientTemperature = 22.0 + (ambientTemperature - 22.0) * 0.4;
        }
        if (CryogenicChillerManager.isPointChilled(player.level(), pos)) {
            ambientTemperature = 16.0;
        }
        SandstormWeatherComponent weather = SandstormWeatherHandler.getWeather();
        double solarMultiplier = weather.getSolarEfficiencyMultiplier();
        if (suitData.hasUpgrade(player.getUUID(), "advanced_lens")) {
            solarMultiplier = Math.max(solarMultiplier, 0.40);
        }

        suit.tick(exposedToSunlight, ambientTemperature, underground, solarMultiplier);
        handlePortableEnergyPacks(player, suit, exposedToSunlight, underground, solarMultiplier);
        if (player.isSprinting() && suit.getThermal().getCurrentTemperature() < 36.6) {
            double cur = suit.getThermal().getCurrentTemperature();
            suit.getThermal().setCurrentTemperature(Math.min(36.6, cur + 0.06));
        }
        handleExoSuitChips(player, suit);
        MugenInfinityHandler.tickPlayer(player, suit);
        if (insideSaltRoom && player.tickCount % 10 == 0 && suit.getEnergyStorage().getStoredEnergy() < suit.getEnergyStorage().getCapacity()) {
            suit.getEnergyStorage().receiveEnergy(1L);
        }

        if (suit.getEnergyStorage().getStoredEnergy() >= suit.getEnergyStorage().getCapacity() * 0.6) {
            if (!player.entityTags().contains("sandstorm.battery_60")) {
                player.addTag("sandstorm.battery_60");
                MinecraftServer server = player.level().getServer();
                if (server != null) {
                    PlayerQuestSavedData data = PlayerQuestSavedData.get(server);
                    data.markConditionCompleted(player.getUUID(), "sandstorm.battery_60");
                    QuestRewardHandler.syncPlayerQuests(player, data);
                    QuestRewardHandler.checkPlayerNotifications(player, data);
                }
            }
        }

        long currentEnergy = suit.getEnergyStorage().getStoredEnergy();
        long currentCapacity = suit.getEnergyStorage().getCapacity();
        double currentTemp = suit.getThermal().getCurrentTemperature();

        LastSyncState last = LAST_SYNC_MAP.get(player.getUUID());
        boolean energyStateChanged = last == null || last.energy != currentEnergy;
        boolean shouldSync = last == null
                || (player.tickCount - last.tick >= 20)
                || Math.abs(currentEnergy - last.energy) >= Math.max(5L, currentCapacity / 200L)
                || (energyStateChanged && (currentEnergy == 0 || currentEnergy == currentCapacity))
                || Math.abs(currentTemp - last.temperature) >= 0.1
                || armorCount != last.armorCount;

        if (shouldSync) {
            LAST_SYNC_MAP.put(player.getUUID(), new LastSyncState(currentEnergy, currentCapacity, currentTemp, armorCount, player.tickCount));
            ServerPlayNetworking.send(
                    player,
                    new SuitSyncPayload(
                            currentEnergy,
                            currentCapacity,
                            currentTemp,
                            armorCount
                    )
            );
        }

        if (player.tickCount % SUIT_PERSIST_INTERVAL_TICKS == 0) {
            MinecraftServer persistServer = player.level().getServer();
            if (persistServer != null) {
                PlayerSuitSavedData.get(persistServer).setSuitData(player.getUUID(), currentEnergy, currentTemp);
            }
            updatePlayerSuitTags(player, currentEnergy, currentTemp);
        }

        if (suit.isFullSuitEquipped()) {
            boolean lowBattery = suit.getEnergyStorage().getStoredEnergy() > 0 &&
                    suit.getEnergyStorage().getStoredEnergy() < suit.getEnergyStorage().getCapacity() * 0.15;
            if (lowBattery && player.tickCount % 160 == 0) {
                player.level().playSound(null, pos, SandStormSoundEvents.SUIT_BATTERY_LOW, SoundSource.PLAYERS, 0.25f, 1.0f);
            }
            if (exposedToSunlight && !underground && player.tickCount % 200 == 0 && suit.getEnergyStorage().getStoredEnergy() < suit.getEnergyStorage().getCapacity() * 0.98) {
                player.level().playSound(null, pos, SandStormSoundEvents.SUIT_SOLAR_CHARGE, SoundSource.PLAYERS, 0.10f, 1.0f);
            }

            int flashlightMode = FlashlightStateServer.getMode(player.getUUID());
            if (flashlightMode > 0) {
                boolean hadEnergy = suit.getEnergyStorage().getStoredEnergy() > 0;
                long baseDrain = suitData.hasUpgrade(player.getUUID(), "visor") ? 1L : 2L;
                long multiplier = switch (flashlightMode) {
                    case 2 -> 2L;
                    case 3 -> 4L;
                    default -> 1L;
                };
                long drain = baseDrain * multiplier;
                suit.consumeEnergy(drain);
                if (hadEnergy && suit.getEnergyStorage().getStoredEnergy() == 0) {
                    FlashlightStateServer.setFlashlightMode(player.getUUID(), 0);
                }
            }
        }

        if (!player.isCreative() && !player.isSpectator() && sandStormWorld) {
            if (suit.getThermal().isOverheating() && player.tickCount % 30 == 0) {
                float excess = (float) (suit.getThermal().getCurrentTemperature() - 50.0);
                float damage = Math.max(1.0f, 1.0f + excess * 0.25f);
                player.hurtServer(player.level(), player.damageSources().dryOut(), damage);
            } else if (suit.getThermal().isFreezing() && player.tickCount % 30 == 0) {
                float deficit = (float) (10.0 - suit.getThermal().getCurrentTemperature());
                float damage = Math.max(1.0f, 1.0f + deficit * 0.25f);
                player.hurtServer(player.level(), player.damageSources().freeze(), damage);
                player.setTicksFrozen(Math.min(player.getTicksFrozen() + 40, 140));
            }
        }

        if (isOverworld && sandStormWorld && !player.isCreative() && !player.isSpectator() && weather.canCauseSandDamage() && canSeeSky && !suit.isFullSuitEquipped()) {
            if (player.tickCount % 40 == 0) {
                player.hurtServer(player.level(), player.damageSources().dryOut(), 1.0f);
            }
        }

        if (sandStormWorld && !player.isCreative() && !player.isSpectator()) {
            applyMissingSuitExposure(player, 4 - armorCount);
        }
    }

    public static int calculateMissingSuitPoisonAmplifier(int missingPieces) {
        return Math.max(0, Math.min(3, missingPieces - 1));
    }

    public static float calculateMissingSuitDirectDamage(int missingPieces) {
        if (missingPieces <= 0) {
            return 0.0f;
        }
        return 0.5f * missingPieces;
    }

    public static void applyMissingSuitExposure(ServerPlayer player, int missingPieces) {
        if (player == null || missingPieces <= 0) {
            return;
        }
        int amplifier = calculateMissingSuitPoisonAmplifier(missingPieces);
        MobEffectInstance currentPoison = player.getEffect(MobEffects.POISON);
        if (currentPoison == null || currentPoison.getAmplifier() != amplifier || currentPoison.getDuration() <= 25) {
            player.addEffect(new MobEffectInstance(MobEffects.POISON, 60, amplifier, false, true, true));
        }
        if (player.tickCount % 30 == 0 && player.getHealth() <= 1.0f) {
            player.hurtServer((ServerLevel) player.level(), player.damageSources().magic(), calculateMissingSuitDirectDamage(missingPieces));
        }
    }

    public static int countEquippedSuitPieces(ServerPlayer player) {
        int count = 0;
        if (isSuitItem(player.getItemBySlot(EquipmentSlot.HEAD), SandStormItems.SPACE_SUIT_HELMET)) {
            count++;
        }
        if (isSuitItem(player.getItemBySlot(EquipmentSlot.CHEST), SandStormItems.SPACE_SUIT_CHESTPLATE)) {
            count++;
        }
        if (isSuitItem(player.getItemBySlot(EquipmentSlot.LEGS), SandStormItems.SPACE_SUIT_LEGGINGS)) {
            count++;
        }
        if (isSuitItem(player.getItemBySlot(EquipmentSlot.FEET), SandStormItems.SPACE_SUIT_BOOTS)) {
            count++;
        }
        return count;
    }

    private static boolean isSuitItem(ItemStack stack, Item expected) {
        return !stack.isEmpty() && stack.is(expected);
    }

    public static double calculateAmbientTemperature(ServerPlayer player) {
        BlockPos pos = player.blockPosition();
        boolean sheltered = ShelterDetectionHelper.isSheltered(player.level(), pos);
        boolean canSeeSky = !sheltered && ((player.tickCount % 10 == 0)
                ? player.level().canSeeSkyFromBelowWater(pos)
                : player.level().canSeeSky(pos));
        boolean isDay = player.level().getSkyDarken() < 4;
        return calculateAmbientTemperature(player, pos.getY(), canSeeSky, isDay);
    }

    public static double calculateAmbientTemperature(ServerPlayer player, int posY, boolean canSeeSky, boolean isDay) {
        if (player.level().dimension() == Level.NETHER) {
            return 48.0 + 0.3 * Math.sin(player.tickCount * 0.05);
        }
        if (player.level().dimension() == Level.END) {
            return 5.0 + 0.2 * Math.cos(player.tickCount * 0.05);
        }
        if (posY < 50) {
            return Math.max(2.0, 20.0 - (50 - posY) * 0.25);
        }
        if (canSeeSky && isDay) {
            return 48.0 + 0.3 * Math.sin(player.tickCount * 0.05);
        } else if (canSeeSky) {
            return 8.0 + 0.2 * Math.cos(player.tickCount * 0.05);
        } else if (isDay) {
            return 24.0 + 0.2 * Math.sin(player.tickCount * 0.05);
        } else {
            return 16.0;
        }
    }

    public static boolean isInsideSaltBrickRoom(ServerPlayer player) {
        BlockPos pos = player.blockPosition();
        int count = 0;
        for (BlockPos p : BlockPos.betweenClosed(pos.offset(-3, -1, -3), pos.offset(3, 3, 3))) {
            BlockState state = player.level().getBlockState(p);
            if (state.is(SandStormBlocks.SALT_BRICKS) || state.is(SandStormBlocks.SALT_BRICK_STAIRS)
                    || state.is(SandStormBlocks.SALT_BRICK_SLAB) || state.is(SandStormBlocks.SALT_BRICK_WALL)) {
                count++;
                if (count >= 10) {
                    return true;
                }
            }
        }
        return false;
    }

    public static double calculateLocalHeatSourceBonus(ServerLevel level, BlockPos center) {
        double maxBonus = 0.0;
        int torchCount = 0;
        for (BlockPos p : BlockPos.betweenClosed(center.offset(-4, -2, -4), center.offset(4, 2, 4))) {
            BlockState state = level.getBlockState(p);
            double distSq = center.distSqr(p);
            if (state.is(Blocks.LAVA) || state.is(Blocks.LAVA_CAULDRON)) {
                double bonus = (distSq <= 4.0) ? 38.0 : ((distSq <= 9.0) ? 26.0 : 16.0);
                maxBonus = Math.max(maxBonus, bonus);
            } else if (state.is(Blocks.CAMPFIRE) || state.is(Blocks.SOUL_CAMPFIRE) || state.is(Blocks.FIRE) || state.is(Blocks.SOUL_FIRE)) {
                if (!state.hasProperty(BlockStateProperties.LIT) || state.getValue(BlockStateProperties.LIT)) {
                    double bonus = (distSq <= 4.0) ? 24.0 : ((distSq <= 9.0) ? 16.0 : 10.0);
                    maxBonus = Math.max(maxBonus, bonus);
                }
            } else if (state.is(Blocks.FURNACE) || state.is(Blocks.BLAST_FURNACE) || state.is(Blocks.SMOKER)
                    || state.is(SandStormBlocks.SANDSTONE_FURNACE) || state.is(SandStormBlocks.ELECTRIC_ARC_FURNACE)) {
                if (state.hasProperty(BlockStateProperties.LIT) && state.getValue(BlockStateProperties.LIT)) {
                    double bonus = (distSq <= 4.0) ? 20.0 : ((distSq <= 9.0) ? 14.0 : 8.0);
                    maxBonus = Math.max(maxBonus, bonus);
                }
            } else if (state.is(Blocks.TORCH) || state.is(Blocks.WALL_TORCH) || state.is(Blocks.SOUL_TORCH) || state.is(Blocks.SOUL_WALL_TORCH) || state.is(Blocks.LANTERN) || state.is(Blocks.SOUL_LANTERN)) {
                torchCount++;
            }
        }
        if (torchCount > 0) {
            double torchBonus = Math.min(14.0, torchCount * 3.5);
            maxBonus = Math.max(maxBonus, torchBonus);
        }
        return Math.min(45.0, maxBonus);
    }

    public static SuitPowerComponent getOrCreateSuit(UUID playerUuid) {
        SuitPowerComponent suit = PLAYER_SUIT_MAP.get(playerUuid);
        if (suit == null) {
            suit = new SuitPowerComponent();
            if (currentServer != null) {
                PlayerSuitSavedData data = PlayerSuitSavedData.get(currentServer);
                PlayerSuitSavedData.Entry entry = data.getSuitData(playerUuid);
                if (entry != null) {
                    suit.getEnergyStorage().setStoredEnergy(entry.energy());
                    suit.getThermal().setCurrentTemperature(entry.temperature());
                }
            }
            PLAYER_SUIT_MAP.put(playerUuid, suit);
        }
        return suit;
    }

    public static SuitPowerComponent getOrCreateSuit(ServerPlayer player) {
        UUID uuid = player.getUUID();
        SuitPowerComponent suit = PLAYER_SUIT_MAP.get(uuid);
        if (suit == null) {
            suit = new SuitPowerComponent();
            MinecraftServer server = player.level().getServer() != null ? player.level().getServer() : currentServer;
            long restoredEnergy = -1L;
            double restoredTemp = -1.0;

            int restoredTier = -1;
            if (server != null) {
                PlayerSuitSavedData data = PlayerSuitSavedData.get(server);
                PlayerSuitSavedData.Entry entry = data.getSuitData(uuid);
                if (entry != null) {
                    restoredEnergy = entry.energy();
                    restoredTemp = entry.temperature();
                    restoredTier = data.getCapacityTier(uuid);
                }
            }

            if (restoredEnergy < 0) {
                for (String tag : player.entityTags()) {
                    if (tag.startsWith("sandstorm.suit_energy:")) {
                        try {
                            restoredEnergy = Long.parseLong(tag.substring(22));
                        } catch (NumberFormatException ignored) {
                        }
                    } else if (tag.startsWith("sandstorm.suit_temp:")) {
                        try {
                            restoredTemp = Double.parseDouble(tag.substring(20)) / 100.0;
                        } catch (NumberFormatException ignored) {
                        }
                    } else if (tag.startsWith("sandstorm.capacity_tier:")) {
                        try {
                            restoredTier = Integer.parseInt(tag.substring(24));
                        } catch (NumberFormatException ignored) {
                        }
                    }
                }
            }

            if (restoredTier > 0) {
                suit.setCapacityTier(restoredTier);
            }

            if (restoredEnergy >= 0) {
                suit.getEnergyStorage().setStoredEnergy(restoredEnergy);
                if (restoredTemp > 0) {
                    suit.getThermal().setCurrentTemperature(restoredTemp);
                }
            } else if (player.entityTags().contains("sandstorm.fused_suit")) {
                suit.getEnergyStorage().setStoredEnergy(50000L);
                suit.getThermal().setCurrentTemperature(37.0);
            }

            for (ExoSuitChipComponent chip : ExoSuitChipComponent.values()) {
                String chipTag = "sandstorm.chip." + chip.name().toLowerCase();
                if (player.entityTags().contains(chipTag)) {
                    suit.installChip(chip);
                }
            }

            PLAYER_SUIT_MAP.put(uuid, suit);
        }
        return suit;
    }

    public static void savePlayerSuit(ServerPlayer player, MinecraftServer server) {
        SuitPowerComponent suit = PLAYER_SUIT_MAP.get(player.getUUID());
        if (suit != null) {
            long energy = suit.getEnergyStorage().getStoredEnergy();
            double temp = suit.getThermal().getCurrentTemperature();
            int tier = suit.getCapacityTier();
            updatePlayerSuitTags(player, energy, temp, tier);

            MinecraftServer s = server != null ? server : (player.level().getServer() != null ? player.level().getServer() : currentServer);
            if (s != null) {
                PlayerSuitSavedData data = PlayerSuitSavedData.get(s);
                data.setSuitData(
                        player.getUUID(),
                        energy,
                        temp
                );
                data.setCapacityTier(player.getUUID(), tier);
            }
        }
    }

    public static void savePlayerSuit(ServerPlayer player) {
        savePlayerSuit(player, null);
    }

    private static void updatePlayerSuitTags(ServerPlayer player, long energy, double temp) {
        SuitPowerComponent suit = PLAYER_SUIT_MAP.get(player.getUUID());
        int tier = suit != null ? suit.getCapacityTier() : 0;
        updatePlayerSuitTags(player, energy, temp, tier);
    }

    private static void updatePlayerSuitTags(ServerPlayer player, long energy, double temp, int tier) {
        for (String tag : new ArrayList<>(player.entityTags())) {
            if (tag.startsWith("sandstorm.suit_energy:") || tag.startsWith("sandstorm.suit_temp:") || tag.startsWith("sandstorm.capacity_tier:")) {
                player.removeTag(tag);
            }
        }
        player.addTag("sandstorm.suit_energy:" + energy);
        player.addTag("sandstorm.suit_temp:" + Math.round(temp * 100.0));
        player.addTag("sandstorm.capacity_tier:" + tier);
    }

    private static void handlePortableEnergyPacks(ServerPlayer player, SuitPowerComponent suit, boolean exposedToSunlight, boolean underground, double solarMultiplier) {
        long current = suit.getEnergyStorage().getStoredEnergy();
        long capacity = suit.getEnergyStorage().getCapacity();

        if (current >= capacity && exposedToSunlight && !underground) {
            long surplus = Math.round(5L * Math.clamp(solarMultiplier, 0.0, 1.0));
            if (surplus > 0) {
                for (int i = 0; i < player.getInventory().getContainerSize(); i++) {
                    ItemStack stack = player.getInventory().getItem(i);
                    if (!stack.isEmpty() && stack.getItem() instanceof PortableEnergyPackItem) {
                        long accepted = PortableEnergyPackItem.receiveEnergy(stack, surplus);
                        if (accepted > 0) {
                            break;
                        }
                    }
                }
            }
        } else if (current < capacity) {
            long needed = capacity - current;
            long transferRate = Math.min(needed, 100L);
            for (int i = 0; i < player.getInventory().getContainerSize(); i++) {
                ItemStack stack = player.getInventory().getItem(i);
                if (!stack.isEmpty() && stack.getItem() instanceof PortableEnergyPackItem) {
                    long extracted = PortableEnergyPackItem.extractEnergy(stack, transferRate);
                    if (extracted > 0) {
                        suit.getEnergyStorage().receiveEnergy(extracted);
                        break;
                    }
                }
            }
        }
    }

    public static long getTotalAvailableEnergy(ServerPlayer player) {
        if (player == null) {
            return 0L;
        }
        SuitPowerComponent suit = getOrCreateSuit(player);
        long total = suit.getEnergyStorage().getStoredEnergy();
        for (int i = 0; i < player.getInventory().getContainerSize(); i++) {
            ItemStack stack = player.getInventory().getItem(i);
            if (!stack.isEmpty() && stack.getItem() instanceof PortableEnergyPackItem) {
                total += PortableEnergyPackItem.getStoredEnergy(stack);
            }
        }
        return total;
    }

    public static long drainUpToEnergy(ServerPlayer player, long maxAmount) {
        if (player == null || maxAmount <= 0L) {
            return 0L;
        }
        SuitPowerComponent suit = getOrCreateSuit(player);
        if (suit.isInfiniteEnergy()) {
            return maxAmount;
        }
        long stored = suit.getEnergyStorage().getStoredEnergy();
        long fromSuit = Math.min(stored, maxAmount);
        if (fromSuit > 0L) {
            suit.getEnergyStorage().setStoredEnergy(stored - fromSuit);
        }
        long remaining = maxAmount - fromSuit;
        long totalDrained = fromSuit;
        if (remaining > 0L) {
            for (int i = 0; i < player.getInventory().getContainerSize(); i++) {
                ItemStack stack = player.getInventory().getItem(i);
                if (!stack.isEmpty() && stack.getItem() instanceof PortableEnergyPackItem) {
                    long extracted = PortableEnergyPackItem.extractEnergy(stack, remaining);
                    totalDrained += extracted;
                    remaining -= extracted;
                    if (remaining <= 0L) {
                        break;
                    }
                }
            }
        }
        return totalDrained;
    }

    public static boolean consumePlayerEnergy(ServerPlayer player, long amount) {
        if (amount <= 0L) {
            return true;
        }
        SuitPowerComponent suit = getOrCreateSuit(player);
        if (suit.consumeEnergy(amount)) {
            return true;
        }
        long availableInSuit = suit.getEnergyStorage().getStoredEnergy();
        long neededFromPacks = amount - availableInSuit;
        long totalInPacks = 0L;
        for (int i = 0; i < player.getInventory().getContainerSize(); i++) {
            ItemStack stack = player.getInventory().getItem(i);
            if (!stack.isEmpty() && stack.getItem() instanceof PortableEnergyPackItem) {
                totalInPacks += PortableEnergyPackItem.getStoredEnergy(stack);
            }
        }
        if (availableInSuit + totalInPacks >= amount) {
            suit.getEnergyStorage().setStoredEnergy(0L);
            for (int i = 0; i < player.getInventory().getContainerSize(); i++) {
                ItemStack stack = player.getInventory().getItem(i);
                if (!stack.isEmpty() && stack.getItem() instanceof PortableEnergyPackItem) {
                    long extracted = PortableEnergyPackItem.extractEnergy(stack, neededFromPacks);
                    neededFromPacks -= extracted;
                    if (neededFromPacks <= 0L) {
                        break;
                    }
                }
            }
            return true;
        }
        return false;
    }

    private static boolean hasPropellant(ServerPlayer player) {
        for (int i = 0; i < player.getInventory().getContainerSize(); i++) {
            ItemStack stack = player.getInventory().getItem(i);
            if (!stack.isEmpty() && stack.is(SandStormItems.PROPELLANT_CARTRIDGE)) {
                return true;
            }
        }
        return false;
    }



    private static boolean consumePropellant(ServerPlayer player) {
        for (int i = 0; i < player.getInventory().getContainerSize(); i++) {
            ItemStack stack = player.getInventory().getItem(i);
            if (!stack.isEmpty() && stack.is(SandStormItems.PROPELLANT_CARTRIDGE)) {
                stack.shrink(1);
                ItemStack empty = new ItemStack(SandStormItems.EMPTY_CARTRIDGE);
                if (!player.getInventory().add(empty)) {
                    player.spawnAtLocation((ServerLevel) player.level(), empty);
                }
                return true;
            }
        }
        return false;
    }



    private static void handleJetpackFlight(ServerPlayer player) {
        if (player.isCreative() || player.isSpectator()) {
            return;
        }

        UUID uuid = player.getUUID();
        int currentFuel = PROPELLANT_TICKS_MAP.getOrDefault(uuid, 0);
        boolean hasCartridge = hasPropellant(player);

        if (currentFuel > 0 || hasCartridge) {
            if (!player.getAbilities().mayfly) {
                player.getAbilities().mayfly = true;
                player.onUpdateAbilities();
            }
        }

        if (player.getAbilities().flying) {
            if (currentFuel <= 0) {
                if (consumePropellant(player)) {
                    currentFuel = 1200;
                    PROPELLANT_TICKS_MAP.put(uuid, currentFuel);
                    player.sendSystemMessage(Component.translatable("message.sandstorm.jetpack_refueled"), true);
                    player.level().playSound(null, player.blockPosition(), SoundEvents.FIRECHARGE_USE, SoundSource.PLAYERS, 0.8f, 1.2f);
                } else {
                    player.getAbilities().flying = false;
                    player.getAbilities().mayfly = false;
                    player.onUpdateAbilities();
                    player.sendSystemMessage(Component.translatable("message.sandstorm.jetpack_out_of_fuel"), true);
                    player.level().playSound(null, player.blockPosition(), SoundEvents.LAVA_EXTINGUISH, SoundSource.PLAYERS, 0.8f, 1.0f);
                    player.addEffect(new MobEffectInstance(MobEffects.SLOW_FALLING, 100, 0, false, false, true));
                    PROPELLANT_TICKS_MAP.put(uuid, 0);
                    return;
                }
            }

            currentFuel--;
            PROPELLANT_TICKS_MAP.put(uuid, currentFuel);
            player.fallDistance = 0.0f;

            ServerLevel sLevel = (ServerLevel) player.level();
            double px = player.getX();
            double py = player.getY() + 0.2;
            double pz = player.getZ();
            sLevel.sendParticles(ParticleTypes.SOUL_FIRE_FLAME, px, py, pz, 2, 0.1, 0.05, 0.1, 0.01);
            sLevel.sendParticles(ParticleTypes.SMOKE, px, py, pz, 1, 0.05, 0.05, 0.05, 0.02);

            if (player.isSprinting()) {
                Vec3 look = player.getLookAngle();
                Vec3 motion = player.getDeltaMovement();
                player.setDeltaMovement(motion.add(look.x * 0.06, look.y * 0.04, look.z * 0.06));
                if (currentFuel > 0) {
                    currentFuel--;
                    PROPELLANT_TICKS_MAP.put(uuid, currentFuel);
                }
            }

            if (currentFuel == 200) {
                player.sendSystemMessage(Component.translatable("message.sandstorm.jetpack_fuel_low"), true);
                sLevel.playSound(null, player.blockPosition(), SoundEvents.NOTE_BLOCK_BELL.value(), SoundSource.PLAYERS, 0.8f, 1.5f);
            }
        } else {
            if (currentFuel <= 0 && !hasCartridge && player.getAbilities().mayfly) {
                player.getAbilities().mayfly = false;
                player.onUpdateAbilities();
            }
        }
    }

    private static void handleExoSuitChips(ServerPlayer player, SuitPowerComponent suit) {
        if (!suit.isFullSuitEquipped() && suit.getInstalledChips().isEmpty()) {
            return;
        }
        ServerLevel level = (ServerLevel) player.level();
        long energy = suit.getStoredEnergy();

        if (suit.hasChip(ExoSuitChipComponent.GRAVITATIONAL_MAGNET) && energy >= 5L) {
            if (player.tickCount % 10 == 0) {
                AABB magnetBox = player.getBoundingBox().inflate(8.0);
                List<ItemEntity> items = level.getEntitiesOfClass(ItemEntity.class, magnetBox);
                for (ItemEntity item : items) {
                    if (item.isAlive() && !item.hasPickUpDelay()) {
                        Vec3 dir = player.position().add(0, 0.8, 0).subtract(item.position()).normalize().scale(0.35);
                        item.setDeltaMovement(item.getDeltaMovement().add(dir));
                    }
                }
                List<ExperienceOrb> orbs = level.getEntitiesOfClass(ExperienceOrb.class, magnetBox);
                for (ExperienceOrb orb : orbs) {
                    if (orb.isAlive()) {
                        Vec3 dir = player.position().add(0, 0.5, 0).subtract(orb.position()).normalize().scale(0.3);
                        orb.setDeltaMovement(orb.getDeltaMovement().add(dir));
                    }
                }
                suit.consumeEnergy(1L);
            }
        }

        if (suit.hasChip(ExoSuitChipComponent.OSMOTIC_RECYCLER) && energy >= 20L) {
            if (player.tickCount % 60 == 0) {
                if (player.getFoodData().needsFood()) {
                    player.getFoodData().eat(1, 1.0f);
                    suit.consumeEnergy(10L);
                }
            }
        }

        if (suit.hasChip(ExoSuitChipComponent.SEISMIC_SONAR) && energy >= 10L) {
            if (player.tickCount % 40 == 0 && (player.isCrouching() || player.getY() < 50)) {
                AABB sonarBox = player.getBoundingBox().inflate(16.0);
                List<LivingEntity> nearby = level.getEntitiesOfClass(LivingEntity.class, sonarBox, e -> e != player && e.isAlive());
                for (LivingEntity e : nearby) {
                    e.addEffect(new MobEffectInstance(MobEffects.GLOWING, 35, 0, false, false));
                }
                suit.consumeEnergy(5L);
            }
        }

        if (suit.hasChip(ExoSuitChipComponent.KINETIC_DEFLECTOR) && energy >= 15L) {
            if (player.fallDistance > 3.0f) {
                player.fallDistance = Math.max(0.0f, player.fallDistance - 2.5f);
                suit.consumeEnergy(15L);
            }
        }

        if (suit.hasChip(ExoSuitChipComponent.GLIDER_MODULE) && energy >= 2L) {
            if (!player.onGround() && !player.isInWater() && !player.isFallFlying()) {
                Vec3 motion = player.getDeltaMovement();
                if (motion.y < -0.05) {
                    double glideY = Math.max(motion.y * 0.75, -0.08);
                    boolean isThermal = level.getSkyDarken() < 4 && level.canSeeSky(player.blockPosition());
                    if (isThermal) {
                        glideY = Math.max(glideY, -0.02);
                    }
                    Vec3 look = player.getLookAngle();
                    double forwardSpeed = 0.04;
                    Vec3 horizontal = new Vec3(look.x * forwardSpeed, 0, look.z * forwardSpeed);
                    player.setDeltaMovement(motion.x * 0.98 + horizontal.x, glideY, motion.z * 0.98 + horizontal.z);
                    player.fallDistance = 0.0f;
                    if (player.tickCount % 20 == 0) {
                        suit.consumeEnergy(1L);
                        level.playSound(null, player.getX(), player.getY(), player.getZ(),
                                SandStormSoundEvents.SUIT_GLIDER_WHOOSH, SoundSource.PLAYERS, 0.4f, 1.0f);
                    }
                }
            }
        }
    }

    public static void removePlayer(UUID playerUuid) {
        PLAYER_SUIT_MAP.remove(playerUuid);
        LAST_SYNC_MAP.remove(playerUuid);
        PROPELLANT_TICKS_MAP.remove(playerUuid);
        THERMAL_CACHE_MAP.remove(playerUuid);
        MugenInfinityHandler.removePlayer(playerUuid);
    }
}
