#[cfg(test)]
mod cyber_steed_sprint_mount_and_no_inventory_rules {
    use std::fs;
    use std::path::PathBuf;

    fn java_source(relative: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join("java").join(relative);
        fs::read_to_string(path).unwrap()
    }

    fn steed_source() -> String {
        java_source("com/fhfelipefh/sandstorm/content/entity/CyberSteedEntity.java")
    }

    fn mixin_source() -> String {
        java_source("com/fhfelipefh/sandstorm/mixin/AbstractHorseMixin.java")
    }

    fn window_after(content: &str, marker: &str, len: usize) -> String {
        let start = content.find(marker).unwrap_or_else(|| panic!("missing marker {marker}"));
        content[start..].chars().take(len).collect()
    }

    #[test]
    fn test_pick_radius_expands_hitbox_beyond_single_block() {
        assert!(steed_source().contains("return 1.25f;"));
    }

    #[test]
    fn test_sprint_mount_priority_in_cyber_steed_entity() {
        let block = window_after(&steed_source(), "if (!this.isVehicle() && player.isSprinting())", 650);
        assert!(block.contains("this.setOrderedToSit(false)"));
        assert!(block.contains("player.startRiding(this)"));
        assert!(block.contains("return InteractionResult.SUCCESS;"));
    }

    #[test]
    fn test_sit_stand_toggle_restricted_to_empty_hand_or_repair_tool_when_stationary() {
        let source = steed_source();
        let secondary = window_after(&source, "if (player.isSecondaryUseActive())", 250);
        assert!(secondary.contains("canToggleStandby"));
        assert!(secondary.contains("this.setOrderedToSit(!this.isOrderedToSit())"));
        assert!(!secondary.contains("cargoInventory"));
        let helper = window_after(&source, "boolean canToggleStandby(Player player, ItemStack itemStack)", 200);
        assert!(helper.contains("!player.isSprinting()"));
        assert!(helper.contains("itemStack.isEmpty() || itemStack.is(SandStormItems.REPAIR_TOOL)"));
    }

    #[test]
    fn test_sitting_cyber_steed_wakes_up_and_mounts_on_single_interaction() {
        let block = window_after(&steed_source(), "if (!this.isVehicle()) {", 650);
        assert!(block.contains("if (this.isOrderedToSit())"));
        assert!(block.contains("this.setOrderedToSit(false)"));
        assert!(block.contains("player.startRiding(this)"));
    }

    #[test]
    fn test_abstract_horse_mixin_priority_mount_when_sprinting() {
        let mixin = mixin_source();
        assert!(mixin.contains("@Inject(method = \"mobInteract\", at = @At(\"HEAD\"), cancellable = true)"));
        assert!(mixin.contains("sandstorm$priorityMountWhenRushing"));
        assert!(mixin.contains("player.isSprinting()"));
        assert!(mixin.contains("this.doPlayerRide(player)"));
        assert!(mixin.contains("cir.setReturnValue(InteractionResult.SUCCESS)"));
    }

    #[test]
    fn test_abstract_horse_mixin_suppresses_accidental_inventory_screen() {
        let mixin = mixin_source();
        assert!(mixin.contains("@Redirect("));
        assert!(mixin.contains("sandstorm$suppressInventoryScreenWhenMounting"));
        assert!(mixin.contains("if (player.isSprinting())"));
        assert!(mixin.contains("return false;"));
        assert!(mixin.contains("isEquippableInSlot(main, EquipmentSlot.BODY)"));
    }

    #[test]
    fn test_weapons_and_tools_never_hijack_mounting_for_sit_or_inventory() {
        let helper = window_after(&steed_source(), "boolean canToggleStandby(Player player, ItemStack itemStack)", 200);
        assert!(helper.contains("itemStack.isEmpty() || itemStack.is(SandStormItems.REPAIR_TOOL)"));
        assert!(mixin_source().contains("!main.isEmpty() && !horse.isEquippableInSlot(main, EquipmentSlot.BODY)"));
    }
}
