package com.fhfelipefh.sandstorm.content.item;

import net.minecraft.ChatFormatting;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.component.TooltipDisplay;
import net.minecraft.world.level.block.Block;

import java.util.function.Consumer;

public class MobWardEmitterItem extends BlockItem {
    public MobWardEmitterItem(Block block, Properties properties) {
        super(block, properties);
    }

    @Override
    public void appendHoverText(ItemStack stack, TooltipContext context, TooltipDisplay display, Consumer<Component> tooltipAdder, TooltipFlag flag) {
        super.appendHoverText(stack, context, display, tooltipAdder, flag);
        String path = BuiltInRegistries.BLOCK.getKey(getBlock()).getPath();
        tooltipAdder.accept(Component.translatable("tooltip.sandstorm." + path + "_desc1").withStyle(ChatFormatting.GRAY));
        tooltipAdder.accept(Component.translatable("tooltip.sandstorm." + path + "_desc2").withStyle(ChatFormatting.AQUA));
    }
}
