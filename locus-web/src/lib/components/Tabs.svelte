<script lang="ts">
	import type { Snippet } from 'svelte';
	let {
		id,
		label,
		items,
		active = $bindable(0),
		children
	}: {
		id: string;
		label: string;
		items: { name: string; detail?: string }[];
		active?: number;
		children: Snippet;
	} = $props();
	function navigate(event: KeyboardEvent, index: number) {
		const moves: Record<string, number> = {
			ArrowRight: index + 1,
			ArrowLeft: index - 1,
			Home: 0,
			End: items.length - 1
		};
		const next = moves[event.key];
		if (typeof next !== 'number') return;
		event.preventDefault();
		active = (next + items.length) % items.length;
		document.getElementById(id + '-tab-' + active)?.focus();
	}
</script>

<div class="tabs" role="tablist" aria-label={label}>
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
			{item.name}
			{#if item.detail}<span class="mono">{item.detail}</span>{/if}
		</button>
	{/each}
</div>
<div role="tabpanel" id={id + '-panel'} aria-labelledby={id + '-tab-' + active} tabindex="0">
	{@render children()}
</div>
