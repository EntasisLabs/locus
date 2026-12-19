<script lang="ts">
	import MemoryStack from './MemoryStack.svelte';
	import demo from '$lib/data/compression.json';
	let { paused = $bindable(false) }: { paused: boolean } = $props();
	const stages = [{ tier: 'raw', points: demo.notes }, ...demo.passes];
	const labels = [
		'Import timeout',
		'Partial record',
		'Validation rule',
		'Regression test',
		'Rejection log'
	];
	let step = $state(0);
	let selected = $state(2);
	let current = $derived(stages[step]);
	let retained = $derived(current.points.includes(demo.notes[selected]));
	let count = $derived(current.points.length);
	let next = $derived(stages[step + 1]);
</script>

<figure aria-label="Compression walkthrough">
	<div class="instrument" style:--accent={'var(--locus-tier-' + current.tier + ')'}>
		<div class="steps" role="group" aria-label="Compression stage">
			{#each stages as stage, i (stage.tier)}
				<button
					type="button"
					style:--tier={'var(--locus-tier-' + stage.tier + ')'}
					aria-pressed={step === i}
					onclick={() => (step = i)}
				>
					<svg aria-hidden="true" width="16" height="20" viewBox="0 0 16 20">
						{#each stage.points as point, j (point)}
							<rect x="1" y={17 - 3.8 * j} width="14" height="2.2" rx=".6" fill="currentColor" />
						{/each}
					</svg>{stage.tier}</button
				>
			{/each}
		</div>
		<div class="chart">
			<div class="notes" role="group" aria-label="Inspect a note">
				{#each demo.notes as note, i (note)}
					{@const kept = current.points.includes(note)}
					<button
						type="button"
						aria-pressed={i === selected}
						class:omitted={!kept}
						onclick={() => (selected = i)}
					>
						<span class="mono">0{i + 1}</span><span>{labels[i]}</span>
						<span class="sr-only">{step === 0 ? 'Input' : kept ? 'Kept' : 'Omitted'}</span>
					</button>
				{/each}
			</div>
			<MemoryStack
				{paused}
				{selected}
				choose={(i) => (selected = i)}
				positions={demo.notes.map((note) => current.points.indexOf(note))}
			/>
		</div>
		<div role="status">
			<div class="readout">
				<span class="mono"
					>0{selected + 1} / {step === 0 ? 'Input' : retained ? 'Kept' : 'Omitted'}</span
				>
				<p>{demo.notes[selected]}</p>
			</div>
			<div class="count mono">
				{demo.notes.length} notes{step ? ` → ${count} ${count === 1 ? 'point' : 'points'}` : ''}
			</div>
		</div>
		<button class="advance btn" type="button" onclick={() => (step = (step + 1) % stages.length)}>
			{#if next}Compress <span aria-hidden="true">→</span>
				<span class="tier">{next.tier}</span>{:else}Reset <span aria-hidden="true">↺</span>{/if}
		</button>
	</div>
	<figcaption>
		<span
			>Recorded SDK run · Each pass starts with the same five notes. We set point limits of 3 for
			daily, 2 for weekly and 1 for monthly.</span
		>
		<button
			class="motion"
			type="button"
			aria-label={paused ? 'Resume motion' : 'Pause motion'}
			title={paused ? 'Resume motion' : 'Pause motion'}
			onclick={() => (paused = !paused)}
		>
			<svg width="18" height="18" viewBox="0 0 18 18" fill="currentColor" aria-hidden="true">
				{#if paused}<path d="M4 2L16 9L4 16Z" />{:else}<rect
						x="4"
						y="3"
						width="3"
						height="12"
						rx=".8"
					/><rect x="11" y="3" width="3" height="12" rx=".8" />{/if}
			</svg>
		</button>
	</figcaption>
</figure>

<style>
	figure {
		min-width: 0;
	}
	.instrument {
		position: relative;
	}
	button {
		cursor: pointer;
		background: none;
		border: 0;
	}
	.steps {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 4px;
		padding-block: 5px;
		border-block: 1px solid var(--locus-border-strong);
	}
	.steps button,
	.tier {
		text-transform: capitalize;
	}
	.steps button {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		min-height: 44px;
		font-size: 14px;
		font-weight: 500;
		color: var(--locus-ink-2);
		border-radius: 5px;
		transition:
			background-color 0.2s,
			color 0.2s;
	}
	.steps svg {
		color: var(--tier);
		flex-shrink: 0;
	}
	.steps button:hover,
	.notes button:hover {
		color: var(--locus-ink-1);
		background: var(--locus-surface-2);
	}
	.steps button[aria-pressed='true'] {
		color: var(--locus-ink-1);
		background: color-mix(in srgb, var(--tier) 15%, transparent);
	}
	.chart {
		display: grid;
		grid-template-columns: max-content minmax(0, 1fr);
		align-items: stretch;
		gap: 10px;
		padding-block: 22px;
	}
	.notes {
		display: grid;
		grid-template-rows: repeat(5, 1fr);
	}
	.notes button {
		display: flex;
		align-items: center;
		gap: 14px;
		padding: 0 12px;
		min-height: 58px;
		text-align: left;
		font-weight: 500;
		font-size: 15px;
		letter-spacing: -0.015em;
		border-radius: 6px;
		transition:
			color 0.25s,
			background-color 0.25s;
	}
	.notes .mono {
		font-size: 12px;
		color: var(--locus-ink-3);
	}
	.notes .omitted {
		color: var(--locus-ink-3);
		text-decoration: line-through;
		text-decoration-color: #93999f99;
	}
	.notes button[aria-pressed='true'],
	.notes button[aria-pressed='true'] .mono {
		color: var(--locus-tier-monthly);
	}
	.notes button[aria-pressed='true'] {
		background: #e8c98a0d;
	}
	.readout {
		padding: 16px 4px;
		display: grid;
		grid-template-columns: 105px 1fr;
		align-items: center;
		gap: 14px;
		border-block: 1px solid var(--locus-border-strong);
		min-height: 84px;
	}
	.readout .mono {
		color: var(--locus-tier-monthly);
		font-size: 13px;
		white-space: nowrap;
	}
	.readout p {
		color: var(--locus-ink-1);
		font-size: 16px;
		line-height: 24px;
		letter-spacing: -0.01em;
	}
	.count {
		display: flex;
		align-items: center;
		height: 82px;
		padding-left: 4px;
		font-size: 14px;
	}
	.advance {
		position: absolute;
		right: 0;
		bottom: 18px;
		height: 46px;
		width: 184px;
		background: var(--locus-tier-monthly);
		color: var(--locus-bg);
		font-weight: 600;
	}
	.advance:hover {
		background: #f5dca9;
	}
	.advance:active {
		background: var(--locus-tier-weekly);
	}
	.motion {
		display: grid;
		place-items: center;
		flex-shrink: 0;
		width: 44px;
		height: 44px;
		color: var(--locus-ink-2);
		border: 1px solid var(--locus-border);
		border-radius: 50%;
	}
	.motion:hover {
		color: var(--locus-ink-1);
		border-color: var(--locus-border-strong);
	}
	@media (prefers-reduced-motion: reduce) {
		.motion {
			display: none;
		}
	}
	figcaption {
		display: flex;
		align-items: center;
		gap: 18px;
		font-size: 13px;
		color: var(--locus-ink-3);
		line-height: 20px;
		text-wrap: pretty;
		padding-left: 4px;
	}
	.sr-only {
		position: absolute;
		clip-path: inset(50%);
		height: 1px;
		width: 1px;
		overflow: hidden;
	}
	@media (max-width: 1120px) {
		.notes button {
			font-size: 14px;
			padding-inline: 6px;
			gap: 9px;
			min-height: 53px;
		}
		.readout {
			grid-template-columns: 92px 1fr;
			gap: 8px;
			min-height: 92px;
		}
		.readout p {
			font-size: 15px;
		}
	}
	@media (max-width: 540px) {
		.chart {
			gap: 3px;
			padding-block: 14px;
			border-top: 1px solid var(--locus-border);
			margin-top: 68px;
		}
		.notes button {
			font-size: 13px;
			padding: 0 4px;
			gap: 6px;
			min-height: 46px;
		}
		.notes .mono {
			font-size: 11px;
		}
		.steps {
			gap: 0;
		}
		.steps button {
			font-size: 13px;
			gap: 5px;
		}
		.steps svg {
			width: 12px;
		}
		.readout {
			display: block;
			padding: 12px 2px;
			min-height: 110px;
		}
		.readout p {
			font-size: 15px;
			line-height: 22px;
		}
		.count {
			position: absolute;
			top: 56px;
			left: 0;
			font-size: 12px;
			height: 68px;
			padding: 0;
		}
		.advance {
			top: 68px;
			width: 158px;
			font-size: 13px;
			gap: 5px;
			height: 44px;
		}
		figcaption {
			margin-top: 12px;
			padding: 0;
		}
	}
	@media (max-width: 370px) {
		.steps button,
		.notes button {
			font-size: 12px;
		}
		.steps svg {
			width: 10px;
		}
		.notes button {
			padding: 0 1px;
		}
		.count {
			font-size: 11px;
		}
		.advance {
			width: 138px;
			font-size: 12px;
		}
	}
</style>
