package com.fhfelipefh.sandstorm.architecture;

import org.junit.jupiter.api.Test;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Stream;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

class HorizonTestNameParityArchitectureTest {

    private static final Path RUST_SOURCES = Path.of("horizon", "src");
    private static final Path JAVA_TESTS = Path.of("src", "test", "java");
    private static final Pattern RUST_MODULE = Pattern.compile("mod\\s+(\\w+_test)\\s*\\{");
    private static final Pattern RUST_TEST = Pattern.compile("#\\[test]\\s*fn\\s+(\\w+)");
    private static final Pattern JAVA_TEST = Pattern.compile("@Test\\s+void\\s+(\\w+)\\s*\\(");

    private static final Set<String> EXPECTED_COMPLETE = Set.of(
            "EnergyStorageComponentTest",
            "MountainCliffDetectorTest",
            "WaveFunctionCollapseSolverTest",
            "IrrigationSystemTest",
            "AdaptiveTextTest",
            "FlashlightFocalModelTest",
            "WirelessSolarReceiverBlockEntityTest",
            "ElectricFencePylonTest",
            "DewCondenserBlockEntityTest",
            "ProceduralRuinsManagerTest",
            "RecipeProcessorComponentTest",
            "ThermalComponentTest",
            "SuitPowerComponentTest",
            "WirelessChargerComponentTest",
            "BrackishWaterComponentTest",
            "VibrationEmitterComponentTest",
            "RadarComponentTest",
            "SeismicTrackerComponentTest",
            "SandstormWeatherComponentTest",
            "TerraformingIndexComponentTest",
            "MachineRecipeRegistryTest",
            "NumberFormatTest",
            "GameMetricsTrackerTest",
            "IonSandstormTest",
            "SandStormConfigTest",
            "SuitUpgradeTest",
            "SuitSurvivalHandlerTest",
            "DroneDockBlockTest",
            "AssemblyBayBlockTest",
            "SonicCannonItemTest",
            "HeavyPlasmaCannonTest",
            "EmpBlasterItemTest",
            "AtmosphericAnalyzerItemTest",
            "ThumperBlockTest",
            "BrackishWaterBottleItemTest",
            "PotableWaterBottleItemTest",
            "SpaceRationItemTest",
            "ThermalGeneratorTest"
    );

    @Test
    void everyRustMirrorTestShouldExistWithTheSameNameInTheJavaClass() throws IOException {
        List<String> missing = new ArrayList<>();
        for (Path rustFile : rustFiles()) {
            String source = Files.readString(rustFile).replace("\r\n", "\n");
            Matcher module = RUST_MODULE.matcher(source);
            while (module.find()) {
                String javaClass = toPascalCase(module.group(1));
                Path javaFile = findJavaTest(javaClass);
                Set<String> javaNames = javaTestNamesSnake(javaFile);
                for (String rustName : rustTestNames(moduleBody(source, module.end()))) {
                    if (!javaNames.contains(rustName)) {
                        missing.add(rustFile.getFileName() + " " + module.group(1) + "::" + rustName);
                    }
                }
            }
        }
        assertTrue(missing.isEmpty(), "Rust tests with no same-named Java test: " + missing);
    }

    @Test
    void completeMirrorsShouldCoverEveryJavaTestOfTheClass() throws IOException {
        for (String expectedClass : EXPECTED_COMPLETE) {
            Set<String> javaNames = javaTestNamesSnake(findJavaTest(expectedClass));
            Set<String> rustNames = new TreeSet<>();
            for (Path rustFile : rustFiles()) {
                String source = Files.readString(rustFile).replace("\r\n", "\n");
                Matcher module = RUST_MODULE.matcher(source);
                while (module.find()) {
                    if (toPascalCase(module.group(1)).equals(expectedClass)) {
                        rustNames.addAll(rustTestNames(moduleBody(source, module.end())));
                    }
                }
            }
            Set<String> uncovered = new TreeSet<>(javaNames);
            uncovered.removeAll(rustNames);
            assertTrue(uncovered.isEmpty(), expectedClass + " has Java tests without a Rust mirror: " + uncovered);
        }
    }

    @Test
    void snakeCaseConversionShouldBeStable() {
        assertEquals("test_printer3_d_recipes", toSnakeCase("testPrinter3DRecipes"));
        assertEquals("should_initialize_with_zero_stored_energy", toSnakeCase("shouldInitializeWithZeroStoredEnergy"));
        assertFalse(toSnakeCase("alreadysnake").contains("_"));
    }

    private static List<Path> rustFiles() throws IOException {
        try (Stream<Path> files = Files.walk(RUST_SOURCES)) {
            return files.filter(path -> path.toString().endsWith(".rs")).toList();
        }
    }

    private static Path findJavaTest(String className) throws IOException {
        try (Stream<Path> files = Files.walk(JAVA_TESTS)) {
            return files.filter(path -> path.getFileName().toString().equals(className + ".java"))
                    .findFirst()
                    .orElseThrow(() -> new AssertionError("No Java test class named " + className));
        }
    }

    private static Set<String> javaTestNamesSnake(Path javaFile) throws IOException {
        Matcher matcher = JAVA_TEST.matcher(Files.readString(javaFile));
        Set<String> names = new TreeSet<>();
        while (matcher.find()) {
            names.add(toSnakeCase(matcher.group(1)));
        }
        return names;
    }

    private static String moduleBody(String source, int bodyStart) {
        int depth = 1;
        int index = bodyStart;
        while (index < source.length() && depth > 0) {
            char character = source.charAt(index);
            if (character == '{') {
                depth++;
            } else if (character == '}') {
                depth--;
            }
            index++;
        }
        return source.substring(bodyStart, index);
    }

    private static List<String> rustTestNames(String moduleBody) {
        Matcher matcher = RUST_TEST.matcher(moduleBody);
        List<String> names = new ArrayList<>();
        while (matcher.find()) {
            names.add(matcher.group(1));
        }
        return names;
    }

    private static String toSnakeCase(String camel) {
        StringBuilder builder = new StringBuilder();
        for (char character : camel.toCharArray()) {
            if (Character.isUpperCase(character)) {
                builder.append('_').append(Character.toLowerCase(character));
            } else {
                builder.append(character);
            }
        }
        return builder.toString();
    }

    private static String toPascalCase(String snake) {
        StringBuilder builder = new StringBuilder();
        for (String part : snake.split("_")) {
            builder.append(Character.toUpperCase(part.charAt(0))).append(part.substring(1));
        }
        return builder.toString();
    }
}
