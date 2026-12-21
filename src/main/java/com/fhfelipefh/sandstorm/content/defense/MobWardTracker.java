package com.fhfelipefh.sandstorm.content.defense;

import com.fhfelipefh.sandstorm.content.world.EmpParalysisHandler;
import net.fabricmc.fabric.api.event.lifecycle.v1.ServerEntityEvents;
import net.fabricmc.fabric.api.event.lifecycle.v1.ServerLifecycleEvents;
import net.minecraft.core.BlockPos;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.monster.Enemy;
import net.minecraft.world.level.Level;

import java.util.Collection;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;

public final class MobWardTracker {
    public interface Zone {
        boolean contains(BlockPos pos);

        boolean electronicOnly();
    }

    public record SphereZone(BlockPos center, double radiusSq, boolean electronicOnly) implements Zone {
        @Override
        public boolean contains(BlockPos pos) {
            return center.distSqr(pos) <= radiusSq;
        }
    }

    public record CellZone(Set<Long> cells, boolean threeDimensional, int minY, int maxY, boolean electronicOnly) implements Zone {
        @Override
        public boolean contains(BlockPos pos) {
            if (threeDimensional) {
                return cells.contains(pos.asLong());
            }
            return pos.getY() >= minY && pos.getY() <= maxY && cells.contains(BlockPos.asLong(pos.getX(), 0, pos.getZ()));
        }
    }

    public record HullZone(List<int[]> polygon, int minY, int maxY, boolean electronicOnly) implements Zone {
        @Override
        public boolean contains(BlockPos pos) {
            if (pos.getY() < minY || pos.getY() > maxY || polygon.size() < 3) {
                return false;
            }
            for (int i = 0; i < polygon.size(); i++) {
                int[] a = polygon.get(i);
                int[] b = polygon.get((i + 1) % polygon.size());
                long cross = (long) (b[0] - a[0]) * (pos.getZ() - a[1]) - (long) (b[1] - a[1]) * (pos.getX() - a[0]);
                if (cross < 0) {
                    return false;
                }
            }
            return true;
        }
    }

    private static final Map<ResourceKey<Level>, Map<BlockPos, Zone>> ZONES = new ConcurrentHashMap<>();
    private static final Map<ResourceKey<Level>, Set<BlockPos>> IONIC_POSTS = new ConcurrentHashMap<>();

    private MobWardTracker() {
    }

    public static void initialize() {
        ServerEntityEvents.ENTITY_LOAD.register((entity, level) -> {
            if (ZONES.isEmpty() || !(entity instanceof Mob mob) || !isBlockableReason(mob.spawnReason())) {
                return;
            }
            boolean electronic = EmpParalysisHandler.isAndroidOrAutomaton(mob);
            if ((mob instanceof Enemy || electronic) && blocksSpawn(level.dimension(), mob.blockPosition(), electronic)) {
                mob.discard();
            }
        });
        ServerLifecycleEvents.SERVER_STOPPED.register(server -> clearAll());
    }

    private static boolean isBlockableReason(EntitySpawnReason reason) {
        return reason == EntitySpawnReason.NATURAL
                || reason == EntitySpawnReason.CHUNK_GENERATION
                || reason == EntitySpawnReason.SPAWNER
                || reason == EntitySpawnReason.PATROL
                || reason == EntitySpawnReason.REINFORCEMENT
                || reason == EntitySpawnReason.JOCKEY
                || reason == EntitySpawnReason.EVENT
                || reason == EntitySpawnReason.TRIAL_SPAWNER;
    }

    public static void register(ResourceKey<Level> dimension, BlockPos pos, Zone zone) {
        ZONES.computeIfAbsent(dimension, key -> new ConcurrentHashMap<>()).put(pos.immutable(), zone);
    }

    public static void unregister(ResourceKey<Level> dimension, BlockPos pos) {
        Map<BlockPos, Zone> zones = ZONES.get(dimension);
        if (zones != null) {
            zones.remove(pos);
        }
        Set<BlockPos> posts = IONIC_POSTS.get(dimension);
        if (posts != null) {
            posts.remove(pos);
        }
    }

    public static void registerIonicPost(ResourceKey<Level> dimension, BlockPos pos) {
        IONIC_POSTS.computeIfAbsent(dimension, key -> ConcurrentHashMap.newKeySet()).add(pos.immutable());
    }

    public static Collection<BlockPos> ionicPosts(ResourceKey<Level> dimension) {
        Set<BlockPos> posts = IONIC_POSTS.get(dimension);
        return posts == null ? Set.of() : posts;
    }

    public static boolean blocksSpawn(ResourceKey<Level> dimension, BlockPos pos, boolean electronic) {
        Map<BlockPos, Zone> zones = ZONES.get(dimension);
        if (zones == null || zones.isEmpty()) {
            return false;
        }
        for (Zone zone : zones.values()) {
            if ((!zone.electronicOnly() || electronic) && zone.contains(pos)) {
                return true;
            }
        }
        return false;
    }

    public static void clearAll() {
        ZONES.clear();
        IONIC_POSTS.clear();
    }
}
