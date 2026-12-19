# Locus website

## Reproduce the homepage

Run `node scripts/verify-compression.mjs` from `locus-web` with Rust installed. It runs the SDK example in the parent workspace and checks the notes, point selections, canonical STTP record and retrieval trace against `src/lib/data/compression.json`.

To update the recording after an intentional SDK change, run these commands from the repository root and inspect the diff.

```sh
cargo run --locked -q -p locus-sdk --no-default-features --example compression_walkthrough > locus-web/src/lib/data/compression.json
cd locus-web
npx prettier --write src/lib/data/compression.json
node scripts/verify-compression.mjs
```

The daily, weekly and monthly settings are three independent point limits on the same notes. Only the final decision is written to the in-memory store.

## Developing

Once you've created a project and installed dependencies with `npm install` (or `pnpm install` or `yarn`), start a development server:

```sh
npm run dev

# or start the server and open the app in a new browser tab
npm run dev -- --open
```

## Building

To create a production version of your app:

```sh
npm run build
```

You can preview the production build with `npm run preview`.

> To deploy your app, you may need to install an [adapter](https://svelte.dev/docs/kit/adapters) for your target environment.
