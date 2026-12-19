<script lang="ts">
	import { resolve } from '$app/paths';
	import { afterNavigate } from '$app/navigation';
	let { active = '' }: { active?: 'home' | 'quickstart' | 'docs' | 'ops' | '' } = $props();
	let open = $state(false);
	let header: HTMLElement;
	let toggle: HTMLButtonElement;
	afterNavigate(() => (open = false));
	function closeOutside(event: Event) {
		if (!header.contains(event.target as Node)) open = false;
	}
	function keydown(event: KeyboardEvent) {
		if (open && event.key === 'Escape') {
			open = false;
			toggle.focus();
		}
	}
</script>

<svelte:window onkeydown={keydown} onpointerdown={closeOutside} onfocusin={closeOutside} />
<header bind:this={header}>
	<div class="shell">
		<a class="brand" href={resolve('/')}>
			<svg width="21" height="21" viewBox="0 0 18 18" aria-hidden="true">
				<rect x="1.5" y="2" width="15" height="3" rx="0.75" fill="#7E8794" />
				<rect x="1.5" y="7.5" width="15" height="3" rx="0.75" fill="#68A8B8" />
				<rect x="1.5" y="13" width="15" height="3" rx="0.75" fill="#D4A359" />
			</svg>Locus</a
		>
		<a
			class="btn btn-primary"
			href={resolve('/quickstart')}
			aria-current={active === 'quickstart' ? 'page' : undefined}>Quickstart</a
		>
		<button
			type="button"
			bind:this={toggle}
			aria-label="Menu"
			aria-controls="primary"
			aria-expanded={open}
			onclick={() => (open = !open)}
		>
			<svg
				width="22"
				height="22"
				viewBox="0 0 22 22"
				fill="none"
				stroke="currentColor"
				stroke-width="1.5"
				aria-hidden="true"
				><path d={open ? 'M4 4L18 18M4 18L18 4' : 'M2 5H20M2 11H20M2 17H20'} /></svg
			>
		</button>
		<nav id="primary" class:open aria-label="Primary">
			<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
			<a href={`${resolve('/')}#surfaces`} onclick={() => (open = false)}>Integrations</a>
			<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
			<a href={`${resolve('/')}#primitives`} onclick={() => (open = false)}>Primitives</a>
			<a href={resolve('/docs')} aria-current={active === 'docs' ? 'page' : undefined}>Docs</a>
			<a href="https://github.com/EntasisLabs/locus">GitHub ↗</a>
		</nav>
	</div>
</header>

<style>
	header {
		position: sticky;
		top: 0;
		z-index: 40;
		background: rgba(9, 10, 12, 0.96);
		backdrop-filter: blur(12px);
		border-bottom: 1px solid var(--locus-border);
	}
	.shell,
	nav,
	a {
		display: flex;
		align-items: center;
	}
	.shell {
		min-height: 66px;
		gap: 18px;
	}
	.brand {
		font-size: 19px;
		letter-spacing: -0.03em;
		font-weight: 600;
		gap: 9px;
		margin-right: auto;
	}
	a,
	button {
		min-height: 44px;
	}
	nav {
		gap: 4px;
	}
	nav a {
		font-size: 14px;
		font-weight: 500;
		color: var(--locus-ink-2);
		padding: 0 12px;
	}
	nav a:hover,
	nav a[aria-current] {
		color: var(--locus-ink-1);
	}
	.btn {
		order: 1;
	}
	button {
		display: none;
		border: none;
		background: none;
		cursor: pointer;
		width: 44px;
	}
	@media (max-width: 740px) {
		.shell {
			gap: 10px;
			min-height: 62px;
		}
		.btn {
			order: 0;
			padding-inline: 14px;
		}
		button {
			display: grid;
			place-items: center;
			margin-right: -8px;
		}
		nav {
			display: none;
			position: absolute;
			top: 100%;
			left: 0;
			right: 0;
			background: var(--locus-surface-1);
			padding: 10px 16px 16px;
			border-block: 1px solid var(--locus-border-strong);
			max-height: calc(100dvh - 63px);
			overflow: auto;
		}
		nav.open {
			display: grid;
		}
		nav a {
			color: var(--locus-ink-1);
			font-size: 16px;
		}
	}
</style>
