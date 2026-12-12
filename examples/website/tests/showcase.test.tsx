import { expect, open, test } from "nsh/test";

const OUT = "screenshots";

test("docs button page renders and handles real press in light & dark", async () => {
  const light = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "button" },
  });
  await light.waitFor("Button");
  await light.waitFor("Play");
  await light.press("Play");
  await light.waitFor("Pressed 1x");
  await light.screenshot(`${OUT}/website-button-light.png`);

  const dark = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "dark",
    storage: { page: "button" },
  });
  await dark.waitFor("Button");
  await dark.screenshot(`${OUT}/website-button-dark.png`);
});

test("docs card page renders frosted radial cards over colored pills", async () => {
  const app = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "card" },
  });
  await app.waitFor("Istanbul");
  await app.waitFor("Design review");
  await app.screenshot(`${OUT}/website-card-light.png`);

  const dark = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "dark",
    storage: { page: "card" },
  });
  await dark.waitFor("Istanbul");
  await dark.screenshot(`${OUT}/website-card-dark.png`);
});

test("docs tabs, switch, and slider respond to real clicks", async () => {
  const tabs = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "tabs" },
  });
  await tabs.waitFor("52.1");
  await tabs.press("Month");
  await tabs.waitFor("214.6");
  await tabs.screenshot(`${OUT}/website-tabs-light.png`);

  const sw = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "switch" },
  });
  await sw.waitFor("Notifications");
  await sw.screenshot(`${OUT}/website-switch-light.png`);

  const slider = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "slider" },
  });
  await slider.waitFor("Brightness");
  await slider.press("label:Increase");
  await slider.waitFor("45");
  await slider.screenshot(`${OUT}/website-slider-light.png`);
});

test("popups, menus, and dialog open and respond on real macOS", async () => {
  const sel = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "select" },
  });
  await sel.waitFor("Select backend");
  await sel.press("Select backend");
  await sel.waitFor("Metal (macOS / iOS)");
  await sel.press("Metal (macOS / iOS)");
  await sel.waitFor("Last selection: metal");

  const pop = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "popover" },
  });
  await pop.waitFor("Inspect optics");
  await pop.press("Inspect optics");
  await pop.waitFor("WGSL Optical Engine");
  await pop.screenshot(`${OUT}/website-popover-light.png`);

  const dlg = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "dialog" },
  });
  await dlg.waitFor("Open Dialog");
  await dlg.press("Open Dialog");
  await dlg.waitFor("Publish release?");
  await dlg.screenshot(`${OUT}/website-dialog-light.png`);
  await dlg.press("Publish");
  await dlg.waitFor("Confirmed 1x");
  expect(dlg.texts()).toContain("Confirmed 1x");
});
