package org.intrepion.driftwillow

/**
 * A reusable visual submission gate. Simulation can advance independently; the GPU
 * only needs a new draw after a visible camera/mesh/viewport change. Commit on success.
 */
class DrawPlanner {
    private val lastCamera = FloatArray(35)
    private var lastWidth = 0
    private var lastHeight = 0
    private var ready = false
    fun invalidate(){ready=false}
    fun needsDraw(camera:FloatArray,changedMask:Long,width:Int,height:Int):Boolean {
        require(camera.size==35)
        return !ready || changedMask!=0L || width!=lastWidth || height!=lastHeight || !camera.contentEquals(lastCamera)
    }
    fun didDraw(camera:FloatArray,width:Int,height:Int) {
        require(camera.size==35)
        camera.copyInto(lastCamera)
        lastWidth=width;lastHeight=height;ready=true
    }
}
