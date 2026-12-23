// Builds the app icon set and menu-bar icon from the native Homer icon.
// The menu-bar glyph is a black template image on a transparent background.
// This must run on macOS because it reads .icns and uses AppKit.
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";

if (process.platform !== "darwin") {
  console.error("Icon generation uses macOS tools. Run this script on macOS.");
  process.exit(1);
}

mkdirSync("src-tauri/icons", { recursive: true });

// Draw the 1024×1024 PNG source.
execFileSync("swift", ["scripts/render-app-icon.swift", "src-tauri/icons/source.png"], {
  stdio: "inherit",
});

// Generate every Tauri icon size (icns, ico, PNGs, mobile icons).
execFileSync("npx", ["tauri", "icon", "src-tauri/icons/source.png"], { stdio: "inherit" });

// Render the menu-bar glyph that matches the native icon.
execFileSync("swift", ["scripts/render-tray-icon.swift", "src-tauri/icons"], { stdio: "inherit" });

console.log("Homer app icons and tray icon written to src-tauri/icons");
