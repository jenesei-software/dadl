import { expect, test } from "@playwright/test";

test("refresh login, history panel, CSV export, and sign out", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "E2E App" })).toBeVisible();
  await expect(page.getByRole("alert")).toContainText("UNAUTHENTICATED");

  await page.getByLabel("Refresh token").fill("e2e-refresh");
  await page.getByRole("button", { name: "Refresh" }).click();
  await expect(page.getByText("E2E Issue [open]")).toBeVisible();
  expect(await page.evaluate(() => window.localStorage.getItem("dadl.token"))).toBe(
    "e2e-access-2",
  );
  expect(
    await page.evaluate(() => window.localStorage.getItem("dadl.refresh_token")),
  ).toBe("e2e-refresh-2");

  await page
    .locator("tr", { hasText: "E2E Issue" })
    .getByRole("button", { name: "Open" })
    .click();
  await expect(page.getByRole("heading", { name: "Issue Detail" })).toBeVisible();
  await page.getByRole("button", { name: "History" }).click();
  const history = page.getByRole("region", { name: "Workflow history" });
  await expect(history.getByText("in_progress")).toBeVisible();
  await expect(history.getByText("admin-uuid")).toBeVisible();

  const downloadPromise = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export CSV" }).click();
  const download = await downloadPromise;
  expect(download.suggestedFilename()).toBe("issue-issue-1-history.csv");

  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page.getByLabel("Bearer token")).toHaveValue("");
  await expect(page.getByLabel("Refresh token")).toHaveValue("");
  expect(await page.evaluate(() => window.localStorage.getItem("dadl.token"))).toBeNull();
  expect(
    await page.evaluate(() => window.localStorage.getItem("dadl.refresh_token")),
  ).toBeNull();
});
