package com.fhfelipefh.sandstorm.content.defense;

public enum MobWardType {
    SONIC_WALL("sonic_wall_emitter", 12, 20, false),
    EXCLUSION_BEACON("exclusion_beacon", 8, 16, false),
    PRESSURE_DOME("pressure_dome_emitter", 14, 12, false),
    SALT_IRON_FENCE("salt_iron_fence_emitter", 6, 28, false),
    IONIC_PERIMETER("ionic_perimeter_post", 7, 24, false),
    EMP_NET("emp_net_emitter", 16, 14, true);

    private final String path;
    private final int upkeepPerTick;
    private final int range;
    private final boolean electronicOnly;

    MobWardType(String path, int upkeepPerTick, int range, boolean electronicOnly) {
        this.path = path;
        this.upkeepPerTick = upkeepPerTick;
        this.range = range;
        this.electronicOnly = electronicOnly;
    }

    public String path() {
        return path;
    }

    public int upkeepPerTick() {
        return upkeepPerTick;
    }

    public int range() {
        return range;
    }

    public boolean electronicOnly() {
        return electronicOnly;
    }
}
