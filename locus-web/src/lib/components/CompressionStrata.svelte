<script lang="ts">
	type TierKey = 'raw' | 'daily' | 'weekly' | 'monthly';

	interface StrataNode {
		id: string;
		title: string;
		conf: string;
		metaRight: string;
	}

	interface TierSpec {
		label: string;
		stepLabel: string;
		countSize: string;
		ratio: string;
		accent: string;
		nodes: StrataNode[];
		recallCmd: string;
		recallResult: string;
		caption: string;
	}

	const tierOrder: TierKey[] = ['raw', 'daily', 'weekly', 'monthly'];

	const tiers: Record<TierKey, TierSpec> = {
		raw: {
			label: 'Raw',
			stepLabel: 'Compress → Daily',
			countSize: '5 sessions · 14.2 KB',
			ratio: '1.0×',
			accent: 'var(--locus-tier-raw)',
			nodes: [
				{
					id: 'ses_0421',
					title: 'Parser hardening & malformed payload rejection',
					conf: '0.94',
					metaRight: 'Apr 21 · 3.1 KB'
				},
				{
					id: 'ses_0422',
					title: 'Grammar update for strict layer boundaries',
					conf: '0.91',
					metaRight: 'Apr 22 · 2.6 KB'
				},
				{
					id: 'ses_0423',
					title: 'Retrieval tuning under 12ms local budget',
					conf: '0.96',
					metaRight: 'Apr 23 · 3.4 KB'
				},
				{
					id: 'ses_0424',
					title: 'SDK design for in-process Rust embedding',
					conf: '0.89',
					metaRight: 'Apr 24 · 2.4 KB'
				},
				{
					id: 'ses_0425',
					title: 'Transport layer parity across MCP and gRPC',
					conf: '0.93',
					metaRight: 'Apr 25 · 2.7 KB'
				}
			],
			recallCmd: 'memory_recall("parser validation", tier="raw")',
			recallResult: '→ 5 raw nodes (420 tokens)',
			caption: 'Every tool call and session note is stored verbatim before rollup.'
		},
		daily: {
			label: 'Daily',
			stepLabel: 'Compress → Weekly',
			countSize: '2 rollups · 3.1 KB',
			ratio: '4.6×',
			accent: 'var(--locus-tier-daily)',
			nodes: [
				{
					id: 'day_0421_23',
					title: 'Core parser + retrieval hardened',
					conf: '0.95',
					metaRight: '3 sources · 1.7 KB'
				},
				{
					id: 'day_0424_25',
					title: 'SDK embedding + transport parity locked',
					conf: '0.92',
					metaRight: '2 sources · 1.4 KB'
				}
			],
			recallCmd: 'memory_recall("parser validation", tier="daily")',
			recallResult: '→ 1 daily rollup (96 tokens · verified)',
			caption: 'Duplicate retries collapse into verified daily rollups with source IDs intact.'
		},
		weekly: {
			label: 'Weekly',
			stepLabel: 'Compress → Monthly',
			countSize: '1 pattern · 840 B',
			ratio: '16.9×',
			accent: 'var(--locus-tier-weekly)',
			nodes: [
				{
					id: 'wk_2026_17',
					title:
						'v0.4 runtime contract: strict parser, <12ms recall, single Rust core across MCP + gRPC',
					conf: '0.96',
					metaRight: '2 rollups · 840 B'
				}
			],
			recallCmd: 'memory_recall("parser validation", tier="weekly")',
			recallResult: '→ 1 weekly node (38 tokens · lineage intact)',
			caption: 'Cross-session decisions distill into a single durable weekly pattern.'
		},
		monthly: {
			label: 'Monthly',
			stepLabel: 'Reset → Raw',
			countSize: '1 signal · 210 B',
			ratio: '67.6×',
			accent: 'var(--locus-tier-monthly)',
			nodes: [
				{
					id: 'mo_2026_04',
					title:
						'April signal: transport-neutral memory core stabilized; ready for downstream agent runtimes',
					conf: '0.97',
					metaRight: '4 weeks · 210 B'
				}
			],
			recallCmd: 'memory_recall("April architecture", tier="monthly")',
			recallResult: '→ 1 monthly signal (19 tokens · zero drift)',
			caption: 'Long-horizon architectural signal fits in 19 tokens with full lineage back to raw.'
		}
	};

	let activeTier = $state<TierKey>('raw');
	let current = $derived(tiers[activeTier]);
	let currentIndex = $derived(tierOrder.indexOf(activeTier));

	function stepForward() {
		activeTier = tierOrder[(currentIndex + 1) % tierOrder.length];
	}

	function handleTierKeydown(event: KeyboardEvent, idx: number) {
		let nextIdx: number | null = null;
		if (event.key === 'ArrowRight') {
			nextIdx = (idx + 1) % tierOrder.length;
		} else if (event.key === 'ArrowLeft') {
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
		document.getElementById(`strata-tab-${nextKey}`)?.focus();
	}
</script>

<div class="strata-panel" style={`--active-accent: ${current.accent}`}>
	<div class="strata-topbar">
		<div class="tier-pills" role="tablist" aria-label="Compression tiers">
			{#each tierOrder as key, idx (key)}
				<button
					type="button"
					role="tab"
					id={`strata-tab-${key}`}
					class="tier-pill"
					class:active={activeTier === key}
					style={`--pill-accent: ${tiers[key].accent}`}
					aria-selected={activeTier === key}
					aria-controls="strata-stage"
					tabindex={activeTier === key ? 0 : -1}
					onclick={() => (activeTier = key)}
					onkeydown={(e) => handleTierKeydown(e, idx)}
				>
					{tiers[key].label}
				</button>
			{/each}
		</div>

		<button type="button" class="step-btn" onclick={stepForward}>
			{current.stepLabel}
		</button>
	</div>

	<div class="metrics-row mono">
		<span class="metrics-left">{current.countSize}</span>
		<span class="metrics-right">compression <strong>{current.ratio}</strong></span>
	</div>

	<div
		class="strata-body"
		id="strata-stage"
		role="tabpanel"
		aria-labelledby={`strata-tab-${activeTier}`}
		tabindex="0"
	>
		<div class="strata-list">
			{#each current.nodes as node (node.id)}
				<div class="strata-row">
					<div class="row-top">
						<span class="row-title">{node.title}</span>
						<span class="row-conf mono">conf {node.conf}</span>
					</div>
					<div class="row-meta mono">
						<span>{node.id}</span>
						<span>{node.metaRight}</span>
					</div>
				</div>
			{/each}
		</div>

		<div class="recall-footer">
			<div class="recall-terminal mono">
				<span class="recall-cmd">{current.recallCmd}</span>
				<span class="recall-out">{current.recallResult}</span>
			</div>
			<p class="recall-caption">{current.caption}</p>
		</div>
	</div>
</div>

<style>
	.strata-panel {
		min-width: 0;
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border-strong);
		border-radius: var(--radius-lg);
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	.strata-topbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 12px 14px;
		border-bottom: 1px solid var(--locus-border);
		flex-wrap: wrap;
	}

	.tier-pills {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		flex-wrap: wrap;
	}

	.tier-pill {
		padding: 5px 10px;
		border-radius: var(--radius-sm);
		border: 1px solid transparent;
		background: transparent;
		color: var(--locus-ink-2);
		font-family: var(--font-mono);
		font-size: 12px;
		line-height: 16px;
		font-weight: 500;
		cursor: pointer;
		transition:
			border-color 140ms ease,
			color 140ms ease,
			background-color 140ms ease;
	}

	.tier-pill:hover {
		color: var(--locus-ink-1);
		background: var(--locus-surface-2);
	}

	.tier-pill.active {
		background: var(--locus-surface-2);
		border-color: var(--pill-accent);
		color: var(--pill-accent);
	}

	.step-btn {
		padding: 5px 11px;
		border-radius: var(--radius-sm);
		border: 1px solid var(--locus-border-strong);
		background: var(--locus-surface-2);
		color: var(--locus-ink-1);
		font-family: var(--font-mono);
		font-size: 11px;
		line-height: 16px;
		font-weight: 500;
		cursor: pointer;
		white-space: nowrap;
		transition:
			border-color 140ms ease,
			color 140ms ease;
	}

	.step-btn:hover {
		border-color: var(--active-accent);
		color: var(--active-accent);
	}

	.metrics-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 9px 14px;
		border-bottom: 1px solid var(--locus-border);
		font-size: 12px;
		line-height: 16px;
		background: rgba(9, 10, 12, 0.35);
	}

	.metrics-left {
		color: var(--active-accent);
		font-weight: 500;
	}

	.metrics-right {
		color: var(--locus-ink-3);
	}

	.metrics-right strong {
		color: var(--locus-ink-2);
		font-weight: 500;
	}

	.strata-body {
		padding: 12px 14px 14px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.strata-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.strata-row {
		background: var(--locus-surface-2);
		border: 1px solid var(--locus-border);
		border-left: 3px solid var(--active-accent);
		border-radius: var(--radius-sm);
		padding: 9px 12px;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.row-top {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
	}

	.row-title {
		font-size: 13px;
		line-height: 18px;
		font-weight: 500;
		color: var(--locus-ink-1);
	}

	.row-conf {
		flex: 0 0 auto;
		font-size: 12px;
		line-height: 16px;
		font-weight: 500;
		color: var(--active-accent);
	}

	.row-meta {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		font-size: 11px;
		line-height: 16px;
		color: var(--locus-ink-3);
	}

	.recall-footer {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.recall-terminal {
		background: var(--locus-bg);
		border: 1px solid var(--locus-border);
		border-radius: var(--radius-md);
		padding: 10px 12px;
		font-size: 12px;
		line-height: 18px;
		display: flex;
		flex-direction: column;
		gap: 2px;
		overflow-x: auto;
	}

	.recall-cmd {
		color: var(--locus-ink-2);
		white-space: nowrap;
	}

	.recall-out {
		color: var(--active-accent);
		white-space: nowrap;
	}

	.recall-caption {
		font-size: 12px;
		line-height: 18px;
		color: var(--locus-ink-2);
	}
</style>
