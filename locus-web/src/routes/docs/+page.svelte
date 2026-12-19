<script lang="ts">
	import { resolve } from '$app/paths';
	import AppNav from '$lib/components/AppNav.svelte';

	const docGroups = [
		{
			tag: 'Manual & API',
			title: 'mdBook + rustdoc',
			desc: 'Full workspace manual and generated Rust API docs for locus-core-rs, locus-sdk, locus-mcp, and locus-gateway.',
			staticPath: '/docs/technical/index.html',
			path: '',
			cta: 'Open manual & API →'
		},
		{
			tag: 'Protocol',
			title: 'STTP Typed IR & AVEC',
			desc: 'Four-layer wire format (Provenance, Envelope, Content, Metrics) and AVEC scoring math (ρ, κ, ψ).',
			staticPath: '',
			path: 'blob/main/docs/sttp_typed_ir_language_spec.md',
			cta: 'Read STTP specification →'
		},
		{
			tag: 'SDK',
			title: 'Primitives & Reflex',
			desc: 'In-process Rust guide for find, recall, explain, aggregate, transform, schema, and MemoryReflexService.',
			staticPath: '',
			path: 'blob/main/locus-sdk/README.md',
			cta: 'Read locus-sdk →'
		},
		{
			tag: 'MCP',
			title: 'MCP Server Integration',
			desc: 'Connect Claude, Cursor, or custom MCP clients over stdio or Docker with persistent volume storage.',
			staticPath: '',
			path: 'blob/main/locus-mcp/README.md',
			cta: 'Read locus-mcp →'
		},
		{
			tag: 'Gateway',
			title: 'HTTP + gRPC Service',
			desc: 'Multi-agent gateway deployment flags, SQLite persistence, and health endpoints.',
			staticPath: '',
			path: 'blob/main/locus-gateway/README.md',
			cta: 'Read locus-gateway →'
		},
		{
			tag: 'Releases',
			title: 'Versioning & Security',
			desc: 'Release readiness checklist, workspace tag prefixes, and crate changelogs.',
			staticPath: '',
			path: 'blob/main/docs/release.md',
			cta: 'Read release guide →'
		}
	];
</script>

<svelte:head>
	<title>Docs | Locus</title>
	<meta
		name="description"
		content="Locus documentation hub: STTP specification, Rust SDK, MCP server, HTTP/gRPC gateway, and release runbooks."
	/>
</svelte:head>

<AppNav active="docs" />

<main>
	<section class="page-hero">
		<div class="shell">
			<span class="eyebrow">Documentation</span>
			<h1>Protocol specs, SDK guides, and runbooks.</h1>
			<p class="section-lede">
				Everything behind the four surfaces—from STTP layer validation and AVEC scoring math to
				production deployment runbooks.
			</p>
			<div class="hero-actions">
				<a href={resolve('/quickstart')} class="btn btn-primary">Quickstart</a>
				<a href={resolve('/deployment-operations')} class="btn btn-secondary">Deploy &amp; Ops</a>
			</div>
		</div>
	</section>

	<section class="section">
		<div class="shell">
			<div class="docs-grid">
				{#each docGroups as doc (doc.title)}
					<article class="doc-card">
						<span class="eyebrow eyebrow-muted">{doc.tag}</span>
						<h2>{doc.title}</h2>
						<p>{doc.desc}</p>
						{#if doc.staticPath}
							<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
							<a href={doc.staticPath} class="text-link mono">
								{doc.cta}
							</a>
						{:else}
							<a
								href={`https://github.com/entasislabs/locus/${doc.path}`}
								target="_blank"
								rel="noreferrer"
								class="text-link mono"
							>
								{doc.cta}
							</a>
						{/if}
					</article>
				{/each}
			</div>
		</div>
	</section>
</main>

<footer class="site-footer">
	<div class="shell site-footer-inner">
		<div class="footer-brand">
			<span>Locus</span>
			<span class="sep">·</span>
			<span class="org">Entasis Labs</span>
		</div>
		<div class="site-footer-links">
			<a href={resolve('/')}>Home</a>
			<a href={resolve('/quickstart')}>Quickstart</a>
			<a href={resolve('/deployment-operations')}>Deploy</a>
		</div>
	</div>
</footer>

<style>
	.page-hero {
		padding: clamp(44px, 5vw, 72px) 0 48px;
	}

	.page-hero h1 {
		font-size: clamp(36px, 4.4vw, 52px);
		line-height: 1.08;
		font-weight: 600;
		letter-spacing: -0.03em;
		color: var(--locus-ink-1);
		max-width: 18ch;
	}

	.hero-actions {
		margin-top: 22px;
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
	}

	.docs-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 16px;
	}

	.doc-card {
		min-width: 0;
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border);
		border-radius: var(--radius-lg);
		padding: 20px;
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		gap: 10px;
	}

	.doc-card h2 {
		font-size: 18px;
		line-height: 24px;
		font-weight: 600;
		color: var(--locus-ink-1);
	}

	.doc-card p {
		font-size: 14px;
		line-height: 22px;
		color: var(--locus-ink-2);
	}

	.text-link {
		margin-top: 6px;
		font-size: 13px;
		color: var(--locus-tier-weekly);
	}

	.text-link:hover {
		color: var(--locus-tier-monthly);
	}

	@media (max-width: 900px) {
		.docs-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}

	@media (max-width: 640px) {
		.docs-grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
