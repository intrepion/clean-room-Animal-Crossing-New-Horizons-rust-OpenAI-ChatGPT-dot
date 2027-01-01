// Original shared palettes; the starter coat is unchanged.
const palettes=Object.freeze([
 ['#dd9b59','#554c57','#548e9f','#78aeb2'],['#dd9b59','#554c57','#548e9f','#78aeb2'],
 ['#779b65','#495853','#b98a58','#dfb47a'],['#b86c80','#634f6b','#8c7464','#c4a286'],['#7489b9','#454654','#bd8d5f','#edc18e']
].map(Object.freeze));
export const OUTFIT_NAMES=Object.freeze(['Original','Original','Kelp green','Berry','Twilight']);
export const outfitPalette=id=>palettes[id]??palettes[0];
