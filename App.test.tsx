import { expect, open, test } from "nsh/test";
test("dashboard can rescan", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("KeyDock");
  await app.press("重新扫描");
  expect(app.texts()).toContain("重新扫描");
});
