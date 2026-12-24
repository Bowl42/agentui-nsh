// Verifies source TodoList progress semantics, item states and translated words.
import { expect, open, test } from "nsh/test";
test("Default names five plan items and reports forty percent", async () => {
  using app = await open("./fixtures/todo-stories.tsx");
  expect(app.accessibility("id:default")?.name).toBe("Plan");
  expect(app.count("id:default >> role:group")).toBe(5);
  expect(app.shows("id:default >> role:group[Done: Inspect acme]")).toBe(true);
  expect(app.shows("id:default >> role:group[In progress: Update example]")).toBe(true);
  expect(app.accessibility("id:default >> role:progressbar[2 of 5]")?.value).toBe("40%");
  expect(app.spanStyle("id:default >> text:Update example").fontWeight).toBe(500);
});
test("Labels names the region count and each translated status", async () => {
  using app = await open("./fixtures/todo-stories.tsx");
  expect(app.accessibility("id:labels")?.name).toBe("Tasks");
  expect(app.texts()).toContain("2/5 finished");
  for (const label of ["Finished: Inspect acme", "Working: Update example", "Waiting: Run checks"])
    expect(app.shows(`id:labels >> role:group[${label}]`)).toBe(true);
});
