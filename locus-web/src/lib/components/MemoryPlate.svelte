<script lang="ts">
	// Model coordinates are centred on the two side contacts. Each instance
	// defines the geometry once, then reuses it for every layer in its SVG.
	let { id }: { id: string } = $props();
	const rim =
		'M-116 -10 L-6 -60 Q0 -63 6 -60 L116 -10 Q123 -7 116 -4 L6 46 Q0 49 -6 46 L-116 -4 Q-123 -7 -116 -10Z';
</script>

<defs>
	<linearGradient id={id + '-top'} x1="0" y1="1" x2=".82" y2="0">
		<stop stop-color="#f5f7ff" stop-opacity=".24" />
		<stop offset=".32" stop-color="#f5f7ff" stop-opacity=".06" />
		<stop offset=".69" stop-color="#090a0c" stop-opacity=".31" />
		<stop offset="1" stop-color="#f5f7ff" stop-opacity=".11" />
	</linearGradient>
	<linearGradient id={id + '-edge'}>
		<stop stop-opacity=".32" />
		<stop offset=".022" stop-color="#fff" stop-opacity=".55" />
		<stop offset=".12" stop-color="#fff" stop-opacity=".07" />
		<stop offset=".44" stop-opacity=".1" />
		<stop offset=".5" stop-color="#fff" stop-opacity=".36" />
		<stop offset=".51" stop-opacity=".42" />
		<stop offset=".88" stop-opacity=".69" />
		<stop offset=".99" stop-opacity=".32" />
		<stop offset="1" stop-color="#fff" stop-opacity=".45" />
	</linearGradient>
	<path id={id + '-rim'} d={rim} />
	<path
		id={id + '-wall'}
		d="M-119.5 -7 V7 Q-119.5 9 -115 11 L-6 61 Q0 64 6 61 L115 11 Q119.5 9 119.5 7 V-7L0 44Z"
	/>
	<g id={id + '-plate'} stroke-linejoin="round">
		<use href={'#' + id + '-wall'} fill="#11151b" stroke="currentColor" stroke-opacity=".74" />
		<use href={'#' + id + '-wall'} fill="currentColor" fill-opacity=".68" />
		<use href={'#' + id + '-wall'} fill={'url(#' + id + '-edge)'} />
		<path
			d="M-118 4L-5 55Q0 57 5 55L118 4"
			fill="none"
			stroke="#090a0c"
			stroke-opacity=".66"
			stroke-width="2"
		/>
		<path
			d="M14 48l5 -2.27m4 -1.82l5 -2.27m4 -1.82l5 -2.27"
			fill="none"
			stroke="currentColor"
			stroke-width="3"
		/>
		<path d="M-108 4l15 6.82m3 1.37l6 2.72" stroke="#111317" stroke-width="2.5" />
		<use href={'#' + id + '-rim'} fill="#0e1116" />
		<use href={'#' + id + '-rim'} fill="currentColor" fill-opacity=".15" />
		<use
			href={'#' + id + '-rim'}
			fill={'url(#' + id + '-top)'}
			stroke="currentColor"
			stroke-width="1.4"
		/>
		<g transform="translate(0 -7) matrix(1 .455 -1 .455 0 0)" fill="none" stroke="currentColor">
			<rect
				x="-54"
				y="-54"
				width="108"
				height="108"
				rx="4"
				stroke-opacity=".67"
				stroke-width=".85"
			/>
			<path d="M-42 -47h-5v5M42 -47h5v5M-42 47h-5v-5M42 47h5v-5" stroke-width="1.5" />
			<path
				d="M-54 -21h15l8 8v15M-54 -15h10l7 7v18l12 12M54 -1H30l-6 -6M54 5H42l-8 8H24M4 54V32l-6 -6M10 54V39l6 -6V24M18 -54v14L6 -28M12 -54v11L3 -34"
				stroke-width=".8"
				stroke-opacity=".45"
			/>
			<g fill="currentColor" stroke="none">
				<circle cx="-31" cy="2" r="1.6" /><circle cx="24" cy="-7" r="1.6" /><circle
					cx="16"
					cy="24"
					r="1.6"
				/>
				<rect x="-18" y="-17" width="36" height="7" rx="1.6" />
				<rect x="-18" y="-3.5" width="36" height="7" rx="1.6" />
				<rect x="-18" y="10" width="36" height="7" rx="1.6" />
			</g>
		</g>
	</g>
</defs>
