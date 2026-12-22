package com.fhfelipefh.sandstorm.architecture;

import org.junit.jupiter.api.Test;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;

class PrinterRecipeCoverageArchitectureTest {

    private static final Path CONTENT = Path.of("src", "main", "java", "com", "fhfelipefh", "sandstorm", "content");
    private static final Pattern OUTPUT = Pattern.compile(
            "new MachineRecipe\\(\\s*\\(\\)\\s*->\\s*new ItemStack\\(SandStorm(?:Items|Blocks)\\.([A-Z0-9_]+)");

    @Test
    void everyListedPrinterRecipeIsCraftedByThePrinterBlock() throws IOException {
        String registry = Files.readString(CONTENT.resolve(Path.of("recipe", "MachineRecipeRegistry.java")));
        String printer = Files.readString(CONTENT.resolve(Path.of("block", "entity", "Printer3DBlockEntity.java")));
        int start = registry.indexOf("private static void registerPrinter3DRecipes()");
        String listed = registry.substring(start, registry.indexOf("RECIPES.put(", start));
        List<String> outputs = new ArrayList<>();
        List<String> missing = new ArrayList<>();
        Matcher matcher = OUTPUT.matcher(listed);
        while (matcher.find()) {
            String output = matcher.group(1);
            outputs.add(output);
            if (!Pattern.compile("\\." + output + "\\b").matcher(printer).find()) {
                missing.add(output);
            }
        }
        assertFalse(outputs.isEmpty());
        assertEquals(List.of(), missing);
    }
}
