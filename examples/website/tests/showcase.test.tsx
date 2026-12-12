import { expect, open, test } from "nsh/test";

const OUT = "screenshots";

function wait(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

test("docs button page renders calibrated glass and handles press in light & dark", async () => {
  const light = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "button" },
  });
  await light.waitFor("Button");
  await light.waitFor("Play");
  await light.hover("Play");
  await light.drag("Play", { x: 24, y: 8 });
  await light.press("Play");
  await light.waitFor("Pause");
  await light.waitFor("Clear · Pressed 1x");
  await light.press("Tinted");
  await light.waitFor("Tinted · Pressed 1x");
  await light.press("Clear");
  await light.waitFor("Clear · Pressed 1x");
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

test("docs card page renders airy frosted radial cards in light & dark", async () => {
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

test("temporal motion: tabs lens glide, action-button droplet merge, and sweep wave", async () => {
  const tabs = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "tabs" },
  });
  await tabs.waitFor("52.1");
  await tabs.screenshot(`${OUT}/motion-tabs-t0.png`);
  await tabs.press("Month");
  await wait(45);
  await tabs.screenshot(`${OUT}/motion-tabs-t50.png`);
  await tabs.waitFor("214.6");
  await wait(320);
  await tabs.screenshot(`${OUT}/website-tabs-light.png`);

  const action = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "action-button" },
  });
  await action.waitFor("Deploy build");
  await action.screenshot(`${OUT}/motion-action-idle.png`);
  await action.press("Deploy build");
  await wait(80);
  await action.screenshot(`${OUT}/motion-action-pending.png`);
  await action.waitFor("Done");
  await action.screenshot(`${OUT}/motion-action-success.png`);

  const sweep = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "sweep" },
  });
  await sweep.waitFor("Run Sweep Wave");
  await sweep.press("Run Sweep Wave");
  await wait(240);
  await sweep.screenshot(`${OUT}/motion-sweep-mid.png`);
  await sweep.waitFor("Resting (screen_effect unmounted — 0 GPU cost)");

  const grp = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "button-group" },
  });
  await grp.waitFor("Edit");
  await grp.press("Edit");
  await grp.waitFor("Last action: edit");
  await grp.press("Share");
  await grp.waitFor("Last action: share");
});

test("layout & interaction verification: slider, switch, slide-to-confirm, input, search, checkbox", async () => {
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
  await slider.waitFor("40");
  await slider.drag("label:Slider thumb", { x: 65, y: 0 });
  await wait(120);
  const afterDrag = slider.texts();
  expect(afterDrag).not.toContain("40");
  await slider.screenshot(`${OUT}/website-slider-light.png`);

  const stc = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "slide-to-confirm" },
  });
  await stc.waitFor("Slide to confirm");
  await stc.drag("Slide to confirm", { x: 45, y: 0 });
  await wait(150);
  expect(stc.texts()).toContain("Slide to confirm");
  await stc.drag("Slide to confirm", { x: 240, y: 0 });
  await stc.waitFor("Confirmed");
  await stc.screenshot(`${OUT}/website-slide-to-confirm-light.png`);

  const inp = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "input" },
  });
  await inp.waitFor("Input");
  await inp.screenshot(`${OUT}/website-input-light.png`);

  const search = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "search" },
  });
  await search.waitFor("Search");
  await search.screenshot(`${OUT}/website-search-light.png`);

  const cb = await open("..", {
    width: 1320,
    height: 860,
    colorScheme: "light",
    storage: { page: "checkbox" },
  });
  await cb.waitFor("Native WGSL shaders");
  await cb.screenshot(`${OUT}/website-checkbox-light.png`);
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
