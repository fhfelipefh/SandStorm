package com.fhfelipefh.sandstorm.content.world;

import com.fhfelipefh.sandstorm.core.SandStormMod;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.storage.loot.LootTable;

public final class SandStormLootTables {

    public static final ResourceKey<LootTable> SPAWN_BONUS_CHEST =
            ResourceKey.create(Registries.LOOT_TABLE, SandStormMod.id("chests/spawn_bonus_chest"));

    private SandStormLootTables() {
    }
}
