package com.fhfelipefh.sandstorm.architecture;

import com.fhfelipefh.sandstorm.component.SuitPowerComponent;
import org.junit.jupiter.api.Test;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.stream.Stream;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

class CreativeModeParityArchitectureTest {

    private static final Path HANDLER = Path.of("src", "main", "java", "com", "fhfelipefh", "sandstorm", "content", "survival", "SuitSurvivalHandler.java");
    private static final Path WEAPONS = Path.of("src", "main", "java", "com", "fhfelipefh", "sandstorm", "content", "item");

    @Test
    void creativePlayersMustHaveInfiniteSuitEnergyEveryTick() throws IOException {
        String source = Files.readString(HANDLER);
        assertTrue(source.contains("suit.setInfiniteEnergy(player.isCreative())"),
                "SuitSurvivalHandler must grant infinite suit energy to creative players on every tick");
        assertTrue(source.contains("suit.isInfiniteEnergy()"),
                "drainUpToEnergy must not drain creative players");
    }

    @Test
    void infiniteEnergySuitNeverRunsDryAndResetsOutsideCreative() {
        SuitPowerComponent suit = new SuitPowerComponent();
        suit.setInfiniteEnergy(true);
        for (int i = 0; i < 100000; i++) {
            assertTrue(suit.consumeEnergy(5000L));
        }
        assertEquals(suit.getEnergyStorage().getCapacity(), suit.getEnergyStorage().getStoredEnergy());
        suit.setInfiniteEnergy(false);
        suit.getEnergyStorage().setStoredEnergy(0L);
        assertFalse(suit.consumeEnergy(1L));
    }

    @Test
    void weaponsMustConsumeEnergyThroughSuitSoCreativeBypassApplies() throws IOException {
        try (Stream<Path> paths = Files.walk(WEAPONS)) {
            List<Path> offenders = paths.filter(p -> p.toString().endsWith(".java")).filter(p -> {
                try {
                    String src = Files.readString(p);
                    return src.contains("ENERGY_COST") && src.contains("getEnergyStorage().setStoredEnergy(");
                } catch (IOException e) {
                    throw new RuntimeException(e);
                }
            }).toList();
            assertTrue(offenders.isEmpty(), "Weapons must use suit.consumeEnergy to honor creative: " + offenders);
        }
    }

    @Test
    void creativePlayersMustNotBeHurtByWorldHazards() throws IOException {
        String source = Files.readString(HANDLER);
        assertTrue(source.contains("!player.isCreative() && !player.isSpectator() && weather.canCauseSandDamage()"),
                "Sand damage must skip creative players");
        assertTrue(source.contains("!player.isCreative() && !player.isSpectator() && player.getAbilities().mayfly"),
                "Flight reset must never strip creative flight");
    }

    @Test
    void worldPhysicsAndGenerationMustNotBeGatedByCreativeMode() throws IOException {
        Path world = Path.of("src", "main", "java", "com", "fhfelipefh", "sandstorm", "content", "world");
        try (Stream<Path> paths = Files.walk(world)) {
            List<Path> offenders = paths.filter(p -> p.toString().endsWith(".java")).filter(p -> {
                try {
                    String src = Files.readString(p);
                    return src.contains("isCreative()") && (src.contains("scheduleTick") || src.contains("ServerChunkEvents"));
                } catch (IOException e) {
                    throw new RuntimeException(e);
                }
            }).toList();
            assertTrue(offenders.isEmpty(), "World physics must run regardless of game mode: " + offenders);
        }
    }
}
