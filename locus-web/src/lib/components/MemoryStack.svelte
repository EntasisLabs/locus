<script lang="ts">
	import { onMount } from 'svelte';
	import { Spring, prefersReducedMotion } from 'svelte/motion';
	import MemoryPlate from './MemoryPlate.svelte';

	// Each input keeps its own spring and connector, even during a reversal.
	let {
		positions,
		selected,
		choose,
		paused,
		inspect = false
	}: {
		positions: number[];
		selected: number;
		choose: (index: number) => void;
		paused: boolean;
		inspect?: boolean;
	} = $props();
	const id = $props.id();
	let root: HTMLDivElement;
	let width = $state(360);
	let visible = $state(false);
	const pointer = new Spring({ x: 0, y: 0 }, { stiffness: 0.08, damping: 0.68, precision: 0.001 });
	const count = $derived(positions.filter((p) => p >= 0).length);
	const gap = $derived(inspect ? 54 : count === 5 ? 40 : 50);
	const targets = $derived(
		positions.map((slot, i) => ({
			depth: slot < 0 ? 0 : (slot - (count - 1) / 2) * gap,
			size: slot < 0 ? 0.24 : count === 1 ? 1.06 : 1,
			pull: i === selected ? 1 : 0
		}))
	);
	const layers = Spring.of(() => targets, { stiffness: 0.105, damping: 0.6, precision: 0.001 });
	const still = $derived(paused || prefersReducedMotion.current || !visible);
	const center = $derived(width * 0.625);
	const radius = $derived(Math.min(126, width * 0.31));
	const frames = $derived.by(() => {
		const gaze = still ? { x: 0, y: 0 } : pointer.current;
		return (still ? targets : layers.current).map(({ depth, size, pull }, i) => {
			const kept = positions[i] >= 0;
			const source = ((i + 0.5) * 300) / positions.length;
			const x =
				center +
				radius *
					((inspect ? 0.18 : count === 1 ? 0 : 0.07) * pull -
						(inspect ? 0.085 : 0) +
						gaze.x * (0.038 - 0.00135 * depth));
			const y = 150 + depth + gaze.y * (4 - depth * 0.05) + pull * (inspect ? -4 : 2);
			const scaleX = (radius / 120) * size * (1 + pull * 0.036);
			const scaleY = Math.max(0.69, radius / 120) * size * (1 + gaze.y * 0.055);
			const anchor = kept ? x - 119 * scaleX : width * 0.155;
			const end = kept ? y : source;
			const wire = `M6 ${source} C${anchor * 0.51} ${source} ${anchor * 0.53} ${end} ${anchor} ${end}`;
			return { i, x, y, scaleX, scaleY, source, anchor, wire, kept, active: i === selected };
		});
	});
	onMount(() => {
		const region = root.parentElement!;
		const observer = new IntersectionObserver(([entry]) => (visible = entry.isIntersecting));
		observer.observe(root);
		function move(event: PointerEvent) {
			if (still || event.pointerType !== 'mouse') return;
			const box = region.getBoundingClientRect();
			pointer.target = {
				x: (2 * (event.clientX - box.left)) / box.width - 1,
				y: (2 * (event.clientY - box.top)) / box.height - 1
			};
		}
		function reset() {
			pointer.target = { x: 0, y: 0 };
		}
		region.addEventListener('pointermove', move);
		region.addEventListener('pointerleave', reset);
		return () => {
			observer.disconnect();
			region.removeEventListener('pointermove', move);
			region.removeEventListener('pointerleave', reset);
		};
	});
</script>

<div class="scene" class:still bind:this={root} bind:clientWidth={width} aria-hidden="true">
	<svg viewBox={`0 0 ${width || 360} 300`} preserveAspectRatio="none">
		<MemoryPlate {id} />
		<defs>
			<pattern id={id + '-grid'} width="40" height="18.2" patternUnits="userSpaceOnUse">
				<path
					d="M0 9.1 20 0 40 9.1 20 18.2Z"
					fill="none"
					stroke="#abbcd3"
					stroke-opacity=".22"
					stroke-width=".7"
				/>
				<circle cx="20" r="1" fill="#a2b2c6" opacity=".5" />
			</pattern>
			<radialGradient id={id + '-fade'}
				><stop stop-color="white" /><stop
					offset="1"
					stop-color="white"
					stop-opacity="0"
				/></radialGradient
			>
			<mask id={id + '-mask'}
				><ellipse
					cx={center}
					cy="176"
					rx={radius * 2}
					ry="220"
					fill={'url(#' + id + '-fade)'}
				/></mask
			>
		</defs>
		<rect
			x="0"
			y="-18"
			{width}
			height="346"
			fill={'url(#' + id + '-grid)'}
			mask={'url(#' + id + '-mask)'}
		/>
		<g transform={`translate(${center} 150)`} stroke="currentColor" fill="none" opacity=".33">
			{#each [-1, 1] as side (side)}
				<path d={`M${side * radius} -112v224`} stroke-dasharray="2 6" />
				<path d={`M${side * radius - 4} -112h8m-4 -4v8m-4 220h8m-4 -4v8`} />
			{/each}
		</g>
		{#each frames as f (f.i)}
			<g class:active={f.active} class:cut={!f.kept} stroke="currentColor" fill="none">
				<path
					d={f.wire}
					stroke-opacity={f.active ? 1 : 0.6}
					stroke-dasharray={f.kept ? 'none' : '3 4'}
				/>
				{#if f.kept}
					<path
						class="signal"
						style:animation-delay={-f.i * 0.82 + 's'}
						d={f.wire}
						pathLength="100"
						stroke-width="2"
						stroke-linecap="round"
						stroke-dasharray="5 95"
					/>
				{:else}
					<path d={`M${f.anchor + 4} ${f.source - 3}l6 6m-6 0l6 -6`} />
				{/if}
				<circle
					cx="6"
					cy={f.source}
					r={f.active ? 3.6 : 2.6}
					fill={f.kept ? 'currentColor' : 'var(--locus-bg)'}
				/>
			</g>
		{/each}
		{#each [...frames].reverse() as f (f.i)}
			<g
				role="presentation"
				class="plate"
				onpointerup={(event) => {
					if (f.kept && event.button === 0) choose(f.i);
				}}
				class:gone={!f.kept}
				class:active={f.active}
				transform={`translate(${f.x} ${f.y}) scale(${f.scaleX} ${f.scaleY})`}
			>
				{#if count === 1 && f.kept}
					<g opacity=".45" fill="none" stroke="currentColor" stroke-width=".9">
						{#each [1.14, 1.28, 1.42] as spread, j (spread)}
							<g
								transform={`translate(0 7) scale(${1 + j * 0.045} ${spread})`}
								pointer-events="none"
								><use
									class="echo"
									href={'#' + id + '-rim'}
									style:animation-delay={0.18 + j * 0.065 + 's'}
								/></g
							>
						{/each}
					</g>
				{/if}
				<g class="drift" style:animation-delay={-f.i * 0.62 + 's'}>
					<use href={'#' + id + '-plate'} />
					{#if f.active}
						<path
							class="light"
							d="M-117 -4L-6 46 Q0 49 6 46 L117 -4"
							stroke="#fff4cf"
							stroke-width="1.8"
							fill="none"
						/>
					{/if}
				</g>
			</g>
		{/each}
	</svg>
</div>

<style>
	.scene {
		position: relative;
		min-width: 0;
		pointer-events: none;
		color: var(--accent, var(--locus-tier-raw));
	}
	svg {
		position: absolute;
		inset: 0;
		display: block;
		width: 100%;
		height: 100%;
		overflow: visible;
	}
	g {
		transition: color 240ms;
	}
	.cut {
		color: var(--locus-tier-raw);
	}
	.active {
		color: var(--locus-tier-monthly);
	}
	.plate {
		pointer-events: visiblePainted;
		cursor: pointer;
		transition:
			opacity 260ms ease-out,
			color 300ms;
	}
	.plate.gone {
		opacity: 0;
		pointer-events: none;
	}
	@media (hover: hover) {
		.plate:hover:not(.active) {
			color: var(--locus-ink-1);
		}
	}
	.echo {
		opacity: 0.5;
	}
	.scene:not(.still) .echo {
		animation: resonate 0.68s cubic-bezier(0.18, 0.74, 0.28, 0.99) both;
	}
	@keyframes resonate {
		0% {
			opacity: 0;
			transform: scale(0.86);
		}
		45% {
			opacity: 1;
		}
		100% {
			opacity: 0.5;
			transform: scale(1);
		}
	}
	.light {
		filter: drop-shadow(0 0 4px #ffbc46);
	}
	.signal {
		stroke: #eff9ff;
		animation: travel 3.8s infinite ease-in-out;
	}
	.active .signal {
		stroke: #fff4cf;
		animation-duration: 2.3s;
	}
	.drift {
		animation: breathe 5.6s ease-in-out infinite;
	}
	.still .plate {
		transition: none;
	}
	.still .drift,
	.still .signal {
		animation: none;
	}
	.still .signal {
		display: none;
	}
	@keyframes travel {
		0% {
			stroke-dashoffset: 5;
			opacity: 0;
		}
		14%,
		58% {
			opacity: 0.95;
		}
		75%,
		100% {
			stroke-dashoffset: -100;
			opacity: 0;
		}
	}
	@keyframes breathe {
		0%,
		100% {
			transform: translateY(-2px);
		}
		50% {
			transform: translateY(2px);
		}
	}
</style>
