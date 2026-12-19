<script lang="ts">
	import Tabs from './Tabs.svelte';
	import CopyButton from './CopyButton.svelte';
	import demo from '$lib/data/compression.json';
	const lines = demo.node.split('\n');
	const layers = [
		{
			name: 'Provenance',
			explanation:
				'This node came from the import-review session. The trigger records that the example created it manually.'
		},
		{
			name: 'Envelope',
			explanation:
				'The envelope ties the node to a session, a timestamp and the monthly tier. It also records the STTP schema version.'
		},
		{
			name: 'Content',
			explanation:
				'The example puts the one remaining point in a field called decision. The wording comes straight from note 03.'
		},
		{
			name: 'Metrics',
			explanation:
				'The builder includes numeric metadata for the node. These values describe the stored node and stay the same across queries.'
		}
	];
	let active = $state(2);
</script>

<Tabs id="layer" label="Memory node layers" items={layers} bind:active>
	<p>{layers[active].explanation}</p>
	<pre class="code-frame"><code>{lines[active]}</code></pre>
	<div class="copy">
		<span>Full STTP node · 4 layers</span><CopyButton label="full STTP node" text={demo.node} />
	</div>
</Tabs>

<style>
	p {
		margin: 20px 0;
		color: var(--locus-ink-2);
		font-size: 15px;
		line-height: 24px;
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
