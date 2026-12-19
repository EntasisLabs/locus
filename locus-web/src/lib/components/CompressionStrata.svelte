<script lang="ts">
	import demo from '$lib/data/compression.json';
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
					onclick={() => (step = i)}>{stage.tier}</button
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
			<svg viewBox="0 0 300 240" preserveAspectRatio="none" aria-hidden="true">
				<defs>
					<pattern id="lattice" width="22" height="10" patternUnits="userSpaceOnUse">
						<path
							d="M0 5L11 0L22 5L11 10Z"
							stroke="#edeae2"
							stroke-opacity=".085"
							stroke-width=".6"
							fill="none"
						/>
					</pattern>
					<linearGradient id="edge"
						><stop stop-color="white" stop-opacity=".2" /><stop
							offset=".5"
							stop-color="white"
							stop-opacity=".55"
						/><stop offset=".5" stop-color="#090a0c" stop-opacity=".3" /><stop
							offset="1"
							stop-color="white"
							stop-opacity=".05"
						/></linearGradient
					>
				</defs>
				<path d="M65 178 185 121 300 175 300 186 187 240Z" fill="url(#lattice)" />
				{#each demo.notes as note, i (note)}
					{@const index = current.points.indexOf(note)}
					{@const kept = index >= 0}
					{@const y = 24 + i * 48}
					{@const end = 120 + (index - (count - 1) / 2) * 34}
					<g
						style:color={selected === i
							? 'var(--locus-tier-monthly)'
							: kept
								? 'var(--accent)'
								: 'var(--locus-tier-raw)'}
					>
						<path
							d={`M6 ${y} C62 ${y} 59 ${kept ? end : y} ${kept ? 107 : 69} ${kept ? end : y}`}
							fill="none"
							stroke="currentColor"
							stroke-opacity={selected === i ? 1 : 0.65}
							stroke-width="1.3"
							stroke-dasharray={kept ? 'none' : '3 5'}
						/>
						<circle
							cx="6"
							cy={y}
							r={selected === i ? 4 : 3}
							fill={kept ? 'currentColor' : 'var(--locus-surface-1)'}
							stroke="currentColor"
						/>
						{#if !kept}<path d={`M73 ${y - 3}l6 6m-6 0l6 -6`} stroke="currentColor" />{/if}
					</g>
				{/each}
				{#each [...demo.notes].reverse() as note (note)}
					{@const index = current.points.indexOf(note)}
					{@const y = 120 + (index - (count - 1) / 2) * 34}
					<g
						class="plate"
						class:gone={index < 0}
						class:selected={note === demo.notes[selected]}
						style:transform={`translateY(${index < 0 ? 120 : y}px)`}
						style:color={note === demo.notes[selected]
							? 'var(--locus-tier-monthly)'
							: 'var(--accent)'}
					>
						<path
							d="M102 -6 193 -44 284 -6V6L193 44 102 6Z"
							fill="#101216"
							stroke="currentColor"
							stroke-width="1.3"
							stroke-linejoin="round"
						/>
						<path class="side" d="M102 -6 193 32 284 -6V6L193 44 102 6Z" fill="currentColor" />
						<path d="M102 -6 193 32 284 -6V6L193 44 102 6Z" fill="url(#edge)" />
						<path
							class="face"
							d="M102 -6 193 -44 284 -6 193 32Z"
							fill="currentColor"
							stroke="currentColor"
						/>
						<path
							d="M102 -6 193 32 284 -6M113 -6 193 -39 273 -6 193 27Z"
							stroke="currentColor"
							stroke-width="1"
							fill="none"
						/>
						<path
							d="M155 -6l29 -12 7 3 -29 12ZM166 -1l29 -12 7 3 -29 12ZM177 4l29 -12 7 3 -29 12Z"
							fill="currentColor"
						/>
						<path
							d="M203 33l4 -1.7m4 -1.7l4 -1.7m4 -1.7l4 -1.7"
							stroke="currentColor"
							stroke-width="3"
						/>
					</g>
				{/each}
			</svg>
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
		<button
			class="advance btn btn-secondary"
			type="button"
			onclick={() => (step = (step + 1) % stages.length)}
		>
			{#if next}Compress <span aria-hidden="true">→</span>
				<span class="tier">{next.tier}</span>{:else}Reset <span aria-hidden="true">↺</span>{/if}
		</button>
	</div>
	<figcaption>
		Recorded SDK run. Each pass starts with the same five notes. We set the daily, weekly and
		monthly limits to 3, 2 and 1 points for this example.
	</figcaption>
</figure>

<style>
	.instrument {
		border: 1px solid var(--locus-border-strong);
		background: var(--locus-surface-1);
		border-radius: var(--radius-xl);
		position: relative;
		box-shadow: 0 20px 48px #0003;
	}
	button {
		cursor: pointer;
		background: none;
		border: none;
	}
	.steps {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		border-bottom: 1px solid var(--locus-border);
		padding: 6px;
		gap: 4px;
	}
	.steps button,
	.tier {
		text-transform: capitalize;
	}
	.steps button {
		min-height: 44px;
		padding: 0 4px;
		color: var(--locus-ink-2);
		font-size: 14px;
		font-weight: 500;
		border: 1px solid transparent;
		border-radius: 8px;
	}
	.steps button:hover,
	.notes button:hover {
		color: var(--locus-ink-1);
		background: var(--locus-surface-2);
	}
	.steps button[aria-pressed='true'] {
		border-color: color-mix(in srgb, var(--tier) 38%, transparent);
		color: var(--tier);
		background: color-mix(in srgb, var(--tier) 10%, transparent);
	}
	.chart {
		display: grid;
		grid-template-columns: max-content minmax(0, 1fr);
		align-items: center;
		gap: 12px;
		padding: 18px 12px;
		background: var(--locus-bg);
	}
	.notes {
		display: grid;
	}
	.notes button {
		display: flex;
		gap: 12px;
		align-items: center;
		min-height: 48px;
		text-align: left;
		padding: 0 12px;
		font-size: 14px;
		border-radius: 6px;
		font-weight: 500;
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
	.notes button[aria-pressed='true'] {
		background: #e8c98a0d;
	}
	.notes button[aria-pressed='true'],
	.notes button[aria-pressed='true'] .mono {
		color: var(--locus-tier-monthly);
	}
	svg {
		width: 100%;
		height: 240px;
		display: block;
		overflow: visible;
	}
	.chart svg > g:not(.plate) > path {
		transition: d 520ms cubic-bezier(0.2, 0.79, 0.2, 1);
	}
	.plate {
		transition:
			transform 520ms cubic-bezier(0.2, 0.79, 0.2, 1),
			opacity 280ms,
			color 240ms;
	}
	.plate.gone {
		opacity: 0;
		transition:
			opacity 180ms,
			transform 420ms;
	}
	.plate.selected {
		filter: drop-shadow(0 0 7px #d4a35938);
	}
	.face {
		fill-opacity: 0.15;
	}
	.side {
		opacity: 0.42;
	}
	.selected .face {
		fill-opacity: 0.31;
	}
	.selected .side {
		opacity: 0.85;
	}
	.readout {
		padding: 14px 22px;
		display: flex;
		align-items: baseline;
		gap: 18px;
		border-block: 1px solid var(--locus-border);
		min-height: 80px;
	}
	.readout .mono {
		font-size: 12px;
		color: var(--locus-tier-monthly);
		flex: 0 0 90px;
		white-space: nowrap;
	}
	.readout p {
		font-size: 15px;
		line-height: 23px;
		text-wrap: pretty;
	}
	.count {
		display: flex;
		align-items: center;
		height: 74px;
		padding-left: 22px;
		font-size: 13px;
	}
	.advance {
		position: absolute;
		right: 15px;
		bottom: 15px;
		width: 172px;
		background: var(--locus-surface-2);
	}
	.advance:hover {
		border-color: var(--locus-tier-monthly);
	}
	figcaption {
		margin-top: 14px;
		font-size: 13px;
		line-height: 20px;
		color: var(--locus-ink-2);
		text-wrap: pretty;
	}
	.sr-only {
		position: absolute;
		clip-path: inset(50%);
		height: 1px;
		width: 1px;
		overflow: hidden;
	}
	@media (max-width: 1100px) {
		.readout {
			display: block;
			min-height: 103px;
			padding: 12px 16px;
		}
		.chart {
			gap: 4px;
		}
		.notes button {
			padding: 0 7px;
			gap: 8px;
		}
	}
	@media (max-width: 520px) {
		.instrument {
			display: flex;
			flex-direction: column;
		}
		.steps {
			order: -2;
		}
		.chart {
			order: -1;
			margin-top: 66px;
			border-top: 1px solid var(--locus-border);
			padding: 10px 4px;
			gap: 2px;
		}
		.notes button {
			font-size: 13px;
			gap: 6px;
		}
		.notes .mono {
			font-size: 11px;
		}
		.steps {
			gap: 1px;
			padding: 4px;
		}
		.steps button {
			font-size: 13px;
		}
		.count {
			position: absolute;
			top: 53px;
			left: 0;
			padding-left: 12px;
			font-size: 12px;
			height: 66px;
		}
		.advance {
			width: 148px;
			font-size: 13px;
			gap: 5px;
			top: 64px;
			bottom: auto;
			right: 9px;
		}
		.readout {
			border-bottom: none;
			min-height: 118px;
			padding: 10px 12px;
		}
		.readout p {
			font-size: 14px;
			line-height: 21px;
		}
	}
	@media (max-width: 375px) {
		.count {
			font-size: 11px;
			padding-left: 8px;
		}
		.advance {
			width: 130px;
			font-size: 12px;
			gap: 3px;
			right: 5px;
		}
		.notes button {
			font-size: 12px;
			padding-inline: 4px;
		}
	}
</style>
