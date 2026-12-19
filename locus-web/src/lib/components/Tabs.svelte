<script lang="ts">
	import type { Snippet } from 'svelte';
	let {
		id,
		label,
		items,
		active = $bindable(0),
		visual,
		children
	}: {
		id: string;
		label: string;
		items: { name: string; detail?: string; glyph?: string }[];
		active?: number;
		visual?: Snippet;
		children: Snippet;
	} = $props();
	function navigate(event: KeyboardEvent, index: number) {
		const moves: Record<string, number> = {
			ArrowRight: index + 1,
			ArrowLeft: index - 1,
			Home: 0,
			End: items.length - 1
		};
		if (visual) {
			moves.ArrowUp = index - 1;
			moves.ArrowDown = index + 1;
		}
		const next = moves[event.key];
		if (typeof next !== 'number') return;
		event.preventDefault();
		active = (next + items.length) % items.length;
		document.getElementById(id + '-tab-' + active)?.focus();
	}
</script>

<div class:explorer={!!visual}>
	<div class:diagram={!!visual}>
		<div
			class={visual ? 'layers' : 'tabs'}
			role="tablist"
			aria-label={label}
			aria-orientation={visual ? 'vertical' : 'horizontal'}
		>
			{#each items as item, i (item.name)}
				<button
					type="button"
					id={id + '-tab-' + i}
					role="tab"
					aria-selected={active === i}
					aria-controls={id + '-panel'}
					tabindex={active === i ? 0 : -1}
					onclick={() => (active = i)}
					onkeydown={(e) => navigate(e, i)}
				>
					{#if item.glyph}<span class="glyph" aria-hidden="true">{item.glyph}</span>{/if}
					{item.name}
					{#if item.detail}<span class="mono">{item.detail}</span>{/if}
				</button>
			{/each}
		</div>
		{@render visual?.()}
	</div>
	<div role="tabpanel" id={id + '-panel'} aria-labelledby={id + '-tab-' + active} tabindex="0">
		{@render children()}
	</div>
</div>

<style>
	.explorer {
		display: grid;
		grid-template-columns: minmax(0, 0.84fr) minmax(0, 1.16fr);
		gap: clamp(36px, 5vw, 76px);
		align-items: start;
	}
	.diagram {
		display: grid;
		grid-template-columns: max-content minmax(0, 1fr);
		gap: 12px;
	}
	.layers {
		display: grid;
		grid-auto-rows: 1fr;
	}
	.layers button {
		border: 0;
		border-radius: 6px;
		background: none;
		cursor: pointer;
		min-height: 72px;
		display: flex;
		align-items: center;
		gap: 10px;
		text-align: left;
		font-size: 16px;
		font-weight: 500;
		letter-spacing: -0.015em;
		padding-inline: 12px;
		color: var(--locus-ink-2);
		transition:
			color 0.2s,
			background-color 0.2s;
	}
	.layers button:hover {
		color: var(--locus-ink-1);
	}
	.layers button[aria-selected='true'] {
		color: var(--locus-tier-monthly);
		background: #e8c98a0d;
	}
	.glyph {
		font: 22px/1.2 var(--font-mono);
		width: 24px;
		text-align: center;
	}
	@media (max-width: 940px) {
		.explorer {
			grid-template-columns: minmax(0, 1fr);
			gap: 26px;
		}
		.diagram {
			max-width: 560px;
			width: 100%;
			justify-self: center;
		}
	}
	@media (max-width: 540px) {
		.layers button {
			min-height: 56px;
			padding-inline: 4px;
			font-size: 14px;
			gap: 6px;
		}
		.glyph {
			font-size: 18px;
			width: 20px;
		}
		.diagram {
			gap: 2px;
		}
	}
</style>
