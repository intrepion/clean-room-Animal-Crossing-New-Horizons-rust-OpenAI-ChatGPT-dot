import { defineConfig } from 'astro/config';
export default defineConfig({ site:'https://intrepion.github.io', base:process.env.PAGES==='1'?'/clean-room-Animal-Crossing-New-Horizons-rust-OpenAI-ChatGPT-dot/':'/', output:'static' });
