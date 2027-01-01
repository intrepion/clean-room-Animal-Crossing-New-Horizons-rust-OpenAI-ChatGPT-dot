// Compare visual state without allocating per frame; simulation ticks remain independent.
export class FrameGate {
 #x;#z;#cx;#cz;#fx;#fz;#view;#phase;#shells;#viewport;
 dirty(x,z,cx,cz,fx,fz,view,phase,shells,viewport){
  if(this.#x===x&&this.#z===z&&this.#cx===cx&&this.#cz===cz&&this.#fx===fx&&this.#fz===fz&&this.#view===view&&this.#phase===phase&&this.#shells===shells&&this.#viewport===viewport)return false;
  this.#x=x;this.#z=z;this.#cx=cx;this.#cz=cz;this.#fx=fx;this.#fz=fz;this.#view=view;this.#phase=phase;this.#shells=shells;this.#viewport=viewport;
  return true;
 }
}
