import {defineConfig} from '@playwright/test';
const url='http://127.0.0.1:4179';
export default defineConfig({testDir:'./e2e',workers:1,use:{baseURL:url,headless:true,launchOptions:process.env.DRIFTWILLOW_CHROMIUM?{executablePath:process.env.DRIFTWILLOW_CHROMIUM}:{}},webServer:{command:'node serve-dist.mjs',url:url+(process.env.PAGES==='1'?'/clean-room-Animal-Crossing-New-Horizons-rust-OpenAI-ChatGPT-dot/':''),reuseExistingServer:false}});
