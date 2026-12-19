<script lang="ts">
	import type { Snippet } from 'svelte';
	import PlateEmblem from './PlateEmblem.svelte';
	let {
		title,
		children,
		recall = false
	}: { title: string; children: Snippet; recall?: boolean } = $props();
</script>

<div class="shell guide">
	<div>
		<h1>{title}</h1>
		{@render children()}
	</div>
	<div class="art"><PlateEmblem {recall} /></div>
</div>

<style>
	.guide {
		display: grid;
		align-items: center;
		grid-template-columns: minmax(0, 1.3fr) minmax(0, 1fr);
		gap: clamp(28px, 5vw, 80px);
		padding-block: clamp(44px, 6vw, 88px);
	}
	h1 {
		font-size: clamp(36px, 4.6vw, 60px);
		line-height: 1.06;
		letter-spacing: -0.048em;
		font-weight: 600;
	}
	.guide :global(.section-lede) {
		font-size: clamp(16px, 1.5vw, 18px);
		line-height: 1.55;
		margin-top: 20px;
	}
	@media (max-width: 820px) {
		.guide {
			display: block;
			max-width: 800px;
		}
		.art {
			display: none;
		}
	}
</style>
