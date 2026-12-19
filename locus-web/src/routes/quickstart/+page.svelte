<script lang="ts">
	import demo from '$lib/data/compression.json';
	import { resolve } from '$app/paths';
	import GuideHero from '$lib/components/GuideHero.svelte';
	import PageMeta from '$lib/components/PageMeta.svelte';
	import AppNav from '$lib/components/AppNav.svelte';
	import CodeSample from '$lib/components/CodeSample.svelte';
	import { mcpConfig, mcpDownload, storeArgs, recallArgs, reproduce } from '$lib/data/examples';
	const extract = 'tar -xzf locus-mcp-0.6.0-linux-x64.tar.gz\npwd';
	const build =
		'git clone https://github.com/EntasisLabs/locus.git\ncd locus\ncargo build --locked --release -p locus-mcp';
</script>

<PageMeta
	title="Quickstart | Locus"
	description="Connect an MCP client to Locus, save a decision in SQLite, and recall it in a new chat."
/>
<AppNav active="quickstart" />
<main>
	<GuideHero recall title="Give your agent a memory it can come back to.">
		<p class="section-lede">
			Save one decision in SQLite, then retrieve it in a fresh chat. You’ll need an MCP client that
			can launch local commands and a writable folder for the database.
		</p></GuideHero
	>
	<div class="walkthrough shell">
		<section>
			<h2>1. Get the MCP server</h2>
			<p>
				On Linux x64, download the release and extract it in the folder where you want to keep
				Locus. Run <code>pwd</code> there to get the full folder path.
			</p>
			<a rel="external" href={mcpDownload} class="btn btn-primary"
				>Download MCP 0.6.0 · Linux x64 ↓</a
			>
			<CodeSample label="Extract the Linux release" text={extract} />
			<details>
				<summary>Build from source on other platforms</summary>
				<p>
					Install Git, stable Rust and your platform’s native build tools. The release build
					includes the SurrealDB backend, so allow space for a large build even when using SQLite.
				</p>
				<CodeSample text={build} label="MCP source build" />
				<p>
					Use the binary at <code>target/release/locus-mcp</code> in your checkout. On Windows,
					include the <code>.exe</code> extension.
				</p>
			</details>
		</section>
		<section>
			<h2>2. Connect your client</h2>
			<p>
				Merge the <code>locus</code> entry into your client’s <code>mcpServers</code> configuration.
				Replace both <code>/path/to</code> prefixes with absolute paths. The database folder must exist.
				Locus creates the SQLite file.
			</p>
			<CodeSample label="MCP client configuration" text={mcpConfig} />
			<p>
				Restart your client. It launches Locus and talks to it over standard input and output.
				Running the binary by itself leaves it waiting for a request.
			</p>
			<p>
				Ask the client to call <code>get_schema</code> with no arguments. A connected server
				responds with a four-layer example beginning with <code>⊕</code>.
			</p>
		</section>
		<section>
			<h2>3. Save the import rule</h2>
			<p>
				Ask your client to call <code>store_context</code> with these exact arguments. The node contains
				the decision from the compression demo.
			</p>
			<CodeSample label="store_context arguments" text={storeArgs} />
			<p>
				Look for <code>"valid": true</code> and a <code>node_id</code>. If validation fails, check
				that the client preserved the symbols, quotes and line breaks.
			</p>
		</section>
		<section>
			<h2>4. Recall it in a new chat</h2>
			<p>
				Restart your client to reconnect to the same file. In a new chat, ask it to call <code
					>get_context</code
				> with these arguments.
			</p>
			<CodeSample label="get_context arguments" text={recallArgs} />
			<p>
				Open the tool result and check <code>nodes</code>. In a fresh store, one node should contain
				this decision.
			</p>
			<blockquote>{demo.passes[demo.passes.length - 1].points[0]}</blockquote>
			<p>
				If you see zero results, check that the SQLite path is unchanged and the session ID is <code
					>import-review</code
				>.
			</p>
		</section>
		<section>
			<h2>Run the compression step in Rust</h2>
			<p>
				The MCP walkthrough starts with the compressed node. To see how the SDK picks that sentence
				from five notes, run this from the root of a <a href="https://github.com/EntasisLabs/locus"
					>Locus checkout</a
				> with Rust installed. It uses a separate in-memory store.
			</p>
			<CodeSample label="Compression walkthrough" text={reproduce} />
			<div class="links">
				<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
				<a href={`${resolve('/')}#surfaces`}>CLI and gateway →</a>
				<a href={resolve('/deployment-operations')}>Deployment →</a>
				<a href={resolve('/docs')}>Docs →</a>
			</div>
		</section>
	</div>
</main>

<style>
	.walkthrough {
		max-width: 800px;
		padding-bottom: 80px;
	}
	section:first-child {
		margin-top: 0;
	}
	section {
		margin-top: 48px;
		padding-top: 40px;
		border-top: 1px solid var(--locus-border-strong);
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 20px;
	}
	h2 {
		font-size: clamp(24px, 3vw, 30px);
		line-height: 1.2;
		letter-spacing: -0.025em;
		font-weight: 600;
	}
	p {
		color: var(--locus-ink-2);
		overflow-wrap: anywhere;
	}
	code {
		font-size: 0.9em;
		color: var(--locus-ink-1);
	}
	.btn {
		justify-self: start;
		white-space: normal;
		text-align: center;
	}
	summary {
		cursor: pointer;
		min-height: 44px;
		padding: 10px 0;
		color: var(--locus-tier-monthly);
	}
	details p {
		margin: 16px 0;
	}
	blockquote {
		font-size: 23px;
		line-height: 1.4;
		color: var(--locus-tier-monthly);
		letter-spacing: -0.02em;
		text-wrap: balance;
	}
	.links {
		display: flex;
		flex-wrap: wrap;
		gap: 8px 24px;
	}
	.links a {
		display: inline-flex;
		min-height: 44px;
		align-items: center;
	}
	a:not(.btn) {
		color: var(--locus-tier-monthly);
	}
	a:not(.btn):hover {
		text-decoration: underline;
		text-underline-offset: 4px;
	}
</style>
