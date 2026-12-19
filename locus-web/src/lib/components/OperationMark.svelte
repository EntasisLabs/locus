<script lang="ts">
	let { name }: { name: string } = $props();
</script>

<svg
	width="42"
	height="42"
	viewBox="0 0 44 44"
	stroke="currentColor"
	stroke-linejoin="round"
	stroke-linecap="round"
	stroke-width="1.4"
	fill="none"
	aria-hidden="true"
>
	<g class="base"><path d="M4 26 22 35 40 26M4 31 22 40 40 31" /></g>
	{#if name === 'Find'}
		<path d="M16 15 4 21 22 30 40 21 30 16" /><circle cx="21" cy="12" r="7" /><path
			d="m26 17 6 6"
		/>
	{:else if name === 'Recall'}
		<path d="M30 16 40 21 22 30 4 21 14 16M22 21V4m-7 7 7 -7 7 7" />
	{:else if name === 'Explain'}
		<path d="M22 30 4 21 22 12 40 21Z" /><circle cx="22" cy="21" r="2" /><path
			d="M22 19V9l8 -4h8"
		/>
	{:else if name === 'Aggregate'}
		<path d="M4 21 22 30 40 21M22 20V6M10 18V10M34 18V3M16 20v-7m12 7V10" stroke-width="2.3" />
	{:else if name === 'Transform'}
		<path d="m4 21 18 9 18 -9M7 12l15 -8 15 8m-1 -6 1 6 -7 1M37 17l-15 8 -15 -8m1 6 -1 -6 7 -1" />
	{:else}
		<path d="M4 19 22 10 40 19 22 28ZM13 14.5l18 9m0 -9 -18 9M4 11 22 2 40 11" />
	{/if}
</svg>

<style>
	svg {
		color: var(--locus-tier-monthly);
		flex-shrink: 0;
	}
	.base {
		color: var(--locus-tier-raw);
	}
	@media (max-width: 1000px) {
		svg {
			width: 34px;
			height: 34px;
		}
	}
</style>
