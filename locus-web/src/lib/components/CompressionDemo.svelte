<script lang="ts">
	type TierKey = 'raw' | 'daily' | 'weekly' | 'monthly';

	const tierOrder: TierKey[] = ['raw', 'daily', 'weekly', 'monthly'];

	let activeTier = $state<TierKey>('raw');

	const rawSessions = [
		{
			id: 'sess-101 · Mon 09:14',
			tokens: 1120,
			title: 'SQLite adapter schema',
			kept: 'Use unix-ms integers for timestamps so ordering never depends on RFC3339 string width.',
			noise: '14 schema migration retries, Cargo.toml dependency diffs, compiler output'
		},
		{
			id: 'sess-102 · Mon 15:40',
			tokens: 940,
			title: 'Concurrent worker locking',
			kept: 'Enable SQLite WAL mode + busy_timeout=5000ms to prevent SQLITE_BUSY under parallel workers.',
			noise: 'Stack traces from 3 failed load-test runs, temporary debug prints'
		},
		{
			id: 'sess-103 · Tue 11:05',
			tokens: 890,
			title: 'Natural-language recall',
			kept: 'Multi-word queries rank content term hits above pure state distance; single tokens stay exact.',
			noise: 'Fixture generation logs, benchmark table formatting tweaks'
		},
		{
			id: 'sess-104 · Wed 16:22',
			tokens: 1030,
			title: 'Durable Object parity',
			kept: 'One Cloudflare Durable Object = one SQLite database; shard tenants by store name.',
			noise: 'Wrangler dev restart logs, local port conflicts, curl headers'
		},
		{
			id: 'sess-105 · Thu 10:18',
			tokens: 840,
			title: 'SurrealDB 4.1 upgrade note',
			kept: 'Native SurrealKV 3.x dirs require SURREAL_EXPERIMENTAL_UPGRADE_FROM_3X=true (one-way).',
			noise: 'Docker image layer logs, tag-push checklist chatter'
		}
	];

	const tierData: Record<
		TierKey,
		{
			label: string;
			nodes: number;
			tokens: number;
			reduction: string;
			barPct: number;
			headline: string;
			summary: string;
			kept: string[];
			dropped: string;
		}
	> = {
		raw: {
			label: 'Raw',
			nodes: 5,
			tokens: 4820,
			reduction: 'Baseline',
			barPct: 100,
			headline: '5 raw sessions sitting in working context',
			summary:
				'Every debugging detour, stack trace, and intermediate diff is still taking up prompt budget.',
			kept: [],
			dropped: ''
		},
		daily: {
			label: 'Daily rollup',
			nodes: 2,
			tokens: 680,
			reduction: '−86% tokens',
			barPct: 14,
			headline: '2 daily checkpoints replace 5 raw sessions',
			summary:
				'Session noise is stripped. Only durable decisions, invariants, and open flags survive into the next day.',
			kept: [
				'Day 1–2 (Storage & Recall): SQLite adapter uses unix-ms timestamps, WAL + 5s busy timeout; multi-word recall prioritizes content term hits.',
				'Day 3–4 (Cloud & Upgrades): Durable Objects shard one SQLite DB per store name; SurrealKV 3.x → 4.1 is a one-way opt-in upgrade.'
			],
			dropped:
				'Dropped 4,140 tokens of compiler output, stack traces, wrangler restart logs, and intermediate diffs.'
		},
		weekly: {
			label: 'Weekly signal',
			nodes: 1,
			tokens: 240,
			reduction: '−95% tokens',
			barPct: 5,
			headline: '1 weekly signal captures the architectural shift',
			summary:
				'An agent joining on Monday gets the exact week of decisions in a single 240-token node.',
			kept: [
				'Storage parity landed across SQLite, SurrealDB 4.1, and Cloudflare Durable Objects (4 shared tables, unix-ms ordering, WAL locking).',
				'Recall ranks natural-language queries by content terms first; SurrealKV 3.x upgrades are explicitly opt-in and one-way.'
			],
			dropped:
				'Dropped day-by-day sequencing while preserving every production invariant and upgrade caveat.'
		},
		monthly: {
			label: 'Monthly archive',
			nodes: 1,
			tokens: 95,
			reduction: '−98% tokens',
			barPct: 2,
			headline: '1 monthly anchor stays retrievable indefinitely',
			summary:
				'Long-horizon continuity without dragging weeks of history into every prompt window.',
			kept: [
				'May 2026: Multi-backend storage parity (SQLite, SurrealDB 4.1, Durable Objects) + natural-language content-term recall shipped.'
			],
			dropped:
				'Raw and daily nodes remain auditable on disk, but stay out of the hot prompt window.'
		}
	};

	let current = $derived(tierData[activeTier]);
	let currentIndex = $derived(tierOrder.indexOf(activeTier));

	function stepForward() {
		const next = (currentIndex + 1) % tierOrder.length;
		activeTier = tierOrder[next];
	}

	function handleTierKeydown(event: KeyboardEvent, idx: number) {
		let nextIdx: number | null = null;
		if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
			nextIdx = (idx + 1) % tierOrder.length;
		} else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
			nextIdx = (idx - 1 + tierOrder.length) % tierOrder.length;
		} else if (event.key === 'Home') {
			nextIdx = 0;
		} else if (event.key === 'End') {
			nextIdx = tierOrder.length - 1;
		}
		if (nextIdx === null) return;
		event.preventDefault();
		const nextKey = tierOrder[nextIdx];
		activeTier = nextKey;
		document.getElementById(`tier-tab-${nextKey}`)?.focus();
	}
</script>

<div class="comp-shell">
	<div class="comp-controls">
		<div class="tier-tabs" role="tablist" aria-label="Compression tiers">
			{#each tierOrder as key, idx (key)}
				<button
					type="button"
					role="tab"
					id={`tier-tab-${key}`}
					class="tier-btn"
					class:active={activeTier === key}
					aria-selected={activeTier === key}
					aria-controls="tier-panel"
					tabindex={activeTier === key ? 0 : -1}
					onclick={() => (activeTier = key)}
					onkeydown={(e) => handleTierKeydown(e, idx)}
				>
					<span class="tier-step">{idx + 1}</span>
					<span>{tierData[key].label}</span>
				</button>
			{/each}
		</div>

		<div class="comp-actions">
			<button type="button" class="btn btn-dark btn-sm" onclick={stepForward}>
				{currentIndex < tierOrder.length - 1 ? 'Compress next tier →' : 'Reset to 5 raw sessions'}
			</button>
		</div>
	</div>

	<div class="metrics-bar">
		<div class="metric">
			<span class="metric-label">Nodes in window</span>
			<strong class="mono">{current.nodes}</strong>
		</div>
		<div class="metric">
			<span class="metric-label">Prompt budget</span>
			<strong class="mono">{current.tokens.toLocaleString()} tokens</strong>
		</div>
		<div class="metric">
			<span class="metric-label">Compression</span>
			<strong class="mono" class:metric-good={activeTier !== 'raw'}>{current.reduction}</strong>
		</div>
		<div class="meter-wrap" aria-hidden="true">
			<div class="meter-track">
				<div class="meter-fill" style="width: {current.barPct}%"></div>
			</div>
		</div>
	</div>

	<div
		class="comp-stage"
		id="tier-panel"
		role="tabpanel"
		aria-labelledby={`tier-tab-${activeTier}`}
		tabindex="0"
	>
		<div class="stage-head">
			<h3>{current.headline}</h3>
			<p>{current.summary}</p>
		</div>

		{#if activeTier === 'raw'}
			<div class="raw-grid">
				{#each rawSessions as s (s.id)}
					<article class="raw-card">
						<div class="raw-top">
							<span class="mono raw-id">{s.id}</span>
							<span class="mono raw-tok">{s.tokens} tok</span>
						</div>
						<h4>{s.title}</h4>
						<p class="raw-kept">{s.kept}</p>
						<p class="raw-noise">Noise: {s.noise}</p>
					</article>
				{/each}
			</div>
		{:else}
			<div class="compressed-view">
				<div class="kept-box">
					<span class="box-label">Preserved signal</span>
					<ul>
						{#each current.kept as item (item)}
							<li>{item}</li>
						{/each}
					</ul>
				</div>
				<div class="dropped-box">
					<span class="box-label">Compacted out of prompt</span>
					<p>{current.dropped}</p>
				</div>
			</div>
		{/if}
	</div>
</div>

<style>
	.comp-shell {
		margin-top: 32px;
		background: var(--card-elevated);
		border: 1px solid var(--line-strong);
		border-radius: 12px;
		overflow: hidden;
		box-shadow: 0 12px 32px rgba(18, 22, 28, 0.06);
	}

	.comp-controls {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 16px 20px;
		background: var(--card);
		border-bottom: 1px solid var(--line);
		flex-wrap: wrap;
	}

	.tier-tabs {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.tier-btn {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 38px;
		padding: 0 14px;
		border-radius: 6px;
		border: 1px solid var(--line-strong);
		background: #ffffff;
		color: var(--text-2);
		font-size: 14px;
		font-weight: 600;
		transition:
			background 0.15s ease,
			color 0.15s ease,
			border-color 0.15s ease;
	}

	.tier-btn:hover {
		color: var(--text-1);
		border-color: var(--accent);
	}

	.tier-btn.active {
		background: var(--graphite);
		border-color: var(--graphite);
		color: var(--frost);
	}

	.tier-step {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		border-radius: 4px;
		font: 600 11px/1 var(--font-code);
		background: rgba(34, 94, 141, 0.12);
		color: var(--accent);
	}

	.tier-btn.active .tier-step {
		background: rgba(160, 220, 255, 0.2);
		color: var(--ice);
	}

	.btn-sm {
		min-height: 38px;
		padding: 0 14px;
		font-size: 13px;
	}

	.metrics-bar {
		display: grid;
		grid-template-columns: repeat(3, auto) 1fr;
		align-items: center;
		gap: 24px;
		padding: 16px 20px;
		border-bottom: 1px solid var(--line);
		background: #ffffff;
	}

	.metric {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.metric-label {
		font-size: 12px;
		color: var(--text-3);
		font-weight: 500;
	}

	.metric strong {
		font-size: 16px;
		color: var(--text-1);
	}

	.metric strong.metric-good {
		color: #0e6f56;
	}

	.meter-track {
		width: 100%;
		height: 8px;
		border-radius: 999px;
		background: var(--muted);
		overflow: hidden;
	}

	.meter-fill {
		height: 100%;
		border-radius: 999px;
		background: var(--accent);
		transition: width 0.35s ease;
	}

	.comp-stage {
		padding: 24px 20px;
	}

	.stage-head h3 {
		font-size: 20px;
		font-weight: 600;
		color: var(--text-1);
	}

	.stage-head p {
		margin-top: 6px;
		font-size: 15px;
		color: var(--text-2);
	}

	.raw-grid {
		margin-top: 20px;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
		gap: 12px;
	}

	.raw-card {
		padding: 14px;
		border-radius: 8px;
		background: var(--card);
		border: 1px solid var(--line);
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.raw-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		font-size: 11px;
	}

	.raw-id {
		color: var(--accent);
		font-weight: 500;
	}

	.raw-tok {
		color: var(--text-3);
	}

	.raw-card h4 {
		font-size: 15px;
		font-weight: 600;
		color: var(--text-1);
	}

	.raw-kept {
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--text-1);
	}

	.raw-noise {
		margin-top: auto;
		padding-top: 8px;
		border-top: 1px solid var(--line);
		font-size: 12px;
		color: var(--text-3);
	}

	.compressed-view {
		margin-top: 20px;
		display: grid;
		grid-template-columns: 1.45fr 1fr;
		gap: 16px;
	}

	.kept-box,
	.dropped-box {
		padding: 18px;
		border-radius: 8px;
	}

	.kept-box {
		background: var(--code-bg);
		color: var(--frost);
		border: 1px solid rgba(196, 203, 214, 0.2);
	}

	.dropped-box {
		background: var(--card);
		color: var(--text-2);
		border: 1px solid var(--line);
	}

	.box-label {
		display: inline-block;
		font: 600 11px/1 var(--font-code);
		letter-spacing: 0.08em;
		text-transform: uppercase;
		margin-bottom: 12px;
	}

	.kept-box .box-label {
		color: var(--ok);
	}

	.dropped-box .box-label {
		color: var(--text-3);
	}

	.kept-box ul {
		margin: 0;
		padding-left: 18px;
		display: flex;
		flex-direction: column;
		gap: 10px;
		font-size: 14.5px;
		line-height: 1.55;
		color: var(--frost);
	}

	.dropped-box p {
		font-size: 14.5px;
		line-height: 1.55;
		color: var(--text-2);
	}

	@media (max-width: 780px) {
		.metrics-bar {
			grid-template-columns: repeat(3, 1fr);
		}

		.meter-wrap {
			grid-column: 1 / -1;
		}

		.compressed-view {
			grid-template-columns: 1fr;
		}
	}
</style>
