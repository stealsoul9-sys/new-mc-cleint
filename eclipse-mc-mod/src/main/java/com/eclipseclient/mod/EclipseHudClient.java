package com.eclipseclient.mod;

import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.option.KeyBinding;
import net.minecraft.client.util.InputUtil;
import org.lwjgl.glfw.GLFW;

/**
 * Eclipse Client Fabric in-game HUD entrypoint.
 * Opens EclipseHudScreen on Right Shift (configurable in Minecraft Controls).
 */
public class EclipseHudClient implements ClientModInitializer {
    private static KeyBinding openMenuKey;

    @Override
    public void onInitializeClient() {
        openMenuKey = KeyBindingHelper.registerKeyBinding(new KeyBinding(
            "key.eclipseclient.menu",
            InputUtil.Type.KEYSYM,
            GLFW.GLFW_KEY_RIGHT_SHIFT,
            "category.eclipseclient"
        ));

        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            if (client.runDirectory != null) {
                EclipseConfigSync.reload(client.runDirectory.toPath());
            }
            while (openMenuKey.wasPressed()) {
                client.setScreen(new EclipseHudScreen());
            }
        });

        HudRenderCallback.EVENT.register((context, tickCounter) -> {
            MinecraftClient client = MinecraftClient.getInstance();
            if (client.player == null || client.options.hudHidden) {
                return;
            }
            long usedMem = (Runtime.getRuntime().totalMemory() - Runtime.getRuntime().freeMemory()) / (1024 * 1024);
            long maxMem = Runtime.getRuntime().maxMemory() / (1024 * 1024);
            int fps = client.getCurrentFps();
            String coords = String.format("XYZ: %.0f / %.0f / %.0f", client.player.getX(), client.player.getY(), client.player.getZ());

            context.drawTextWithShadow(client.textRenderer, "ECLIPSE | " + fps + " FPS", 8, 8, 0xFF8B5CF6);
            context.drawTextWithShadow(client.textRenderer, coords, 8, 20, 0xFFE2E8F0);
            context.drawTextWithShadow(client.textRenderer, "MEM: " + usedMem + "/" + maxMem + " MB", 8, 32, 0xFF06B6D4);
        });
    }
}
