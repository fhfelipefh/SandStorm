package com.fhfelipefh.sandstorm.architecture;

import org.junit.jupiter.api.Test;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Set;
import java.util.stream.Collectors;
import java.util.stream.Stream;

import static org.junit.jupiter.api.Assertions.assertEquals;

class VanillaRecipeOverrideArchitectureTest {

    private static final Path OVERRIDES_DIR = Path.of("src", "main", "resources", "data", "minecraft", "recipe");

    @Test
    void onlyMagicSuppressedRecipesMayOverrideVanilla() throws IOException {
        try (Stream<Path> files = Files.list(OVERRIDES_DIR)) {
            assertEquals(
                    Set.of("anvil.json", "brewing_stand.json", "chipped_anvil.json", "damaged_anvil.json", "enchanting_table.json"),
                    files.map(path -> path.getFileName().toString()).collect(Collectors.toSet()));
        }
    }
}
