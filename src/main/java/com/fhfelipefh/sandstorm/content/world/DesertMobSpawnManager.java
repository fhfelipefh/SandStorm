package com.fhfelipefh.sandstorm.content.world;

import com.fhfelipefh.sandstorm.content.block.SandStormBlocks;
import com.fhfelipefh.sandstorm.content.defense.AcousticDefenseTracker;
import com.fhfelipefh.sandstorm.content.defense.MobWardTracker;
import com.fhfelipefh.sandstorm.content.defense.KineticShieldTracker;
import com.fhfelipefh.sandstorm.content.entity.CrawlerDroneEntity;
import com.fhfelipefh.sandstorm.content.entity.CyberHoundEntity;
import com.fhfelipefh.sandstorm.content.entity.CyberMoleEntity;
import com.fhfelipefh.sandstorm.content.entity.CyberSteedEntity;
import com.fhfelipefh.sandstorm.content.entity.DeactivatableAndroid;
import com.fhfelipefh.sandstorm.content.entity.DerelictAutomatonEntity;
import com.fhfelipefh.sandstorm.content.entity.LaborerUnitEntity;
import com.fhfelipefh.sandstorm.content.entity.SandStormEntities;
import com.fhfelipefh.sandstorm.content.entity.ScavengerVultureEntity;
import com.fhfelipefh.sandstorm.content.entity.ScoutDroneEntity;
import com.fhfelipefh.sandstorm.content.entity.ScrapSentinelEntity;
import net.fabricmc.fabric.api.event.lifecycle.v1.ServerTickEvents;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.util.Mth;
import net.minecraft.util.RandomSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.biome.Biomes;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;

import java.util.List;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;

public class DesertMobSpawnManager {
    private static final ResourceKey<Biome> SULFUR_CAVES = ResourceKey.create(Registries.BIOME, Identifier.fromNamespaceAndPath("minecraft", "sulfur_caves"));
    private static final Set<BlockPos> TRACKED_VULTURE_NESTS = ConcurrentHashMap.newKeySet();
    private static int tickCounter = 0;

    public static void registerVultureNest(BlockPos pos) {
        TRACKED_VULTURE_NESTS.add(pos.immutable());
    }

    public static void unregisterVultureNest(BlockPos pos) {
        TRACKED_VULTURE_NESTS.remove(pos);
    }

    public static void clearVultureNests() {
        TRACKED_VULTURE_NESTS.clear();
    }

    public static void initialize() {
        ServerTickEvents.END_SERVER_TICK.register(DesertMobSpawnManager::handleServerTick);
    }

    public static void handleServerTick(MinecraftServer server) {
        tickCounter++;
        if (tickCounter % 50 != 0) {
            return;
        }

        for (ServerPlayer player : server.getPlayerList().getPlayers()) {
            attemptSpawnForPlayer(player);
            if (tickCounter % 150 == 0) {
                attemptSpawnVultureNestForPlayer(player);
            }
        }

        if (tickCounter % 250 == 0) {
            for (ServerLevel level : server.getAllLevels()) {
                if (SandStormWorldHelper.isSandStormWorld(level)) {
                    cleanupDistantArtificialMobs(level);
                }
            }
        }
    }

    public static void attemptSpawnForPlayer(ServerPlayer player) {
        if (!player.isAlive() || player.isSpectator()) {
            return;
        }
        ServerLevel level = player.level();
        if (!SandStormWorldHelper.isSandStormWorld(level) || level.dimension() != Level.OVERWORLD) {
            return;
        }
        if (KineticShieldTracker.isInsideShield(level.dimension(), player.blockPosition())) {
            return;
        }
        if (AcousticDefenseTracker.isInsideAcousticDamping(level.dimension(), player.blockPosition())) {
            return;
        }

        AABB localBounds = player.getBoundingBox().inflate(64.0);
        List<PathfinderMob> nearbyMobs = level.getEntitiesOfClass(
                PathfinderMob.class,
                localBounds,
                DesertMobSpawnManager::isArtificialMob
        );
        if (nearbyMobs.size() >= 10) {
            return;
        }

        RandomSource random = level.getRandom();
        for (int attempt = 0; attempt < 12; attempt++) {
            double distance = 24.0 + random.nextDouble() * 32.0;
            double baseHeading = Math.toRadians(player.getYRot() + 180.0f);
            double angle = baseHeading + (random.nextDouble() - 0.5) * Math.PI * 1.5;

            int candidateX = Mth.floor(player.getX() + Math.cos(angle) * distance);
            int candidateZ = Mth.floor(player.getZ() + Math.sin(angle) * distance);

            if (candidateX * candidateX + candidateZ * candidateZ < 256) {
                continue;
            }

            int surfaceY = level.getHeight(Heightmap.Types.MOTION_BLOCKING, candidateX, candidateZ);
            boolean isUnderground = player.getBlockY() < surfaceY - 8;

            BlockPos targetPos;
            boolean deactivatedRoll = random.nextInt(5) == 0;

            if (isUnderground) {
                targetPos = findSubterraneanSpawnPos(level, candidateX, candidateZ, player.getBlockY(), random);
                if (targetPos == null) {
                    continue;
                }
            } else {
                boolean undergroundRoll = random.nextInt(10) == 0;
                if (undergroundRoll) {
                    targetPos = findSubterraneanSpawnPos(level, candidateX, candidateZ, surfaceY, random);
                    if (targetPos == null) {
                        targetPos = new BlockPos(candidateX, surfaceY, candidateZ);
                    }
                } else {
                    targetPos = new BlockPos(candidateX, surfaceY, candidateZ);
                }
            }

            BlockPos groundPos = targetPos.below();
            BlockState groundState = level.getBlockState(groundPos);
            boolean validGround = isUnderground || targetPos.getY() < surfaceY - 4
                    ? isSubterraneanGround(groundState)
                    : isSpawnableGround(groundState);
            if (!validGround) {
                continue;
            }

            if (!level.getBlockState(targetPos).isAir() || !level.getBlockState(targetPos.above()).isAir()) {
                continue;
            }

            Holder<Biome> biome = level.getBiome(targetPos);
            boolean isDesertBiome = biome.is(Biomes.DESERT) || biome.is(SULFUR_CAVES);
            if (!isDesertBiome) {
                continue;
            }

            if (KineticShieldTracker.isInsideShield(level.dimension(), targetPos)) {
                continue;
            }
            if (AcousticDefenseTracker.isInsideAcousticDamping(level.dimension(), targetPos)) {
                continue;
            }

            if (MobWardTracker.blocksSpawn(level.dimension(), targetPos, true)) {
                continue;
            }

            if (isPositionVisibleToAnyPlayer(level, targetPos)) {
                continue;
            }

            EntityType<? extends Mob> entityType = selectArtificialMobType(random, isUnderground);
            Mob mob = entityType.create(level, EntitySpawnReason.NATURAL);
            if (mob != null) {
                mob.setPos(targetPos.getX() + 0.5, targetPos.getY(), targetPos.getZ() + 0.5);
                if (deactivatedRoll && mob instanceof DeactivatableAndroid deactivatable) {
                    deactivatable.setDeactivated(true);
                }
                mob.addTag(VanillaMonsterSuppressionHandler.ALLOWED_TAG);
                level.addFreshEntity(mob);
                break;
            }
        }
    }

    public static boolean isPositionVisibleToAnyPlayer(ServerLevel level, BlockPos pos) {
        Vec3 targetCenter = new Vec3(pos.getX() + 0.5, pos.getY() + 1.0, pos.getZ() + 0.5);
        for (ServerPlayer player : level.players()) {
            if (!player.isAlive() || player.isSpectator()) {
                continue;
            }
            double distSq = player.distanceToSqr(targetCenter);
            if (distSq < 256.0) {
                return true;
            }
            if (distSq > 6400.0) {
                continue;
            }

            Vec3 eyePos = player.getEyePosition();
            Vec3 toPos = targetCenter.subtract(eyePos).normalize();
            Vec3 lookAngle = player.getLookAngle();
            double dot = lookAngle.dot(toPos);

            if (dot > 0.25) {
                ClipContext clipContext = new ClipContext(
                        eyePos,
                        targetCenter,
                        ClipContext.Block.VISUAL,
                        ClipContext.Fluid.NONE,
                        player
                );
                if (level.clip(clipContext).getType() == HitResult.Type.MISS) {
                    return true;
                }
            }
        }
        return false;
    }

    public static boolean isSpawnableGround(BlockState state) {
        if (state == null || state.isAir()) {
            return false;
        }
        return state.is(Blocks.SAND)
                || state.is(Blocks.RED_SAND)
                || state.is(Blocks.SANDSTONE)
                || state.is(Blocks.RED_SANDSTONE)
                || state.is(Blocks.SUSPICIOUS_SAND)
                || state.is(Blocks.TERRACOTTA);
    }

    public static boolean isSubterraneanGround(BlockState state) {
        if (state == null || state.isAir()) {
            return false;
        }
        return state.is(Blocks.STONE)
                || state.is(Blocks.DEEPSLATE)
                || state.is(Blocks.TUFF)
                || state.is(Blocks.GRANITE)
                || state.is(Blocks.DIORITE)
                || state.is(Blocks.ANDESITE)
                || state.is(Blocks.SANDSTONE)
                || state.is(Blocks.RED_SANDSTONE)
                || state.is(Blocks.SMOOTH_SANDSTONE)
                || state.is(Blocks.DIRT)
                || state.is(Blocks.GRAVEL)
                || isSpawnableGround(state);
    }

    public static BlockPos findSubterraneanSpawnPos(ServerLevel level, int x, int z, int startY, RandomSource random) {
        int minY = Math.max(level.getMinY() + 4, startY - 32);
        int currentY = Math.min(level.getMaxY() - 4, startY + 8);
        while (currentY > minY) {
            BlockPos checkPos = new BlockPos(x, currentY, z);
            BlockPos belowPos = checkPos.below();
            if (isSubterraneanGround(level.getBlockState(belowPos))
                    && level.getBlockState(checkPos).isAir()
                    && level.getBlockState(checkPos.above()).isAir()) {
                return checkPos;
            }
            currentY--;
        }
        return null;
    }

    public static EntityType<? extends Mob> selectArtificialMobType(RandomSource random) {
        return selectArtificialMobType(random, false);
    }

    public static EntityType<? extends Mob> selectArtificialMobType(RandomSource random, boolean isUnderground) {
        if (isUnderground) {
            int roll = random.nextInt(100);
            if (roll < 3) {
                return SandStormEntities.CYBER_MOLE;
            } else if (roll < 35) {
                return SandStormEntities.DERELICT_AUTOMATON;
            } else if (roll < 65) {
                return SandStormEntities.LABORER_UNIT;
            } else if (roll < 85) {
                return SandStormEntities.CYBER_HOUND;
            } else if (roll < 95) {
                return SandStormEntities.CRAWLER_DRONE;
            } else {
                return SandStormEntities.SCRAP_SENTINEL;
            }
        }
        int roll = random.nextInt(100);
        if (roll < 30) {
            return SandStormEntities.DERELICT_AUTOMATON;
        } else if (roll < 55) {
            return SandStormEntities.LABORER_UNIT;
        } else if (roll < 70) {
            return SandStormEntities.CYBER_STEED;
        } else if (roll < 85) {
            return SandStormEntities.CYBER_HOUND;
        } else if (roll < 91) {
            return SandStormEntities.CRAWLER_DRONE;
        } else if (roll < 96) {
            return SandStormEntities.SCRAP_SENTINEL;
        } else {
            return SandStormEntities.SCOUT_DRONE;
        }
    }

    public static boolean isArtificialMob(Entity entity) {
        return entity instanceof DerelictAutomatonEntity
                || entity instanceof CyberHoundEntity
                || entity instanceof CyberMoleEntity
                || entity instanceof CyberSteedEntity
                || entity instanceof LaborerUnitEntity
                || entity instanceof ScoutDroneEntity
                || entity instanceof CrawlerDroneEntity
                || entity instanceof ScrapSentinelEntity;
    }

    public static void cleanupDistantArtificialMobs(ServerLevel level) {
        if (level.dimension() != Level.OVERWORLD) {
            return;
        }
        List<ServerPlayer> players = level.players();
        if (players.isEmpty()) {
            return;
        }
        for (Entity entity : level.getAllEntities()) {
            if (entity instanceof PathfinderMob mob && isArtificialMob(mob)) {
                if (mob.hasCustomName() || mob.isPersistenceRequired()) {
                    continue;
                }
                if (mob instanceof CyberHoundEntity hound && hound.isTame()) {
                    continue;
                }
                if (mob instanceof CyberMoleEntity mole && mole.isTame()) {
                    continue;
                }
                if (mob instanceof CyberSteedEntity steed && steed.isTame()) {
                    continue;
                }
                boolean nearAnyPlayer = false;
                for (ServerPlayer player : players) {
                    if (player.distanceToSqr(mob) <= 65536.0) {
                        nearAnyPlayer = true;
                        break;
                    }
                }
                if (!nearAnyPlayer) {
                    mob.discard();
                }
            }
        }
    }

    public static void attemptSpawnVultureNestForPlayer(ServerPlayer player) {
        if (!player.isAlive() || player.isSpectator()) {
            return;
        }
        ServerLevel level = player.level();
        if (!SandStormWorldHelper.isSandStormWorld(level) || level.dimension() != Level.OVERWORLD) {
            return;
        }
        if (KineticShieldTracker.isInsideShield(level.dimension(), player.blockPosition())) {
            return;
        }
        if (AcousticDefenseTracker.isInsideAcousticDamping(level.dimension(), player.blockPosition())) {
            return;
        }

        RandomSource random = level.getRandom();
        for (int attempt = 0; attempt < 8; attempt++) {
            int rx = player.getBlockX() + (random.nextInt(65) - 32);
            int rz = player.getBlockZ() + (random.nextInt(65) - 32);
            BlockPos probe = new BlockPos(rx, 0, rz);
            if (!level.isLoaded(probe)) {
                continue;
            }

            int surfaceY = level.getHeight(Heightmap.Types.MOTION_BLOCKING, rx, rz);
            if (surfaceY < 72) {
                continue;
            }

            BlockPos nestPos = new BlockPos(rx, surfaceY, rz);
            if (MobWardTracker.blocksSpawn(level.dimension(), nestPos, false)) {
                continue;
            }
            if (!level.getBlockState(nestPos).isAir() || !level.canSeeSky(nestPos)) {
                continue;
            }

            BlockPos groundPos = nestPos.below();
            BlockState groundState = level.getBlockState(groundPos);
            if (!groundState.isSolid() || groundState.is(SandStormBlocks.VULTURE_NEST)) {
                continue;
            }

            Holder<Biome> biome = level.getBiome(nestPos);
            if (!biome.is(Biomes.DESERT) && !biome.is(SULFUR_CAVES)) {
                continue;
            }

            double radiusSq = 36.0 * 36.0;
            boolean nestNearby = false;
            for (BlockPos existingPos : TRACKED_VULTURE_NESTS) {
                if (existingPos.distSqr(nestPos) <= radiusSq) {
                    nestNearby = true;
                    break;
                }
            }
            if (nestNearby) {
                continue;
            }

            level.setBlock(nestPos, SandStormBlocks.VULTURE_NEST.defaultBlockState(), 3);
            registerVultureNest(nestPos);

            if (random.nextFloat() < 0.40f) {
                ScavengerVultureEntity vulture = SandStormEntities.SCAVENGER_VULTURE.create(level, EntitySpawnReason.EVENT);
                if (vulture != null) {
                    vulture.setPos(nestPos.getX() + 0.5, nestPos.getY() + 1.0, nestPos.getZ() + 0.5);
                    vulture.setVultureState(ScavengerVultureEntity.STATE_CIRCLING);
                    level.addFreshEntity(vulture);
                }
            }
            break;
        }
    }
}
