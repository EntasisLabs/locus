<script lang="ts">
	type StepId = 'store' | 'recall' | 'explain';

	let activeStep = $state<StepId>('store');

	const steps: { id: StepId; num: string; label: string }[] = [
		{ id: 'store', num: '01', label: 'Store' },
		{ id: 'recall', num: '02', label: 'Recall' },
		{ id: 'explain', num: '03', label: 'Explain' }
	];

	function nextStep() {
		const order: StepId[] = ['store', 'recall', 'explain'];
		const idx = order.indexOf(activeStep);
		activeStep = order[(idx + 1) % order.length];
	}

	function handleStepKeydown(event: KeyboardEvent, idx: number) {
		let nextIdx: number | null = null;
		if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
			nextIdx = (idx + 1) % steps.length;
		} else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
			nextIdx = (idx - 1 + steps.length) % steps.length;
		} else if (event.key === 'Home') {
			nextIdx = 0;
		} else if (event.key === 'End') {
			nextIdx = steps.length - 1;
		}
		if (nextIdx === null) return;
		event.preventDefault();
		const nextId = steps[nextIdx].id;
		activeStep = nextId;
		document.getElementById(`loop-tab-${nextId}`)?.focus();
	}
</script>

<div class="loop-card" aria-label="Interactive memory loop preview">
	<div class="loop-head">
		<div class="step-tabs" role="tablist" aria-label="Memory loop steps">
			{#each steps as step, idx (step.id)}
				<button
					type="button"
					role="tab"
					id={`loop-tab-${step.id}`}
					class="step-tab"
					class:active={activeStep === step.id}
					aria-selected={activeStep === step.id}
					aria-controls="loop-panel"
					tabindex={activeStep === step.id ? 0 : -1}
					onclick={() => (activeStep = step.id)}
					onkeydown={(e) => handleStepKeydown(e, idx)}
				>
					<span class="step-num">{step.num}</span>
					<span>{step.label}</span>
				</button>
			{/each}
		</div>
		<button type="button" class="step-next" onclick={nextStep}>Next step →</button>
	</div>

	<div
		class="loop-body"
		id="loop-panel"
		role="tabpanel"
		aria-labelledby={`loop-tab-${activeStep}`}
		tabindex="0"
	>
		{#if activeStep === 'store'}
			<div class="panel-meta">
				<span class="tag tag-ice">MCP · store_context</span>
				<span class="status-ok">validated · node_84f1</span>
			</div>
			<p class="panel-caption">
				Session 14 finishes a storage migration. The agent stores one structured memory node instead
				of dumping a 12-page transcript.
			</p>
			<pre class="panel-code"><code
					>{`tool: store_context
session_id: "backend-storage"
tier: "raw"
summary: "Switched default local store to SQLite (WAL + unix-ms timestamps).
          Keep SurrealDB 4.1 behind LOCUS_STORAGE=surreal."
tags: ["sqlite", "storage", "migration"]`}</code
				></pre>
			<div class="panel-foot">
				<span>Schema check: <strong>strict_typed_ir passed</strong></span>
				<span>Stored size: <strong>94 tokens</strong></span>
			</div>
		{:else if activeStep === 'recall'}
			<div class="panel-meta">
				<span class="tag tag-ice">MCP · get_context</span>
				<span class="status-ok">2 nodes · 142 tokens</span>
			</div>
			<p class="panel-caption">
				Four days later, a fresh chat asks: <em>“Why did we move the default store to SQLite?”</em>
			</p>
			<div class="recall-list">
				<div class="recall-item top">
					<div class="recall-top">
						<span class="mono node-id">node_84f1 · daily</span>
						<span class="score">rank #1 · 0.94</span>
					</div>
					<p>
						Switched default local store to SQLite (WAL + unix-ms timestamps) for single-file
						deploys. SurrealDB 4.1 remains available via <code>LOCUS_STORAGE=surreal</code>.
					</p>
				</div>
				<div class="recall-item">
					<div class="recall-top">
						<span class="mono node-id">node_81c0 · weekly</span>
						<span class="score">rank #2 · 0.79</span>
					</div>
					<p>
						Storage contract requires parity across in-memory, SQLite, SurrealDB, and Cloudflare
						Durable Objects using the same 4 tables.
					</p>
				</div>
			</div>
		{:else}
			<div class="panel-meta">
				<span class="tag tag-ice">SDK · memory_explain</span>
				<span class="status-ok">deterministic trace</span>
			</div>
			<p class="panel-caption">
				Every recall can return a trace showing what was scanned, how it scored, and whether any
				fallback ran.
			</p>
			<dl class="trace-grid">
				<div>
					<dt>Candidates scanned</dt>
					<dd class="mono">148 nodes → 12 in scope</dd>
				</div>
				<div>
					<dt>Retrieval path</dt>
					<dd class="mono">content_terms + state_rank</dd>
				</div>
				<div>
					<dt>Top node breakdown</dt>
					<dd class="mono">query_terms 0.88 · state 0.82</dd>
				</div>
				<div>
					<dt>Fallback policy</dt>
					<dd class="mono">on_empty (not triggered)</dd>
				</div>
			</dl>
			<div class="panel-foot">
				<span>No opaque black-box prompt stuffing.</span>
				<span><strong>Auditable per call</strong></span>
			</div>
		{/if}
	</div>
</div>

<style>
	.loop-card {
		background: var(--code-bg);
		border: 1px solid rgba(196, 203, 214, 0.2);
		border-radius: 10px;
		overflow: hidden;
		box-shadow: 0 18px 48px rgba(0, 0, 0, 0.35);
	}

	.loop-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 16px;
		background: #141923;
		border-bottom: 1px solid rgba(196, 203, 214, 0.14);
		flex-wrap: wrap;
	}

	.step-tabs {
		display: flex;
		gap: 6px;
	}

	.step-tab {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 34px;
		padding: 0 12px;
		border-radius: 6px;
		border: 1px solid transparent;
		background: transparent;
		color: #9aa3b0;
		font-size: 13px;
		font-weight: 600;
		transition:
			background 0.15s ease,
			color 0.15s ease,
			border-color 0.15s ease;
	}

	.step-tab:hover {
		color: var(--frost);
		background: rgba(255, 255, 255, 0.05);
	}

	.step-tab.active {
		background: rgba(160, 220, 255, 0.14);
		border-color: rgba(160, 220, 255, 0.4);
		color: var(--frost);
	}

	.step-num {
		font-family: var(--font-code);
		font-size: 11px;
		color: var(--ice);
	}

	.step-next {
		border: none;
		background: transparent;
		color: var(--ice);
		font: 500 13px/1 var(--font-code);
		padding: 6px 4px;
	}

	.step-next:hover {
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	.loop-body {
		padding: 20px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.panel-meta {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
	}

	.tag {
		font: 500 12px/1 var(--font-code);
		padding: 5px 9px;
		border-radius: 5px;
	}

	.tag-ice {
		background: rgba(160, 220, 255, 0.12);
		color: var(--ice);
		border: 1px solid rgba(160, 220, 255, 0.25);
	}

	.status-ok {
		font: 500 12px/1 var(--font-code);
		color: var(--ok);
	}

	.panel-caption {
		font-size: 14px;
		line-height: 1.55;
		color: var(--platinum);
	}

	.panel-caption em {
		color: var(--frost);
		font-style: normal;
		font-weight: 500;
	}

	.panel-code {
		margin: 0;
		padding: 14px 16px;
		background: #0b0e14;
		border: 1px solid rgba(196, 203, 214, 0.14);
		border-radius: 7px;
		font: 400 13px/1.6 var(--font-code);
		color: var(--frost);
		overflow-x: auto;
	}

	.recall-list {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.recall-item {
		padding: 12px 14px;
		border-radius: 7px;
		background: #0b0e14;
		border: 1px solid rgba(196, 203, 214, 0.14);
	}

	.recall-item.top {
		border-color: rgba(160, 220, 255, 0.35);
	}

	.recall-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		margin-bottom: 6px;
		font-size: 12px;
	}

	.node-id {
		color: var(--ice);
	}

	.score {
		font-family: var(--font-code);
		color: var(--ok);
	}

	.recall-item p {
		font-size: 14px;
		line-height: 1.5;
		color: var(--frost);
	}

	.recall-item code {
		color: var(--ice);
		font-size: 12px;
	}

	.trace-grid {
		margin: 0;
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 10px;
	}

	.trace-grid div {
		padding: 12px;
		border-radius: 7px;
		background: #0b0e14;
		border: 1px solid rgba(196, 203, 214, 0.14);
	}

	.trace-grid dt {
		font-size: 12px;
		color: #9aa3b0;
		margin-bottom: 4px;
	}

	.trace-grid dd {
		margin: 0;
		font-size: 13px;
		color: var(--frost);
	}

	.panel-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding-top: 10px;
		border-top: 1px solid rgba(196, 203, 214, 0.12);
		font-size: 13px;
		color: #9aa3b0;
		flex-wrap: wrap;
	}

	.panel-foot strong {
		color: var(--frost);
		font-weight: 600;
	}

	@media (max-width: 560px) {
		.trace-grid {
			grid-template-columns: 1fr;
		}
	}
</style>
