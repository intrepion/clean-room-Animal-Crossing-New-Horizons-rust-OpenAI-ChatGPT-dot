// Original painted cottage finishes, shared by both browser renderers.
export const ROOF_NAMES=['Clay','Seaglass','Juniper','Dusk plum'];
const ROOFS=[
 ['#c77755','#bf7658','#b56c50','#c68060'],
 ['#638ca2','#59859b','#4f7990','#729db0'],
 ['#71915f','#658756','#58794a','#82a570'],
 ['#9b799f','#926b97','#825f87','#ab89b0']
];
export function roofPalette(finish){return ROOFS[finish]??ROOFS[0];}
