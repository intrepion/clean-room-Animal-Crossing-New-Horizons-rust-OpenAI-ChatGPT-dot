// Depth-tested, GPU rasterized rolling-island preview; no third-party engine.
import {buildIslandMesh,buildExplorerMesh,rgb} from './scene-3d.js';
import {viewUnit} from './camera.js';
import {lightPalette} from './light.js';
const VERTEX=`#version 300 es
precision highp float;
layout(location=0) in vec3 position;
layout(location=1) in vec3 color;
uniform vec2 camera;
uniform vec2 scale;
uniform vec2 pitch;
uniform float distance;
uniform vec3 offset;
uniform vec2 heading;
out vec3 vColor;
void main(){
 vec3 pos=vec3(position.x*heading.x-position.z*heading.y,position.y,position.x*heading.y+position.z*heading.x)+offset;
 float theta=clamp((pos.z-camera.y)/19.0,-1.1,1.1);
 float depth=19.0*sin(theta),h=pos.y+19.0*(cos(theta)-1.0);
 float w=distance-depth*pitch.y-h*pitch.x;
 float nearZ=distance*.32,farZ=distance*3.3;
 float A=(farZ+nearZ)/(farZ-nearZ),B=-2.0*farZ*nearZ/(farZ-nearZ);
 gl_Position=vec4((pos.x-camera.x)*scale.x,-.2*w-(depth*pitch.x-h*pitch.y)*scale.y,A*w+B,w);
 vColor=color;
}`;
const FRAGMENT=`#version 300 es
precision mediump float;
in vec3 vColor;
uniform float ambient;
out vec4 outColor;
void main(){outColor=vec4(vColor*ambient,1.0);}
`;
function shader(gl,type,source){
 const s=gl.createShader(type);gl.shaderSource(s,source);gl.compileShader(s);
 if(!gl.getShaderParameter(s,gl.COMPILE_STATUS)){const error=gl.getShaderInfoLog(s);gl.deleteShader(s);throw Error(error);}
 return s;
}
export function createIslandRenderer(canvas){
 const gl=canvas.getContext('webgl2',{alpha:false,depth:true,antialias:true});
 if(!gl)return null;
 const vs=shader(gl,gl.VERTEX_SHADER,VERTEX),fs=shader(gl,gl.FRAGMENT_SHADER,FRAGMENT);
 const program=gl.createProgram();gl.attachShader(program,vs);gl.attachShader(program,fs);gl.linkProgram(program);
 gl.deleteShader(vs);gl.deleteShader(fs);
 if(!gl.getProgramParameter(program,gl.LINK_STATUS))throw Error(gl.getProgramInfoLog(program));
 const locations=Object.fromEntries(['camera','scale','pitch','distance','offset','heading','ambient'].map(s=>[s,gl.getUniformLocation(program,s)]));
 const terrain=gl.createBuffer(),explorer=gl.createBuffer(),vao=gl.createVertexArray();
 const character=buildExplorerMesh();gl.bindBuffer(gl.ARRAY_BUFFER,explorer);gl.bufferData(gl.ARRAY_BUFFER,character,gl.STATIC_DRAW);
 gl.enable(gl.DEPTH_TEST);gl.depthFunc(gl.LEQUAL);gl.bindVertexArray(vao);gl.enableVertexAttribArray(0);gl.enableVertexAttribArray(1);
 let cached='',count=0,uploads=0;
 function drawBuffer(buffer,vertices,x,y,z,fx,fz){
   gl.bindBuffer(gl.ARRAY_BUFFER,buffer);gl.vertexAttribPointer(0,3,gl.FLOAT,false,24,0);gl.vertexAttribPointer(1,3,gl.FLOAT,false,24,12);
   gl.uniform3f(locations.offset,x,y,z);const len=Math.hypot(fx,fz)||1;gl.uniform2f(locations.heading,fz/len,-fx/len);
   gl.drawArrays(gl.TRIANGLES,0,vertices);
 }
 return {
  draw(world,width,height,cx,cz,view,revision){
   if(gl.isContextLost())throw Error('WebGL context lost');
   const ratio=Math.min(devicePixelRatio||1,2),w=Math.max(1,Math.round(width*ratio)),h=Math.max(1,Math.round(height*ratio));
   if(canvas.width!==w||canvas.height!==h){canvas.width=w;canvas.height=h;}
   const season=world.clock_season(),key=[season,world.gameplay_day(),world.collected_count(),revision].join(':');
   if(key!==cached){const mesh=buildIslandMesh(world,season);gl.bindBuffer(gl.ARRAY_BUFFER,terrain);gl.bufferData(gl.ARRAY_BUFFER,mesh,gl.STATIC_DRAW);count=mesh.length/6;cached=key;canvas.dataset.geometryUploads=String(++uploads);canvas.dataset.vertices=String(count);}
   const phase=world.clock_phase(),sky=rgb(lightPalette(phase).sky[0]);gl.viewport(0,0,w,h);gl.clearColor(...sky,1);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);gl.useProgram(program);gl.bindVertexArray(vao);
   const unit=viewUnit(width,height)*view.zoom,pitch=view.pitch*Math.PI/180;
   gl.uniform2f(locations.camera,cx,cz);gl.uniform2f(locations.scale,2*unit*view.distance/width,2*unit*view.distance/height);
   gl.uniform2f(locations.pitch,Math.sin(pitch),Math.cos(pitch));gl.uniform1f(locations.distance,view.distance);gl.uniform1f(locations.ambient,[.60,.87,1,.79][phase]??1);
   drawBuffer(terrain,count,0,0,0,0,1);drawBuffer(explorer,character.length/6,world.x()/1000,0,world.z()/1000,world.facing_x(),world.facing_z());
   canvas.dataset.renderer='webgl2';canvas.dataset.drawCalls='2';
  },
 };
}
