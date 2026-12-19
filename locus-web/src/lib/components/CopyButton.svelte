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
		min-height: 30px;
		padding: 0 10px;
		border-radius: 5px;
		border: 1px solid var(--line-strong);
		background: transparent;
		color: var(--text-2);
		font: 500 12px/1 var(--font-code);
		transition:
			border-color 0.15s ease,
			color 0.15s ease,
			background 0.15s ease;
	}

	.copy-btn:hover {
		border-color: var(--accent);
		color: var(--text-1);
	}

	.copy-btn.copied {
		border-color: #15805d;
		color: #15805d;
		background: rgba(21, 128, 93, 0.1);
	}

	:global(.obsidian) .copy-btn.copied {
		border-color: var(--ok);
		color: var(--ok);
		background: rgba(142, 230, 199, 0.12);
	}
</style>
