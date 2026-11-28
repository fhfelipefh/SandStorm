package com.fhfelipefh.sandstorm.content.block;

import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import net.minecraft.core.BlockPos;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.Level;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;

import java.io.FileReader;
import java.io.IOException;
import java.nio.file.Path;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

class HandCrankedGeneratorTest {

    @AfterEach
    void tearDown() {
        HandCrankedGeneratorManager.clear();
        WirelessSolarReceiverManager.clear();
    }

    @Test
    void handCrankedGeneratorManagerProvidesWptChargeWithinRadius() {
        ResourceKey<Level> dim = Level.OVERWORLD;
        BlockPos genPos = new BlockPos(0, 64, 0);

        HandCrankedGeneratorManager.registerActive(dim, genPos, 40);

        BlockPos nearPos = new BlockPos(2, 64, 2);
        long chargeNear = HandCrankedGeneratorManager.getWptChargeAt(dim, nearPos);
        assertEquals(HandCrankedGeneratorManager.TRANSFER_RATE_PER_TICK, chargeNear);

        BlockPos farPos = new BlockPos(30, 64, 30);
        long chargeFar = HandCrankedGeneratorManager.getWptChargeAt(dim, farPos);
        assertEquals(0L, chargeFar);

        HandCrankedGeneratorManager.unregisterGenerator(dim, genPos);
        assertEquals(0L, HandCrankedGeneratorManager.getWptChargeAt(dim, nearPos));
    }

    @Test
    void basicThermalGeneratorRecipeMustNotRequireCopperCoil() throws IOException {
        Path recipePath = Path.of("src", "main", "resources", "data", "sandstorm", "recipe", "basic_thermal_generator.json");
        assertTrue(recipePath.toFile().exists());

        try (FileReader reader = new FileReader(recipePath.toFile())) {
            JsonObject json = JsonParser.parseReader(reader).getAsJsonObject();
            JsonObject key = json.getAsJsonObject("key");
            for (String k : key.keySet()) {
                String item = key.get(k).getAsString();
                assertFalse(item.contains("copper_coil"), "Basic thermal generator recipe must not require 3D printed copper coil");
                assertFalse(item.contains("circuit_board"), "Basic thermal generator recipe must not require circuit board");
            }
        }
    }

    @Test
    void handCrankedGeneratorRecipeMustExistAndBeEarlyGame() throws IOException {
        Path recipePath = Path.of("src", "main", "resources", "data", "sandstorm", "recipe", "hand_cranked_generator.json");
        assertTrue(recipePath.toFile().exists());

        try (FileReader reader = new FileReader(recipePath.toFile())) {
            JsonObject json = JsonParser.parseReader(reader).getAsJsonObject();
            JsonObject key = json.getAsJsonObject("key");
            for (String k : key.keySet()) {
                String item = key.get(k).getAsString();
                assertFalse(item.contains("copper_coil"));
                assertFalse(item.contains("circuit_board"));
            }
        }
    }
}
