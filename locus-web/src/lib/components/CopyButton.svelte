<script lang="ts">
	import { onDestroy, tick } from 'svelte';
	let { text, label }: { text: string; label: string } = $props();
	let result = $state<'idle' | 'copied' | 'manual'>('idle');
	let fallback = $state<HTMLTextAreaElement>();
	let timer: ReturnType<typeof setTimeout>;
	onDestroy(() => clearTimeout(timer));

	async function copy() {
		clearTimeout(timer);
		try {
			await navigator.clipboard.writeText(text);
			result = 'copied';
			timer = setTimeout(() => (result = 'idle'), 2400);
		} catch {
			result = 'manual';
			await tick();
			fallback?.focus();
			fallback?.select();
		}
	}
</script>

<button type="button" aria-label={'Copy ' + label} onclick={copy}>
	<svg
		width="15"
		height="15"
		viewBox="0 0 16 16"
		stroke="currentColor"
		fill="none"
		aria-hidden="true"
		><rect x="5" y="5" width="9" height="9" rx="1.5" /><path d="M3 11H2V2h9v1" /></svg
	>
	{result === 'copied' ? 'Copied' : result === 'manual' ? 'Retry' : 'Copy'}</button
>
<span role="status" class:manual={result === 'manual'}
	>{result === 'copied'
		? label + ' copied.'
		: result === 'manual'
			? 'Clipboard unavailable. Use Copy on the selected text or press Ctrl+C / ⌘C.'
			: ''}</span
>
{#if result === 'manual'}<textarea
		bind:this={fallback}
		aria-label={label}
		readonly
		value={text}
		rows="4"
	></textarea>{/if}

<style>
	button {
		display: inline-flex;
		gap: 7px;
		align-items: center;
		justify-content: center;
		min-width: 84px;
		min-height: 44px;
		background: transparent;
		border: 0;
		cursor: pointer;
		font-size: 14px;
		font-weight: 500;
		border-radius: 6px;
	}
	button:hover {
		background: var(--locus-surface-2);
	}
	span:not(.manual) {
		position: absolute;
		clip-path: inset(50%);
		width: 1px;
		height: 1px;
		overflow: hidden;
	}
	.manual,
	textarea {
		width: 100%;
		margin: 4px 8px 10px;
		color: var(--locus-tier-monthly);
		font-size: 14px;
		line-height: 1.5;
	}
	textarea {
		font: 16px var(--font-mono);
		min-width: 0;
		background: var(--locus-bg);
		color: var(--locus-ink-1);
		border: 1px solid var(--locus-border-strong);
		padding: 8px;
	}
</style>
