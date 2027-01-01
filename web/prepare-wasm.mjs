import { mkdir, copyFile } from 'node:fs/promises';
await mkdir(new URL('./public/generated/', import.meta.url), {recursive:true});
await copyFile(new URL('../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url),new URL('./public/generated/world.wasm',import.meta.url));
