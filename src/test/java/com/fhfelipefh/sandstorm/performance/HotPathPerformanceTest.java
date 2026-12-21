package com.fhfelipefh.sandstorm.performance;

import com.fhfelipefh.sandstorm.component.EnergyStorageComponent;
import com.fhfelipefh.sandstorm.component.SuitPowerComponent;
import com.fhfelipefh.sandstorm.content.world.ProceduralRuinsManager;
import com.fhfelipefh.sandstorm.content.world.dungeon.MountainCliffDetector;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertTrue;

class HotPathPerformanceTest {

    @Test
    void suitTickStaysCheap() {
        int ticks = 200_000;
        SuitPowerComponent suit = new SuitPowerComponent();
        suit.updateEquippedArmorCount(4);
        suit.setStoredEnergy(50_000L);
        double nanos = PerformanceHarness.measureNanosPerOp("suit.tick", ticks, () -> {
            for (int i = 0; i < ticks; i++) {
                suit.tick(i % 3 != 0, 20.0 + (i % 40), false, 0.8);
            }
            return suit.getStoredEnergy();
        });
        PerformanceHarness.assertWithinBudget("suit.tick", nanos, 5_000.0);
    }

    @Test
    void energyStorageTransferStaysCheap() {
        int ops = 500_000;
        EnergyStorageComponent source = new EnergyStorageComponent(1_000_000L, 500L);
        EnergyStorageComponent target = new EnergyStorageComponent(1_000_000L, 500L);
        source.setStoredEnergy(900_000L);
        double nanos = PerformanceHarness.measureNanosPerOp("energy.transfer", ops, () -> {
            long moved = 0;
            for (int i = 0; i < ops; i++) {
                moved += source.transferTo(target, 100L);
                moved += target.transferTo(source, 100L);
            }
            return moved;
        });
        PerformanceHarness.assertWithinBudget("energy.transfer", nanos, 2_000.0);
    }

    @Test
    void ruinChunkFilterStaysCheap() {
        int chunks = 200_000;
        long seed = 8675309L;
        double nanos = PerformanceHarness.measureNanosPerOp("ruins.chunkHashFilter", chunks, () -> {
            long candidates = 0;
            for (int i = 0; i < chunks; i++) {
                long roll = Math.abs(ProceduralRuinsManager.hash64(((long) i << 32 | (i * 31L & 0xFFFFFFFFL)) ^ seed));
                if (roll % ProceduralRuinsManager.PETRA_DUNGEON_RARITY == 0
                        || roll % ProceduralRuinsManager.BUNKER_RARITY == 0
                        || roll % ProceduralRuinsManager.OUTPOST_RARITY == 0) {
                    candidates++;
                }
            }
            return candidates;
        });
        PerformanceHarness.assertWithinBudget("ruins.chunkHashFilter", nanos, 2_000.0);
    }

    @Test
    void cliffEncasementValidationStaysCheap() {
        int ops = 20_000;
        BlockPos origin = new BlockPos(0, 70, 0);
        double nanos = PerformanceHarness.measureNanosPerOp("cliff.validateEncasement", ops, () -> {
            long accepted = 0;
            for (int i = 0; i < ops; i++) {
                Direction facing = Direction.from2DDataValue(i & 3);
                MountainCliffDetector.HeightSampler sampler = (x, z) -> 70 + ((x * 31 + z * 17) & 63);
                if (MountainCliffDetector.validateEncasement(sampler, origin.offset(i & 15, 0, i & 7), facing, 23, 27, 35, 10)) {
                    accepted++;
                }
            }
            return accepted;
        });
        PerformanceHarness.assertWithinBudget("cliff.validateEncasement", nanos, 100_000.0);
    }

    @Test
    void harnessRecordedSomething() {
        assertTrue(PerformanceHarness.sink() != Long.MIN_VALUE);
    }
}
