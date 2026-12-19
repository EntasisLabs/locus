<script lang="ts">
	import { resolve } from '$app/paths';
	import AppNav from '$lib/components/AppNav.svelte';
	import PlateEmblem from '$lib/components/PlateEmblem.svelte';
	import OperationMark from '$lib/components/OperationMark.svelte';
	import CompressionStrata from '$lib/components/CompressionStrata.svelte';
	import CodeSample from '$lib/components/CodeSample.svelte';
	import NodeAnatomyInspector from '$lib/components/NodeAnatomyInspector.svelte';
	import Tabs from '$lib/components/Tabs.svelte';
	import demo from '$lib/data/compression.json';
	import {
		gatewayDownload,
		cliDownload,
		gateway,
		mcpConfig,
		reproduce,
		spec
	} from '$lib/data/examples';

	const description =
		'Compress agent memory into key points. Choose what to save, then inspect how Locus finds it in a later session. Self-host with SQLite or embed the Rust SDK.';
	const decision = demo.passes[demo.passes.length - 1].points[0];
	const surfaces = [
		{
			name: 'MCP',
			detail: 'locus-mcp',
			title: 'Give your assistant local memory.',
			description:
				'Install locus-mcp, then replace both paths below with absolute paths to your binary and SQLite file. Your client starts the server for you.',
			label: 'MCP client configuration',
			snippet: mcpConfig
		},
		{
			name: 'CLI',
			detail: 'locus-cli',
			title: 'Check a local SQLite store.',
			description:
				'Download the Linux x64 CLI and run these commands in the download directory. Look for “status” set to “ok” in the response.',
			label: 'CLI health check',
			download: cliDownload,
			snippet:
				'tar -xzf locus-cli-0.6.0-linux-x64.tar.gz\n./locus-cli --storage sqlite --sqlite-path ./memory.sqlite health'
		},
		{
			name: 'Rust SDK',
			detail: 'locus-sdk',
			title: 'Run the compression example.',
			description:
				'From the root of a Locus checkout with Rust installed, run the same example as the demo. It prints the input notes, retained points, stored node and retrieval trace.',
			label: 'Rust SDK example',
			snippet: reproduce
		},
		{
			name: 'Gateway',
			detail: 'locus-gateway',
			title: 'Serve memory over HTTP and gRPC.',
			description:
				'Download the Linux x64 gateway and run it on an isolated machine. It binds all interfaces on ports 8080 (HTTP) and 8081 (gRPC).',
			label: 'Gateway start command',
			download: gatewayDownload,
			snippet: gateway
		}
	];
	let paused = $state(false);
	let active = $state(0);
	let surface = $derived(surfaces[active]);
	const primitives = [
		{
			name: 'Find',
			task: 'Filter stored nodes by session, tier or time window.',
			mcp: 'list_nodes',
			note: 'Browse the inventory.'
		},
		{
			name: 'Recall',
			task: 'Retrieve context for a query and limit how many nodes come back.',
			mcp: 'get_context',
			note: 'Request relevant nodes.'
		},
		{
			name: 'Explain',
			task: 'Inspect retrieval stages, scoring settings and fallback behavior.',
			note: 'Use the SDK for the trace.'
		},
		{
			name: 'Aggregate',
			task: 'Group statistics by tier or session.',
			mcp: 'create_monthly_rollup',
			note: 'A separate tool saves monthly summaries.'
		},
		{
			name: 'Transform',
			task: 'Preview an embedding backfill or rebuild the embedding index.',
			mcp: 'preview_embedding_migration',
			note: 'Check a migration before running it.'
		},
		{
			name: 'Schema',
			task: 'Discover supported filters, sort fields and operations.',
			mcp: 'get_schema',
			note: 'Read the node format. The store_context tool validates writes.'
		}
	];
</script>

<svelte:head>
	<title>Locus — Compress agent memory. Keep the decision.</title>
	<meta name="description" content={description} />
	<meta property="og:title" content="Locus — Compress agent memory. Keep the decision." />
	<meta property="og:description" content={description} />
</svelte:head>
<AppNav active="home" />
<main>
	<section class="shell hero">
		<div class="intro">
			<h1>Compress<br />agent memory.<br /><span>Keep the decision.</span></h1>
			<p>
				Locus turns session notes into key points. You choose which ones to save so your agent can
				recall them in a new session.
			</p>
			<div class="actions">
				<a class="btn btn-primary" href={resolve('/quickstart')}
					>Quickstart <span aria-hidden="true">→</span></a
				>
				<a class="btn btn-secondary" rel="external" href={spec}
					>Read the spec <span aria-hidden="true">↗</span></a
				>
			</div>
			<p class="license">Self-hosted · SQLite · Apache 2.0</p>
		</div>
		<CompressionStrata bind:paused />
	</section>
	<section class="section proof" id="recall">
		<div class="shell">
			<div class="split introduction">
				<h2 class="section-title">What comes back on recall?</h2>
				<p class="section-lede">
					The example saves only the monthly result in memory. The SDK searches for “{demo.query}”
					and checks that the returned node matches what it saved, byte for byte.
				</p>
			</div>
			<div class="split answer">
				<div class="returned"><PlateEmblem recall {paused} /></div>
				<div class="terminal">
					<div class="query mono">
						<svg
							viewBox="0 0 20 20"
							width="18"
							height="18"
							fill="none"
							stroke="currentColor"
							stroke-width="1.5"
							aria-hidden="true"><circle cx="8" cy="8" r="5.5" /><path d="m12 12 6 6" /></svg
						>“{demo.query}”
					</div>
					<blockquote>{decision}</blockquote>
					<div class="meta mono">{demo.retrieved} node · import-review · monthly</div>
					<details>
						<summary>Inspect the retrieval trace</summary>
						<p>
							This run always checks for word matches. The SDK reports <code
								>{demo.explain.retrievalPath}</code
							> because the query terms matched the saved text.
						</p>
						<ol>
							{#each demo.explain.stages as stage (stage.stage)}
								<li><code>{stage.stage}</code><span>{stage.count} node</span></li>
							{/each}
						</ol>
						<CodeSample text={JSON.stringify(demo.explain, null, 2)} label="SDK explanation JSON" />
					</details>
				</div>
			</div>
			<div class="reproduce">
				<div>
					<h3>Reproduce the run</h3>
					<p>
						Install Rust and run this from the root of the <a
							href="https://github.com/EntasisLabs/locus">Locus repository</a
						>.
					</p>
				</div>
				<CodeSample label="Compression walkthrough" text={reproduce} />
			</div>
		</div>
	</section>
	<section class="section" id="node">
		<div class="shell">
			<div class="split introduction">
				<h2 class="section-title">Inside the saved node</h2>
				<div>
					<p class="section-lede">
						Locus stores the decision with its origin, session and metrics. Inspect the four layers
						of the same record in Structured Thought Transfer Protocol (STTP) format.
					</p>
					<a class="link" rel="external" href={spec}>Read the STTP specification ↗</a>
				</div>
			</div>
			<NodeAnatomyInspector {paused} />
		</div>
	</section>
	<section class="section" id="surfaces">
		<div class="shell">
			<div class="split introduction">
				<h2 class="section-title">Connect Locus to your stack.</h2>
				<p class="section-lede">
					Start with an MCP client, work from a terminal, embed the Rust SDK or connect a service
					over the network.
				</p>
			</div>
			<div class="surface">
				<Tabs id="surface" label="Integrations" items={surfaces} bind:active>
					<div class="split integration">
						<div>
							<h3>{surface.title}</h3>
							<p>{surface.description}</p>
							{#if surface.download}<a class="link" rel="external" href={surface.download}
									>Download {surface.name} for Linux x64 ↓</a
								><br />{/if}
							{#if active === 0}<a class="link" href={resolve('/quickstart')}
									>Follow the quickstart →</a
								>
							{:else}
								<a
									class="link"
									href={'https://github.com/EntasisLabs/locus/blob/main/' +
										surface.detail +
										'/README.md'}>{surface.name} guide ↗</a
								>{/if}
						</div>
						<CodeSample label={surface.label} text={surface.snippet} />
					</div>
				</Tabs>
			</div>
		</div>
	</section>
	<section class="section" id="primitives">
		<div class="shell">
			<div class="split introduction">
				<h2 class="section-title">What can your agent do?</h2>
				<p class="section-lede">
					The Rust SDK exposes these six memory operations. MCP has its own tools for related tasks.
				</p>
			</div>
			<div class="operations">
				<div class="row headings" aria-hidden="true">
					<span>Rust SDK</span><span>Operation</span><span>Related MCP tools</span>
				</div>
				{#each primitives as item (item.name)}
					<article class="row">
						<div class="identity">
							<OperationMark name={item.name} />
							<div>
								<h3>{item.name}</h3>
								<code>Memory{item.name}Service</code>
							</div>
						</div>
						<p>{item.task}</p>
						<div>
							<span class="mobile-label">MCP ·</span>{#if item.mcp}<code>{item.mcp}</code>{/if}
							<p>{item.note}</p>
						</div>
					</article>
				{/each}
			</div>
		</div>
	</section>
	<section class="section closing">
		<div class="shell split">
			<div>
				<h2 class="section-title">Save your first decision.</h2>
				<p class="section-lede">
					Connect your MCP client to a local SQLite store. Save the import rule and ask for it again
					in a fresh chat.
				</p>
				<a class="btn btn-primary" href={resolve('/quickstart')}>Open quickstart →</a>
			</div>
			<div class="signature"><PlateEmblem /></div>
		</div>
		<div class="shell">
			<div class="references">
				<a rel="external" href={spec}>STTP specification <span>↗</span></a>
				<a href="https://resonantia.me">Resonantia, a Locus client <span>↗</span></a>
				<a href={resolve('/deployment-operations')}>Deployment and operations <span>→</span></a>
			</div>
		</div>
	</section>
</main>
<footer class="site-footer">
	<div class="shell site-footer-inner">
		<div class="footer-brand">
			Locus <span class="sep">·</span><span class="org">Entasis Labs</span>
		</div>
		<div class="site-footer-links">
			<a href={resolve('/docs')}>Docs</a>
			<a rel="external" href={spec}>Spec</a>
			<a href="https://github.com/EntasisLabs/locus">GitHub</a>
			<a href="https://github.com/EntasisLabs/locus/blob/main/LICENSE">License</a>
		</div>
	</div>
</footer>

<style>
	.hero,
	.split,
	.reproduce {
		display: grid;
		grid-template-columns: minmax(0, 0.84fr) minmax(0, 1.16fr);
		gap: clamp(36px, 5vw, 76px);
		align-items: start;
	}
	.hero {
		padding-block: clamp(58px, 5.7vw, 94px);
		grid-template-columns: minmax(0, 0.92fr) minmax(0, 1.08fr);
		gap: clamp(32px, 3.4vw, 56px);
	}
	.intro {
		padding-top: clamp(52px, 5vw, 82px);
	}
	h1 {
		font-size: clamp(46px, 5.37vw, 68px);
		line-height: 1.045;
		font-weight: 600;
		letter-spacing: -0.057em;
		text-wrap: initial;
	}
	h1 span {
		color: var(--locus-tier-monthly);
		font-size: 0.905em;
	}
	.intro p {
		font-size: 18px;
		line-height: 1.57;
		margin-top: 24px;
		max-width: 40ch;
		color: var(--locus-ink-2);
	}
	.actions {
		display: flex;
		gap: 10px;
		flex-wrap: wrap;
		margin-top: 30px;
	}
	.actions .btn {
		min-height: 48px;
		font-size: 15px;
		gap: 12px;
	}
	.intro .license {
		font: 13px/1.5 var(--font-mono);
		margin-top: 20px;
		color: var(--locus-ink-3);
	}
	h3 {
		font-size: clamp(22px, 2vw, 27px);
		line-height: 1.3;
		font-weight: 600;
		letter-spacing: -0.032em;
	}
	.link,
	.references a,
	.reproduce a {
		color: var(--locus-tier-monthly);
		font-weight: 500;
	}
	.link {
		display: inline-flex;
		align-items: center;
		min-height: 44px;
		margin-top: 16px;
	}
	.link:hover,
	.reproduce a:hover {
		text-decoration: underline;
		text-underline-offset: 4px;
	}
	.query,
	.meta {
		display: flex;
		gap: 18px;
		flex-wrap: wrap;
		font-size: 14px;
		line-height: 1.5;
	}
	blockquote {
		font-size: clamp(26px, 2.65vw, 37px);
		line-height: 1.19;
		letter-spacing: -0.032em;
		color: var(--locus-tier-monthly);
		margin: 18px 0 22px;
		text-wrap: balance;
	}
	.meta {
		font-size: 13px;
		color: var(--locus-tier-daily);
	}
	details {
		margin-top: 24px;
		border-block: 1px solid var(--locus-border-strong);
	}
	summary {
		padding-block: 14px;
		cursor: pointer;
		font-weight: 500;
	}
	details p,
	.integration p,
	.reproduce p {
		color: var(--locus-ink-2);
		margin-top: 12px;
	}
	details p code,
	li code,
	.row code {
		overflow-wrap: anywhere;
		font-size: 13px;
		color: var(--locus-tier-daily);
	}
	details {
		padding-bottom: 0;
	}
	details[open] {
		padding-bottom: 18px;
	}
	ol {
		list-style: none;
		margin-block: 20px;
	}
	li {
		display: flex;
		justify-content: space-between;
		align-items: center;
		font-size: 14px;
	}
	.reproduce {
		margin-top: 56px;
		border-top: 1px solid var(--locus-border);
		padding-top: 36px;
	}
	.row {
		display: grid;
		grid-template-columns: minmax(0, 1.02fr) minmax(0, 1fr) minmax(0, 1fr);
		gap: clamp(24px, 3vw, 48px);
		align-items: center;
		padding: 28px 0;
		border-bottom: 1px solid var(--locus-border);
	}
	.headings {
		padding-block: 14px;
		font-size: 14px;
		color: var(--locus-ink-2);
	}
	.row p {
		font-size: 15px;
		line-height: 1.55;
		color: var(--locus-ink-2);
	}
	.row > div:last-child p {
		margin-top: 4px;
	}
	.row .identity code {
		color: var(--locus-ink-2);
	}
	.mobile-label {
		display: none;
	}
	.closing .btn {
		margin-top: 24px;
	}

	.introduction {
		margin-bottom: clamp(40px, 4.5vw, 68px);
	}
	.introduction .section-lede {
		margin: 0;
		font-size: clamp(17px, 1.5vw, 19px);
		line-height: 1.55;
		letter-spacing: -0.013em;
		max-width: 55ch;
	}
	.introduction .section-title {
		max-width: 18ch;
	}
	.introduction .link {
		margin-top: 4px;
	}
	.returned {
		align-self: start;
	}
	.query {
		align-items: center;
		gap: 10px;
		color: var(--locus-ink-1);
	}
	.query svg {
		color: var(--locus-tier-daily);
	}
	.proof,
	.closing {
		background: #0e1014;
	}
	.row .identity {
		display: flex;
		align-items: center;
		gap: clamp(12px, 1.65vw, 24px);
		min-width: 0;
	}
	.row .identity code {
		font-size: 12px;
	}
	.row h3 {
		font-size: 21px;
		line-height: 1.2;
	}
	.operations {
		margin-top: 0;
	}
	.integration {
		padding-top: 48px;
	}
	.integration p,
	.reproduce p {
		font-size: 17px;
		line-height: 1.6;
		max-width: 44ch;
	}
	.closing {
		padding-bottom: 24px;
	}
	.closing .split {
		align-items: center;
	}
	.closing .section-title {
		font-size: clamp(40px, 4.3vw, 62px);
		max-width: 15ch;
	}
	.signature {
		width: min(100%, 560px);
		justify-self: end;
	}
	.references {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		margin-top: 68px;
		border-top: 1px solid var(--locus-border-strong);
		padding-top: 18px;
		gap: 12px;
	}
	.references a {
		display: flex;
		gap: 14px;
		align-items: center;
		min-height: 44px;
		color: var(--locus-ink-1);
		font-weight: 500;
	}
	.references a:hover,
	.references span {
		color: var(--locus-tier-monthly);
	}
	@media (max-width: 940px) {
		.split.introduction {
			gap: 16px;
			margin-bottom: 32px;
		}
		.introduction .section-title {
			max-width: 24ch;
		}
		.split.answer {
			grid-template-columns: minmax(0, 0.83fr) minmax(0, 1.17fr);
		}
		.returned {
			margin-top: 20px;
		}
		.signature {
			justify-self: start;
			max-width: 420px;
		}
		.references {
			margin-top: 28px;
		}
	}
	@media (max-width: 740px) {
		.split.answer {
			grid-template-columns: minmax(0, 1fr);
			gap: 18px;
		}
		.returned {
			width: min(100%, 360px);
			margin: 0 auto;
		}
		.references {
			flex-direction: column;
			gap: 0;
		}
		.references a {
			justify-content: space-between;
		}
		.signature {
			margin-inline: auto;
		}
	}
	@media (max-width: 940px) {
		.hero,
		.split,
		.reproduce {
			grid-template-columns: minmax(0, 1fr);
			gap: 32px;
		}
		.hero {
			max-width: 676px;
			padding-block: 54px;
			gap: 40px;
		}
		.intro {
			padding-top: 0;
		}
		h1 {
			font-size: clamp(38px, 8.5vw, 60px);
			text-wrap: initial;
		}
		h1 span {
			font-size: 0.95em;
		}
		.intro p {
			max-width: 50ch;
		}
		.section-lede {
			max-width: 62ch;
		}
		.row {
			gap: 16px;
		}
	}
	@media (max-width: 760px) {
		.headings {
			display: none;
		}
		.row {
			grid-template-columns: minmax(0, 1fr);
			gap: 8px;
		}
		.mobile-label {
			margin-right: 5px;
			display: inline;
			font-size: 14px;
			color: var(--locus-ink-2);
		}
		.row > div:last-child p {
			display: inline;
			margin-left: 6px;
		}
		.row h3 {
			margin-bottom: 0;
		}
	}
	@media (max-width: 520px) {
		.hero {
			padding-block: 36px;
			gap: 28px;
		}
		h1 {
			font-size: clamp(34px, 10.6vw, 52px);
			letter-spacing: -0.05em;
			max-width: none;
			text-wrap: initial;
		}
		.intro p {
			font-size: 16px;
			line-height: 1.5;
			margin-top: 16px;
		}
		.intro .license {
			font-size: 12px;
			margin-top: 16px;
		}
		.actions {
			margin-top: 22px;
			gap: 8px;
		}
		.actions .btn {
			font-size: 14px;
			padding-inline: 12px;
			gap: 6px;
			flex: 1 0 auto;
		}
	}
	@media (max-width: 360px) {
		.actions .btn {
			font-size: 13px;
			padding-inline: 8px;
		}
	}
</style>
