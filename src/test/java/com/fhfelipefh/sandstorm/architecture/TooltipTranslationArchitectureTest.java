package com.fhfelipefh.sandstorm.architecture;

import org.junit.jupiter.api.Assertions;
import org.junit.jupiter.api.Test;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Stream;

class TooltipTranslationArchitectureTest {
    private static final Pattern TOOLTIP_KEY = Pattern.compile("\"(tooltip\\.sandstorm\\.[a-z0-9_.]*[a-z0-9])\"");

    @Test
    void everyLiteralTooltipKeyIsTranslatedInEveryLanguage() throws IOException {
        Set<String> keys = new TreeSet<>();
        try (Stream<Path> sources = Files.walk(Path.of("src/main/java"))) {
            for (Path source : sources.filter(path -> path.toString().endsWith(".java")).toList()) {
                Matcher matcher = TOOLTIP_KEY.matcher(Files.readString(source, StandardCharsets.UTF_8));
                while (matcher.find()) {
                    keys.add(matcher.group(1));
                }
            }
        }
        List<String> missing = new ArrayList<>();
        for (String language : List.of("en_us", "es_es", "pt_br")) {
            String translations = Files.readString(Path.of("src/main/resources/assets/sandstorm/lang", language + ".json"), StandardCharsets.UTF_8);
            keys.stream()
                    .filter(key -> !translations.contains("\"" + key + "\""))
                    .forEach(key -> missing.add(language + ": " + key));
        }
        Assertions.assertEquals(List.of(), missing);
    }
}
