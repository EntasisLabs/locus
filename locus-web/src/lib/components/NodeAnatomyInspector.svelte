<script lang="ts">
	import Tabs from './Tabs.svelte';
	import CopyButton from './CopyButton.svelte';
	import MemoryStack from './MemoryStack.svelte';
	import demo from '$lib/data/compression.json';
	let { paused }: { paused: boolean } = $props();
	const lines = demo.node.split('\n');
	const layers = [
		{
			name: 'Provenance',
			title: 'Where did this come from?',
			explanation:
				'The example created the node manually in the import-review session. Its provenance also records the context summary and retrieval budget.'
		},
		{
			name: 'Envelope',
			title: 'When was it saved?',
			explanation:
				'The envelope ties the node to a timestamp, a session and the monthly tier. It also records the STTP schema version.'
		},
		{
			name: 'Content',
			title: 'Which words survived?',
			explanation:
				'The example writes the remaining point to the decision field. Every word comes from note 03.'
		},
		{
			name: 'Metrics',
			title: 'What describes this node?',
			explanation:
				'The builder includes numeric metadata for the node. These values stay with the record across queries.'
		}
	].map((layer, i) => ({ ...layer, glyph: lines[i][0] }));
	let active = $state(2);
</script>

<Tabs id="layer" label="Memory node layers" items={layers} bind:active>
	{#snippet visual()}
		<MemoryStack
			{paused}
			inspect
			positions={[0, 1, 2, 3]}
			selected={active}
			choose={(i) => (active = i)}
		/>
	{/snippet}
	<h3>{layers[active].title}</h3>
	<p>{layers[active].explanation}</p>
	<pre class="code-frame"><code>{lines[active]}</code></pre>
	<div class="copy">
		<span>Full STTP node · 4 layers</span><CopyButton label="full STTP node" text={demo.node} />
	</div>
</Tabs>

<style>
	h3 {
		font-size: clamp(22px, 2vw, 28px);
		line-height: 1.2;
		letter-spacing: -0.035em;
		font-weight: 550;
	}
	p {
		margin: 14px 0 24px;
		color: var(--locus-ink-2);
		font-size: 16px;
		line-height: 1.6;
	}
	.code-frame {
		background: var(--locus-surface-1);
		color: var(--locus-tier-monthly);
		font-size: 14px;
		line-height: 1.75;
		padding: 20px;
	}
	.copy {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		font-size: 14px;
		color: var(--locus-ink-2);
		margin-top: 8px;
	}
</style>
