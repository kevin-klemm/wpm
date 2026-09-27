import { expect, test, type Page } from '@playwright/test';

/** Types the word under the cursor, plus a space unless told otherwise. */
async function typeActiveWord(page: Page, { space = true } = {}): Promise<string> {
  const word = (await page.locator('.word.active').textContent()) ?? '';
  await page.keyboard.type(space ? `${word} ` : word);
  return word;
}

async function choose(page: Page, label: string): Promise<void> {
  await page.getByRole('button', { name: label, exact: true }).click();
}

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await page.evaluate(() => {
    localStorage.clear();
  });
  await page.reload();
});

test('completes a words test and shows the result', async ({ page }) => {
  // A fake clock paces the typing; tests under a second are not recorded.
  await page.clock.install();
  await page.reload();
  await choose(page, 'words');
  await choose(page, '10');
  await expect(page.locator('.counter')).toHaveText('0/10');

  for (let i = 0; i < 9; i++) {
    await typeActiveWord(page);
    await page.clock.runFor(400);
  }
  await typeActiveWord(page, { space: false });

  const result = page.getByRole('region', { name: 'Result' });
  await expect(result).toBeVisible();
  await expect(result.locator('.stat.hero').first()).toContainText('wpm');
  await expect(result.getByText('words 10')).toBeVisible();
  await expect(result.getByText('new personal best')).toBeVisible();
  await expect(result.locator('.line.wpm')).toHaveAttribute('d', /^M/);
});

test('ends a timed test when the clock runs out', async ({ page }) => {
  await page.clock.install();
  await page.reload();
  await choose(page, '15');
  await typeActiveWord(page);
  await page.clock.runFor(8_000);
  await expect(page.locator('.counter')).toHaveText('7');
  await page.clock.runFor(8_000);
  await expect(page.getByRole('region', { name: 'Result' })).toBeVisible();
  await expect(page.getByText('15.0s')).toBeVisible();
});

test('scrolls typed lines out of view', async ({ page }) => {
  await choose(page, '60');
  const first = await page.locator('.word').first().textContent();
  const top = async () => (await page.locator('.word.active').boundingBox())?.y ?? 0;
  const startTop = await top();

  for (let i = 0; i < 40; i++) await typeActiveWord(page);

  await expect(page.locator('.word').first()).not.toHaveText(first ?? '');
  // The active line settles on the second visible line and stays there.
  expect(await top()).toBeGreaterThan(startTop);
  expect(await top()).toBeLessThan(startTop + 100);
});

test('marks mistakes and lets them be corrected', async ({ page }) => {
  const word = (await page.locator('.word.active').textContent()) ?? '';
  await page.keyboard.type(`${word.slice(0, -1)}#`);
  await expect(page.locator('.word.active .letter.incorrect')).toHaveCount(1);
  await page.keyboard.press('Backspace');
  await expect(page.locator('.word.active .letter.incorrect')).toHaveCount(0);
});

test('restarts with new text on tab', async ({ page }) => {
  await page.keyboard.type('abc');
  await page.keyboard.press('Tab');
  await expect(
    page.locator('.word.active .letter.correct, .word.active .letter.incorrect'),
  ).toHaveCount(0);
  await expect(page.locator('.live-wpm')).toHaveText('');
});

test('remembers settings across visits', async ({ page }) => {
  await choose(page, 'quote');
  await choose(page, 'short');
  await page.reload();
  await expect(page.getByRole('button', { name: 'quote', exact: true })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  await expect(page.getByRole('button', { name: 'short', exact: true })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
});

test('ends a zen session with escape', async ({ page }) => {
  await page.clock.install();
  await page.reload();
  await choose(page, 'zen');
  await page.keyboard.type('whatever comes to mind ');
  await page.clock.runFor(3_000);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('region', { name: 'Result' })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Result' }).getByText('zen')).toBeVisible();
});
