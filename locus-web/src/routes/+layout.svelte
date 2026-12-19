<script lang="ts">
	import { page } from '$app/state';
	import '$lib/styles/theme.css';

	let { children } = $props();

	const siteUrl = 'https://locus.black';
	const canonicalHref = $derived(`${siteUrl}${page.url.pathname}`);
	const preview = `${siteUrl}/locus-social.png`;
	const previewAlt =
		'Locus — Compress agent memory. Keep the decision. A gold layer stands out in a stack of five memory nodes.';
	const website = {
		'@context': 'https://schema.org',
		'@type': 'WebSite',
		name: 'Locus',
		url: siteUrl,
		image: preview,
		publisher: {
			'@type': 'Organization',
			name: 'Entasis Labs',
			url: 'https://github.com/EntasisLabs'
		},
		about: {
			'@type': 'SoftwareSourceCode',
			name: 'Locus',
			codeRepository: 'https://github.com/EntasisLabs/locus',
			programmingLanguage: 'Rust',
			image: `${siteUrl}/locus-512.png`
		}
	};
</script>

<svelte:head>
	<link rel="icon" href="/favicon.ico" sizes="16x16 32x32 48x48" />
	<link rel="icon" href="/favicon.svg" type="image/svg+xml" sizes="any" />
	<link rel="apple-touch-icon" href="/apple-touch-icon.png" sizes="180x180" />
	<link rel="manifest" href="/site.webmanifest" />
	<meta name="application-name" content="Locus" />
	<meta name="apple-mobile-web-app-title" content="Locus" />
	<meta name="author" content="Entasis Labs" />
	<meta name="robots" content={page.status >= 400 ? 'noindex' : 'index, follow'} />
	{#if page.status < 400}
		<link rel="canonical" href={canonicalHref} />
		<meta property="og:site_name" content="Locus" />
		<meta property="og:type" content="website" />
		<meta property="og:url" content={canonicalHref} />
		<meta property="og:image" content={preview} />
		<meta property="og:image:type" content="image/png" />
		<meta property="og:image:width" content="1200" />
		<meta property="og:image:height" content="630" />
		<meta property="og:image:alt" content={previewAlt} />
		<meta name="twitter:card" content="summary_large_image" />
		<meta name="twitter:image" content={preview} />
		<meta name="twitter:image:alt" content={previewAlt} />
		<meta name="twitter:site" content="@entasislabs" />
		<meta name="twitter:creator" content="@entasislabs" />
		<!-- eslint-disable-next-line svelte/no-at-html-tags -->
		{@html `<script type="application/ld+json">${JSON.stringify(website)}</scr` + 'ipt>'}
	{/if}
</svelte:head>
{@render children()}
