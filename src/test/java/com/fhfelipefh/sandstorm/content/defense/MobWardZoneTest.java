package com.fhfelipefh.sandstorm.content.defense;

import net.minecraft.core.BlockPos;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.Level;
import org.junit.jupiter.api.Test;

import java.util.List;
import java.util.Set;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

class MobWardZoneTest {

    @Test
    void sphereZoneCoversRadius() {
        MobWardTracker.SphereZone zone = new MobWardTracker.SphereZone(new BlockPos(0, 64, 0), 16.0 * 16.0, false);
        assertTrue(zone.contains(new BlockPos(10, 64, 10)));
        assertFalse(zone.contains(new BlockPos(20, 64, 20)));
    }

    @Test
    void flatCellZoneRespectsHeightBand() {
        Set<Long> cells = Set.of(BlockPos.asLong(3, 0, 3));
        MobWardTracker.CellZone zone = new MobWardTracker.CellZone(cells, false, 60, 72, false);
        assertTrue(zone.contains(new BlockPos(3, 64, 3)));
        assertFalse(zone.contains(new BlockPos(3, 90, 3)));
        assertFalse(zone.contains(new BlockPos(4, 64, 3)));
    }

    @Test
    void hullZoneContainsInteriorOnly() {
        List<int[]> square = List.of(new int[]{0, 0}, new int[]{10, 0}, new int[]{10, 10}, new int[]{0, 10});
        MobWardTracker.HullZone zone = new MobWardTracker.HullZone(square, 60, 80, false);
        assertTrue(zone.contains(new BlockPos(5, 64, 5)));
        assertFalse(zone.contains(new BlockPos(15, 64, 5)));
        assertFalse(zone.contains(new BlockPos(5, 100, 5)));
    }

    @Test
    void trackerBlocksOnlyMatchingMobKinds() {
        MobWardTracker.clearAll();
        MobWardTracker.SphereZone emp = new MobWardTracker.SphereZone(new BlockPos(0, 64, 0), 100.0, true);
        ResourceKey<Level> dimension = Level.OVERWORLD;
        MobWardTracker.register(dimension, new BlockPos(0, 64, 0), emp);
        assertTrue(MobWardTracker.blocksSpawn(dimension, new BlockPos(2, 64, 2), true));
        assertFalse(MobWardTracker.blocksSpawn(dimension, new BlockPos(2, 64, 2), false));
        MobWardTracker.unregister(dimension, new BlockPos(0, 64, 0));
        assertFalse(MobWardTracker.blocksSpawn(dimension, new BlockPos(2, 64, 2), true));
    }

    @Test
    void onlyEmpNetIsElectronicOnly() {
        for (MobWardType type : MobWardType.values()) {
            assertEquals(type == MobWardType.EMP_NET, type.electronicOnly());
        }
    }
}
