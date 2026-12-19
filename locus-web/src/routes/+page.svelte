<script lang="ts">
	import { resolve } from '$app/paths';
	import AppNav from '$lib/components/AppNav.svelte';
	import CompressionDemo from '$lib/components/CompressionDemo.svelte';
	import CopyButton from '$lib/components/CopyButton.svelte';
	import MemoryLoopDemo from '$lib/components/MemoryLoopDemo.svelte';

	type SurfaceId = 'mcp' | 'sdk' | 'gateway' | 'cli';

	let activeSurface = $state<SurfaceId>('mcp');

	const surfaces: Record<
		SurfaceId,
		{
			name: string;
			badge: string;
			summary: string;
			detail: string;
			command: string;
			docHref: string;
			docLabel: string;
		}
	> = {
		mcp: {
			name: 'locus-mcp',
			badge: 'MCP · stdio',
			summary: 'Give Claude, Cursor, or any MCP client persistent memory in one command.',
			detail:
				'Exposes 9 tools over stdio (calibrate_session, store_context, get_context, list_nodes, create_monthly_rollup, and more). Mount /data so memory survives container restarts, or pass LOCUS_MCP_IN_MEMORY=true for a disposable test.',
			command: `docker run --rm -i \\
  -v "$PWD/locus-data:/data" \\
  ghcr.io/entasislabs/locus-mcp:0.6.0`,
			docHref: 'https://github.com/entasislabs/locus/blob/main/locus-mcp/README.md',
			docLabel: 'locus-mcp README'
		},
		sdk: {
			name: 'locus-sdk',
			badge: 'Rust · in-process',
			summary: 'Embed the exact same primitives directly in your Rust agent or service.',
			detail:
				'Use SttpDocumentBuilder to construct valid nodes without hand-writing wire syntax, then run MemoryRecallService, MemoryFindService, MemoryExplainService, or MemoryReflexService in-process.',
			command: `cargo add locus-sdk locus-core-rs`,
			docHref: 'https://github.com/entasislabs/locus/blob/main/locus-sdk/README.md',
			docLabel: 'locus-sdk README'
		},
		gateway: {
			name: 'locus-gateway',
			badge: 'HTTP + gRPC',
			summary: 'Serve tenant-scoped memory to Python, TypeScript, Go, or multi-service stacks.',
			detail:
				'Single deployable Rust binary exposing REST on :8080 and gRPC on :8081 with health checks, session calibration, node storage, and ranked context retrieval.',
			command: `docker run -d --rm -p 8080:8080 -p 8081:8081 \\
  -e LOCUS_GATEWAY_BACKEND=sqlite \\
  -e LOCUS_GATEWAY_SQLITE_PATH=/data/locus-gateway.sqlite \\
  -v "$PWD/locus-data:/data" \\
  ghcr.io/entasislabs/locus-gateway:0.7.0

curl -s http://127.0.0.1:8080/health`,
			docHref: 'https://github.com/entasislabs/locus/blob/main/locus-gateway/README.md',
			docLabel: 'locus-gateway README'
		},
		cli: {
			name: 'locus-cli',
			badge: 'Terminal',
			summary: 'Inspect stores, run rollups, and verify recall behavior from your shell.',
			detail:
				'Backed directly by locus-sdk so operator workflows match what your agents and services execute at runtime.',
			command: `cargo run -p locus-cli -- --help`,
			docHref: 'https://github.com/entasislabs/locus/blob/main/locus-cli/README.md',
			docLabel: 'locus-cli README'
		}
	};

	const surfaceOrder: SurfaceId[] = ['mcp', 'sdk', 'gateway', 'cli'];
	let currentSurface = $derived(surfaces[activeSurface]);
	let surfaceHorizontal = $state(false);

	$effect(() => {
		const mq = window.matchMedia('(max-width: 980px)');
		const sync = () => {
			surfaceHorizontal = mq.matches;
		};
		sync();
		mq.addEventListener('change', sync);
		return () => mq.removeEventListener('change', sync);
	});

	function handleSurfaceKeydown(event: KeyboardEvent, idx: number) {
		let nextIdx: number | null = null;
		if (surfaceHorizontal ? event.key === 'ArrowRight' : event.key === 'ArrowDown') {
			nextIdx = (idx + 1) % surfaceOrder.length;
		} else if (surfaceHorizontal ? event.key === 'ArrowLeft' : event.key === 'ArrowUp') {
			nextIdx = (idx - 1 + surfaceOrder.length) % surfaceOrder.length;
		} else if (event.key === 'Home') {
			nextIdx = 0;
		} else if (event.key === 'End') {
			nextIdx = surfaceOrder.length - 1;
		}
		if (nextIdx === null) return;
		event.preventDefault();
		const nextId = surfaceOrder[nextIdx];
		activeSurface = nextId;
		document.getElementById(`surface-tab-${nextId}`)?.focus();
	}

	const primitives = [
		{
			name: 'find',
			api: 'memory_find',
			desc: 'Filter and sort stored nodes by session, tier, time window, tags, or embedding status without ranking.'
		},
		{
			name: 'recall',
			api: 'memory_recall',
			desc: 'Rank candidate nodes against natural-language query terms, caller state, and optional embeddings.'
		},
		{
			name: 'explain',
			api: 'memory_explain',
			desc: 'Return the exact retrieval trace: candidate counts, score breakdown, retrieval path, and fallback status.'
		},
		{
			name: 'aggregate',
			api: 'memory_aggregate',
			desc: 'Group nodes by day, week, month, or tier for timeline rollups and storage audits.'
		},
		{
			name: 'transform',
			api: 'memory_transform',
			desc: 'Run bounded batch mutations and embedding backfills with explicit dry-run previews.'
		},
		{
			name: 'schema',
			api: 'memory_schema',
			desc: 'Expose supported fields, sort keys, and fallback policies at runtime for dynamic clients.'
		}
	];

	const storageBackends = [
		{ name: 'In-memory', note: 'Default for tests and disposable MCP runs.' },
		{ name: 'SQLite', note: 'Single-file store with WAL mode and unix-ms ordering.' },
		{ name: 'SurrealDB 4.1', note: 'Embedded SurrealKV or remote WebSocket server.' },
		{ name: 'Durable Objects', note: 'One Cloudflare Durable Object per SQLite database.' },
		{ name: 'Browser WASM', note: 'In-browser parsing and OPFS persistence via locus-wasm.' }
	];

	const githubHref = 'https://github.com/entasislabs/locus';
</script>

<svelte:head>
	<title>Locus — Persistent memory for agents that compresses over time</title>
	<meta
		name="description"
		content="Persistent, structured memory for AI agents. Store validated nodes, roll raw sessions into daily and weekly summaries, and recall ranked context over MCP, HTTP/gRPC, CLI, or Rust."
	/>
	<meta property="og:type" content="website" />
	<meta property="og:title" content="Locus — Persistent memory for agents" />
	<meta
		property="og:description"
		content="Store structured session memory, compress history into daily and weekly summaries, and recall ranked context with an explain trace."
	/>
	<meta name="twitter:card" content="summary_large_image" />
	<meta name="twitter:title" content="Locus — Persistent memory for agents" />
	<meta
		name="twitter:description"
		content="Store structured session memory, compress history into daily and weekly summaries, and recall ranked context with an explain trace."
	/>
</svelte:head>

<AppNav active="home" />

<main>
	<section class="hero obsidian">
		<div class="shell hero-grid">
			<div class="hero-intro">
				<span class="band-eyebrow">Open-source Rust memory engine</span>
				<h1>
					Persistent memory for agents.
					<span>Compresses instead of bloating.</span>
				</h1>
				<p class="hero-lede">
					Store validated session checkpoints, roll raw history into daily and weekly summaries, and
					recall ranked context with a deterministic explain trace.
				</p>
				<p class="hero-platform">
					Self-hosted. Same engine over MCP, HTTP/gRPC, CLI, or in-process Rust.
				</p>
				<div class="hero-actions">
					<a href={resolve('/quickstart')} class="btn btn-primary">Quickstart</a>
					<a href="#compression" class="btn btn-secondary">Watch 5 sessions compress</a>
					<a href={githubHref} target="_blank" rel="noopener noreferrer" class="hero-link">
						GitHub →
					</a>
				</div>
			</div>

			<MemoryLoopDemo />
		</div>
	</section>

	<section class="band" id="compression">
		<div class="shell">
			<span class="band-eyebrow">Hierarchical compression</span>
			<h2>Roll five noisy sessions into one clean signal.</h2>
			<p class="band-lede">
				Long-running agents drown in their own transcripts. Locus separates working history into
				explicit tiers — Raw, Daily, Weekly, and Monthly — so you keep decisions and invariants
				without dragging compiler logs into every prompt.
			</p>
			<CompressionDemo />
		</div>
	</section>

	<section class="band obsidian" id="surfaces">
		<div class="shell">
			<span class="band-eyebrow">Four surfaces</span>
			<h2>Start with Docker MCP. Drop down to Rust when you need it.</h2>
			<p class="band-lede">
				Every surface runs the same core validation, storage, and retrieval logic. Pick the
				transport that fits your stack today and switch later without changing schemas.
			</p>

			<div class="surface-layout">
				<div
					class="surface-tabs"
					role="tablist"
					aria-label="Locus surfaces"
					aria-orientation={surfaceHorizontal ? 'horizontal' : 'vertical'}
				>
					{#each surfaceOrder as id, idx (id)}
						<button
							type="button"
							role="tab"
							id={`surface-tab-${id}`}
							class="surface-tab"
							class:active={activeSurface === id}
							aria-selected={activeSurface === id}
							aria-controls="surface-panel"
							tabindex={activeSurface === id ? 0 : -1}
							onclick={() => (activeSurface = id)}
							onkeydown={(e) => handleSurfaceKeydown(e, idx)}
						>
							<span class="mono surface-name">{surfaces[id].name}</span>
							<span class="surface-badge">{surfaces[id].badge}</span>
						</button>
					{/each}
				</div>

				<div
					class="surface-panel"
					id="surface-panel"
					role="tabpanel"
					aria-labelledby={`surface-tab-${activeSurface}`}
					tabindex="0"
				>
					<div class="surface-panel-head">
						<div>
							<h3>{currentSurface.summary}</h3>
							<p>{currentSurface.detail}</p>
						</div>
					</div>
					<div class="cmd-wrap">
						<div class="cmd-toolbar">
							<span class="mono cmd-label">{currentSurface.name} · {currentSurface.badge}</span>
							<CopyButton text={currentSurface.command} />
						</div>
						<pre class="code-block"><code>{currentSurface.command}</code></pre>
					</div>
					<div class="surface-foot">
						<a
							href={`https://github.com/entasislabs/locus/blob/main/${currentSurface.name}/README.md`}
							target="_blank"
							rel="noopener noreferrer"
							class="ice-link"
						>
							Read {currentSurface.docLabel} →
						</a>
					</div>
				</div>
			</div>
		</div>
	</section>

	<section class="band" id="primitives">
		<div class="shell">
			<span class="band-eyebrow">Core primitives</span>
			<h2>Six composable operations. No black-box magic.</h2>
			<p class="band-lede">
				Every MCP tool, gateway endpoint, and CLI command is built on the same six primitives in
				<code>locus-sdk</code>, plus <code>MemoryReflexService</code> when a host wants a System 1 gate
				to decide whether to recall or persist before touching a store.
			</p>

			<div class="prim-grid">
				{#each primitives as p (p.name)}
					<article class="prim-card">
						<div class="prim-head">
							<h3>{p.name}</h3>
							<code class="prim-api">{p.api}</code>
						</div>
						<p>{p.desc}</p>
					</article>
				{/each}
			</div>
		</div>
	</section>

	<section class="band obsidian" id="storage">
		<div class="shell">
			<span class="band-eyebrow">Storage & operations</span>
			<h2>One schema across five storage targets.</h2>
			<p class="band-lede">
				Every adapter implements the same four tables (<code>temporal_node</code>,
				<code>calibration</code>, <code>sync_checkpoint</code>, <code>semantic_tag_index</code>).
			</p>

			<div class="storage-grid">
				{#each storageBackends as b (b.name)}
					<div class="storage-card">
						<h3>{b.name}</h3>
						<p>{b.note}</p>
					</div>
				{/each}
			</div>

			<div class="deploy-notes">
				<h3>What to know before deploying</h3>
				<ul>
					<li>
						<strong>Sync-ready, not a sync policy engine.</strong> Nodes carry deterministic sync keys
						and connector checkpoints, while your host owns authority and conflict resolution.
					</li>
					<li>
						<strong>Strict validation is on by default.</strong> Raw text does not land directly in
						the store; build nodes with <code>SttpDocumentBuilder</code> or
						<code>build_content_from_text</code>.
					</li>
					<li>
						<strong>SurrealDB 3.x → 4.1 upgrades are one-way.</strong> Existing native SurrealKV
						directories require <code>SURREAL_EXPERIMENTAL_UPGRADE_FROM_3X=true</code> and rewrite in
						place.
					</li>
					<li>
						<strong>One Durable Object equals one SQLite database.</strong> Shard production traffic by
						store name rather than routing every tenant through a single global object.
					</li>
				</ul>
			</div>

			<div class="deep-docs">
				<div>
					<h3>Want the protocol and math?</h3>
					<p>
						The STTP four-layer typed IR specification, AVEC state scoring model, Core Data Atlas,
						and full rustdoc API reference live in the docs.
					</p>
				</div>
				<div class="deep-links">
					<a href={resolve('/docs')} class="btn btn-primary">Open docs hub</a>
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a href="/docs/technical/index.html" class="btn btn-secondary">mdBook + rustdoc</a>
				</div>
			</div>
		</div>
	</section>
</main>

<footer class="site-footer">
	<div class="shell site-footer-inner">
		<span>Locus · Apache-2.0 · Entasis Labs</span>
		<div class="site-footer-links">
			<a href={resolve('/quickstart')}>Quickstart</a>
			<a href={resolve('/deployment-operations')}>Deploy</a>
			<a href={resolve('/docs')}>Docs</a>
			<a href={githubHref} target="_blank" rel="noopener noreferrer">GitHub</a>
			<a href="https://github.com/EntasisLabs/stasis" target="_blank" rel="noopener noreferrer"
				>Stasis</a
			>
			<a href="https://dispositor.dev" target="_blank" rel="noopener noreferrer">Dispositor</a>
			<a href="https://medousa.app" target="_blank" rel="noopener noreferrer">Medousa</a>
		</div>
	</div>
</footer>

<style>
	.hero {
		padding: clamp(44px, 5vw, 76px) 0 clamp(56px, 6vw, 88px);
		background-image: radial-gradient(70% 60% at 76% 32%, #141a24 0%, var(--midnight) 78%);
	}

	.hero-grid {
		display: grid;
		grid-template-columns: minmax(0, 0.92fr) minmax(0, 1.08fr);
		gap: 36px clamp(28px, 4vw, 56px);
		align-items: center;
	}

	.hero h1 {
		font-size: clamp(38px, 4.6vw, 60px);
		font-weight: 600;
		line-height: 1.04;
		color: var(--frost);
	}

	.hero h1 span {
		display: block;
		color: var(--ice);
	}

	.hero-lede {
		margin-top: 22px;
		font-size: clamp(16px, 1.35vw, 19px);
		line-height: 1.55;
		color: var(--platinum);
		max-width: 44ch;
	}

	.hero-platform {
		margin-top: 12px;
		font-size: 15px;
		font-weight: 600;
		color: var(--frost);
	}

	.hero-actions {
		margin-top: 28px;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px;
	}

	.hero-link {
		display: inline-flex;
		align-items: center;
		min-height: 44px;
		padding: 0 8px;
		font-size: 14px;
		font-weight: 600;
		color: var(--ice);
		text-decoration: none;
	}

	.hero-link:hover {
		text-decoration: underline;
		text-underline-offset: 4px;
	}

	.surface-layout {
		margin-top: 32px;
		display: grid;
		grid-template-columns: 240px minmax(0, 1fr);
		gap: 20px;
		align-items: start;
	}

	.surface-tabs {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.surface-tab {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		width: 100%;
		padding: 13px 14px;
		border-radius: 8px;
		border: 1px solid rgba(196, 203, 214, 0.14);
		background: var(--code-bg);
		color: var(--platinum);
		text-align: left;
		transition:
			border-color 0.15s ease,
			background 0.15s ease,
			color 0.15s ease;
	}

	.surface-tab:hover {
		border-color: rgba(160, 220, 255, 0.35);
		color: var(--frost);
	}

	.surface-tab.active {
		background: #172330;
		border-color: var(--ice);
		color: var(--frost);
	}

	.surface-name {
		font-size: 14px;
		font-weight: 600;
	}

	.surface-badge {
		font: 500 11px/1 var(--font-code);
		color: #9aa3b0;
	}

	.surface-tab.active .surface-badge {
		color: var(--ice);
	}

	.surface-panel {
		min-width: 0;
		background: var(--code-bg);
		border: 1px solid rgba(196, 203, 214, 0.18);
		border-radius: 10px;
		padding: 24px;
		display: flex;
		flex-direction: column;
		gap: 18px;
	}

	.surface-panel h3 {
		font-size: 20px;
		font-weight: 600;
		color: var(--frost);
	}

	.surface-panel p {
		margin-top: 8px;
		font-size: 15px;
		line-height: 1.6;
		color: var(--platinum);
	}

	.cmd-wrap {
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.cmd-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.cmd-label {
		font-size: 12px;
		color: #9aa3b0;
	}

	.ice-link {
		font-size: 14px;
		font-weight: 600;
		color: var(--ice);
		text-decoration: none;
	}

	.ice-link:hover {
		text-decoration: underline;
		text-underline-offset: 4px;
	}

	.prim-grid {
		margin-top: 32px;
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 16px;
	}

	.prim-card {
		padding: 22px;
		border-radius: 10px;
		background: var(--card-elevated);
		border: 1px solid var(--line-strong);
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.prim-head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 10px;
	}

	.prim-card h3 {
		font-size: 19px;
		font-weight: 600;
		color: var(--text-1);
	}

	.prim-api {
		font-size: 12px;
		color: var(--accent);
		background: var(--accent-soft);
		padding: 3px 8px;
		border-radius: 4px;
	}

	.prim-card p {
		font-size: 14.5px;
		line-height: 1.58;
		color: var(--text-2);
	}

	.storage-grid {
		margin-top: 28px;
		display: grid;
		grid-template-columns: repeat(5, minmax(0, 1fr));
		gap: 12px;
	}

	.storage-card {
		padding: 16px;
		border-radius: 8px;
		background: var(--code-bg);
		border: 1px solid rgba(196, 203, 214, 0.16);
	}

	.storage-card h3 {
		font-size: 15px;
		font-weight: 600;
		color: var(--frost);
	}

	.storage-card p {
		margin-top: 6px;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--platinum);
	}

	.deploy-notes {
		margin-top: 32px;
		padding: 24px;
		border-radius: 10px;
		background: var(--code-bg);
		border: 1px solid rgba(196, 203, 214, 0.16);
	}

	.deploy-notes h3 {
		font-size: 18px;
		font-weight: 600;
		color: var(--frost);
		margin-bottom: 14px;
	}

	.deploy-notes ul {
		margin: 0;
		padding-left: 20px;
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 14px 28px;
		color: var(--platinum);
		font-size: 14.5px;
		line-height: 1.58;
	}

	.deploy-notes strong {
		color: var(--frost);
	}

	.deploy-notes code {
		color: var(--ice);
		font-size: 12.5px;
	}

	.deep-docs {
		margin-top: 24px;
		padding: 24px;
		border-radius: 10px;
		background: #131922;
		border: 1px solid rgba(160, 220, 255, 0.22);
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 20px;
		flex-wrap: wrap;
	}

	.deep-docs h3 {
		font-size: 18px;
		font-weight: 600;
		color: var(--frost);
	}

	.deep-docs p {
		margin-top: 6px;
		font-size: 14.5px;
		color: var(--platinum);
		max-width: 56ch;
	}

	.deep-links {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
	}

	@media (max-width: 980px) {
		.hero-grid {
			grid-template-columns: minmax(0, 1fr);
		}

		.surface-layout {
			grid-template-columns: minmax(0, 1fr);
		}

		.surface-tabs {
			flex-direction: row;
			flex-wrap: wrap;
		}

		.surface-tab {
			width: auto;
			flex: 1 1 180px;
		}

		.prim-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.storage-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.deploy-notes ul {
			grid-template-columns: 1fr;
		}
	}

	@media (max-width: 600px) {
		.prim-grid,
		.storage-grid {
			grid-template-columns: 1fr;
		}
	}
</style>
