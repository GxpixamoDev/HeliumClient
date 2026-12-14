import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createRequire } from "node:module";
import { once } from "node:events";
import { createInterface } from "node:readline";
import { test } from "node:test";
import { chromium, firefox, webkit } from "playwright";

const browsers = { chromium, firefox, webkit };
const engine = process.env.HELIUM_TEST_BROWSER || "chromium";
const axePath = createRequire(import.meta.url).resolve("axe-core/axe.min.js");
const mobile = { width: 390, height: 844 };
const desktop = { width: 1440, height: 960 };

test(engine + " website journeys", async (t) => {
  let url = process.env.HELIUM_TEST_URL;
  if (!url) {
    const server = spawn(process.execPath, ["server.mjs"], {
      cwd: new URL("../", import.meta.url),
      env: { ...process.env, PORT: "0", HOST: "127.0.0.1" },
      stdio: ["ignore", "pipe", "inherit"],
    });
    t.after(() => server.kill());
    const output = createInterface({ input: server.stdout });
    const [line] = await once(output, "line", {
      signal: AbortSignal.timeout(10000),
    });
    url = line.match(/http:\/\/127\.0\.0\.1:\d+/)[0] + "/";
    output.close();
  }
  const browser = await browsers[engine].launch({
    executablePath:
      engine === "chromium" ? process.env.HELIUM_CHROMIUM_PATH : undefined,
  });
  t.after(() => browser.close());
  const page = await browser.newPage({
    viewport: desktop,
    reducedMotion: "reduce",
  });
  page.setDefaultTimeout(10000);
  page.setDefaultNavigationTimeout(30000);
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("response", (r) => {
    if (r.url().startsWith(url) && r.status() >= 400)
      errors.push(r.status() + " " + r.url());
  });
  const goHome = () => page.goto(url, { waitUntil: "load" });
  const focused = (locator) =>
    locator.evaluate((el) => el === document.activeElement);
  async function checkAccessibility(target) {
    await target.addScriptTag({ path: axePath });
    const violations = await target.evaluate(async () => {
      const report = await window.axe.run(document, {
        runOnly: {
          type: "tag",
          values: [
            "wcag2a",
            "wcag2aa",
            "wcag21aa",
            "wcag22aa",
            "best-practice",
          ],
        },
      });
      return report.violations.map((v) => [v.id, v.nodes.map((n) => n.target)]);
    });
    assert.deepEqual(violations, []);
  }
  await goHome();
  await t.test(
    "tab icons preserve the transparent logo and its inner cutout",
    async () => {
      const icons = page.locator('link[rel="icon"]');
      assert.equal(await icons.count(), 2);
      for (const icon of await icons.all()) {
        const alpha = await icon.evaluate(async (link) => {
          const image = new Image();
          image.src = link.href;
          await image.decode();
          const canvas = document.createElement("canvas");
          canvas.width = canvas.height = 32;
          const ctx = canvas.getContext("2d");
          ctx.drawImage(image, 0, 0, 32, 32);
          const pixels = ctx.getImageData(0, 0, 32, 32).data;
          const at = (x, y) => pixels[(y * 32 + x) * 4 + 3];
          return [at(0, 0), at(31, 31), at(15, 19), at(8, 21)];
        });
        assert.deepEqual(alpha, [0, 0, 0, 255]);
      }
      const fallback = await page.request.get(new URL("favicon.ico", url).href);
      assert.equal(fallback.status(), 200);
      const ico = await fallback.body();
      assert.equal(ico.readUInt16LE(2), 1);
      assert.equal(ico.readUInt16LE(4), 3);
      assert.deepEqual([ico[6], ico[22], ico[38]], [16, 32, 48]);
    },
  );
  await t.test("skip link moves keyboard focus into main", async () => {
    await page.keyboard.press("Tab");
    assert(await focused(page.locator(".skip")));
    await page.keyboard.press("Enter");
    assert(await focused(page.locator("main")));
  });
  for (const id of ["overview", "features", "gallery", "faq"]) {
    await t.test("desktop navigation to " + id, async () => {
      await page.locator('.nav-links a[href="#' + id + '"]').click();
      assert.equal(new URL(page.url()).hash, "#" + id);
      await page.waitForFunction(
        (hash) =>
          document.querySelector(".nav-links [aria-current]")?.hash === hash,
        "#" + id,
      );
    });
  }
  for (const selector of [
    ".nav .brand",
    ".hero-actions .secondary",
    ".scroll-link",
    "footer .brand",
  ]) {
    await t.test("section link " + selector, async () => {
      const link = page.locator(selector);
      const hash = await link.getAttribute("href");
      await link.click();
      assert.equal(new URL(page.url()).hash, hash);
    });
  }
  for (const selector of [
    ".nav-download",
    ".hero-actions [data-download]",
    ".download-strip [data-download]",
  ]) {
    await t.test("download picker from " + selector, async () => {
      const trigger = page.locator(selector);
      await trigger.focus();
      await trigger.press("Enter");
      assert(await page.locator("dialog").isVisible());
      assert.equal(await page.locator(".installers a").count(), 3);
      for (let i = 0; i < 10; i++) {
        await page.keyboard.press("Tab");
        // Some engines allow one Tab stop in browser chrome at the dialog boundary.
        assert(
          await page.evaluate(
            () =>
              document.activeElement === document.body ||
              !!document.activeElement.closest("dialog"),
          ),
        );
      }
      if (selector === ".nav-download") await page.keyboard.press("Escape");
      else if (selector.startsWith(".hero"))
        await page.locator(".dialog-close").click();
      else await page.mouse.click(2, 2);
      assert(!(await page.locator("dialog").isVisible()));
      assert(await focused(trigger));
    });
  }
  await t.test("release, repository, guide and integrity links", async () => {
    await page.locator(".nav-download").click();
    const release = new URL(
      await page.locator(".release-pill").getAttribute("href"),
    );
    assert.equal(release.hostname, "github.com");
    assert(
      release.pathname.startsWith("/GxpixamoDev/HeliumClient/releases/tag/"),
    );
    const assetRoot = release.href.replace("/tag/", "/download/") + "/";
    const names = [
      "HeliumClient-windows-x64-setup.exe",
      "HeliumClient-macos-arm64.pkg",
      "HeliumClient-linux-x64.tar.gz",
    ];
    for (const [index, name] of names.entries()) {
      assert.equal(
        await page.locator(".installers a").nth(index).getAttribute("href"),
        assetRoot + name,
      );
    }
    assert.equal(
      await page.getByRole("link", { name: "Checksums" }).getAttribute("href"),
      assetRoot + "SHA256SUMS",
    );
    assert.equal(
      await page
        .getByRole("link", { name: "Release notes", exact: true })
        .getAttribute("href"),
      release.href,
    );
    assert.match(
      await page
        .getByRole("link", { name: "Setup guide" })
        .getAttribute("href"),
      /\/blob\/main\/.+desktop\/README\.md$/,
    );
    await page.keyboard.press("Escape");
    for (const selector of [".repo", ".questions a", "footer .source-link"]) {
      assert.equal(
        await page.locator(selector).getAttribute("href"),
        "https://github.com/GxpixamoDev/HeliumClient",
      );
    }
  });
  for (const platform of ["Windows", "macOS", "Linux"]) {
    await t.test(
      platform + " download and next installation step",
      async () => {
        await page.locator(".nav-download").click();
        const link = page
          .locator(".installers a")
          .filter({ hasText: platform });
        const asset = await link.getAttribute("href");
        const filename = new URL(asset).pathname.split("/").at(-1);
        const liveDownloads = process.env.HELIUM_TEST_DOWNLOADS === "live";
        if (!liveDownloads)
          await page.route(asset, (route) => route.fulfill({ status: 204 }));
        try {
          if (liveDownloads) {
            const [download] = await Promise.all([
              page.waitForEvent("download", { timeout: 45000 }),
              link.click({ noWaitAfter: true }),
            ]);
            assert.equal(download.suggestedFilename(), filename);
            await download.cancel();
          } else {
            await Promise.all([
              page.waitForRequest(asset),
              link.click({ noWaitAfter: true }),
            ]);
          }
          assert.equal(
            await page.locator(".requirements strong").textContent(),
            platform + " setup",
          );
          assert.equal(
            await page.locator(".requirements span").textContent(),
            await link.getAttribute("data-instruction"),
          );
        } finally {
          if (!liveDownloads) await page.unroute(asset);
          await page.keyboard.press("Escape");
        }
      },
    );
  }
  await t.test(
    "feature rail reaches every card and returns by keyboard",
    async () => {
      const rail = page.locator(".feature-track");
      const next = page.locator("#features-next");
      const prev = page.locator("#features-prev");
      assert.equal(await prev.getAttribute("aria-disabled"), "true");
      for (
        let i = 0;
        i < 5 && (await next.getAttribute("aria-disabled")) !== "true";
        i++
      ) {
        const before = await page.locator("#feature-position").textContent();
        await next.click();
        await page.waitForFunction(
          (previous) =>
            document.querySelector("#feature-position").textContent !==
            previous,
          before,
        );
      }
      assert.equal(await next.getAttribute("aria-disabled"), "true");
      assert.match(
        await page.locator("#feature-position").textContent(),
        /5 of 5$/,
      );
      await rail.focus();
      for (let i = 0; i < 5; i++) await rail.press("ArrowLeft");
      await page.waitForFunction(
        () => document.querySelector(".feature-track").scrollLeft < 2,
      );
    },
  );
  const thumbs = page.locator(".thumbnails a");
  async function checkScene(index) {
    const thumb = thumbs.nth(index);
    const path = await thumb.getAttribute("href");
    assert.equal(await thumb.getAttribute("aria-current"), "true");
    assert.equal(
      await page.locator("#scene-name").textContent(),
      (await thumb.innerText()).trim(),
    );
    assert.equal(
      await page.locator(".full-image").evaluate((el) => el.href),
      new URL(path, url).href,
    );
    const preview = await thumb.getAttribute("data-preview");
    await page.waitForFunction(
      (sources) => {
        const image = document.querySelector("#gallery-image");
        return (
          image.complete &&
          image.naturalWidth > 0 &&
          sources.includes(image.currentSrc)
        );
      },
      [new URL(path, url).href, new URL(preview, url).href],
    );
  }
  for (let i = 0; i < 4; i++) {
    await t.test("gallery thumbnail " + (i + 1), async () => {
      await thumbs.nth(i).click();
      await checkScene(i);
    });
  }
  await t.test("gallery wraparound, keyboard and full-size image", async () => {
    await page.locator("#gallery-next").click();
    await checkScene(0);
    await page.locator("#gallery-prev").click();
    await checkScene(3);
    await thumbs.nth(3).focus();
    await page.keyboard.press("ArrowRight");
    await checkScene(0);
    assert(await focused(thumbs.nth(0)));
    await page.keyboard.press("ArrowLeft");
    await checkScene(3);
    await page.locator(".full-image").click();
    assert(new URL(page.url()).pathname.endsWith("/night.webp"));
    await page.goBack();
    await page.locator(".gallery-stage").waitFor();
  });
  for (const [name, overlay] of [
    ["crosshair", ".hud-crosshair"],
    ["coordinates", ".hud-coordinate"],
    ["keystrokes", ".hud-keys"],
  ]) {
    await t.test("HUD control " + name, async () => {
      const input = page.locator('input[name="' + name + '"]');
      const initial = await input.isChecked();
      await input.focus();
      await page.keyboard.press("Space");
      assert.equal(await page.locator(overlay).isVisible(), !initial);
      await input.click();
      assert.equal(await page.locator(overlay).isVisible(), initial);
    });
  }
  await t.test(
    "all seven interface accents change the HUD preview by keyboard",
    async () => {
      const radios = page
        .getByRole("group", { name: "Interface accent" })
        .getByRole("radio");
      assert.equal(await radios.count(), 7);
      await radios.last().focus();
      const fromViolet = (await radios.all()).reverse();
      for (const [index, radio] of fromViolet.entries()) {
        if (index > 0) await page.keyboard.press("ArrowLeft");
        assert(await radio.isChecked());
        const swatch = await radio.evaluate(
          (el) => getComputedStyle(el).backgroundColor,
        );
        const toggle = page.locator(".hud-controls input:checked").first();
        assert.equal(
          await toggle.evaluate((el) => getComputedStyle(el).backgroundColor),
          swatch,
        );
        assert(
          await radio.evaluate((el) => {
            const name = el.nextElementSibling;
            return (
              getComputedStyle(name).clipPath === "none" &&
              name.getBoundingClientRect().bottom <=
                el.getBoundingClientRect().top
            );
          }),
        );
      }
    },
  );
  const questions = page.locator(".questions details");
  for (let i = 0; i < (await questions.count()); i++) {
    await t.test("FAQ disclosure " + (i + 1), async () => {
      const item = questions.nth(i),
        summary = item.locator("summary");
      const before = await item.evaluate((el) => el.open);
      await summary.focus();
      await summary.press("Enter");
      assert.equal(await item.locator("p").isVisible(), !before);
      await summary.click();
      assert.equal(await item.locator("p").isVisible(), before);
    });
  }
  await t.test(
    "motion follows the system and remembers an explicit choice",
    async () => {
      await goHome();
      assert.equal(
        await page
          .locator(".hero-mark img")
          .evaluate((el) => getComputedStyle(el).animationName),
        "none",
      );
      await page.getByRole("button", { name: "Play site animations" }).click();
      await page.reload();
      await page.getByRole("button", { name: "Pause site animations" }).click();
      await page.reload();
      assert(
        await page
          .getByRole("button", { name: "Play site animations" })
          .isVisible(),
      );
      await page.evaluate(() => localStorage.removeItem("helium-motion"));
    },
  );
  for (const width of [
    320, 360, 390, 650, 651, 740, 768, 800, 960, 1024, 1440, 1920,
  ]) {
    await t.test("layout at " + width + "px", async () => {
      await page.setViewportSize({ width, height: 900 });
      assert(
        await page.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
      );
      const card = page.locator(".feature-card").first();
      assert(
        await card.evaluate(
          (el) => el.getBoundingClientRect().width <= innerWidth,
        ),
      );
    });
  }
  await t.test(
    "mobile hero stays in place while the script loads",
    async () => {
      const coldPage = await browser.newPage({
        viewport: { width: 412, height: 824 },
        reducedMotion: "reduce",
      });
      try {
        const script = new URL("site.js", url);
        // Finish the initial page load before enabling the real module. Some
        // engines defer font readiness until every initial module has settled.
        await coldPage.route(
          script.href,
          (route) =>
            route.fulfill({ contentType: "text/javascript", body: "" }),
          { times: 1 },
        );
        await coldPage.goto(url);
        await coldPage.evaluate(() => document.fonts.ready);
        const features = coldPage.locator("#features");
        const before = (await features.boundingBox()).y;
        script.searchParams.set("layout-check", "1");
        await coldPage.addScriptTag({ type: "module", url: script.href });
        await coldPage.locator("html.js").waitFor();
        assert(Math.abs((await features.boundingBox()).y - before) <= 1);
      } finally {
        await coldPage.close();
      }
    },
  );
  await t.test("mobile menu keyboard order, dismissal and focus", async () => {
    await page.setViewportSize(mobile);
    await goHome();
    const menu = page.locator(".menu-toggle");
    await menu.focus();
    await menu.press("Enter");
    await page.keyboard.press("Tab");
    assert(await focused(page.locator(".nav-links a").first()));
    await page.keyboard.press("Escape");
    assert(await focused(menu));
    assert(await page.locator(".nav-links").isHidden());
    await menu.click();
    await page.mouse.click(10, 230);
    assert(await page.locator(".nav-links").isHidden());
    for (const id of ["features", "gallery", "faq", "overview"]) {
      await menu.click();
      await page.locator('.nav-links a[href="#' + id + '"]').click();
      assert(await page.locator(".nav-links").isHidden());
      assert.equal(new URL(page.url()).hash, "#" + id);
    }
  });
  await t.test(
    "landscape phone can reach every download and dismiss the dialog",
    async () => {
      await page.setViewportSize({ width: 667, height: 320 });
      await goHome();
      await page.locator(".nav-download").click();
      for (const link of await page.locator("dialog a").all()) {
        await link.focus();
        await link.scrollIntoViewIfNeeded();
        assert(await focused(link));
      }
      await page.locator(".dialog-close").click();
      assert(!(await page.locator("dialog").isVisible()));
    },
  );
  await t.test(
    "user preference changes take effect without reloading",
    async () => {
      await page.emulateMedia({ reducedMotion: "no-preference" });
      await goHome();
      assert(
        await page
          .getByRole("button", { name: "Pause site animations" })
          .isVisible(),
      );
      await page.emulateMedia({ reducedMotion: "reduce" });
      await page
        .getByRole("button", { name: "Play site animations" })
        .waitFor();
      assert.equal(
        await page
          .locator(".orbit")
          .evaluate((el) => getComputedStyle(el).animationName),
        "none",
      );
    },
  );
  for (const view of [mobile, desktop]) {
    await t.test("accessibility at " + view.width + "px", async () => {
      await page.setViewportSize(view);
      await goHome();
      await checkAccessibility(page);
      if (view === mobile) {
        await page.locator(".menu-toggle").click();
        await checkAccessibility(page);
        await page.keyboard.press("Escape");
      }
      await page.locator(".nav-download").click();
      await checkAccessibility(page);
      await page.keyboard.press("Escape");
    });
  }
  await t.test(
    "essential links and HUD controls without JavaScript",
    async () => {
      const fallback = await browser.newPage({
        javaScriptEnabled: false,
        viewport: mobile,
      });
      try {
        await fallback.goto(url);
        assert(await fallback.locator(".nav-links a").first().isVisible());
        assert.match(
          await fallback
            .locator(".hero-actions [data-download]")
            .getAttribute("href"),
          /releases\/tag\//,
        );
        assert(!(await fallback.locator(".motion-toggle").isVisible()));
        await fallback.locator('input[name="coordinates"]').check();
        assert(await fallback.locator(".hud-coordinate").isVisible());
        await fallback.locator(".thumbnails a").nth(2).click();
        assert(new URL(fallback.url()).pathname.endsWith("underwater.webp"));
      } finally {
        await fallback.close();
      }
    },
  );
  await t.test("page and asset requests complete without errors", () =>
    assert.deepEqual(errors, []),
  );
});
