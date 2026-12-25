// Regenerate every icon from its SVG:  node scripts/icons.mjs   (from the desktop folder)
//
//   app-icon.svg             the main icon (dark)
//   brand/icon-light.svg     the light icon, for a light taskbar
//   brand/icon-small*.svg    the same two with fewer bars, for 32 pixels and less
//   brand/tray-*.svg         the quill alone, for the system tray and the menu bar
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const icons = "src-tauri/icons";
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "shreiber-icons-"));
const tauri = (...args) =>
  execFileSync(process.execPath, ["node_modules/@tauri-apps/cli/tauri.js", "icon", ...args], { stdio: "pipe" });

/** The SVG at these pixel sizes: { size: PNG bytes }. */
function render(svg, sizes) {
  const out = fs.mkdtempSync(path.join(tmp, "png-"));
  tauri(svg, "-o", out, ...sizes.flatMap((s) => ["-p", String(s)]));
  return Object.fromEntries(sizes.map((s) => [s, fs.readFileSync(path.join(out, `${s}x${s}.png`))]));
}

/** An .ico of PNG layers, in the order given (Tauri reads the first one). */
function ico(layers) {
  const head = Buffer.alloc(6 + 16 * layers.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(layers.length, 4);
  let offset = head.length;
  layers.forEach(([size, png], i) => {
    const at = 6 + 16 * i;
    head.writeUInt8(size % 256, at);
    head.writeUInt8(size % 256, at + 1);
    head.writeUInt16LE(1, at + 4);
    head.writeUInt16LE(32, at + 6);
    head.writeUInt32LE(png.length, at + 8);
    head.writeUInt32LE(offset, at + 12);
    offset += png.length;
  });
  return Buffer.concat([head, ...layers.map(([, png]) => png)]);
}

// Everything the bundles need, then the small sizes again from the simpler drawing.
const all = path.join(tmp, "all");
tauri("app-icon.svg", "-o", all);
for (const f of fs.readdirSync(icons)) {
  if (fs.existsSync(path.join(all, f)) && fs.statSync(path.join(all, f)).isFile())
    fs.copyFileSync(path.join(all, f), path.join(icons, f));
}
const dark = { ...render("app-icon.svg", [48, 64, 256]), ...render("brand/icon-small.svg", [16, 24, 30, 32]) };
const light = { ...render("brand/icon-light.svg", [48, 64]), ...render("brand/icon-small-light.svg", [16, 24, 32]) };
fs.writeFileSync(path.join(icons, "icon.ico"), ico([32, 16, 24, 48, 64, 256].map((s) => [s, dark[s]])));
fs.writeFileSync(path.join(icons, "32x32.png"), dark[32]);
fs.writeFileSync(path.join(icons, "Square30x30Logo.png"), dark[30]);

// The running window's icon on Windows, dark and light (src/icon.rs).
fs.mkdirSync(path.join(icons, "window"), { recursive: true });
for (const s of [16, 24, 32, 48, 64]) {
  fs.writeFileSync(path.join(icons, "window", `dark-${s}.png`), dark[s]);
  fs.writeFileSync(path.join(icons, "window", `light-${s}.png`), light[s]);
}

// The tray.
fs.mkdirSync(path.join(icons, "tray"), { recursive: true });
for (const [name, sizes] of [["on-dark", [16, 20, 24, 32, 48]], ["on-light", [16, 20, 24, 32, 48]], ["any", [48]], ["mac", [36]]]) {
  for (const [s, png] of Object.entries(render(`brand/tray-${name}.svg`, sizes)))
    fs.writeFileSync(path.join(icons, "tray", `${name}-${s}.png`), png);
}
fs.rmSync(tmp, { recursive: true, force: true });
console.log("Icons written to", icons);
