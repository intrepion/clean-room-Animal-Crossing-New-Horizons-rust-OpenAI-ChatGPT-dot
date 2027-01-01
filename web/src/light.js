// Original time-of-day palette. Ambient overlay affects the world only, not controls.
const PALETTES=[
 Object.freeze({sky:['#293e62','#527f99','#386986'],tint:'rgba(42,57,96,.38)',window:'#ffe0a0',lamp:true}),
 Object.freeze({sky:['#f6d8c0','#a6cac0','#78b1b8'],tint:'rgba(227,154,99,.12)',window:'#b8d2cb',lamp:false}),
 Object.freeze({sky:['#b8dedb','#7bc5c0','#70b5c3'],tint:null,window:'#8dc5c7',lamp:false}),
 Object.freeze({sky:['#e5b39a','#b38da2','#6e9da9'],tint:'rgba(141,78,96,.20)',window:'#ffdfa1',lamp:true})
];
export function lightPalette(phase){return PALETTES[phase]??PALETTES[2];}
