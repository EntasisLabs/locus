<script lang="ts">
	import { resolve } from '$app/paths';
	import AppNav from '$lib/components/AppNav.svelte';
	import CopyButton from '$lib/components/CopyButton.svelte';

	const verifyCmd = `cargo check --workspace
cargo test --workspace
cargo check --examples -p locus-sdk`;
</script>

<svelte:head>
	<title>Deployment &amp; Operations | Locus</title>
	<meta
		name="description"
		content="Deployment guardrails, storage targets, health signals, and incident runbooks for Locus."
	/>
</svelte:head>

<AppNav active="ops" />

<main>
	<section class="page-hero">
		<div class="shell">
			<span class="eyebrow">Deployment &amp; Operations</span>
			<h1>Production guardrails and runbooks.</h1>
			<p class="section-lede">
				Storage boundaries, release readiness checks, and triage steps for self-hosted MCP and
				gateway deployments.
			</p>
		</div>
	</section>

	<section class="section">
		<div class="shell ops-grid">
			<article class="panel">
				<h2>Storage &amp; deployment notes</h2>
				<ul>
					<li>
						<strong>SQLite persistence:</strong> Pass <code>LOCUS_GATEWAY_BACKEND=sqlite</code>, set
						<code>LOCUS_GATEWAY_SQLITE_PATH=/data/locus-gateway.sqlite</code>, and mount
						<code>/data</code> so gateway restarts keep stored nodes.
					</li>
					<li>
						<strong>SurrealDB 3.x → 4.x:</strong> Data-dir upgrades are one-way; snapshot volumes before
						bumping the SurrealDB adapter.
					</li>
					<li>
						<strong>Cloudflare Durable Objects:</strong> One SQLite instance per named object; shard by
						tenant or agent workspace ID.
					</li>
					<li>
						<strong>Strict STTP validation:</strong> Malformed payloads fail fast at ingest instead of
						silently degrading recall quality.
					</li>
				</ul>
			</article>

			<article class="panel">
				<div class="panel-head">
					<h2>Release readiness checks</h2>
					<CopyButton text={verifyCmd} />
				</div>
				<pre class="code-frame"><code>{verifyCmd}</code></pre>
				<p class="note">
					Run workspace checks before cutting a release tag or publishing updated container images.
				</p>
			</article>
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
			<a href={resolve('/docs')}>Docs</a>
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
	}

	.ops-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 16px;
	}

	.panel {
		min-width: 0;
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border);
		border-radius: var(--radius-lg);
		padding: 22px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.panel-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.panel h2 {
		font-size: 18px;
		line-height: 24px;
		font-weight: 600;
		color: var(--locus-ink-1);
	}

	.panel ul {
		padding-left: 18px;
		display: flex;
		flex-direction: column;
		gap: 10px;
		font-size: 14px;
		line-height: 22px;
		color: var(--locus-ink-2);
	}

	.panel strong {
		color: var(--locus-ink-1);
		font-weight: 600;
	}

	.note {
		font-size: 13px;
		line-height: 20px;
		color: var(--locus-ink-2);
	}

	@media (max-width: 820px) {
		.ops-grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
