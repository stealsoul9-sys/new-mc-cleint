package com.eclipseclient.mod;

import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

/**
 * Reads Eclipse Client launcher-exported configuration from <gameDir>/config/eclipse_client.json.
 */
public final class EclipseConfigSync {
    private static JsonObject cached = new JsonObject();

    private EclipseConfigSync() {}

    public static void reload(Path gameDir) {
        Path cfg = gameDir.resolve("config").resolve("eclipse_client.json");
        if (!Files.exists(cfg)) {
            return;
        }
        try {
            String raw = Files.readString(cfg);
            cached = JsonParser.parseString(raw).getAsJsonObject();
        } catch (IOException | IllegalStateException ignored) {
            // Keep last valid config when file is being written
        }
    }

    public static String activePreset() {
        return cached.has("preset_name") ? cached.get("preset_name").getAsString() : "Default";
    }
}
