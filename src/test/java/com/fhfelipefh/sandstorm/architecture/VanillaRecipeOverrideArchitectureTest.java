package com.fhfelipefh.sandstorm.architecture;

import org.junit.jupiter.api.Test;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

import static org.junit.jupiter.api.Assertions.assertTrue;

class VanillaRecipeOverrideArchitectureTest {

    private static final Path OVERRIDES_DIR = Path.of("src", "main", "resources", "data", "minecraft", "recipe");

    @Test
    void vanillaToolPatternsStayOverridden() {
        for (String material : List.of("wooden", "stone", "iron", "golden", "diamond", "netherite")) {
            for (String tool : List.of("sword", "pickaxe", "axe", "hoe")) {
                String recipe = material + "_" + tool + ".json";
                assertTrue(Files.exists(OVERRIDES_DIR.resolve(recipe)), "Vanilla tool pattern must stay disabled: " + recipe);
            }
        }
    }
}
