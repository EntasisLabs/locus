<script lang="ts">
	import { resolve } from '$app/paths';
	import AppNav from '$lib/components/AppNav.svelte';
	import CopyButton from '$lib/components/CopyButton.svelte';

	const checkCmd = `cargo check --workspace --examples
cargo test -p locus-core-rs --lib
cargo test -p locus-sdk`;
</script>

<svelte:head>
	<title>Deploy & Operations | Locus</title>
	<meta
		name="description"
		content="Deployment modes, storage backends, readiness checks, and incident runbooks for running Locus in production."
	/>
</svelte:head>

<AppNav active="deploy" />

<main>
	<section class="page-hero obsidian">
		<div class="shell">
			<span class="band-eyebrow">Deployment & Operations</span>
			<h1>Run reliably. Recover fast.</h1>
			<p class="band-lede">
				Storage profiles, preflight verification commands, observability signals, and incident
				triage for production Locus hosts.
			</p>
		</div>
	</section>

	<section class="band">
		<div class="shell">
			<article class="panel">
				<h2>Environment matrix</h2>
				<div class="table-wrap">
					<table>
						<thead>
							<tr>
								<th>Environment</th>
								<th>Storage</th>
								<th>Host profile</th>
								<th>Primary goal</th>
							</tr>
						</thead>
						<tbody>
							<tr>
								<td>Local dev</td>
								<td>In-memory or SQLite</td>
								<td>Single process</td>
								<td>Fast iteration</td>
							</tr>
							<tr>
								<td>CI validation</td>
								<td>In-memory fixtures</td>
								<td>Test jobs only</td>
								<td>Regression detection</td>
							</tr>
							<tr>
								<td>Edge / Workers</td>
								<td>Cloudflare Durable Objects</td>
								<td>One SQLite DB per store name</td>
								<td>Tenant-isolated edge storage</td>
							</tr>
							<tr>
								<td>Production</td>
								<td>SQLite WAL or SurrealDB 4.1</td>
								<td>Managed gateway and MCP deploys</td>
								<td>Durability and auditability</td>
							</tr>
						</tbody>
					</table>
				</div>
			</article>

			<div class="ops-grid">
				<article class="panel">
					<div class="panel-head">
						<h2>Release readiness</h2>
						<CopyButton text={checkCmd} />
					</div>
					<ol>
						<li>Workspace compile and tests pass.</li>
						<li>SDK examples execute in CI smoke path.</li>
						<li>Host integrations confirm MCP and Gateway contract parity.</li>
						<li>Crate changelogs and migration notes updated.</li>
					</ol>
					<pre class="code-block"><code>{checkCmd}</code></pre>
				</article>

				<article class="panel">
					<h2>Health signals</h2>
					<ul>
						<li>Parse success ratio under <code>strict_typed_ir</code></li>
						<li>Validation failure ratio by host</li>
						<li>Recall latency percentiles and candidate counts</li>
						<li>Transform success/failure rates on batch backfills</li>
						<li>Fallback policy trigger rate (<code>on_empty</code>)</li>
					</ul>
				</article>
			</div>

			<div class="ops-grid">
				<article class="panel">
					<h2>Runbook: Parser spike</h2>
					<ol>
						<li>Capture failing node payloads and inspect layer order.</li>
						<li>
							Verify callers use <code>SttpDocumentBuilder</code> rather than raw string templates.
						</li>
						<li>Compare strict-profile validation against last known-good release.</li>
						<li>Roll back host image if correlated with a release bump.</li>
					</ol>
				</article>

				<article class="panel">
					<h2>Runbook: Retrieval regression</h2>
					<ol>
						<li>Capture the exact request payload, scope, and scoring weights.</li>
						<li>Run <code>memory_explain</code> to inspect candidate counts and retrieval path.</li>
						<li>Check whether <code>fallback_policy</code> fired unexpectedly.</li>
						<li>Verify embeddings or tags exist for the target session window.</li>
					</ol>
				</article>
			</div>
		</div>
	</section>
</main>

<footer class="site-footer">
	<div class="shell site-footer-inner">
		<span>Locus Deploy & Ops · Apache-2.0</span>
		<div class="site-footer-links">
			<a href={resolve('/')}>Home</a>
			<a href={resolve('/quickstart')}>Quickstart</a>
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

	.panel {
		min-width: 0;
		background: var(--card-elevated);
		border: 1px solid var(--line-strong);
		border-radius: 10px;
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
		font-size: 20px;
		font-weight: 600;
		color: var(--text-1);
	}

	.panel ol,
	.panel ul {
		margin: 0;
		padding-left: 20px;
		display: flex;
		flex-direction: column;
		gap: 8px;
		font-size: 14.5px;
		color: var(--text-2);
	}

	.table-wrap {
		overflow-x: auto;
	}

	table {
		width: 100%;
		border-collapse: collapse;
		font-size: 14.5px;
	}

	th,
	td {
		text-align: left;
		padding: 12px 14px;
		border-bottom: 1px solid var(--line);
	}

	th {
		font: 600 12px/1 var(--font-code);
		text-transform: uppercase;
		letter-spacing: 0.06em;
		color: var(--text-3);
	}

	td {
		color: var(--text-1);
	}

	.ops-grid {
		margin-top: 20px;
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 20px;
	}

	@media (max-width: 820px) {
		.ops-grid {
			grid-template-columns: 1fr;
		}
	}
</style>
