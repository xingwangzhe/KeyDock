import { expect, open, test } from "nsh/test";
test("dashboard can rescan", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("KeyDock");
  await app.press("重新扫描");
  expect(app.texts()).toContain("重新扫描");
});

import { light, dark } from "./theme";
function luminance(hex: string) {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const v = parseInt(hex.slice(i, i + 2), 16) / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
function contrast(a: string, b: string) {
  const x = luminance(a),
    y = luminance(b);
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}
test("high contrast text and control boundaries", () => {
  for (const t of [light, dark]) {
    for (const bg of [t.background, t.muted]) {
      expect(contrast(t.foreground, bg) >= 7).toBe(true);
      expect(contrast(t["muted-foreground"], bg) >= 7).toBe(true);
      expect(contrast(t.border, bg) >= 3).toBe(true);
    }
    for (const key of ["primary", "secondary"] as const) {
      expect(contrast(t[key], t[`${key}-foreground`]) >= 7).toBe(true);
    }
  }
});
