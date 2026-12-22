package com.fhfelipefh.sandstorm.content.block.entity;

import com.fhfelipefh.sandstorm.content.block.SandStormBlocks;
import com.fhfelipefh.sandstorm.content.gui.Printer3DMenu;
import com.fhfelipefh.sandstorm.content.item.SandStormItems;
import com.fhfelipefh.sandstorm.content.sound.SandStormSoundEvents;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.Container;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockState;

public class Printer3DBlockEntity extends BaseMachineBlockEntity {
    private static final int[] SLOTS_TOP = new int[]{0, 1, 3};
    private static final int[] SLOTS_BOTTOM = new int[]{2, 3};
    private static final int[] SLOTS_SIDES = new int[]{1, 0, 3, 2};

    public Printer3DBlockEntity(BlockPos pos, BlockState state) {
        this(SandStormBlocks.PRINTER_3D_BE, pos, state);
    }

    public Printer3DBlockEntity(BlockEntityType<?> type, BlockPos pos, BlockState state) {
        super(type, pos, state, 4, 100);
    }

    @Override
    protected boolean canProcess() {
        ItemStack in0 = items.get(0);
        ItemStack in1 = items.get(1);
        Item assembled = assemblyResult(in0, in1);
        if (assembled != null) {
            ItemStack out = items.get(2);
            return out.isEmpty() || (out.is(assembled) && out.getCount() < out.getMaxStackSize());
        }
        if (in0.is(SandStormItems.SILICON_WAFER)) {
            if (!in1.is(SandStormItems.RAW_SILICON) && !in1.is(SandStormItems.SCRAP_METAL)) {
                return false;
            }
            ItemStack out = items.get(2);
            if (out.isEmpty()) {
                return true;
            }
            return out.is(SandStormItems.CIRCUIT_BOARD) && out.getCount() < out.getMaxStackSize();
        }
        if (in0.is(SandStormItems.CIRCUIT_BOARD)) {
            if (!in1.is(SandStormItems.NANO_ACTUATOR)) {
                return false;
            }
            ItemStack out = items.get(2);
            return out.isEmpty();
        }
        if (in0.is(SandStormItems.RAW_SILICON)) {
            if (!in1.is(SandStormItems.RAW_SILICON)) {
                return false;
            }
            ItemStack out = items.get(2);
            if (out.isEmpty()) {
                return true;
            }
            return out.is(SandStormItems.ELECTRIC_COMPONENT) && out.getCount() < out.getMaxStackSize();
        }
        if (in0.is(SandStormItems.TITANIUM_CHITIN_COMPOSITE)) {
            if (!in1.is(SandStormItems.PRESSURE_SEAL)) {
                return false;
            }
            ItemStack out = items.get(2);
            return out.isEmpty();
        }
        if (in0.is(Items.GLASS) || in0.is(Items.GLASS_PANE)) {
            if (!in1.isEmpty() && !in1.is(Items.GLASS) && !in1.is(Items.GLASS_PANE)) {
                return false;
            }
            ItemStack out = items.get(2);
            if (out.isEmpty()) {
                return true;
            }
            int yield = in1.isEmpty() ? 1 : 2;
            return out.is(SandStormItems.FIBERGLASS) && out.getCount() + yield <= out.getMaxStackSize();
        }
        if (in0.is(SandStormItems.FIBERGLASS)) {
            if (in1.is(SandStormItems.NANO_ACTUATOR)) {
                ItemStack out = items.get(2);
                return out.isEmpty() || (out.is(SandStormItems.FIBERGLASS_TURBINE_BLADE) && out.getCount() < out.getMaxStackSize());
            }
            if (in1.is(SandStormItems.FIBERGLASS)) {
                ItemStack out = items.get(2);
                return out.isEmpty() || (out.is(SandStormBlocks.FIBERGLASS_CORRUGATED_SHEET.asItem()) && out.getCount() + 2 <= out.getMaxStackSize());
            }
            return false;
        }
        if ((in0.is(Items.COPPER_INGOT) && (in1.is(SandStormItems.SCRAP_METAL) || in1.is(SandStormItems.RAW_SILICON)))
                || ((in0.is(SandStormItems.SCRAP_METAL) || in0.is(SandStormItems.RAW_SILICON)) && in1.is(Items.COPPER_INGOT))) {
            ItemStack out = items.get(2);
            return out.isEmpty() || (out.is(SandStormItems.COPPER_COIL) && out.getCount() < out.getMaxStackSize());
        }
        return false;
    }

    @Override
    protected void processRecipe() {
        if (!canProcess()) {
            return;
        }
        ItemStack in0 = items.get(0);
        ItemStack in1 = items.get(1);
        Item assembled = assemblyResult(in0, in1);
        if (assembled != null) {
            in0.shrink(1);
            in1.shrink(1);
            ItemStack out = items.get(2);
            if (out.isEmpty()) {
                items.set(2, new ItemStack(assembled));
            } else {
                out.grow(1);
            }
        } else if (in0.is(SandStormItems.SILICON_WAFER)) {
            in0.shrink(1);
            in1.shrink(1);
            ItemStack out = items.get(2);
            if (out.isEmpty()) {
                items.set(2, new ItemStack(SandStormItems.CIRCUIT_BOARD));
            } else {
                out.grow(1);
            }
        } else if (in0.is(SandStormItems.CIRCUIT_BOARD)) {
            in0.shrink(1);
            in1.shrink(1);
            items.set(2, new ItemStack(SandStormItems.PLASMA_RIFLE));
        } else if (in0.is(SandStormItems.RAW_SILICON)) {
            in0.shrink(1);
            in1.shrink(1);
            ItemStack out = items.get(2);
            if (out.isEmpty()) {
                items.set(2, new ItemStack(SandStormItems.ELECTRIC_COMPONENT));
            } else {
                out.grow(1);
            }
        } else if (in0.is(SandStormItems.TITANIUM_CHITIN_COMPOSITE)) {
            in0.shrink(1);
            in1.shrink(1);
            items.set(2, new ItemStack(SandStormItems.HYPO_INJECTOR));
        } else if (in0.is(Items.GLASS) || in0.is(Items.GLASS_PANE)) {
            in0.shrink(1);
            int yield = 1;
            if (in1.is(Items.GLASS) || in1.is(Items.GLASS_PANE)) {
                in1.shrink(1);
                yield = 2;
            }
            ItemStack out = items.get(2);
            if (out.isEmpty()) {
                items.set(2, new ItemStack(SandStormItems.FIBERGLASS, yield));
            } else {
                out.grow(yield);
            }
        } else if (in0.is(SandStormItems.FIBERGLASS)) {
            if (in1.is(SandStormItems.NANO_ACTUATOR)) {
                in0.shrink(1);
                in1.shrink(1);
                ItemStack out = items.get(2);
                if (out.isEmpty()) {
                    items.set(2, new ItemStack(SandStormItems.FIBERGLASS_TURBINE_BLADE));
                } else {
                    out.grow(1);
                }
            } else if (in1.is(SandStormItems.FIBERGLASS)) {
                in0.shrink(1);
                in1.shrink(1);
                ItemStack out = items.get(2);
                if (out.isEmpty()) {
                    items.set(2, new ItemStack(SandStormBlocks.FIBERGLASS_CORRUGATED_SHEET, 2));
                } else {
                    out.grow(2);
                }
            }
        } else if ((in0.is(Items.COPPER_INGOT) && (in1.is(SandStormItems.SCRAP_METAL) || in1.is(SandStormItems.RAW_SILICON)))
                || ((in0.is(SandStormItems.SCRAP_METAL) || in0.is(SandStormItems.RAW_SILICON)) && in1.is(Items.COPPER_INGOT))) {
            in0.shrink(1);
            in1.shrink(1);
            ItemStack out = items.get(2);
            if (out.isEmpty()) {
                items.set(2, new ItemStack(SandStormItems.COPPER_COIL));
            } else {
                out.grow(1);
            }
        }
    }

    private static Item assemblyResult(ItemStack base, ItemStack part) {
        if (base.is(SandStormItems.CIRCUIT_BOARD) && part.is(SandStormItems.SILICON_WAFER)) {
            return SandStormItems.FIELD_PROBE;
        }
        if (base.is(SandStormItems.SILICON_WAFER) && part.is(SandStormItems.ELECTRIC_COMPONENT)) {
            return SandStormItems.GEOLOGICAL_SCANNER;
        }
        if (!base.is(SandStormItems.SCRAP_METAL)) {
            return null;
        }
        if (part.is(SandStormItems.ELECTRIC_COMPONENT)) {
            return SandStormItems.REPAIR_TOOL;
        }
        if (part.is(SandStormItems.SCRAP_METAL)) {
            return SandStormItems.STRUCTURAL_PLATE;
        }
        if (part.is(SandStormItems.SILICON_WAFER)) {
            return SandStormItems.CIRCUIT_MOUNT;
        }
        return part.is(SandStormItems.MINERAL_SALT) ? SandStormItems.PRESSURE_SEAL : null;
    }

    @Override
    protected SoundEvent getProcessSound() {
        return SandStormSoundEvents.PRINTER_3D_CRAFT;
    }

    @Override
    protected void onProcessCompleted(Level level, BlockPos pos) {
        level.playSound(null, pos, SandStormSoundEvents.PRINTER_3D_CRAFT, SoundSource.BLOCKS, 0.85f, 1.1f);
        level.playSound(null, pos, SoundEvents.CRAFTER_CRAFT, SoundSource.BLOCKS, 0.7f, 1.25f);
        if (level instanceof ServerLevel serverLevel) {
            serverLevel.sendParticles(ParticleTypes.ELECTRIC_SPARK, pos.getX() + 0.5, pos.getY() + 0.7, pos.getZ() + 0.5, 10, 0.25, 0.15, 0.25, 0.05);
            serverLevel.sendParticles(ParticleTypes.WHITE_SMOKE, pos.getX() + 0.5, pos.getY() + 0.6, pos.getZ() + 0.5, 4, 0.15, 0.1, 0.15, 0.02);
            serverLevel.sendParticles(ParticleTypes.POOF, pos.getX() + 0.5, pos.getY() + 0.8, pos.getZ() + 0.5, 2, 0.1, 0.1, 0.1, 0.03);
        }
    }

    @Override
    protected int getBatterySlotIndex() {
        return 3;
    }

    public ItemStack getPrintingItem() {
        if (this.isProcessing()) {
            ItemStack in0 = items.get(0);
            ItemStack in1 = items.get(1);
            Item assembled = assemblyResult(in0, in1);
            if (assembled != null) {
                return new ItemStack(assembled);
            }
            if (in0.is(SandStormItems.TITANIUM_CHITIN_COMPOSITE)) {
                return new ItemStack(SandStormItems.HYPO_INJECTOR);
            }
            if (in0.is(SandStormItems.CIRCUIT_BOARD)) {
                return new ItemStack(SandStormItems.PLASMA_RIFLE);
            }
            if (in0.is(SandStormItems.RAW_SILICON)) {
                return new ItemStack(SandStormItems.ELECTRIC_COMPONENT);
            }
            if (in0.is(Items.GLASS) || in0.is(Items.GLASS_PANE)) {
                return new ItemStack(SandStormItems.FIBERGLASS);
            }
            if (in0.is(Items.COPPER_INGOT) || in1.is(Items.COPPER_INGOT)) {
                return new ItemStack(SandStormItems.COPPER_COIL);
            }
            return new ItemStack(SandStormItems.CIRCUIT_BOARD);
        }
        return this.getItem(2);
    }

    @Override
    public Component getDisplayName() {
        return Component.translatable("container.sandstorm.printer_3d");
    }

    @Override
    public AbstractContainerMenu createMenu(int syncId, Inventory playerInventory, Player player) {
        return new Printer3DMenu(syncId, playerInventory, this, this.dataAccess);
    }

    @Override
    public int[] getSlotsForFace(Direction side) {
        if (side == Direction.DOWN) {
            return SLOTS_BOTTOM;
        }
        if (side == Direction.UP) {
            return SLOTS_TOP;
        }
        return SLOTS_SIDES;
    }

    @Override
    public boolean canPlaceItem(int slot, ItemStack stack) {
        if (slot == 0) {
            return stack.is(SandStormItems.SILICON_WAFER) || stack.is(SandStormItems.SCRAP_METAL) || stack.is(SandStormItems.CIRCUIT_BOARD) || stack.is(SandStormItems.RAW_SILICON) || stack.is(SandStormItems.TITANIUM_CHITIN_COMPOSITE) || stack.is(Items.GLASS) || stack.is(Items.GLASS_PANE);
        }
        if (slot == 1) {
            return stack.is(SandStormItems.RAW_SILICON) || stack.is(SandStormItems.SCRAP_METAL) || stack.is(SandStormItems.SILICON_WAFER) || stack.is(SandStormItems.ELECTRIC_COMPONENT) || stack.is(SandStormItems.MINERAL_SALT) || stack.is(SandStormItems.NANO_ACTUATOR) || stack.is(SandStormItems.PRESSURE_SEAL) || stack.is(Items.GLASS) || stack.is(Items.GLASS_PANE);
        }
        if (slot == 3) {
            return getFuelEnergy(stack) > 0;
        }
        return false;
    }

    @Override
    public boolean canPlaceItemThroughFace(int slot, ItemStack stack, Direction dir) {
        if (dir == Direction.DOWN) {
            return slot == 3 && getFuelEnergy(stack) > 0;
        }
        return canPlaceItem(slot, stack);
    }

    @Override
    public boolean canTakeItem(Container target, int slot, ItemStack stack) {
        return slot == 2;
    }

    @Override
    public boolean canTakeItemThroughFace(int slot, ItemStack stack, Direction dir) {
        return slot == 2;
    }
}
