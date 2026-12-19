<script lang="ts">
	type LayerId = 'provenance' | 'envelope' | 'content' | 'metrics';

	interface LayerSpec {
		id: LayerId;
		index: string;
		name: string;
		short: string;
		explanation: string;
		json: string;
	}

	const layers: LayerSpec[] = [
		{
			id: 'provenance',
			index: '01',
			name: 'Provenance',
			short: 'Source lineage across rollups',
			explanation:
				'Provenance records where a memory node came from and which upstream sessions were folded into it. When a weekly or monthly rollup is recalled, you can trace every claim back to the original session IDs.',
			json: `{
  "node_id": "wk_2026_17",
  "tier": "weekly",
  "sources": ["day_0421_23", "day_0424_25"],
  "actor": "agent/runtime-builder",
  "created_at": "2026-04-26T00:00:00Z"
}`
		},
		{
			id: 'envelope',
			index: '02',
			name: 'Envelope',
			short: 'Scope, tags, and retention contract',
			explanation:
				'Envelope defines the namespace, retention tier, and typed schema version before the body is parsed. Storage adapters index these fields directly so queries filter without scanning full payloads.',
			json: `{
  "namespace": "locus/runtime",
  "schema": "sttp.node.v1",
  "tags": ["parser", "recall", "transport"],
  "compression_ratio": 16.9,
  "strict_validation": true
}`
		},
		{
			id: 'content',
			index: '03',
			name: 'Content',
			short: 'Typed summary and verified facts',
			explanation:
				'Content holds the distilled claim, structured decisions, and invariants extracted from raw sessions. Strict validation rejects malformed nodes on write so corrupt state never enters the archive.',
			json: `{
  "summary": "v0.4 runtime contract: strict parser, <12ms recall, single Rust core across MCP + gRPC",
  "invariants": [
    "reject malformed STTP payloads on ingest",
    "share locus-core-rs across all four surfaces"
  ]
}`
		},
		{
			id: 'metrics',
			index: '04',
			name: 'Metrics',
			short: 'Verification and confidence scores',
			explanation:
				'Metrics store deterministic confidence, verification state, and recall scoring inputs computed at write and rollup time. Recall uses these fields to rank high-signal nodes ahead of noisy raw logs and explain why.',
			json: `{
  "confidence": 0.96,
  "verified": true,
  "token_count": 38,
  "drift": 0.02,
  "tier_weight": 1.18
}`
		}
	];

	let activeLayer = $state<LayerId>('provenance');
	let current = $derived(layers.find((l) => l.id === activeLayer) ?? layers[0]);
	let isHorizontal = $state(false);

	$effect(() => {
		const mq = window.matchMedia('(max-width: 820px)');
		const sync = () => {
			isHorizontal = mq.matches;
		};
		sync();
		mq.addEventListener('change', sync);
		return () => mq.removeEventListener('change', sync);
	});

	function handleLayerKeydown(event: KeyboardEvent, idx: number) {
		let nextIdx: number | null = null;
		if (isHorizontal ? event.key === 'ArrowRight' : event.key === 'ArrowDown') {
			nextIdx = (idx + 1) % layers.length;
		} else if (isHorizontal ? event.key === 'ArrowLeft' : event.key === 'ArrowUp') {
			nextIdx = (idx - 1 + layers.length) % layers.length;
		} else if (event.key === 'Home') {
			nextIdx = 0;
		} else if (event.key === 'End') {
			nextIdx = layers.length - 1;
		}
		if (nextIdx === null) return;
		event.preventDefault();
		const nextId = layers[nextIdx].id;
		activeLayer = nextId;
		document.getElementById(`layer-tab-${nextId}`)?.focus();
	}
</script>

<div class="anatomy-grid">
	<div
		class="layer-stack"
		role="tablist"
		aria-label="Memory node layers"
		aria-orientation={isHorizontal ? 'horizontal' : 'vertical'}
	>
		{#each layers as layer, idx (layer.id)}
			<button
				type="button"
				role="tab"
				id={`layer-tab-${layer.id}`}
				class="layer-btn"
				class:active={activeLayer === layer.id}
				aria-selected={activeLayer === layer.id}
				aria-controls="layer-panel"
				tabindex={activeLayer === layer.id ? 0 : -1}
				onclick={() => (activeLayer = layer.id)}
				onkeydown={(e) => handleLayerKeydown(e, idx)}
			>
				<span class="layer-idx mono">{layer.index}</span>
				<span class="layer-copy">
					<span class="layer-name">{layer.name}</span>
					<span class="layer-short">{layer.short}</span>
				</span>
			</button>
		{/each}
	</div>

	<div
		class="layer-inspector"
		id="layer-panel"
		role="tabpanel"
		aria-labelledby={`layer-tab-${activeLayer}`}
		tabindex="0"
	>
		<div class="inspector-head">
			<span class="mono inspector-tag">layer {current.index} · {current.name.toLowerCase()}</span>
			<h3>{current.name}</h3>
			<p>{current.explanation}</p>
		</div>
		<pre class="code-frame"><code>{current.json}</code></pre>
	</div>
</div>

<style>
	.anatomy-grid {
		display: grid;
		grid-template-columns: minmax(240px, 0.85fr) minmax(0, 1.35fr);
		gap: 20px;
		align-items: stretch;
	}

	.layer-stack {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.layer-btn {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		text-align: left;
		padding: 14px 16px;
		border-radius: var(--radius-md);
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border);
		border-left: 3px solid transparent;
		cursor: pointer;
		transition:
			background-color 140ms ease,
			border-color 140ms ease;
	}

	.layer-btn:hover {
		background: var(--locus-surface-2);
		border-color: var(--locus-border-strong);
	}

	.layer-btn.active {
		background: var(--locus-surface-2);
		border-color: var(--locus-border-strong);
		border-left-color: var(--locus-tier-weekly);
	}

	.layer-idx {
		font-size: 12px;
		line-height: 20px;
		color: var(--locus-ink-3);
		flex: 0 0 auto;
	}

	.layer-btn.active .layer-idx {
		color: var(--locus-tier-weekly);
	}

	.layer-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.layer-name {
		font-size: 15px;
		line-height: 20px;
		font-weight: 600;
		color: var(--locus-ink-1);
	}

	.layer-short {
		font-size: 13px;
		line-height: 18px;
		color: var(--locus-ink-2);
	}

	.layer-inspector {
		min-width: 0;
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border-strong);
		border-radius: var(--radius-lg);
		padding: 22px;
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		gap: 16px;
	}

	.inspector-head {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.inspector-tag {
		font-size: 11px;
		line-height: 16px;
		letter-spacing: 0.08em;
		text-transform: uppercase;
		color: var(--locus-tier-weekly);
	}

	.inspector-head h3 {
		font-size: 18px;
		line-height: 24px;
		font-weight: 600;
		letter-spacing: -0.015em;
		color: var(--locus-ink-1);
	}

	.inspector-head p {
		font-size: 15px;
		line-height: 24px;
		color: var(--locus-ink-2);
		max-width: 56ch;
	}

	@media (max-width: 820px) {
		.anatomy-grid {
			grid-template-columns: minmax(0, 1fr);
		}

		.layer-stack {
			flex-direction: row;
			flex-wrap: wrap;
		}

		.layer-btn {
			flex: 1 1 140px;
		}
	}
</style>
