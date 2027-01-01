// Compare visual state without allocating per frame; simulation ticks remain independent.
export class FrameGate {
 #x;#z;#cx;#cz;#fx;#fz;#view;#phase;#shells;#viewport;#environment;
 dirty(x,z,cx,cz,fx,fz,view,phase,shells,viewport,environment){
  if(this.#x===x&&this.#z===z&&this.#cx===cx&&this.#cz===cz&&this.#fx===fx&&this.#fz===fz&&this.#view===view&&this.#phase===phase&&this.#shells===shells&&this.#viewport===viewport&&this.#environment===environment)return false;
  this.#x=x;this.#z=z;this.#cx=cx;this.#cz=cz;this.#fx=fx;this.#fz=fz;this.#view=view;this.#phase=phase;this.#shells=shells;this.#viewport=viewport;this.#environment=environment;
  return true;
 }
}
