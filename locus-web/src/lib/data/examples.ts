import demo from './compression.json';

export const spec =
	'https://github.com/EntasisLabs/locus/blob/main/docs/sttp_typed_ir_language_spec.md';
export const reproduce =
	'cargo run --locked -q -p locus-sdk --no-default-features --example compression_walkthrough';
export const mcpConfig = JSON.stringify(
	{
		mcpServers: {
			locus: {
				command: '/path/to/locus-mcp',
				args: ['--storage', 'sqlite', '--sqlite-path', '/path/to/memory.sqlite']
			}
		}
	},
	null,
	2
);
export const mcpDownload =
	'https://github.com/EntasisLabs/locus/releases/download/locus-mcp/v0.6.0/locus-mcp-0.6.0-linux-x64.tar.gz';
export const cliDownload =
	'https://github.com/EntasisLabs/locus/releases/download/locus-cli/v0.6.0/locus-cli-0.6.0-linux-x64.tar.gz';
export const gatewayDownload =
	'https://github.com/EntasisLabs/locus/releases/download/locus-gateway/v0.7.0/locus-gateway-0.7.0-linux-x64.tar.gz';
export const gateway =
	'tar -xzf locus-gateway-0.7.0-linux-x64.tar.gz\n./locus-gateway --backend sqlite --sqlite-path ./gateway.sqlite';
export const storeArgs = JSON.stringify({ session_id: 'import-review', node: demo.node }, null, 2);
export const recallArgs = JSON.stringify(
	{
		session_id: 'import-review',
		stability: 0.9,
		friction: 0.2,
		logic: 0.98,
		autonomy: 0.85,
		context_keywords: [demo.query]
	},
	null,
	2
);
