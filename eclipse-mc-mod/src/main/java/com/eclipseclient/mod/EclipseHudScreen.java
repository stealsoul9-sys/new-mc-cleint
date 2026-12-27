package com.eclipseclient.mod;

import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.text.Text;

/**
 * In-game Eclipse Client menu opened with Right Shift.
 */
public class EclipseHudScreen extends Screen {
    public EclipseHudScreen() {
        super(Text.literal("Eclipse Client Menu"));
    }

    @Override
    public void render(DrawContext context, int mouseX, int mouseY, float delta) {
        this.renderBackground(context, mouseX, mouseY, delta);
        int cx = this.width / 2;
        context.drawCenteredTextWithShadow(this.textRenderer, "ECLIPSE CLIENT — In-Game Menu", cx, 40, 0xFF8B5CF6);
        context.drawCenteredTextWithShadow(
            this.textRenderer,
            "Active HUD Preset: " + EclipseConfigSync.activePreset() + " (Edit layout & crosshair in Eclipse Client launcher)",
            cx,
            60,
            0xFF94A3B8
        );
        super.render(context, mouseX, mouseY, delta);
    }

    @Override
    public boolean shouldPause() {
        return false;
    }
}
