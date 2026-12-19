<script lang="ts">
	import { resolve } from '$app/paths';
	import AppNav from '$lib/components/AppNav.svelte';
	import CopyButton from '$lib/components/CopyButton.svelte';

	const mcpCmd = `docker run --rm -i -v "$PWD/locus-data:/data" ghcr.io/entasislabs/locus-mcp:0.6.0`;
	const gatewayCmd = `docker run -d --rm -p 8080:8080 -p 8081:8081 -e LOCUS_GATEWAY_BACKEND=sqlite -e LOCUS_GATEWAY_SQLITE_PATH=/data/locus-gateway.sqlite -v "$PWD/locus-data:/data" ghcr.io/entasislabs/locus-gateway:0.7.0`;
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
	<section class="page-hero obsidian">
		<div class="shell">
			<span class="band-eyebrow">Quickstart</span>
			<h1>Run Locus in two minutes.</h1>
			<p class="band-lede">
				Start with the containerized MCP server to give an agent persistent memory right away, then
				add the Rust SDK or HTTP/gRPC gateway when you want deeper integration.
			</p>
		</div>
	</section>

	<section class="band">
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
					<pre class="code-block"><code>{mcpCmd}</code></pre>
				</article>

				<article class="qs-card">
					<div class="qs-head">
						<h2>2. Rust SDK in-process</h2>
						<CopyButton text={sdkCmd} />
					</div>
					<p>Embed the same recall, explain, and System 1 reflex primitives directly in Rust.</p>
					<pre class="code-block"><code>{sdkCmd}</code></pre>
				</article>

				<article class="qs-card">
					<div class="qs-head">
						<h2>3. Gateway (HTTP + gRPC)</h2>
						<CopyButton text={gatewayCmd} />
					</div>
					<p>
						HTTP listens on <code>:8080</code> and gRPC on <code>:8081</code> for multi-language stacks.
					</p>
					<pre class="code-block"><code>{gatewayCmd}</code></pre>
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
					<pre class="code-block"><code>{sourceCmd}</code></pre>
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
						<a href={resolve('/deployment-operations')} class="btn btn-dark">Deploy & Ops</a>
						<a href={resolve('/docs')} class="btn btn-secondary">Docs hub</a>
					</div>
				</article>
			</div>
		</div>
	</section>
</main>

<footer class="site-footer">
	<div class="shell site-footer-inner">
		<span>Locus Quickstart · Apache-2.0</span>
		<div class="site-footer-links">
			<a href={resolve('/')}>Home</a>
			<a href={resolve('/deployment-operations')}>Deploy</a>
			<a href={resolve('/docs')}>Docs</a>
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

	.qs-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 20px;
	}

	.qs-card {
		min-width: 0;
		background: var(--card-elevated);
		border: 1px solid var(--line-strong);
		border-radius: 10px;
		padding: 22px;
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
		font-size: 20px;
		font-weight: 600;
		color: var(--text-1);
	}

	.qs-card p {
		font-size: 14.5px;
		color: var(--text-2);
	}

	.next-row {
		margin-top: 24px;
		display: grid;
		grid-template-columns: 1.2fr 0.8fr;
		gap: 20px;
	}

	.next-card {
		background: var(--card);
		border: 1px solid var(--line);
		border-radius: 10px;
		padding: 22px;
	}

	.next-card h3 {
		font-size: 18px;
		font-weight: 600;
		margin-bottom: 12px;
	}

	.next-card ol {
		margin: 0;
		padding-left: 20px;
		display: flex;
		flex-direction: column;
		gap: 8px;
		font-size: 14px;
		color: var(--text-2);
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
