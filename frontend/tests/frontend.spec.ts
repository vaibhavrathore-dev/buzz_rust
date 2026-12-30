import { test, expect } from "@playwright/test";
import { randomUUID } from "node:crypto";
test("navigation and responsive product tour", async ({ page }) => {
  for (const width of [320, 375, 430, 768, 820, 1024, 1440, 1920]) {
    await page.setViewportSize({ width, height: 850 });
    await page.goto("/");
    await page.locator("h1").waitFor();
    await page.evaluate(() => document.fonts.ready);
    expect(
      await page.evaluate(() => document.documentElement.scrollWidth),
    ).toBe(width);
    if (width < 801) {
      await page.getByRole("button", { name: "Menu" }).click();
      await page.locator(".mobile").getByText("Features").click();
      await expect(page).toHaveURL(/#features/);
    }
    await page.getByText("Explore BUZZ").click();
    await page.getByLabel("Next preview").click();
    await expect(page.locator(".caption")).toContainText("Find your college");
  }
});
test("tab session, dependent choices, explicit review, sections and logout", async ({
  page,
}) => {
  const session = randomUUID();
  let attempts = 0,
    expired = false;
  await page.route("http://127.0.0.1:5173/api/**", async (route) => {
    const req = route.request(),
      url = new URL(req.url()),
      path = url.pathname.slice(4);
    const json = (data: unknown) => route.fulfill({ json: data });
    if (path === "/login")
      return route.fulfill({ status: 201, body: "Your token is " + session });
    if (expired || req.headers().authorization !== "Bearer " + session)
      return route.fulfill({ status: 401 });
    if (path === "/me")
      return json({
        id: "user",
        username: "Student",
        email: "student@example.com",
      });
    if (path === "/colleges")
      return json([
        { id: 1, name: "One" },
        { id: 2, name: "Two" },
      ]);
    if (path === "/colleges/1/departments")
      return json([{ id: 13, name: "Design" }]);
    if (path === "/colleges/2/departments")
      return json([{ id: 15, name: "Computing" }]);
    if (path === "/colleges/13/programs") return json([]);
    if (path === "/colleges/15/programs")
      return json([
        { id: 42, program_name: "Engineering", total_semesters: 8 },
      ]);
    if (path === "/enrollments") {
      expect(req.postDataJSON()).toEqual({
        student_id: "user",
        college_d_id: 15,
        program_id: 42,
        batch_year: 2025,
        uni_roll_no: "UA",
        college_roll_no: "CB",
      });
      return json(
        ++attempts === 1
          ? { result: "NO APPLICABLE CURRICULUM", enrollment_id: null }
          : { result: "CREATED", enrollment_id: 77 },
      );
    }
    if (path === "/sections") {
      expect(url.searchParams.get("enrollment_id")).toBe("77");
      if (url.searchParams.get("semester") === "3")
        return route.fulfill({ status: 500 });
      return json(
        url.searchParams.get("semester") === "1"
          ? [{ section_id: 8, section_name: "A" }]
          : [],
      );
    }
    if (path === "/logout") return route.fulfill({ status: 204 });
    return route.abort();
  });
  await page.setViewportSize({ width: 320, height: 710 });
  const click = (name: string) =>
    page.getByRole("button", { name, exact: false }).first().click();
  await page.goto("/dashboard");
  await expect(page).toHaveURL(/login/);
  const login = async () => {
    await page.getByLabel("Email address").fill("student@example.com");
    await page.locator("input[name=password]").fill(randomUUID());
    await click("Log in");
    await expect(page.locator("h1")).toHaveText("Find your college");
  };
  await login();
  for (const name of ["One", "Design"]) await click(name);
  await expect(page.getByText("No options available yet.")).toBeVisible();
  for (const name of ["Back", "Back", "Two", "Computing", "Engineering"])
    await click(name);
  await page.getByLabel("Admission batch year").fill("2025");
  await page.getByLabel("College roll number").fill("CB");
  await page.getByLabel("University roll number").fill("UA");
  await click("Review enrollment");
  expect(attempts).toBe(0);
  await click("Confirm enrollment");
  await expect(page.getByRole("alert")).toContainText("curriculum");
  await click("Confirm enrollment");
  const select = page.getByLabel("Current semester");
  await select.selectOption("1");
  await click("Section A");
  await select.selectOption("2");
  await expect(page.getByText(/No sections available/)).toBeVisible();
  await select.selectOption("3");
  await expect(page.getByRole("alert")).toBeVisible();
  await page.getByText("Open dashboard").click();
  await page.reload();
  await expect(page.locator("dl")).toContainText("Not selected");
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(
    320,
  );
  await page.locator("summary").click();
  await click("Log out");
  await expect(page).toHaveURL(/login/);
  await login();
  expired = true;
  await page.reload();
  await expect(page).toHaveURL(/login/);
});

test("direct auth routes, validation and registration conflict", async ({
  page,
}) => {
  await page.route("http://127.0.0.1:5173/api/**", (route) =>
    route.fulfill({ status: 409 }),
  );
  await page.goto("/register");
  await page.getByRole("button", { name: "Create account" }).click();
  await expect(page.getByRole("alert")).toContainText("name");
  await page.getByLabel("Full name").fill("Test Student");
  await page.getByLabel("Username").fill("fixture");
  await page.getByLabel("Email address").fill("student@example.com");
  await page.locator("[name=password]").fill(randomUUID());
  await page.getByRole("button", { name: "Create account" }).click();
  await expect(page.getByRole("alert")).toContainText("already registered");
  await page.goto("/login");
  await expect(page.locator("h1")).toHaveText("Welcome back");
});

test("desktop motion and deep links into the tour", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.goto("/");
  await page.getByRole("button", { name: "Preview Classrooms" }).click();
  await expect(page.locator(".caption h2")).toHaveText("Classrooms");
  await page.getByRole("button", { name: "Previous preview" }).click();
  await expect(page.locator(".caption h2")).toHaveText("Timetable");
  await page.evaluate(() =>
    window.scrollTo({
      top: document.querySelector<HTMLElement>("#tour")!.offsetTop,
      behavior: "instant",
    }),
  );
  await expect(page.locator(".caption h2")).toHaveText("Meet BUZZ");
});
