<script lang="ts">
	import { resolve } from '$app/paths';

	let { active = 'home' }: { active?: 'home' | 'quickstart' | 'deploy' | 'docs' } = $props();
</script>

<header class="site-nav">
	<div class="shell nav-inner">
		<a href={resolve('/')} class="brand">
			<span class="brand-mark" aria-hidden="true"></span>
			<span>Locus</span>
		</a>
		<nav aria-label="Primary">
			<ul class="nav-links">
				<li>
					<a
						href={resolve('/quickstart')}
						class:active={active === 'quickstart'}
						aria-current={active === 'quickstart' ? 'page' : undefined}>Quickstart</a
					>
				</li>
				<li>
					<a
						href={resolve('/deployment-operations')}
						class:active={active === 'deploy'}
						aria-current={active === 'deploy' ? 'page' : undefined}>Deploy</a
					>
				</li>
				<li>
					<a
						href={resolve('/docs')}
						class:active={active === 'docs'}
						aria-current={active === 'docs' ? 'page' : undefined}>Docs</a
					>
				</li>
				<li>
					<a
						href="https://github.com/entasislabs/locus"
						target="_blank"
						rel="noopener noreferrer"
						class="nav-github">GitHub</a
					>
				</li>
			</ul>
		</nav>
	</div>
</header>

<style>
	.site-nav {
		position: sticky;
		top: 0;
		z-index: 100;
		background: rgba(11, 13, 17, 0.9);
		backdrop-filter: blur(16px);
		border-bottom: 1px solid rgba(196, 203, 214, 0.14);
	}

	.nav-inner {
		display: flex;
		align-items: center;
		justify-content: space-between;
		min-height: 64px;
		gap: 16px;
	}

	.brand {
		display: inline-flex;
		align-items: center;
		gap: 10px;
		font-size: 17px;
		font-weight: 700;
		letter-spacing: -0.02em;
		color: var(--frost);
		text-decoration: none;
	}

	.brand-mark {
		width: 10px;
		height: 10px;
		border-radius: 2px;
		background: var(--ice);
	}

	.nav-links {
		display: flex;
		align-items: center;
		gap: 6px;
		list-style: none;
		margin: 0;
		padding: 0;
	}

	.nav-links a {
		display: inline-flex;
		align-items: center;
		min-height: 36px;
		padding: 0 12px;
		border-radius: 6px;
		font-size: 14px;
		font-weight: 500;
		color: var(--platinum);
		text-decoration: none;
		transition:
			color 0.15s ease,
			background 0.15s ease;
	}

	.nav-links a:hover {
		color: var(--frost);
		background: rgba(255, 255, 255, 0.06);
	}

	.nav-links a.active {
		color: var(--ice);
		background: rgba(160, 220, 255, 0.1);
	}

	.nav-links a.nav-github {
		border: 1px solid rgba(196, 203, 214, 0.22);
		color: var(--frost);
		margin-left: 4px;
	}

	.nav-links a.nav-github:hover {
		border-color: var(--ice);
		color: var(--ice);
	}

	@media (max-width: 600px) {
		.nav-links {
			gap: 2px;
		}

		.nav-links a {
			padding: 0 8px;
			font-size: 13px;
		}
	}
</style>
