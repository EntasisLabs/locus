<script lang="ts">
	import { resolve } from '$app/paths';
	import AppNav from '$lib/components/AppNav.svelte';
	import CompressionStrata from '$lib/components/CompressionStrata.svelte';
	import CopyButton from '$lib/components/CopyButton.svelte';
	import NodeAnatomyInspector from '$lib/components/NodeAnatomyInspector.svelte';

	type SurfaceId = 'mcp' | 'cli' | 'sdk' | 'gateway';

	interface SurfaceSpec {
		id: SurfaceId;
		tabLabel: string;
		crateName: string;
		description: string;
		snippetLabel: string;
		snippet: string;
		readmePath: string;
	}

	const installCliCmd = 'cargo install locus-cli';
	const dockerMcpCmd =
		'docker run --rm -i -v "$PWD/locus-data:/data" ghcr.io/entasislabs/locus-mcp:0.6.0';

	const surfaces: Record<SurfaceId, SurfaceSpec> = {
		mcp: {
			id: 'mcp',
			tabLabel: 'MCP',
			crateName: 'locus-mcp',
			description: 'Drop-in stdio MCP server for Claude, Cursor, and local assistants.',
			snippetLabel: 'mcpServers config',
			snippet: `{
  "mcpServers": {
    "locus": {
      "command": "locus-mcp",
      "args": ["--storage", "sqlite", "--sqlite-path", "./memory.sqlite"]
    }
  }
}`,
			readmePath: 'locus-mcp/README.md'
		},
		cli: {
			id: 'cli',
			tabLabel: 'CLI',
			crateName: 'locus-cli',
			description: 'Inspect nodes, store STTP payloads, and query context from your terminal.',
			snippetLabel: 'Terminal workflow',
			snippet: `locus-cli --storage sqlite --sqlite-path ./memory.sqlite health
locus-cli --storage sqlite --sqlite-path ./memory.sqlite store --session-id ses_0421 --node-file ./node.sttp
locus-cli --storage sqlite --sqlite-path ./memory.sqlite context --session-id ses_0421 --query-text "parser validation" --tiers raw,daily,weekly --stability 0.9 --friction 0.1 --logic 0.9 --autonomy 0.8`,
			readmePath: 'locus-cli/README.md'
		},
		sdk: {
			id: 'sdk',
			tabLabel: 'Rust SDK',
			crateName: 'locus-sdk',
			description: 'Embed the same storage, validation, and retrieval engine directly in Rust.',
			snippetLabel: 'In-process Rust',
			snippet: `let hits = Locus::open("./memory.db")?
    .recall("parser validation")
    .tier(Tier::Weekly)
    .limit(5)
    .execute()?;`,
			readmePath: 'locus-sdk/README.md'
		},
		gateway: {
			id: 'gateway',
			tabLabel: 'Gateway',
			crateName: 'locus-gateway',
			description: 'Self-hosted HTTP and gRPC service for multi-agent fleets.',
			snippetLabel: 'Loopback Docker start',
			snippet: `docker run -d --rm -p 127.0.0.1:8080:8080 -p 127.0.0.1:8081:8081 \\
  -e LOCUS_GATEWAY_BACKEND=sqlite \\
  -e LOCUS_GATEWAY_SQLITE_PATH=/data/locus-gateway.sqlite \\
  -v "$PWD/locus-data:/data" \\
  ghcr.io/entasislabs/locus-gateway:0.7.0`,
			readmePath: 'locus-gateway/README.md'
		}
	};

	const surfaceOrder: SurfaceId[] = ['mcp', 'cli', 'sdk', 'gateway'];
	let activeSurface = $state<SurfaceId>('mcp');
	let currentSurface = $derived(surfaces[activeSurface]);

	function handleSurfaceKeydown(event: KeyboardEvent, idx: number) {
		let nextIdx: number | null = null;
		if (event.key === 'ArrowRight') {
			nextIdx = (idx + 1) % surfaceOrder.length;
		} else if (event.key === 'ArrowLeft') {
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
			desc: 'Filter nodes deterministically by tier, namespace, tag, or time window.',
			call: '{"tool":"memory_find","tiers":["weekly"],"tags":["parser"],"limit":10}'
		},
		{
			name: 'recall',
			desc: 'Retrieve the highest-signal nodes for a query within a strict token budget.',
			call: '{"tool":"memory_recall","query_text":"parser validation","tiers":["weekly"],"limit":5}'
		},
		{
			name: 'aggregate',
			desc: 'Roll raw sessions into daily, weekly, and monthly summaries while preserving lineage.',
			call: '{"tool":"memory_aggregate","group_by":"tier","window":"7d"}'
		},
		{
			name: 'transform',
			desc: 'Project stored nodes into prompt-ready context blocks or structured JSON views.',
			call: '{"tool":"memory_transform","node_id":"wk_2026_17","format":"prompt-compact"}'
		},
		{
			name: 'explain',
			desc: 'Inspect the exact ranking factors behind every recall result without guessing.',
			call: '{"tool":"memory_explain","query_text":"parser validation","limit":5}'
		},
		{
			name: 'schema',
			desc: 'Validate node layers against the active STTP contract before committing writes.',
			call: '{"tool":"memory_schema","strict":true}'
		}
	];

	const explainResults = [
		{
			rank: '#1',
			id: 'wk_2026_17',
			tier: 'Weekly',
			accent: 'var(--locus-tier-weekly)',
			score: '0.96',
			title:
				'v0.4 runtime contract: strict parser, <12ms recall, single Rust core across MCP + gRPC',
			factors: [
				{ label: 'Tier weight', value: '+0.34 (weekly rollup)' },
				{ label: 'Confidence', value: '0.96 verified' },
				{ label: 'Recency', value: '0.92 (4d window)' },
				{ label: 'Lineage', value: '2 rollups · 5 sessions intact' }
			]
		},
		{
			rank: '#2',
			id: 'ses_0421',
			tier: 'Raw',
			accent: 'var(--locus-tier-raw)',
			score: '0.81',
			title: 'Parser hardening & malformed payload rejection',
			factors: [
				{ label: 'Tier weight', value: '+0.12 (raw session)' },
				{ label: 'Confidence', value: '0.94 uncompacted' },
				{ label: 'Recency', value: '0.88 (5d ago)' },
				{ label: 'Lineage', value: 'already folded into wk_2026_17' }
			]
		}
	];
</script>

<svelte:head>
	<title>Locus — Agent memory that compresses instead of bloating</title>
	<meta
		name="description"
		content="Store raw agent sessions once. Locus rolls them into daily, weekly, and monthly memory—typed, verifiable, and queryable over MCP, HTTP, CLI, or Rust."
	/>
</svelte:head>

<AppNav active="home" />

<main>
	<!-- Section 01 — Hero + Interactive Compression Strata -->
	<section class="hero">
		<div class="shell hero-grid">
			<div class="hero-copy">
				<span class="eyebrow">AGENT MEMORY INFRASTRUCTURE · APACHE-2.0</span>
				<h1>Agent memory that compresses instead of bloating.</h1>
				<p class="hero-sub">
					Store raw agent sessions once. Locus rolls them into daily, weekly, and monthly
					memory—typed, verifiable, and queryable over MCP, HTTP, CLI, or Rust.
				</p>

				<div class="hero-actions">
					<a href={resolve('/quickstart')} class="btn btn-primary">Run quickstart</a>
					<a href={resolve('/docs')} class="btn btn-secondary">Read the spec</a>
				</div>

				<div class="install-chip">
					<code class="install-cmd"><span class="prompt">$</span> {installCliCmd}</code>
					<CopyButton text={installCliCmd} />
				</div>
			</div>

			<div class="hero-demo">
				<CompressionStrata />
			</div>
		</div>
	</section>

	<!-- Section 02 — One Core, Four Surfaces -->
	<section id="surfaces" class="section">
		<div class="shell">
			<span class="eyebrow">02 · ONE CORE, FOUR SURFACES</span>
			<h2 class="section-title">One Rust core across every runtime surface.</h2>
			<p class="section-lede">
				<code>locus-core-rs</code> powers the MCP server, CLI, Rust SDK, and HTTP/gRPC gateway. Switch
				surfaces as your deployment grows without changing schemas or storage files.
			</p>

			<div class="surface-frame">
				<div class="surface-bar">
					<div class="surface-tabs" role="tablist" aria-label="Locus runtime surfaces">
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
								<span>{surfaces[id].tabLabel}</span>
								<span class="surface-crate mono">{surfaces[id].crateName}</span>
							</button>
						{/each}
					</div>
					<span class="core-badge mono">backed by locus-core-rs</span>
				</div>

				<div
					class="surface-panel"
					id="surface-panel"
					role="tabpanel"
					aria-labelledby={`surface-tab-${activeSurface}`}
					tabindex="0"
				>
					<div class="surface-meta">
						<p class="surface-desc">{currentSurface.description}</p>
						<div class="surface-tools">
							<span class="mono snippet-label">{currentSurface.snippetLabel}</span>
							<CopyButton text={currentSurface.snippet} />
						</div>
					</div>
					<pre class="code-frame"><code>{currentSurface.snippet}</code></pre>
					<div class="surface-foot">
						<a
							href={`https://github.com/entasislabs/locus/blob/main/${currentSurface.readmePath}`}
							target="_blank"
							rel="noreferrer"
							class="text-link mono"
						>
							Read {currentSurface.crateName} README →
						</a>
					</div>
				</div>
			</div>
		</div>
	</section>

	<!-- Section 03 — Six Primitives -->
	<section id="primitives" class="section">
		<div class="shell">
			<span class="eyebrow">03 · SIX PRIMITIVES</span>
			<h2 class="section-title">Plain operations with predictable output.</h2>
			<p class="section-lede">
				Every memory workflow composes six deterministic primitives exposed identically over CLI,
				MCP, SDK, and Gateway.
			</p>

			<div class="primitives-grid">
				{#each primitives as prim (prim.name)}
					<article class="prim-card">
						<h3 class="mono prim-name">{prim.name}</h3>
						<p class="prim-desc">{prim.desc}</p>
						<pre class="prim-call mono"><code>{prim.call}</code></pre>
					</article>
				{/each}
			</div>
		</div>
	</section>

	<!-- Section 04 — Anatomy of a Memory Node -->
	<section id="anatomy" class="section">
		<div class="shell">
			<span class="eyebrow">04 · ANATOMY OF A MEMORY NODE</span>
			<h2 class="section-title">Four typed layers. Verified on every write.</h2>
			<p class="section-lede">
				Every node stored in Locus carries four ordered layers so rollups keep their source lineage
				and recall scores stay reproducible. Click a layer to inspect its fields.
			</p>

			<div class="anatomy-wrap">
				<NodeAnatomyInspector />
			</div>
		</div>
	</section>

	<!-- Section 05 — Explainable Recall -->
	<section id="recall" class="section">
		<div class="shell">
			<span class="eyebrow">05 · EXPLAINABLE RECALL</span>
			<h2 class="section-title">See why one node outranked another.</h2>
			<p class="section-lede">
				Call <code>memory_explain</code> on any recall query to inspect the exact tier weight, confidence,
				recency, and lineage signals behind the ranking.
			</p>

			<div class="explain-frame">
				<div class="explain-cmd mono">
					{`{"tool":"memory_explain","query_text":"parser validation","limit":5}`}
				</div>

				<div class="explain-grid">
					{#each explainResults as item (item.id)}
						<article class="explain-card" style={`--card-accent: ${item.accent}`}>
							<div class="explain-head">
								<div class="explain-id mono">
									<span class="rank">{item.rank}</span>
									<span>{item.id}</span>
									<span class="tier-tag">{item.tier}</span>
								</div>
								<span class="explain-score mono">score {item.score}</span>
							</div>
							<h3 class="explain-title">{item.title}</h3>
							<dl class="factor-list">
								{#each item.factors as f (f.label)}
									<div class="factor-row">
										<dt>{f.label}</dt>
										<dd class="mono">{f.value}</dd>
									</div>
								{/each}
							</dl>
						</article>
					{/each}
				</div>

				<details class="math-disclosure">
					<summary>Under the hood: scoring &amp; drift math (AVEC · ρ, κ, ψ)</summary>
					<div class="math-body">
						<p>
							Locus scores candidate nodes by combining lexical/semantic relevance with an AVEC
							state vector—stability (<code>ρ</code>), friction/contradiction pressure (<code
								>κ</code
							>), and derived coherence (<code>ψ</code>)—weighted by compression tier and
							verification status. Higher-tier rollups with intact provenance outrank redundant raw
							logs unless a fresh raw node records a state contradiction.
						</p>
						<a href={resolve('/docs')} class="text-link mono"
							>Read scoring specification in docs →</a
						>
					</div>
				</details>
			</div>
		</div>
	</section>

	<!-- Section 06 — Built on STTP, Powers Resonantia -->
	<section class="section">
		<div class="shell">
			<span class="eyebrow">06 · ECOSYSTEM</span>
			<h2 class="section-title">Built on STTP, powers Resonantia.</h2>

			<div class="ecosystem-grid">
				<article class="eco-card">
					<span class="eyebrow eyebrow-muted">Protocol layer</span>
					<h3>STTP Specification</h3>
					<p>
						Locus implements the Structured Thought Transfer Protocol—the typed intermediate
						representation that keeps memory nodes portable across runtimes and storage engines.
					</p>
					<a
						href="https://github.com/entasislabs/locus/tree/main/docs"
						target="_blank"
						rel="noreferrer"
						class="text-link mono"
					>
						Read STTP specification →
					</a>
				</article>

				<article class="eco-card">
					<span class="eyebrow eyebrow-muted">Reference client</span>
					<h3>Resonantia</h3>
					<p>
						Resonantia runs Locus in production for long-horizon agent continuity—storing daily
						sessions, compressing weekly patterns, and serving explainable recall.
					</p>
					<a href="https://resonantia.me" target="_blank" rel="noreferrer" class="text-link mono">
						Visit resonantia.me →
					</a>
				</article>
			</div>
		</div>
	</section>

	<!-- Section 07 — Run It Locally -->
	<section class="section">
		<div class="shell">
			<span class="eyebrow">07 · RUN IT LOCALLY</span>
			<h2 class="section-title">Start in under a minute.</h2>
			<p class="section-lede">
				Install the CLI binary or boot the containerized MCP server with a mounted volume.
				Apache-2.0 licensed, self-hosted, zero telemetry.
			</p>

			<div class="local-grid">
				<article class="local-card">
					<div class="local-head">
						<h3>CLI binary</h3>
						<CopyButton text={installCliCmd} />
					</div>
					<pre class="code-frame"><code>$ {installCliCmd}</code></pre>
				</article>

				<article class="local-card">
					<div class="local-head">
						<h3>MCP server (Docker)</h3>
						<CopyButton text={dockerMcpCmd} />
					</div>
					<pre class="code-frame"><code>{dockerMcpCmd}</code></pre>
				</article>
			</div>
		</div>
	</section>
</main>

<footer class="site-footer">
	<div class="shell site-footer-inner">
		<div class="footer-brand">
			<svg width="16" height="16" viewBox="0 0 18 18" fill="none" aria-hidden="true">
				<rect x="1.5" y="2" width="15" height="3" rx="0.75" fill="#7E8794" />
				<rect x="1.5" y="7.5" width="15" height="3" rx="0.75" fill="#68A8B8" />
				<rect x="1.5" y="13" width="15" height="3" rx="0.75" fill="#D4A359" />
			</svg>
			<span>Locus</span>
			<span class="sep">·</span>
			<span class="org">Entasis Labs</span>
		</div>
		<div class="site-footer-links">
			<a href={resolve('/docs')}>Docs</a>
			<a
				href="https://github.com/entasislabs/locus/tree/main/docs"
				target="_blank"
				rel="noreferrer"
			>
				Spec
			</a>
			<a href="https://github.com/entasislabs/locus" target="_blank" rel="noreferrer">GitHub</a>
			<a
				href="https://github.com/entasislabs/locus/blob/main/LICENSE"
				target="_blank"
				rel="noreferrer"
			>
				License
			</a>
		</div>
	</div>
</footer>

<style>
	/* Section 01 — Hero */
	.hero {
		padding: clamp(44px, 6vw, 76px) 0 clamp(64px, 7vw, 96px);
	}

	.hero-grid {
		display: grid;
		grid-template-columns: minmax(260px, 0.92fr) minmax(320px, 1.18fr);
		gap: 32px;
		align-items: center;
	}

	.hero-copy {
		min-width: 0;
		display: flex;
		flex-direction: column;
		align-items: flex-start;
	}

	.hero-copy h1 {
		font-size: clamp(40px, 5vw, 58px);
		line-height: 1.05;
		font-weight: 600;
		letter-spacing: -0.035em;
		color: var(--locus-ink-1);
		max-width: 14ch;
	}

	.hero-sub {
		margin-top: 18px;
		font-size: 16px;
		line-height: 26px;
		color: var(--locus-ink-2);
		max-width: 48ch;
	}

	.hero-actions {
		margin-top: 24px;
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
	}

	.install-chip {
		margin-top: 20px;
		max-width: 100%;
		display: inline-flex;
		align-items: center;
		gap: 12px;
		padding: 8px 10px 8px 14px;
		border-radius: var(--radius-md);
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border);
	}

	.install-cmd {
		font-size: 13px;
		line-height: 20px;
		color: var(--locus-ink-1);
		overflow-x: auto;
		white-space: nowrap;
	}

	.prompt {
		color: var(--locus-ink-3);
		margin-right: 4px;
	}

	.hero-demo {
		min-width: 0;
	}

	/* Section 02 — Surfaces */
	.surface-frame {
		margin-top: 32px;
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border-strong);
		border-radius: var(--radius-lg);
		overflow: hidden;
	}

	.surface-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 12px 16px;
		border-bottom: 1px solid var(--locus-border);
		flex-wrap: wrap;
	}

	.surface-tabs {
		display: flex;
		align-items: center;
		gap: 6px;
		flex-wrap: wrap;
	}

	.surface-tab {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 7px 12px;
		border-radius: var(--radius-sm);
		border: 1px solid transparent;
		background: transparent;
		color: var(--locus-ink-2);
		font-size: 13px;
		line-height: 18px;
		font-weight: 500;
		cursor: pointer;
		transition:
			background-color 140ms ease,
			border-color 140ms ease,
			color 140ms ease;
	}

	.surface-tab:hover {
		color: var(--locus-ink-1);
		background: var(--locus-surface-2);
	}

	.surface-tab.active {
		background: var(--locus-surface-2);
		border-color: var(--locus-tier-weekly);
		color: var(--locus-ink-1);
	}

	.surface-crate {
		font-size: 11px;
		color: var(--locus-ink-3);
	}

	.surface-tab.active .surface-crate {
		color: var(--locus-tier-weekly);
	}

	.core-badge {
		font-size: 11px;
		line-height: 16px;
		color: var(--locus-ink-3);
	}

	.surface-panel {
		min-width: 0;
		padding: 20px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.surface-meta {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		flex-wrap: wrap;
	}

	.surface-desc {
		font-size: 15px;
		line-height: 24px;
		color: var(--locus-ink-2);
	}

	.surface-tools {
		display: inline-flex;
		align-items: center;
		gap: 10px;
	}

	.snippet-label {
		font-size: 11px;
		color: var(--locus-ink-3);
		text-transform: uppercase;
		letter-spacing: 0.06em;
	}

	.surface-foot {
		display: flex;
		justify-content: flex-end;
	}

	.text-link {
		font-size: 13px;
		line-height: 20px;
		color: var(--locus-tier-weekly);
		transition: color 140ms ease;
	}

	.text-link:hover {
		color: var(--locus-tier-monthly);
	}

	/* Section 03 — Primitives */
	.primitives-grid {
		margin-top: 32px;
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 16px;
	}

	.prim-card {
		min-width: 0;
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border);
		border-radius: var(--radius-md);
		padding: 18px;
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		gap: 12px;
	}

	.prim-name {
		font-size: 16px;
		line-height: 22px;
		font-weight: 600;
		color: var(--locus-ink-1);
	}

	.prim-desc {
		font-size: 14px;
		line-height: 22px;
		color: var(--locus-ink-2);
	}

	.prim-call {
		background: var(--locus-bg);
		border: 1px solid var(--locus-border);
		border-radius: var(--radius-sm);
		padding: 8px 10px;
		font-size: 12px;
		line-height: 18px;
		color: var(--locus-ink-1);
		overflow-x: auto;
		white-space: nowrap;
	}

	/* Section 04 — Anatomy */
	.anatomy-wrap {
		margin-top: 32px;
	}

	/* Section 05 — Explainable Recall */
	.explain-frame {
		margin-top: 32px;
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border-strong);
		border-radius: var(--radius-lg);
		padding: 20px;
		display: flex;
		flex-direction: column;
		gap: 18px;
	}

	.explain-cmd {
		background: var(--locus-bg);
		border: 1px solid var(--locus-border);
		border-radius: var(--radius-md);
		padding: 10px 14px;
		font-size: 13px;
		line-height: 20px;
		color: var(--locus-ink-1);
		overflow-x: auto;
		white-space: nowrap;
	}

	.explain-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 16px;
	}

	.explain-card {
		min-width: 0;
		background: var(--locus-surface-2);
		border: 1px solid var(--locus-border);
		border-left: 3px solid var(--card-accent);
		border-radius: var(--radius-md);
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.explain-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		flex-wrap: wrap;
	}

	.explain-id {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		font-size: 12px;
		color: var(--locus-ink-2);
	}

	.rank {
		color: var(--card-accent);
		font-weight: 600;
	}

	.tier-tag {
		padding: 2px 7px;
		border-radius: var(--radius-sm);
		border: 1px solid var(--locus-border-strong);
		font-size: 11px;
		color: var(--card-accent);
	}

	.explain-score {
		font-size: 12px;
		font-weight: 600;
		color: var(--card-accent);
	}

	.explain-title {
		font-size: 15px;
		line-height: 22px;
		font-weight: 600;
		color: var(--locus-ink-1);
	}

	.factor-list {
		display: flex;
		flex-direction: column;
		gap: 6px;
		border-top: 1px solid var(--locus-border);
		padding-top: 10px;
	}

	.factor-row {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
		font-size: 12px;
		line-height: 18px;
	}

	.factor-row dt {
		color: var(--locus-ink-3);
	}

	.factor-row dd {
		color: var(--locus-ink-2);
		text-align: right;
	}

	.math-disclosure {
		border-top: 1px solid var(--locus-border);
		padding-top: 14px;
	}

	.math-disclosure summary {
		cursor: pointer;
		font-family: var(--font-mono);
		font-size: 12px;
		line-height: 18px;
		color: var(--locus-ink-2);
		list-style: none;
	}

	.math-disclosure summary::-webkit-details-marker {
		display: none;
	}

	.math-disclosure summary::before {
		content: '+ ';
		color: var(--locus-tier-weekly);
	}

	.math-disclosure[open] summary::before {
		content: '− ';
	}

	.math-body {
		margin-top: 12px;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.math-body p {
		font-size: 14px;
		line-height: 23px;
		color: var(--locus-ink-2);
		max-width: 68ch;
	}

	/* Section 06 — Ecosystem */
	.ecosystem-grid {
		margin-top: 28px;
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 16px;
	}

	.eco-card {
		min-width: 0;
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border);
		border-radius: var(--radius-lg);
		padding: 22px;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.eco-card h3 {
		font-size: 18px;
		line-height: 24px;
		font-weight: 600;
		color: var(--locus-ink-1);
	}

	.eco-card p {
		font-size: 14px;
		line-height: 23px;
		color: var(--locus-ink-2);
	}

	/* Section 07 — Local */
	.local-grid {
		margin-top: 28px;
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 16px;
	}

	.local-card {
		min-width: 0;
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border);
		border-radius: var(--radius-lg);
		padding: 20px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.local-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.local-head h3 {
		font-size: 16px;
		line-height: 22px;
		font-weight: 600;
		color: var(--locus-ink-1);
	}

	@media (max-width: 960px) {
		.hero-grid {
			grid-template-columns: minmax(0, 1fr);
		}

		.primitives-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}

	@media (max-width: 720px) {
		.primitives-grid,
		.explain-grid,
		.ecosystem-grid,
		.local-grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
