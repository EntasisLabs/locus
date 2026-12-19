<script lang="ts">
	import { resolve } from '$app/paths';
	import AppNav from '$lib/components/AppNav.svelte';
</script>

<svelte:head>
	<title>Docs Hub | Locus</title>
	<meta
		name="description"
		content="Locus documentation hub: STTP typed IR specification, AVEC state scoring, Core Data Atlas, SDK Systems Map, mdBook guides, and rustdoc."
	/>
</svelte:head>

<AppNav active="docs" />

<main>
	<section class="page-hero obsidian">
		<div class="shell">
			<span class="band-eyebrow">Documentation</span>
			<h1>Protocol specs, guides, and API reference.</h1>
			<p class="band-lede">
				Start with the Quickstart to run Locus, or dive into the STTP four-layer typed IR, AVEC
				state scoring model, storage schemas, and workspace rustdoc below.
			</p>
		</div>
	</section>

	<section class="band">
		<div class="shell">
			<div class="docs-grid">
				<article class="doc-card featured">
					<span class="doc-tag">Guides + API</span>
					<h2>mdBook + workspace rustdoc</h2>
					<p>
						Generated technical documentation combining architecture guides, cookbooks, and full
						Rust crate API docs in one site.
					</p>
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a href="/docs/technical/index.html" class="btn btn-dark">Open technical docs</a>
				</article>

				<article class="doc-card">
					<span class="doc-tag">Protocol & Data</span>
					<h2>Core Data Atlas</h2>
					<p>
						Data relationships across the 4 shared tables, validation rules, idempotency, and
						sync-checkpoint semantics.
					</p>
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a href="/docs/core-data-atlas.html" class="doc-link">Open data atlas →</a>
				</article>

				<article class="doc-card">
					<span class="doc-tag">SDK Internals</span>
					<h2>SDK Systems Map</h2>
					<p>
						Service topology for the six primitives, provider routing, fallback policies, and
						MemoryReflex gating.
					</p>
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a href="/docs/sdk-systems-map.html" class="doc-link">Open systems map →</a>
				</article>

				<article class="doc-card">
					<span class="doc-tag">Specification</span>
					<h2>STTP Typed IR & AVEC</h2>
					<p>
						Grammar and strict validation rules for the four-layer STTP node format (provenance,
						envelope, content, metrics) and AVEC vector scoring.
					</p>
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a href="/docs/sttp_typed_ir_language_spec.md" class="doc-link">Read STTP spec →</a>
				</article>

				<article class="doc-card">
					<span class="doc-tag">Operations</span>
					<h2>Deployment & Runbooks</h2>
					<p>
						Environment matrix, storage backend selection (SQLite, SurrealDB 4.1, Durable Objects),
						observability, and recovery checklists.
					</p>
					<a href={resolve('/deployment-operations')} class="doc-link">Open deploy guide →</a>
				</article>

				<article class="doc-card">
					<span class="doc-tag">Policy</span>
					<h2>Versioning & Security</h2>
					<p>
						SemVer policy across namespaced crate release lines, secret handling, and release
						orchestration.
					</p>
					<div class="inline-links">
						<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
						<a href="/docs/versioning.md" class="doc-link">Versioning →</a>
						<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
						<a href="/docs/security.md" class="doc-link">Security →</a>
					</div>
				</article>
			</div>
		</div>
	</section>
</main>

<footer class="site-footer">
	<div class="shell site-footer-inner">
		<span>Locus Docs · Apache-2.0</span>
		<div class="site-footer-links">
			<a href={resolve('/')}>Home</a>
			<a href={resolve('/quickstart')}>Quickstart</a>
			<a href={resolve('/deployment-operations')}>Deploy</a>
		</div>
	</div>
</footer>

<style>
	.page-hero {
		padding: clamp(44px, 5vw, 72px) 0;
	}

	.page-hero h1 {
		font-size: clamp(36px, 4.4vw, 54px);
		font-weight: 600;
		color: var(--frost);
	}

	.docs-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 18px;
	}

	.doc-card {
		background: var(--card-elevated);
		border: 1px solid var(--line-strong);
		border-radius: 10px;
		padding: 22px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.doc-card.featured {
		background: var(--card);
		border-color: var(--accent);
	}

	.doc-tag {
		font: 600 11px/1 var(--font-code);
		letter-spacing: 0.08em;
		text-transform: uppercase;
		color: var(--accent);
	}

	.doc-card h2 {
		font-size: 20px;
		font-weight: 600;
		color: var(--text-1);
	}

	.doc-card p {
		font-size: 14.5px;
		line-height: 1.58;
		color: var(--text-2);
		flex: 1;
	}

	.doc-link {
		font-size: 14px;
		font-weight: 600;
		color: var(--accent);
		text-decoration: none;
	}

	.doc-link:hover {
		text-decoration: underline;
		text-underline-offset: 4px;
	}

	.inline-links {
		display: flex;
		gap: 18px;
		flex-wrap: wrap;
	}

	@media (max-width: 900px) {
		.docs-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}

	@media (max-width: 600px) {
		.docs-grid {
			grid-template-columns: 1fr;
		}
	}
</style>
