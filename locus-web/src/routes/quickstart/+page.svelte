<script lang="ts">
	import { resolve } from '$app/paths';
	import AppNav from '$lib/components/AppNav.svelte';
	import CopyButton from '$lib/components/CopyButton.svelte';

	const mcpCmd = `docker run --rm -i -v "$PWD/locus-data:/data" ghcr.io/entasislabs/locus-mcp:0.6.0`;
	const gatewayCmd = `docker run -d --rm -p 127.0.0.1:8080:8080 -p 127.0.0.1:8081:8081 -e LOCUS_GATEWAY_BACKEND=sqlite -e LOCUS_GATEWAY_SQLITE_PATH=/data/locus-gateway.sqlite -v "$PWD/locus-data:/data" ghcr.io/entasislabs/locus-gateway:0.7.0`;
	const sdkCmd = `cargo add locus-sdk locus-core-rs`;
	const sourceCmd = `cargo run -p locus-sdk --example memory_composition
cargo run -p locus-sdk --example memory_reflex
LOCUS_MCP_IN_MEMORY=true cargo run --manifest-path locus-mcp/Cargo.toml`;
</script>

<svelte:head>
	<title>Quickstart | Locus</title>
	<meta
		name="description"
		content="Quickstart guide for Locus: run the MCP Docker image, Rust SDK, HTTP/gRPC gateway, or local source workspace."
	/>
</svelte:head>

<AppNav active="quickstart" />

<main>
	<section class="page-hero">
		<div class="shell">
			<span class="eyebrow">Quickstart</span>
			<h1>Run Locus in two minutes.</h1>
			<p class="section-lede">
				Start with the containerized MCP server to give an agent persistent memory right away, then
				add the Rust SDK or HTTP/gRPC gateway when you want deeper integration.
			</p>
		</div>
	</section>

	<section class="section">
		<div class="shell">
			<div class="qs-grid">
				<article class="qs-card">
					<div class="qs-head">
						<h2>1. MCP via Docker</h2>
						<CopyButton text={mcpCmd} />
					</div>
					<p>
						Fastest path for Claude, Cursor, and MCP clients. Mount <code>/data</code> to persist state.
					</p>
					<pre class="code-frame"><code>{mcpCmd}</code></pre>
				</article>

				<article class="qs-card">
					<div class="qs-head">
						<h2>2. Rust SDK in-process</h2>
						<CopyButton text={sdkCmd} />
					</div>
					<p>Embed the same recall, explain, and compression primitives directly in Rust.</p>
					<pre class="code-frame"><code>{sdkCmd}</code></pre>
				</article>

				<article class="qs-card">
					<div class="qs-head">
						<h2>3. Gateway (HTTP + gRPC)</h2>
						<CopyButton text={gatewayCmd} />
					</div>
					<p>
						HTTP listens on <code>:8080</code> and gRPC on <code>:8081</code> with SQLite persisted
						in <code>/data</code>.
					</p>
					<pre class="code-frame"><code>{gatewayCmd}</code></pre>
				</article>

				<article class="qs-card">
					<div class="qs-head">
						<h2>4. From source</h2>
						<CopyButton text={sourceCmd} />
					</div>
					<p>
						Run the SDK examples and start the in-memory MCP server directly from the Cargo
						workspace.
					</p>
					<pre class="code-frame"><code>{sourceCmd}</code></pre>
				</article>
			</div>

			<div class="next-row">
				<article class="next-card">
					<h3>Workspace verification</h3>
					<ol>
						<li><code>cargo check --workspace</code></li>
						<li><code>cargo test --workspace</code></li>
						<li><code>cargo check --examples -p locus-sdk</code></li>
					</ol>
				</article>
				<article class="next-card">
					<h3>Read next</h3>
					<div class="next-links">
						<a href={resolve('/deployment-operations')} class="btn btn-primary">Deploy &amp; Ops</a>
						<a href={resolve('/docs')} class="btn btn-secondary">Docs hub</a>
					</div>
				</article>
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
			<a href={resolve('/deployment-operations')}>Deploy</a>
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

	.qs-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 16px;
	}

	.qs-card {
		min-width: 0;
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border);
		border-radius: var(--radius-lg);
		padding: 20px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.qs-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.qs-card h2 {
		font-size: 18px;
		line-height: 24px;
		font-weight: 600;
		color: var(--locus-ink-1);
	}

	.qs-card p {
		font-size: 14px;
		line-height: 22px;
		color: var(--locus-ink-2);
	}

	.next-row {
		margin-top: 20px;
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 16px;
	}

	.next-card {
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border);
		border-radius: var(--radius-lg);
		padding: 20px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.next-card h3 {
		font-size: 16px;
		font-weight: 600;
		color: var(--locus-ink-1);
	}

	.next-card ol {
		padding-left: 18px;
		display: flex;
		flex-direction: column;
		gap: 6px;
		font-size: 13px;
		color: var(--locus-ink-2);
	}

	.next-links {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
	}

	@media (max-width: 820px) {
		.qs-grid,
		.next-row {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
