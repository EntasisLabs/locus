<script lang="ts">
	let { text, label = 'Copy' }: { text: string; label?: string } = $props();
	let copied = $state(false);
	let timer: ReturnType<typeof setTimeout> | null = null;

	async function handleCopy() {
		try {
			await navigator.clipboard.writeText(text);
			copied = true;
			if (timer) clearTimeout(timer);
			timer = setTimeout(() => {
				copied = false;
			}, 1800);
		} catch {
			copied = false;
		}
	}
</script>

<button type="button" class="copy-btn" class:copied onclick={handleCopy} aria-label={label}>
	{copied ? 'Copied' : label}
</button>

<style>
	.copy-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 4px 10px;
		border-radius: var(--radius-sm);
		border: 1px solid var(--locus-border-strong);
		background: var(--locus-surface-2);
		color: var(--locus-ink-2);
		font-family: var(--font-mono);
		font-size: 11px;
		line-height: 16px;
		font-weight: 500;
		cursor: pointer;
		transition:
			background-color 140ms ease,
			border-color 140ms ease,
			color 140ms ease;
	}

	.copy-btn:hover {
		color: var(--locus-ink-1);
		border-color: rgba(237, 234, 226, 0.3);
	}

	.copy-btn.copied {
		color: var(--locus-tier-weekly);
		border-color: rgba(212, 163, 89, 0.45);
		background: rgba(212, 163, 89, 0.1);
	}
</style>
