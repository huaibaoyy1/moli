import { createBrowser } from "../../../bindings/node/release/index.js";

const browser = await createBrowser();
try {
  const page = await browser.newPage();
  await page.goto("https://example.com");
  console.log(await page.evaluate("document.title"));
} finally {
  await browser.close();
}
