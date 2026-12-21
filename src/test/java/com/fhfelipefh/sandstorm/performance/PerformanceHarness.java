package com.fhfelipefh.sandstorm.performance;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Locale;
import java.util.Map;
import java.util.TreeMap;
import java.util.function.LongSupplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

final class PerformanceHarness {
    private static final Path REPORT = Path.of("build", "performance", "report.json");
    private static final Path BASELINE = Path.of("src", "test", "resources", "performance", "baseline.json");
    private static final Pattern ENTRY = Pattern.compile("\"([^\"]+)\"\\s*:\\s*([0-9.]+)");
    private static final double STRICT_TOLERANCE = 2.0;
    private static final Map<String, Double> RESULTS = new TreeMap<>();
    private static long sink;

    private PerformanceHarness() {}

    static double measureNanosPerOp(String name, int opsPerRun, LongSupplier operation) {
        for (int warmup = 0; warmup < 5; warmup++) {
            sink += operation.getAsLong();
        }
        double[] samples = new double[9];
        for (int run = 0; run < samples.length; run++) {
            long start = System.nanoTime();
            sink += operation.getAsLong();
            samples[run] = (double) (System.nanoTime() - start) / opsPerRun;
        }
        Arrays.sort(samples);
        double median = samples[samples.length / 2];
        synchronized (RESULTS) {
            RESULTS.put(name, median);
            writeReport();
        }
        System.out.printf("[perf] %-40s %,12.1f ns/op%n", name, median);
        return median;
    }

    static void assertWithinBudget(String name, double nanosPerOp, double budgetNanos) {
        if (nanosPerOp > budgetNanos) {
            throw new AssertionError(name + " took " + nanosPerOp + " ns/op, budget is " + budgetNanos);
        }
        if (System.getenv("SANDSTORM_PERF_STRICT") != null) {
            Double baseline = readBaseline().get(name);
            if (baseline != null && nanosPerOp > baseline * STRICT_TOLERANCE) {
                throw new AssertionError(name + " regressed: " + nanosPerOp + " ns/op vs baseline " + baseline);
            }
        }
    }

    static long sink() {
        return sink;
    }

    private static Map<String, Double> readBaseline() {
        Map<String, Double> baseline = new TreeMap<>();
        if (!Files.exists(BASELINE)) {
            return baseline;
        }
        try {
            Matcher matcher = ENTRY.matcher(Files.readString(BASELINE));
            while (matcher.find()) {
                baseline.put(matcher.group(1), Double.parseDouble(matcher.group(2)));
            }
        } catch (IOException exception) {
            throw new IllegalStateException(exception);
        }
        return baseline;
    }

    private static void writeReport() {
        StringBuilder json = new StringBuilder("{\n");
        RESULTS.forEach((key, value) -> json.append("  \"").append(key).append("\": ").append(String.format(Locale.ROOT, "%.1f", value)).append(",\n"));
        if (json.length() > 2) {
            json.setLength(json.length() - 2);
            json.append('\n');
        }
        json.append("}\n");
        try {
            Files.createDirectories(REPORT.getParent());
            Files.writeString(REPORT, json.toString());
            if (System.getenv("SANDSTORM_PERF_UPDATE") != null) {
                Files.createDirectories(BASELINE.getParent());
                Files.writeString(BASELINE, json.toString());
            }
        } catch (IOException exception) {
            throw new IllegalStateException(exception);
        }
    }
}
