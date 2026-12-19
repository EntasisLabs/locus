<script lang="ts">
	import MemoryPlate from './MemoryPlate.svelte';
	let { recall = false, paused = false }: { recall?: boolean; paused?: boolean } = $props();
	const id = $props.id();
</script>

<svg class:paused viewBox="0 0 480 244" fill="none" aria-hidden="true">
	<MemoryPlate {id} />
	<g transform="translate(240 122)">
		{#if recall}
			{#each [1.22, 1.44, 1.66, 1.88] as scale, i (scale)}
				<g
					transform={`scale(${scale}) translate(0 7)`}
					stroke="currentColor"
					opacity={0.44 - 0.09 * i}
				>
					<use
						href={'#' + id + '-rim'}
						stroke-width=".72"
						stroke-dasharray={i % 2 === 1 ? '1 2' : 'none'}
					/>
				</g>
			{/each}
			<path d="M-231 0h462" stroke="currentColor" stroke-dasharray="2 6" opacity=".65" />
			<circle cx="-200" r="3" fill="currentColor" /><circle cx="200" r="3" fill="currentColor" />
			<g class="return"><use href={'#' + id + '-plate'} /></g>
		{:else}
			{#each [1, 0, -1] as level (level)}
				<g
					transform={`translate(0 ${level * 45})`}
					style:color={level === 1
						? 'var(--locus-tier-weekly)'
						: level === 0
							? 'var(--locus-tier-daily)'
							: 'var(--locus-tier-raw)'}
				>
					<path
						d="M-230 0h110M120 0h110"
						stroke="currentColor"
						stroke-opacity=".45"
						stroke-dasharray="2 5"
					/>
					<circle cx={level === 0 ? 166 : -186} r="3" fill="currentColor" />
					<use href={'#' + id + '-plate'} />
				</g>
			{/each}
		{/if}
	</g>
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
		color: var(--locus-tier-monthly);
	}
	.return {
		filter: drop-shadow(0 6px 16px #e8c98a26);
	}
	@media (prefers-reduced-motion: no-preference) {
		@supports (animation-timeline: view()) {
			svg:not(.paused) .return {
				animation: retrieve linear both;
				animation-timeline: view();
				animation-range: entry 0% entry 100%;
			}
			@keyframes retrieve {
				from {
					transform: translateY(22px) scale(0.86);
				}
				to {
					transform: translateY(0) scale(1);
				}
			}
		}
	}
</style>
