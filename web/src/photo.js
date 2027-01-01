// Photo captures use only the game's own canvas, never a screen or DOM screenshot.
export function photoFilename(time=new Date()){
 const pad=n=>String(n).padStart(2,'0');
 return 'driftwillow-'+time.getFullYear()+pad(time.getMonth()+1)+pad(time.getDate())+'-'+pad(time.getHours())+pad(time.getMinutes())+pad(time.getSeconds())+'.png';
}
export function photoData(canvas){
 const data=canvas.toDataURL('image/png');
 if(!data.startsWith('data:image/png;base64,')||canvas.width<1||canvas.height<1)throw new Error('No game frame');
 return data;
}
