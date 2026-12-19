import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { deepStrictEqual } from 'node:assert';

const fixture = new URL('../src/lib/data/compression.json', import.meta.url);
const output = execFileSync(
	'cargo',
	[
		'run',
		'--locked',
		'-q',
		'-p',
		'locus-sdk',
		'--no-default-features',
		'--example',
		'compression_walkthrough'
	],
	{
		cwd: new URL('../../', import.meta.url),
		encoding: 'utf8',
		stdio: ['ignore', 'pipe', 'inherit']
	}
);
deepStrictEqual(JSON.parse(output), JSON.parse(readFileSync(fixture, 'utf8')));
console.log('Homepage notes, compression passes, STTP node and recall trace match the SDK.');
