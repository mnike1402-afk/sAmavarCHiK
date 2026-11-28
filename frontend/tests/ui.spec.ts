import { expect, test, type Locator, type Page } from "@playwright/test";

interface Rect {
  x: number;
  y: number;
  right: number;
  bottom: number;
  width: number;
  height: number;
}

async function getRects(locator: Locator): Promise<Rect[]> {
  return locator.evaluateAll((els) =>
    els
      .map((el) => {
        const r = el.getBoundingClientRect();
        return {
          x: r.left,
          y: r.top,
          right: r.right,
          bottom: r.bottom,
          width: r.width,
          height: r.height,
        };
      })
      .filter((r) => r.width > 0 && r.height > 0)
  );
}

function assertPairwiseDisjoint(rects: Rect[], label: string, tolerance = 1.5) {
  for (let i = 0; i < rects.length; i += 1) {
    for (let j = i + 1; j < rects.length; j += 1) {
      const a = rects[i];
      const b = rects[j];
      const overlapX =
        Math.min(a.right, b.right) - Math.max(a.x, b.x) > tolerance;
      const overlapY =
        Math.min(a.bottom, b.bottom) - Math.max(a.y, b.y) > tolerance;
      expect(
        overlapX && overlapY,
        `${label}: elements ${i} and ${j} overlap (${JSON.stringify(a)} vs ${JSON.stringify(b)})`
      ).toBe(false);
    }
  }
}

async function assertNoHorizontalOverflow(page: Page, width: number) {
  const dims = await page.evaluate(() => ({
    scrollWidth: document.documentElement.scrollWidth,
    clientWidth: document.documentElement.clientWidth,
  }));
  expect(dims.scrollWidth).toBeLessThanOrEqual(dims.clientWidth);
  expect(dims.clientWidth).toBeLessThanOrEqual(width + 1);
}

const VIEWPORTS = [
  { width: 1280, height: 720, theme: "dark" as const, lang: "ru" as const },
  { width: 1366, height: 768, theme: "light" as const, lang: "en" as const },
  { width: 1920, height: 1080, theme: "dark" as const, lang: "ru" as const },
];

test.describe("Geometric layout & responsive audit (BrowserMockRuntime)", () => {
  for (const vp of VIEWPORTS) {
    test(`no overlap or horizontal overflow at ${vp.width}x${vp.height} (${vp.theme}/${vp.lang})`, async ({
      page,
    }) => {
      const errors: string[] = [];
      page.on("console", (msg) => {
        if (msg.type() === "error") errors.push(msg.text());
      });
      page.on("pageerror", (err) => errors.push(String(err)));

      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto("/");
      await expect(page.getByTestId("sidebar")).toBeVisible();

      if (vp.theme === "light") {
        await page.getByTestId("theme-toggle").click();
        await expect(page.locator("html")).not.toHaveClass(/dark/);
      } else {
        await expect(page.locator("html")).toHaveClass(/dark/);
      }

      if (vp.lang === "en") {
        await page.getByTestId("lang-toggle").click();
        await expect(page.getByTestId("nav-quickstart")).toContainText("Quick Start");
      }

      // 1. Quick Start layout geometry
      await assertNoHorizontalOverflow(page, vp.width);
      const presetCards = await getRects(
        page.locator('[data-testid^="preset-card-"]')
      );
      expect(presetCards).toHaveLength(3);
      assertPairwiseDisjoint(presetCards, "QuickStart preset cards");
      for (const r of presetCards) {
        expect(r.right).toBeLessThanOrEqual(vp.width + 1);
      }

      // 2. Tweaks tab layout geometry
      await page.getByTestId("nav-tweaks").click();
      await expect(page.getByTestId("tweaks-search")).toBeVisible();
      await assertNoHorizontalOverflow(page, vp.width);
      const tweakCatRects = await getRects(
        page.locator('[data-testid^="tweak-cat-"]')
      );
      expect(tweakCatRects).toHaveLength(5);
      assertPairwiseDisjoint(tweakCatRects, "Tweaks category tabs");

      const firstFourTweakCards = await getRects(
        page.locator('[data-testid^="tweak-card-"]').nth(0)
      );
      expect(firstFourTweakCards).toHaveLength(1);
      const tweakCardRects = (
        await getRects(page.locator('[data-testid^="tweak-card-"]'))
      ).slice(0, 6);
      assertPairwiseDisjoint(tweakCardRects, "Tweaks cards");

      // 3. Apps tab layout geometry (Row 1 vs Row 2 strictly separated + install bar clear)
      await page.getByTestId("nav-apps").click();
      await expect(page.getByTestId("apps-search")).toBeVisible();
      await assertNoHorizontalOverflow(page, vp.width);

      const bundleRects = await getRects(
        page.locator('[data-testid^="bundle-btn-"]')
      );
      const searchRects = await getRects(page.getByTestId("apps-search"));
      const appCatRects = await getRects(
        page.locator('[data-testid^="app-cat-"]')
      );
      expect(bundleRects).toHaveLength(3);
      expect(appCatRects).toHaveLength(8);
      assertPairwiseDisjoint(
        [...bundleRects, ...searchRects],
        "Apps Row 1 controls"
      );
      assertPairwiseDisjoint(appCatRects, "Apps Row 2 categories");

      const maxRow1Bottom = Math.max(
        ...bundleRects.map((r) => r.bottom),
        ...searchRects.map((r) => r.bottom)
      );
      const minRow2Top = Math.min(...appCatRects.map((r) => r.y));
      expect(minRow2Top).toBeGreaterThanOrEqual(maxRow1Bottom - 1);

      const sampleAppCards = (
        await getRects(page.locator('[data-testid^="app-card-"]'))
      ).slice(0, 6);
      assertPairwiseDisjoint(sampleAppCards, "Apps cards");

      await page.getByTestId("bundle-btn-fresh_pc").click();
      await expect(page.getByTestId("apps-install-bar")).toBeVisible();
      const [installBarRect] = await getRects(page.getByTestId("apps-install-bar"));
      expect(installBarRect.right).toBeLessThanOrEqual(vp.width + 1);
      expect(installBarRect.y).toBeGreaterThan(
        Math.max(...appCatRects.map((r) => r.bottom))
      );

      // 4. Rescue tab 2x2 grid geometry
      await page.getByTestId("nav-rescue").click();
      await expect(page.getByTestId("rescue-restore-card")).toBeVisible();
      await assertNoHorizontalOverflow(page, vp.width);
      const rescueRects = await getRects(
        page.locator(
          '[data-testid="rescue-restore-card"], [data-testid="rescue-revert-card"], [data-testid="rescue-wu-card"], [data-testid="rescue-network-card"]'
        )
      );
      expect(rescueRects).toHaveLength(4);
      assertPairwiseDisjoint(rescueRects, "Rescue 2x2 cards");
      for (const r of rescueRects) {
        expect(r.right).toBeLessThanOrEqual(vp.width + 1);
      }

      expect(errors).toEqual([]);
    });
  }
});

test.describe("Full user workflows on BrowserMockRuntime", () => {
  test("preset + restore modal -> tweaks search/switch -> apps install & cancel -> rescue revert all", async ({
    page,
  }) => {
    const errors: string[] = [];
    page.on("console", (msg) => {
      if (msg.type() === "error") errors.push(msg.text());
    });
    page.on("pageerror", (err) => errors.push(String(err)));

    await page.setViewportSize({ width: 1366, height: 768 });
    await page.goto("/");

    // Step 1: QuickStart apply preset triggers Restore Point prompt on first change
    await expect(page.getByTestId("nav-tweaks")).toContainText("0/28");
    await page.getByTestId("preset-apply-basic_comfort").click();
    await expect(page.getByTestId("restore-prompt-dialog")).toBeVisible();
    await page.getByTestId("rp-modal-create-and-continue").click();

    await expect(page.getByTestId("restore-prompt-dialog")).toBeHidden();
    await expect(page.getByTestId("nav-tweaks")).not.toContainText("0/28");
    await expect(page.getByTestId("explorer-restart-banner")).toBeVisible();

    await page.getByTestId("banner-restart-explorer").click();
    await expect(page.getByTestId("explorer-restart-banner")).toBeHidden();

    // Step 2: Tweaks filtering, search, and manual switch toggle
    await page.getByTestId("nav-tweaks").click();
    await page.getByTestId("tweaks-search").fill("GameDVR");
    await expect(page.getByTestId("tweak-card-disable_gamedvr")).toBeVisible();
    await expect(
      page.getByTestId("tweak-card-disable_telemetry")
    ).toHaveCount(0);

    const gamedvrSwitch = page.getByTestId("tweak-switch-disable_gamedvr");
    await expect(gamedvrSwitch).toHaveAttribute("aria-checked", "false");
    await gamedvrSwitch.click();
    await expect(gamedvrSwitch).toHaveAttribute("aria-checked", "true");

    await page.getByTestId("tweaks-search").fill("");
    await page.getByTestId("tweaks-filter-applied").click();
    await expect(page.getByTestId("tweak-card-disable_gamedvr")).toBeVisible();

    // Step 3: Apps bundle selection -> floating install bar -> progress bar & cancel -> real install
    await page.getByTestId("nav-apps").click();
    await page.getByTestId("bundle-btn-fresh_pc").click();
    await expect(page.getByTestId("apps-install-bar")).toBeVisible();

    await page.getByTestId("apps-install-btn").click();
    await expect(page.getByTestId("task-progress-bar")).toBeVisible();
    await page.getByTestId("cancel-task-btn").click();
    await expect(page.getByTestId("footer-status")).toContainText(/отменена|cancelled/i);

    await page.getByTestId("apps-clear-selection").click();
    await page.getByTestId("app-card-Google.Chrome").click();
    await page.getByTestId("apps-install-btn").click();
    await expect(page.getByTestId("app-card-Google.Chrome")).toContainText(
      /Установлено|Installed/i
    );

    // Step 4: Rescue restore point creation, log drawer inspection, and full revert all tweaks
    await page.getByTestId("nav-rescue").click();
    await page.getByTestId("rescue-rp-input").fill("E2E Stage C Checkpoint");
    await page.getByTestId("rescue-create-rp-btn").click();
    await expect(page.getByTestId("rescue-restore-card")).toContainText(
      "E2E Stage C Checkpoint"
    );

    await page.getByTestId("toggle-log-drawer").click();
    await expect(page.getByTestId("log-drawer")).toBeVisible();
    await expect(page.getByTestId("log-drawer")).toContainText("E2E Stage C Checkpoint");

    await page.getByTestId("rescue-revert-all-btn").click();
    await expect(page.getByTestId("confirm-revert-all-btn")).toBeVisible();
    await page.getByTestId("confirm-revert-all-btn").click();

    await expect(page.getByTestId("nav-tweaks")).toContainText("0/28");
    await expect(page.getByTestId("system-status-card")).toContainText("0");

    expect(errors).toEqual([]);
  });
});
