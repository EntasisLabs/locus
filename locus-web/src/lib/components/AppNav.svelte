<script lang="ts">
	import { resolve } from '$app/paths';

	let { active = '' }: { active?: 'home' | 'quickstart' | 'docs' | 'ops' | '' } = $props();
</script>

<header class="site-header">
	<div class="shell nav-inner">
		<a class="brand" href={resolve('/')}>
			<svg
				class="brand-mark"
				width="18"
				height="18"
				viewBox="0 0 18 18"
				fill="none"
				aria-hidden="true"
			>
				<rect x="1.5" y="2" width="15" height="3" rx="0.75" fill="#7E8794" />
				<rect x="1.5" y="7.5" width="15" height="3" rx="0.75" fill="#68A8B8" />
				<rect x="1.5" y="13" width="15" height="3" rx="0.75" fill="#D4A359" />
			</svg>
			<span class="brand-name">Locus</span>
		</a>

		<nav class="nav-links" aria-label="Primary">
			<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
			<a href={`${resolve('/')}#surfaces`}>How it works</a>
			<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
			<a href={`${resolve('/')}#primitives`}>Primitives</a>
			<a href={resolve('/docs')} class:is-active={active === 'docs'}>Docs</a>
			<a href="https://github.com/entasislabs/locus" target="_blank" rel="noreferrer">GitHub</a>
			<a href={resolve('/quickstart')} class="nav-cta" class:is-active={active === 'quickstart'}>
				Quickstart
			</a>
		</nav>
	</div>
</header>

<style>
	.site-header {
		position: sticky;
		top: 0;
		z-index: 40;
		background: rgba(9, 10, 12, 0.9);
		backdrop-filter: blur(12px);
		border-bottom: 1px solid var(--locus-border);
	}

	.nav-inner {
		display: flex;
		align-items: center;
		justify-content: space-between;
		min-height: 60px;
		gap: 16px;
	}

	.brand {
		display: inline-flex;
		align-items: center;
		gap: 10px;
		color: var(--locus-ink-1);
	}

	.brand-mark {
		flex: 0 0 auto;
		display: block;
	}

	.brand-name {
		font-size: 15px;
		line-height: 20px;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--locus-ink-1);
	}

	.nav-links {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.nav-links a {
		font-size: 14px;
		line-height: 20px;
		font-weight: 500;
		color: var(--locus-ink-2);
		padding: 6px 11px;
		border-radius: var(--radius-sm);
		transition:
			color 140ms ease,
			background-color 140ms ease;
	}

	.nav-links a:hover,
	.nav-links a.is-active {
		color: var(--locus-ink-1);
	}

	.nav-links a.nav-cta {
		margin-left: 6px;
		background: var(--locus-ink-1);
		color: var(--locus-bg);
		border-radius: 7px;
		padding: 7px 14px;
		font-weight: 600;
	}

	.nav-links a.nav-cta:hover {
		background: #ffffff;
		color: var(--locus-bg);
	}

	@media (max-width: 680px) {
		.nav-inner {
			flex-wrap: wrap;
			padding-top: 10px;
			padding-bottom: 10px;
		}

		.nav-links {
			width: 100%;
			flex-wrap: wrap;
			gap: 4px;
		}

		.nav-links a {
			font-size: 13px;
			padding: 5px 8px;
		}

		.nav-links a.nav-cta {
			margin-left: auto;
		}
	}
</style>
