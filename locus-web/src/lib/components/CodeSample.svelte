<script lang="ts">
	import CopyButton from './CopyButton.svelte';
	let { text, label }: { text: string; label: string } = $props();
	// Only colour tokens in the published samples. Copy always uses the original text.
	const json = $derived(text.startsWith('{'));
	const tokens = $derived(text.split(json ? /("(?:[^"\\]|\\.)*")/g : /(^[\w./-]+|--[\w-]+)/gm));
</script>

<div class="sample">
	<div class="toolbar">
		<svg
			viewBox="0 0 22 22"
			width="19"
			height="19"
			fill="none"
			stroke="currentColor"
			stroke-width="1.6"
			aria-hidden="true"
		>
			{#if json}<path d="M9 3H6V9L3 11L6 13V19H9M13 3H16V9L19 11L16 13V19H13" />{:else}<path
					d="M3 5L9 11L3 17M11 17H20"
				/>{/if}
		</svg>
		<span>{label}</span>{#key text}<CopyButton {text} {label} />{/key}
	</div>
	<pre class="code-frame"><code
			>{#each tokens as token, i (i)}{#if i % 2 === 0}{token}{:else}<span
						class:keyword={json ? tokens[i + 1].startsWith(':') : !token.startsWith('--')}
						>{token}</span
					>{/if}{/each}</code
		></pre>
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
		padding: 4px 6px 4px 14px;
	}
	.toolbar svg {
		color: var(--locus-tier-daily);
	}
	.toolbar span {
		padding: 0 6px 0 10px;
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
		padding: 20px;
		font-size: 13px;
		line-height: 1.7;
	}
	code span {
		color: var(--locus-tier-monthly);
	}
	code .keyword {
		color: var(--locus-tier-daily);
	}
	@media (max-width: 480px) {
		.code-frame {
			padding: 14px;
		}
		.toolbar {
			padding-inline: 10px 2px;
		}
		.toolbar span {
			font-size: 13px;
		}
	}
</style>
