import { expect, test } from '@playwright/test';

test.use({ javaScriptEnabled: false });

for (const [path, title] of [
	['/', 'Locus — Compress agent memory. Keep the decision.'],
	['/quickstart', 'Quickstart | Locus'],
	['/docs', 'Documentation | Locus'],
	['/deployment-operations', 'Deployment & Operations | Locus']
]) {
	test(path + ' has Locus metadata without JavaScript', async ({ page }) => {
		const response = await page.goto(path, { waitUntil: 'domcontentloaded' });
		expect(response?.status()).toBe(200);
		await expect(page).toHaveTitle(title);
		const description = await page.locator('meta[name="description"]').getAttribute('content');
		expect(description).toContain('Locus');
		const canonical = 'https://locus.black' + (path === '/docs' ? '/docs/' : path);
		await expect(page.locator('link[rel="canonical"]')).toHaveAttribute('href', canonical);
		await expect(page.locator('link[rel="icon"][type="image/svg+xml"]')).toHaveAttribute(
			'href',
			'/favicon.svg'
		);
		await expect(page.locator('link[rel="apple-touch-icon"]')).toHaveAttribute(
			'href',
			'/apple-touch-icon.png'
		);
		await expect(page.locator('meta[property="og:url"]')).toHaveAttribute('content', canonical);
		await expect(page.locator('meta[name="twitter:card"]')).toHaveAttribute(
			'content',
			'summary_large_image'
		);
		for (const [attribute, prefix] of [
			['property', 'og'],
			['name', 'twitter']
		]) {
			const tag = (key: string) => page.locator(`meta[${attribute}="${prefix}:${key}"]`);
			await expect(tag('title')).toHaveAttribute('content', title);
			await expect(tag('description')).toHaveAttribute('content', description!);
			await expect(tag('image')).toHaveAttribute('content', 'https://locus.black/locus-social.png');
			await expect(tag('image:alt')).toHaveAttribute('content', /Locus/);
		}
	});
}

test('Brand assets resolve and the sitemap omits starter routes', async ({ request }) => {
	const icon = await request.get('/favicon.svg');
	expect(await icon.text()).toContain('<title>Locus</title>');
	const manifest = await (await request.get('/site.webmanifest')).json();
	expect(manifest.name).toBe('Locus');
	// The local SvelteKit preview serves ICO files without a MIME type.
	const ico = await request.get('/favicon.ico');
	expect(ico.status()).toBe(200);
	expect([...(await ico.body()).subarray(0, 6)]).toEqual([0, 0, 1, 0, 3, 0]);
	for (const url of [
		'/apple-touch-icon.png',
		'/locus-social.png',
		...manifest.icons.map((icon: { src: string }) => icon.src)
	]) {
		const asset = await request.get(url);
		expect(asset.status()).toBe(200);
		expect(asset.headers()['content-type']).toMatch(/^image\//);
	}
	const sitemap = await request.get('/sitemap.xml');
	expect(await sitemap.text()).not.toContain('locus.black/demo');
});
