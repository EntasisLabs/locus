import { expect, test } from '@playwright/test';
import demo from '../lib/data/compression.json' with { type: 'json' };

test.use({ contextOptions: { reducedMotion: 'reduce' } });

for (const width of [320, 393, 768, 1024, 1440]) {
	test('Compression and navigation at ' + width + 'px', async ({ page }) => {
		await page.setViewportSize({ width, height: 860 });
		await page.goto('/', { waitUntil: 'networkidle' });
		const demoPanel = page.getByRole('figure', { name: 'Compression walkthrough' });
		const advance = demoPanel.getByRole('button', { name: /Compress|Reset/i });
		const position = () =>
			advance.evaluate((el) => {
				const rect = el.getBoundingClientRect();
				return [rect.left + window.scrollX, rect.top + window.scrollY, rect.width, rect.height].map(
					Math.round
				);
			});
		const start = await position();
		for (const pass of demo.passes) {
			await advance.click();
			await expect(demoPanel.locator('svg .plate:not(.gone)')).toHaveCount(pass.points.length);
			await expect(demoPanel.getByRole('status')).toContainText(
				'→ ' + pass.points.length + ' point'
			);
			await expect(demoPanel.getByRole('status')).toContainText(demo.notes[2]);
			expect(await position()).toEqual(start);
			for (const [index, note] of demo.notes.entries()) {
				const button = demoPanel
					.getByRole('group', { name: 'Inspect a note' })
					.getByRole('button')
					.nth(index);
				await button.click();
				await expect(demoPanel.getByRole('status')).toContainText(note);
				await expect(demoPanel.getByRole('status')).toContainText(
					pass.points.includes(note) ? 'Kept' : 'Omitted'
				);
				expect(await position()).toEqual(start);
			}
			await demoPanel.getByRole('button', { name: /Validation rule/ }).click();
		}
		await advance.click();
		await expect(demoPanel.getByRole('button', { name: /raw/i })).toHaveAttribute(
			'aria-pressed',
			'true'
		);
		if (width < 741) {
			const menu = page.getByRole('button', { name: 'Menu' });
			await menu.click();
			await page.keyboard.press('Escape');
			await expect(menu).toBeFocused();
			await menu.click();
		}
		await page.getByRole('navigation').getByText('Integrations').click();
		await expect(page).toHaveURL(/#surfaces$/);
		await expect(page.locator('#surfaces h2')).toBeInViewport({ ratio: 1 });
		expect(
			await page.locator('#surfaces h2').evaluate((el) => el.getBoundingClientRect().top)
		).toBeGreaterThanOrEqual(63);
		for (const tab of await page.getByRole('tab').all()) {
			await tab.click();
			await expect(tab).toHaveAttribute('aria-selected', 'true');
			expect(
				await page.evaluate(() =>
					Array.from(document.querySelectorAll('pre,body'))
						.filter((el) => el.scrollWidth > el.clientWidth + 1)
						.map((el) => el.tagName)
				)
			).toEqual([]);
		}
	});
}
test('The inspector, trace and quickstart share the SDK capture', async ({ page }) => {
	await page.goto('/', { waitUntil: 'networkidle' });
	await page.getByText('Inspect the retrieval trace').click();
	const trace = await page.locator('#recall details pre').innerText();
	expect(JSON.parse(trace)).toEqual(demo.explain);
	const tab = page.getByRole('tab', { name: 'Content' });
	await tab.press('Home');
	for (const line of demo.node.split('\n')) {
		await expect(page.locator('#layer-panel pre')).toHaveText(line);
		await page.keyboard.press('ArrowRight');
	}
	await page.locator('header').getByText('Quickstart').click();
	await expect(page).toHaveURL(/quickstart\/?$/);
	const readArgs = async (name: string) =>
		JSON.parse(await page.locator('section').filter({ hasText: name }).locator('pre').innerText());
	expect((await readArgs('store_context arguments')).node).toEqual(demo.node);
	expect((await readArgs('get_context arguments')).context_keywords).toEqual([demo.query]);
});
test('Copy announces success and allows manual recovery', async ({ page }) => {
	await page.addInitScript(() => {
		let blocked = false;
		Object.defineProperty(navigator, 'clipboard', {
			value: {
				writeText: async (text: string) => {
					if (blocked) throw new Error('denied');
					blocked = true;
					document.body.dataset.copied = text;
				}
			}
		});
	});
	await page.goto('/', { waitUntil: 'networkidle' });
	const copy = page.getByRole('button', { name: 'Copy full STTP node' });
	await copy.click();
	await expect(page.locator('body')).toHaveAttribute('data-copied', demo.node);
	await expect(page.locator('#layer-panel [role=status]')).toHaveText('full STTP node copied.');
	await copy.click();
	const fallback = page.getByRole('textbox', { name: 'full STTP node' });
	await expect(fallback).toBeFocused();
	expect(
		await fallback.evaluate((el: HTMLTextAreaElement) =>
			el.value.slice(el.selectionStart, el.selectionEnd)
		)
	).toBe(demo.node);
});
