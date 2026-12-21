package com.fhfelipefh.sandstorm.content.defense;

import com.fhfelipefh.sandstorm.content.block.SandStormBlocks;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockState;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.Deque;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

public final class MobWardZoneBuilder {
    private static final int MAX_FLAT_CELLS = 1600;
    private static final int MAX_VOLUME_CELLS = 3000;
    private static final int POST_LINK_DISTANCE = 24;
    private static final double SALT_WALL_RATIO = 0.6;

    private MobWardZoneBuilder() {
    }

    public static MobWardTracker.Zone build(MobWardType type, Level level, BlockPos origin) {
        return switch (type) {
            case EXCLUSION_BEACON, EMP_NET -> new MobWardTracker.SphereZone(origin, (double) type.range() * type.range(), type.electronicOnly());
            case SONIC_WALL -> floodFlat(level, origin, type.range(), false);
            case SALT_IRON_FENCE -> floodFlat(level, origin, type.range(), true);
            case PRESSURE_DOME -> floodVolume(level, origin, type.range());
            case IONIC_PERIMETER -> ionicHull(level, origin);
        };
    }

    private static boolean isBlocked(Level level, BlockPos pos) {
        BlockState state = level.getBlockState(pos);
        return !state.getCollisionShape(level, pos).isEmpty();
    }

    private static boolean isSalt(BlockState state) {
        return state.is(SandStormBlocks.SALT_BRICKS)
                || state.is(SandStormBlocks.SALT_BRICK_STAIRS)
                || state.is(SandStormBlocks.SALT_BRICK_SLAB)
                || state.is(SandStormBlocks.SALT_BRICK_WALL);
    }

    private static MobWardTracker.Zone floodFlat(Level level, BlockPos origin, int range, boolean requireSalt) {
        int y = origin.getY();
        Set<Long> cells = new HashSet<>();
        Set<Long> wallColumns = new HashSet<>();
        int saltWalls = 0;
        Deque<BlockPos> queue = new ArrayDeque<>();
        for (Direction direction : Direction.Plane.HORIZONTAL) {
            BlockPos start = new BlockPos(origin.getX() + direction.getStepX(), y, origin.getZ() + direction.getStepZ());
            if (!isBlocked(level, start) && !isBlocked(level, start.above()) && cells.add(BlockPos.asLong(start.getX(), 0, start.getZ()))) {
                queue.add(start);
            }
        }
        while (!queue.isEmpty()) {
            BlockPos current = queue.poll();
            for (Direction direction : Direction.Plane.HORIZONTAL) {
                int nx = current.getX() + direction.getStepX();
                int nz = current.getZ() + direction.getStepZ();
                if (Math.abs(nx - origin.getX()) > range || Math.abs(nz - origin.getZ()) > range) {
                    return null;
                }
                long key = BlockPos.asLong(nx, 0, nz);
                if (cells.contains(key) || wallColumns.contains(key)) {
                    continue;
                }
                BlockPos next = new BlockPos(nx, y, nz);
                if (isBlocked(level, next) || isBlocked(level, next.above())) {
                    wallColumns.add(key);
                    if (isSalt(level.getBlockState(next)) || isSalt(level.getBlockState(next.above()))) {
                        saltWalls++;
                    }
                    continue;
                }
                cells.add(key);
                if (cells.size() > MAX_FLAT_CELLS) {
                    return null;
                }
                queue.add(next);
            }
        }
        if (cells.isEmpty()) {
            return null;
        }
        if (requireSalt && saltWalls < wallColumns.size() * SALT_WALL_RATIO) {
            return null;
        }
        return new MobWardTracker.CellZone(cells, false, y - 3, y + 8, false);
    }

    private static MobWardTracker.Zone floodVolume(Level level, BlockPos origin, int range) {
        Set<Long> cells = new HashSet<>();
        Deque<BlockPos> queue = new ArrayDeque<>();
        for (Direction direction : Direction.values()) {
            BlockPos start = origin.relative(direction);
            if (!isBlocked(level, start) && cells.add(start.asLong())) {
                queue.add(start);
            }
        }
        while (!queue.isEmpty()) {
            BlockPos current = queue.poll();
            for (Direction direction : Direction.values()) {
                BlockPos next = current.relative(direction);
                if (Math.abs(next.getX() - origin.getX()) > range
                        || Math.abs(next.getY() - origin.getY()) > range
                        || Math.abs(next.getZ() - origin.getZ()) > range) {
                    return null;
                }
                if (cells.contains(next.asLong()) || isBlocked(level, next)) {
                    continue;
                }
                cells.add(next.asLong());
                if (cells.size() > MAX_VOLUME_CELLS) {
                    return null;
                }
                queue.add(next);
            }
        }
        if (cells.isEmpty()) {
            return null;
        }
        return new MobWardTracker.CellZone(cells, true, origin.getY() - range, origin.getY() + range, false);
    }

    private static MobWardTracker.Zone ionicHull(Level level, BlockPos origin) {
        List<BlockPos> cluster = new ArrayList<>();
        Set<BlockPos> visited = new HashSet<>();
        Deque<BlockPos> queue = new ArrayDeque<>();
        queue.add(origin);
        visited.add(origin);
        double linkSq = (double) POST_LINK_DISTANCE * POST_LINK_DISTANCE;
        while (!queue.isEmpty()) {
            BlockPos current = queue.poll();
            cluster.add(current);
            for (BlockPos post : MobWardTracker.ionicPosts(level.dimension())) {
                if (!visited.contains(post) && current.distSqr(post) <= linkSq) {
                    visited.add(post);
                    queue.add(post);
                }
            }
        }
        if (cluster.size() < 3) {
            return null;
        }
        List<int[]> points = new ArrayList<>();
        int minY = Integer.MAX_VALUE;
        int maxY = Integer.MIN_VALUE;
        for (BlockPos post : cluster) {
            points.add(new int[]{post.getX(), post.getZ()});
            minY = Math.min(minY, post.getY());
            maxY = Math.max(maxY, post.getY());
        }
        List<int[]> hull = convexHull(points);
        if (hull.size() < 3) {
            return null;
        }
        return new MobWardTracker.HullZone(hull, minY - 6, maxY + 12, false);
    }

    private static List<int[]> convexHull(List<int[]> points) {
        List<int[]> sorted = new ArrayList<>(points);
        sorted.sort(Comparator.<int[]>comparingInt(point -> point[0]).thenComparingInt(point -> point[1]));
        List<int[]> hull = new ArrayList<>();
        for (int pass = 0; pass < 2; pass++) {
            int start = hull.size();
            for (int[] point : sorted) {
                while (hull.size() >= start + 2 && cross(hull.get(hull.size() - 2), hull.get(hull.size() - 1), point) <= 0) {
                    hull.remove(hull.size() - 1);
                }
                hull.add(point);
            }
            hull.remove(hull.size() - 1);
            Collections.reverse(sorted);
        }
        return hull;
    }

    private static long cross(int[] a, int[] b, int[] c) {
        return (long) (b[0] - a[0]) * (c[1] - a[1]) - (long) (b[1] - a[1]) * (c[0] - a[0]);
    }
}
