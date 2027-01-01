package org.intrepion.driftwillow

import java.time.LocalDateTime

fun main() {
    check(NativeIsland.abiVersion() == 1)
    val a = checkNotNull(IslandSession.open(42))
    val b = checkNotNull(IslandSession.open(7))
    a.use {
        b.use {
            val frame = LongArray(IslandFrame.SIZE)
            val other = LongArray(IslandFrame.SIZE)
            check(a.fillFrame(frame))
            check(frame[IslandFrame.VALID] == 1L && frame[IslandFrame.X] == 16500L)
            check(a.step(100, 0))
            check(a.fillFrame(frame))
            check(frame[IslandFrame.X] == 16560L && frame[IslandFrame.TICK] == 1L)
            check(b.fillFrame(other) && other[IslandFrame.TICK] == 0L)
            check(a.tile(16, 16) != null && a.tile(-1, 0) == null)
            val tooShort = LongArray(13) { 77 }
            check(!a.fillFrame(tooShort) && tooShort.all { it == 77L })
            val tiles = IntArray(1025) { -1 }
            check(a.fillTiles(tiles) && tiles[1024] == -1)
            for (i in 0 until 1024) check(a.tile(i % 32, i / 32) == tiles[i])
            val shortTiles = IntArray(1023) { 55 }
            check(!a.fillTiles(shortTiles) && shortTiles.all { it == 55 })
            check(a.contextHint != null && a.pickup()==0 && a.cycleTool(1)==0)
            val clock=IntArray(IslandClock.SIZE)
            val early=LocalDateTime.of(2027,1,1,4,59)
            check(a.observeLocalClock(clock,early) && clock[IslandClock.GAMEPLAY_DAY]==20261231)
            check(a.observeLocalClock(clock,early.plusMinutes(1)) && clock[IslandClock.GAMEPLAY_DAY]==20270101)
            check(!a.setClock(2027,13,1,5,0,clock) && clock[IslandClock.GAMEPLAY_DAY]==20270101)
            val shortClock=IntArray(8){77}
            check(!a.observeLocalClock(shortClock,early.plusDays(1)) && shortClock.all{it==77})
            check(a.fillClock(clock) && clock[IslandClock.GAMEPLAY_DAY]==20270101)
            check(b.fillClock(clock) && clock[IslandClock.DATE]==20000101)
            check(!a.netAiming && a.pressNet()==null && a.releaseNet(1)==null && !a.cancelNet())
            val action=IntArray(3)
            check(a.toolAction(action) && action.contentEquals(intArrayOf(1,0,0)))
            val interaction=IntArray(3)
            check(a.interact(interaction) && interaction.contentEquals(intArrayOf(1,0,0)))
            val pockets=IntArray(30)
            check(a.fillPockets(pockets))
            check(a.activatePocket(0,pockets[0])==0)
            check(a.recipePreview(3)==4)
            check(a.craftRecipe(3)==4)
            val camera=FloatArray(35)
            check(a.fillCamera(0,720,1280,camera))
            check(camera[9]>0f)
            check(!a.fillCamera(3,720,1280,camera))
            val geo=LongArray(4)
            check(a.prepareGeometry(geo) && geo[3]==24L)
            val vertices=java.nio.ByteBuffer.allocateDirect(geo[1].toInt())
            check(a.fillGeometry(geo[0],1,vertices))
            val short=java.nio.ByteBuffer.allocateDirect(geo[2].toInt()-1)
            check(!a.fillGeometry(geo[0],2,short))
            check(!a.fillGeometry(geo[0],1,java.nio.ByteBuffer.allocate(geo[1].toInt())))
            val newer=LongArray(4)
            check(a.prepareGeometry(newer) && newer[0]!=geo[0])
            check(!a.fillGeometry(geo[0],1,vertices))
            val save = checkNotNull(a.snapshot())
            check(b.restore(save))
            check(b.fillFrame(other) && frame.contentEquals(other))
            check(checkNotNull(b.snapshot()).contentEquals(save))
            check(!b.restore(byteArrayOf(0xff.toByte())))
            check(!b.restore(ByteArray(8193)))
            check(checkNotNull(b.snapshot()).contentEquals(save))
            println("Kotlin JNI host verified ${save.size} portable bytes, reusable frame arrays, independent handles, and exact restore")
        }
    }
    check(a.isClosed && b.isClosed)
    check(!a.fillFrame(LongArray(IslandFrame.SIZE)))
    check(!a.step(0, 0))
    check(a.snapshot() == null && a.contextHint == null && a.pickup() == null)
    val capacity = List(8) { checkNotNull(IslandSession.open(it)) }
    check(IslandSession.open(99) == null)
    capacity.forEach { it.close() }
    val reopened = checkNotNull(IslandSession.open(42))
    check(!reopened.isClosed)
    reopened.close()
    reopened.close()
}
