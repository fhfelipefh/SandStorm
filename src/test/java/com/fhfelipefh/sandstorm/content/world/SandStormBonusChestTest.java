package com.fhfelipefh.sandstorm.content.world;

import com.fhfelipefh.sandstorm.core.SandStormMod;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.block.Block;
import org.junit.jupiter.api.Test;

import java.io.FileReader;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

class SandStormBonusChestTest {

    private static final Path BONUS_CHEST_LOOT_TABLE_PATH =
            Path.of("src", "main", "resources", "data", "sandstorm", "loot_table", "chests", "spawn_bonus_chest.json");
    private static final Path ITEMS_SOURCE_PATH =
            Path.of("src", "main", "java", "com", "fhfelipefh", "sandstorm", "content", "item", "SandStormItems.java");
    private static final Path BLOCKS_SOURCE_PATH =
            Path.of("src", "main", "java", "com", "fhfelipefh", "sandstorm", "content", "block", "SandStormBlocks.java");

    @Test
    void shouldHaveSpawnBonusChestResourceKey() {
        assertNotNull(SandStormLootTables.SPAWN_BONUS_CHEST);
        assertEquals(Registries.LOOT_TABLE, SandStormLootTables.SPAWN_BONUS_CHEST.registryKey());
        assertEquals("sandstorm", SandStormLootTables.SPAWN_BONUS_CHEST.identifier().getNamespace());
        assertEquals("chests/spawn_bonus_chest", SandStormLootTables.SPAWN_BONUS_CHEST.identifier().getPath());
    }

    @Test
    void bonusChestLootTableMustPhysicallyExist() {
        assertTrue(Files.exists(BONUS_CHEST_LOOT_TABLE_PATH), "Bonus chest loot table must exist");
    }

    @Test
    void bonusChestMustOnlyContainSandStormModItemsAndNoVanillaItems() throws IOException {
        assertTrue(Files.exists(BONUS_CHEST_LOOT_TABLE_PATH));
        String itemsContent = Files.readString(ITEMS_SOURCE_PATH);
        String blocksContent = Files.readString(BLOCKS_SOURCE_PATH);

        try (FileReader reader = new FileReader(BONUS_CHEST_LOOT_TABLE_PATH.toFile())) {
            JsonObject json = JsonParser.parseReader(reader).getAsJsonObject();
            assertEquals("minecraft:chest", json.get("type").getAsString());
            assertTrue(json.has("pools"));
            JsonArray pools = json.getAsJsonArray("pools");
            assertFalse(pools.isEmpty());

            int totalEntries = 0;
            for (JsonElement poolElem : pools) {
                JsonObject pool = poolElem.getAsJsonObject();
                assertTrue(pool.has("entries"));
                JsonArray entries = pool.getAsJsonArray("entries");
                for (JsonElement entryElem : entries) {
                    JsonObject entry = entryElem.getAsJsonObject();
                    String itemName = entry.get("name").getAsString();
                    assertTrue(
                            itemName.startsWith("sandstorm:"),
                            "Bonus chest must only contain SandStorm mod items, found: " + itemName
                    );
                    assertFalse(
                            itemName.startsWith("minecraft:"),
                            "Bonus chest must never contain vanilla items: " + itemName
                    );
                    Identifier id = Identifier.parse(itemName);
                    assertTrue(
                            itemsContent.contains("\"" + id.getPath() + "\"") || blocksContent.contains("\"" + id.getPath() + "\""),
                            "Item in bonus chest loot table must be registered in SandStorm: " + itemName
                    );
                    totalEntries++;
                }
            }
            assertTrue(totalEntries >= 10, "Bonus chest loot table must provide diverse survival starter pool");
        }
    }

    @Test
    void bonusChestMustBeLocatedInsideSpaceshipCabin() {
        BlockPos cabinSpawn = new BlockPos(0, 75, 4);
        BlockPos cratePos = SpaceshipLandingManager.getBonusChestPos(cabinSpawn);

        assertEquals(new BlockPos(2, 75, 7), cratePos);
        assertTrue(cratePos.getY() == cabinSpawn.getY(), "Bonus chest must sit on the cabin floor at player eye/foot level");
        assertTrue(cratePos.getX() > cabinSpawn.getX(), "Bonus chest must sit on the starboard counter in the cabin");
    }

    @Test
    void shouldToggleBonusChestRequestedState() {
        SpaceshipLandingManager.setBonusChestRequested(false);
        assertFalse(SpaceshipLandingManager.isBonusChestRequested());

        SpaceshipLandingManager.setBonusChestRequested(true);
        assertTrue(SpaceshipLandingManager.isBonusChestRequested());
        assertTrue(SpaceshipLandingManager.isBonusChestEnabled(null));

        SpaceshipLandingManager.setBonusChestRequested(false);
    }

    @Test
    void bonusChestMixinMustBeRegisteredInSandstormMixinsJson() throws IOException {
        Path mixinConfig = Path.of("src", "main", "resources", "sandstorm.mixins.json");
        assertTrue(Files.exists(mixinConfig));
        String content = Files.readString(mixinConfig);
        assertTrue(content.contains("BonusChestFeatureMixin"), "sandstorm.mixins.json must register BonusChestFeatureMixin");

        Path mixinJava = Path.of("src", "main", "java", "com", "fhfelipefh", "sandstorm", "mixin", "BonusChestFeatureMixin.java");
        assertTrue(Files.exists(mixinJava), "BonusChestFeatureMixin.java must physically exist");
    }

    @Test
    void sandstoneCrateMustBeRegisteredInSandStormBlocks() throws IOException {
        ResourceKey<Block> key = ResourceKey.create(Registries.BLOCK, SandStormMod.id("sandstone_crate"));
        assertEquals("sandstone_crate", key.identifier().getPath());

        String blocksContent = Files.readString(BLOCKS_SOURCE_PATH);
        assertTrue(blocksContent.contains("\"sandstone_crate\""));
    }
}
