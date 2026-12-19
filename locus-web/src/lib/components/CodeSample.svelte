<script lang="ts">
	import CopyButton from './CopyButton.svelte';
	let { text, label }: { text: string; label: string } = $props();
</script>

<div class="sample">
	<div class="toolbar">
		<span>{label}</span>{#key text}<CopyButton {text} {label} />{/key}
	</div>
	<pre class="code-frame"><code>{text}</code></pre>
</div>

<style>
	.sample {
		background: var(--locus-surface-1);
		border: 1px solid var(--locus-border-strong);
		border-radius: var(--radius-md);
		min-width: 0;
	}
	.toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		padding: 3px 6px 3px 12px;
	}
	.toolbar span {
		padding-left: 4px;
		color: var(--locus-ink-2);
		font-size: 14px;
		line-height: 1.35;
		flex: 1;
		min-width: 8ch;
		overflow-wrap: anywhere;
	}
	.code-frame {
		border: none;
		border-top: 1px solid var(--locus-border);
		border-radius: 0 0 var(--radius-md) var(--radius-md);
		padding-block: 18px;
	}
</style>
