package org.intrepion.driftwillow

import java.time.LocalDateTime
import java.nio.ByteBuffer

/** The native methods use the versioned, shared Rust session ABI. */
internal object NativeIsland {
    init { System.loadLibrary("driftwillow_jni") }
    @JvmStatic external fun abiVersion(): Int
    @JvmStatic external fun create(seed: Int): Long
    @JvmStatic external fun destroy(handle: Long): Boolean
    @JvmStatic external fun step(handle: Long, dx: Int, dz: Int, run: Boolean): Boolean
    @JvmStatic external fun tile(handle: Long, x: Int, z: Int): Int
    @JvmStatic external fun fillFrame(handle: Long, output: LongArray): Boolean
    @JvmStatic external fun fillTiles(handle: Long, output: IntArray): Boolean
    @JvmStatic external fun hint(handle: Long): Int
    @JvmStatic external fun pickup(handle: Long): Int
    @JvmStatic external fun fillFriendshipReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun fillToolRing(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun chooseTool(handle:Long,expected:Int,desired:Int):Int
    @JvmStatic external fun cycleTool(handle: Long, direction: Int): Int
    @JvmStatic external fun clock(handle: Long, output:IntArray):Boolean
    @JvmStatic external fun setClock(handle:Long,year:Int,month:Int,day:Int,hour:Int,minute:Int,output:IntArray):Boolean
    @JvmStatic external fun netAiming(handle:Long):Int
    @JvmStatic external fun netPress(handle:Long):Long
    @JvmStatic external fun netRelease(handle:Long,token:Long):Int
    @JvmStatic external fun netCancel(handle:Long):Int
    @JvmStatic external fun toolAction(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun interact(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun fillPockets(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun fillSnackReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun eatReviewed(handle:Long,index:Int,expected:Int,charges:Int):Int
    @JvmStatic external fun activatePocket(handle:Long,index:Int,expected:Int):Int
    @JvmStatic external fun recipePreview(handle:Long,recipe:Int):Int
    @JvmStatic external fun improvementPreview(handle:Long,item:Int):Int
    @JvmStatic external fun purchaseImprovement(handle:Long,item:Int):Int
    @JvmStatic external fun islandStamps(handle:Long):Int
    @JvmStatic external fun landscapeState(handle:Long):Int
    @JvmStatic external fun toggleLandscape(handle:Long):Int
    @JvmStatic external fun selectLandscapeMaterial(handle:Long,item:Int):Int
    @JvmStatic external fun improvementCost(item:Int):Int
    @JvmStatic external fun fillCareReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun fillCollectionReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun fillMailReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun readMail(handle:Long,day:Int,kind:Int):Int
    @JvmStatic external fun mailText(kind:Int):String?
    @JvmStatic external fun fillIslandEvents(handle:Long,out:IntArray):Boolean
    @JvmStatic external fun weatherOutlook(handle:Long,out:IntArray):Int
    @JvmStatic external fun fillIslandReview(handle:Long,out:IntArray):Boolean
    @JvmStatic external fun islandReviewText(index:Int,part:Int):String?
    @JvmStatic external fun fillAppearanceReview(handle:Long,out:IntArray):Boolean
    @JvmStatic external fun changeAppearance(handle:Long,expected:Int,desired:Int):Int
    @JvmStatic external fun appearancePalette(code:Int,index:Int):Int
    @JvmStatic external fun appearanceText(group:Int,index:Int):String?
    @JvmStatic external fun fillCatchDayReview(handle:Long,out:IntArray):Boolean
    @JvmStatic external fun claimCatchDay(handle:Long,day:Int):Int
    @JvmStatic external fun fillTrailReview(handle:Long,out:IntArray):Boolean
    @JvmStatic external fun stampTrail(handle:Long,day:Int,station:Int):Int
    @JvmStatic external fun trailTile(station:Int):Int
    @JvmStatic external fun trailText(station:Int):String?
    @JvmStatic external fun conversationCode(handle:Long):Int
    @JvmStatic external fun dialogueText(resident:Int,code:Int):String?
    @JvmStatic external fun wildlifeMask(handle:Long):Int
    @JvmStatic external fun wildlifeText(index:Int,part:Int):String?
    @JvmStatic external fun claimCareReward(handle:Long,day:Int):Int
    @JvmStatic external fun fillFenceReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun changeFence(handle:Long,target:Int,expected:Int,desired:Int):Int
    @JvmStatic external fun fillRoofReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun changeRoofFinish(handle:Long,expected:Int,desired:Int):Int
    @JvmStatic external fun fillCultivarReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun plantCultivar(handle:Long,x:Int,z:Int,design:Int):Int
    @JvmStatic external fun fillMarketReview(handle:Long,output:LongArray):Boolean
    @JvmStatic external fun marketTrade(handle:Long,slot:Int,price:Int,held:Int,balance:Long,count:Int):Int
    @JvmStatic external fun saleQuote(handle:Long,kind:Int):Int
    @JvmStatic external fun sellReviewed(handle:Long,kind:Int, expected:Int):Int
    @JvmStatic external fun donationPreview(handle:Long,item:Int):Int
    @JvmStatic external fun donate(handle:Long,item:Int):Int
    @JvmStatic external fun milestoneState(handle:Long):Int
    @JvmStatic external fun milestoneProgress(handle:Long,item:Int):Int
    @JvmStatic external fun claimMilestone(handle:Long,item:Int):Int
    @JvmStatic external fun craftRecipe(handle:Long,recipe:Int):Int
    @JvmStatic external fun fillResidentReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun giftReviewed(handle:Long,who:Int,day:Int,item:Int):Int
    @JvmStatic external fun errandReviewed(handle:Long,day:Int,status:Int,kind:Int):Int
    @JvmStatic external fun fillStorageReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun fillStorageReviewV4(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun fillStorageReviewV3(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun fillStorageReviewV2(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun storagePreview(handle:Long,kind:Int,count:Int,deposit:Boolean):Int
    @JvmStatic external fun storageTransferReviewed(handle:Long,kind:Int,count:Int,deposit:Boolean,expected:Long):Int
    @JvmStatic external fun fillStyleReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun changeStyle(handle:Long,kind:Int,expected:Int):Int
    @JvmStatic external fun fillAtlasReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun fillNatureReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun rugStyle(handle:Long):Int
    @JvmStatic external fun changeRug(handle:Long,expected:Int,design:Int):Int
    @JvmStatic external fun fillRugPose(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun adjustRugPose(handle:Long,candidate:Int,dx:Int,dz:Int,rotate:Boolean):Int
    @JvmStatic external fun previewRugPose(handle:Long,expected:Int,desired:Int):Int
    @JvmStatic external fun changeRugPose(handle:Long,expected:Int,desired:Int):Int
    @JvmStatic external fun fillSeatReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun previewSeat(handle:Long,expected:Int,desired:Int):Int
    @JvmStatic external fun changeSeat(handle:Long,expected:Int,desired:Int):Int
    @JvmStatic external fun fillTableReview(handle:Long,output:IntArray):Boolean
    @JvmStatic external fun previewTable(handle:Long,expected:Int,desired:Int):Int
    @JvmStatic external fun changeTable(handle:Long,expected:Int,desired:Int):Int
    @JvmStatic external fun fillCamera(handle:Long,view:Int,width:Int,height:Int,output:FloatArray):Boolean
    @JvmStatic external fun prepareGeometry(handle:Long,output:LongArray):Boolean
    @JvmStatic external fun fillGeometry(handle:Long,token:Long,kind:Int,output:ByteBuffer):Boolean
    @JvmStatic external fun drive(handle:Long,elapsed:Long,dx:Int,dz:Int,run:Boolean):Int
    @JvmStatic external fun resetDriver(handle:Long):Boolean
    @JvmStatic external fun refreshGeometry(handle:Long,output:LongArray):Boolean
    @JvmStatic external fun controls(handle:Long,mask:Int,output:IntArray):Boolean
    @JvmStatic external fun setControlProfile(handle:Long,profile:Int):Boolean
    @JvmStatic external fun axis(value:Float):Int
    @JvmStatic external fun snapshot(handle: Long): ByteArray?
    @JvmStatic external fun restore(handle: Long, snapshot: ByteArray): Boolean
    @JvmStatic external fun inspectBackup(input:ByteArray,output:LongArray):Boolean
    @JvmStatic external fun restoreReviewed(handle:Long,input:ByteArray,expected:ByteArray):Int
}

/** Indices in the reusable frame array. Unsigned tick/coin values preserve their bits. */
object IslandFrame {
    const val SIZE = 14
    const val VALID = 0
    const val INDOOR = 1
    const val X = 2
    const val Z = 3
    const val FACING_X = 4
    const val FACING_Z = 5
    const val WIDTH = 6
    const val DEPTH = 7
    const val TICK = 8
    const val COINS = 9
    const val POCKETS = 10
    const val CAPACITY = 11
    const val ACTIVE_TOOL = 12
    const val RESTING = 13
}

object IslandClock {
    const val SIZE=9
    const val VALID=0
    const val DATE=1
    const val MINUTE=2
    const val GAMEPLAY_DAY=3
    const val PHASE=4
    const val SEASON=5
    const val WEATHER=6
    const val ADVANCED=7
    const val WATERED=8
}

object IslandBackup {
    const val SIZE=8
    const val VALID=0
    const val DAY=1
    const val CANONICAL_BYTES=2
    const val COINS=3
    const val TICK=4
    const val INDOOR=5
    const val POCKETS=6
    const val CAPACITY=7
}
object IslandAtlas{
    const val SIZE=1030
    const val X=0
    const val Z=1
    const val INDOORS=2
    const val DAY=3
    const val BENCH=4
    const val LANTERN=5
    const val TILES=6
}
object IslandStyle {
    const val SIZE=7
    const val VALID=0
    const val INDOORS=1
    const val EXPANDED=2
    const val LAYOUT=3
    const val DECOR=4
    const val OUTFIT=5
    const val NEXT_LAYOUT=6
}
object IslandStorage {
    const val SIZE=24
    const val AT_CHEST=0
    const val TOTAL=1
    const val HELD=2
    const val STORED=13
    val kinds:IntArray get()=intArrayOf(1,2,6,8,4,5,10,12,13,16,18)
    fun expectation(fields:IntArray,index:Int):Long? {
        if(fields.size<SIZE||index !in 0..10)return null
        return (fields[HELD+index].toLong() and 65535) or ((fields[STORED+index].toLong() and 65535) shl 16) or (fields[TOTAL].toLong() shl 32)
    }
}
object IslandStorageV2 {
    const val SIZE=26
    const val AT_CHEST=0
    const val TOTAL=1
    const val HELD=2
    const val STORED=14
    val kinds:IntArray get()=intArrayOf(1,2,6,8,4,5,10,12,13,16,18,20)
    fun expectation(fields:IntArray,index:Int):Long? {
        if(fields.size<SIZE||index !in 0..11)return null
        return (fields[HELD+index].toLong() and 65535) or ((fields[STORED+index].toLong() and 65535) shl 16) or (fields[TOTAL].toLong() shl 32)
    }
}
object IslandResident{
    const val SIZE=11
    const val VALID=0
    const val RESIDENT=1
    const val DAY=2
    const val LINE=3
    const val FRIENDSHIP=4
    const val SHELL=5
    const val FLOWER=6
    const val FRUIT=7
    const val ERRAND=8
    const val ERRAND_KIND=9
    const val REWARD=10
}
/** Owns one independent Rust island; keep the owner on the UI's serial thread. */
class IslandSession private constructor(private var handle: Long) : AutoCloseable {
    companion object {
        fun open(seed: Int): IslandSession? {
            check(NativeIsland.abiVersion() == 1)
            val handle = NativeIsland.create(seed)
            return if (handle == 0L) null else IslandSession(handle)
        }
    }

    val isClosed: Boolean get() = handle == 0L

    fun step(dx: Int, dz: Int, running: Boolean = false): Boolean =
        NativeIsland.step(handle, dx, dz, running)

    /** Caller retains and reuses a frame array; invalid requests never change it. */
    fun fillFrame(output: LongArray): Boolean = NativeIsland.fillFrame(handle, output)

    fun tile(x: Int, z: Int): Int? = NativeIsland.tile(handle, x, z).takeIf { it >= 0 }

    /** North-up outdoor terrain, copied into a reusable caller-owned array. */
    fun fillTiles(output: IntArray): Boolean = NativeIsland.fillTiles(handle, output)

    val contextHint: Int? get() = NativeIsland.hint(handle).takeIf { it >= 0 }
    fun pickup(): Int? = NativeIsland.pickup(handle).takeIf { it >= 0 }
    fun fillFriendshipReview(output:IntArray):Boolean=NativeIsland.fillFriendshipReview(handle,output)
    fun fillToolRing(output:IntArray):Boolean=NativeIsland.fillToolRing(handle,output)
    fun chooseTool(expected:Int,desired:Int):Int?=NativeIsland.chooseTool(handle,expected,desired).takeIf{it>=0}
    fun cycleTool(direction: Int): Int? = NativeIsland.cycleTool(handle,direction).takeIf { it >= 0 }

    fun fillClock(output:IntArray):Boolean = NativeIsland.clock(handle,output)
    fun setClock(year:Int,month:Int,day:Int,hour:Int,minute:Int,output:IntArray):Boolean =
        NativeIsland.setClock(handle,year,month,day,hour,minute,output)
    fun observeLocalClock(output:IntArray,now:LocalDateTime = LocalDateTime.now()):Boolean =
        setClock(now.year,now.monthValue,now.dayOfMonth,now.hour,now.minute,output)

    val netAiming:Boolean get()=NativeIsland.netAiming(handle)==1
    fun pressNet():Long?=NativeIsland.netPress(handle).takeIf{it!=0L}
    fun releaseNet(token:Long):Int?=NativeIsland.netRelease(handle,token).takeIf{it>=0}
    fun cancelNet():Boolean=NativeIsland.netCancel(handle)==1

    fun toolAction(output:IntArray):Boolean=NativeIsland.toolAction(handle,output)

    fun interact(output:IntArray):Boolean=NativeIsland.interact(handle,output)

    fun fillPockets(output:IntArray):Boolean=NativeIsland.fillPockets(handle,output)
    fun fillSnackReview(output:IntArray):Boolean=NativeIsland.fillSnackReview(handle,output)
    fun eatReviewed(index:Int,expected:Int,charges:Int):Int?=NativeIsland.eatReviewed(handle,index,expected,charges).takeIf{it>=0}
    fun activatePocket(index:Int,expected:Int):Int?=NativeIsland.activatePocket(handle,index,expected).takeIf{it>=0}
    fun recipePreview(recipe:Int):Int?=NativeIsland.recipePreview(handle,recipe).takeIf{it>=0}
    fun improvementPreview(item:Int):Int?=NativeIsland.improvementPreview(handle,item).takeIf{it>=0}
    fun purchaseImprovement(item:Int):Int?=NativeIsland.purchaseImprovement(handle,item).takeIf{it>=0}
    fun islandStamps():Int?=NativeIsland.islandStamps(handle).takeIf{it>=0}
    fun landscapeState():Int?=NativeIsland.landscapeState(handle).takeIf{it>=0}
    fun toggleLandscape():Int?=NativeIsland.toggleLandscape(handle).takeIf{it>=0}
    fun selectLandscapeMaterial(item:Int):Int?=NativeIsland.selectLandscapeMaterial(handle,item).takeIf{it>=0}
    fun improvementCost(item:Int):Int?=NativeIsland.improvementCost(item).takeIf{it>=0}
    fun fillCareReview(output:IntArray):Boolean=output.size>=8&&NativeIsland.fillCareReview(handle,output)
    fun fillCollectionReview(output:IntArray):Boolean=output.size>=20&&NativeIsland.fillCollectionReview(handle,output)
    fun fillMailReview(output:IntArray):Boolean=output.size>=18&&NativeIsland.fillMailReview(handle,output)
    fun readMail(day:Int,kind:Int):Int?=NativeIsland.readMail(handle,day,kind).takeIf{it>=0}
    fun mailText(kind:Int):String?=NativeIsland.mailText(kind)
    fun fillIslandEvents(out:IntArray):Boolean=out.size>=10&&NativeIsland.fillIslandEvents(handle,out)
    fun fillWeatherOutlook(out:IntArray):Boolean=NativeIsland.weatherOutlook(handle,out)==1
    fun fillIslandReview(out:IntArray):Boolean=out.size>=8&&NativeIsland.fillIslandReview(handle,out)
    fun islandReviewText(index:Int,part:Int):String?=NativeIsland.islandReviewText(index,part)
    fun fillAppearanceReview(out:IntArray):Boolean=out.size>=2&&NativeIsland.fillAppearanceReview(handle,out)
    fun changeAppearance(expected:Int,desired:Int):Int?=NativeIsland.changeAppearance(handle,expected,desired).takeIf{it>=0}
    fun appearancePalette(code:Int,index:Int):Int?=NativeIsland.appearancePalette(code,index).takeIf{it>=0}
    fun appearanceText(group:Int,index:Int):String?=NativeIsland.appearanceText(group,index)
    fun fillCatchDayReview(out:IntArray):Boolean=out.size>=6&&NativeIsland.fillCatchDayReview(handle,out)
    fun claimCatchDay(day:Int):Int?=NativeIsland.claimCatchDay(handle,day).takeIf{it>=0}
    fun fillTrailReview(out:IntArray):Boolean=out.size>=5&&NativeIsland.fillTrailReview(handle,out)
    fun stampTrail(day:Int,station:Int):Int?=NativeIsland.stampTrail(handle,day,station).takeIf{it>=0}
    fun trailTile(station:Int):Int=NativeIsland.trailTile(station)
    fun trailText(station:Int):String?=NativeIsland.trailText(station)
    fun conversationCode():Int?=NativeIsland.conversationCode(handle).takeIf{it>=0}
    fun dialogueText(resident:Int,code:Int):String?=NativeIsland.dialogueText(resident,code)
    fun wildlifeMask():Int?=NativeIsland.wildlifeMask(handle).takeIf{it>=0}
    fun wildlifeText(index:Int,part:Int):String?=NativeIsland.wildlifeText(index,part)
    fun claimCareReward(day:Int):Int?=NativeIsland.claimCareReward(handle,day).takeIf{it>=0}
    fun fillFenceReview(output:IntArray):Boolean=output.size>=7&&NativeIsland.fillFenceReview(handle,output)
    fun changeFence(target:Int,expected:Int,desired:Int):Int?=NativeIsland.changeFence(handle,target,expected,desired).takeIf{it>=0}
    fun fillRoofReview(output:IntArray):Boolean=output.size>=3&&NativeIsland.fillRoofReview(handle,output)
    fun changeRoofFinish(expected:Int,desired:Int):Int?=NativeIsland.changeRoofFinish(handle,expected,desired).takeIf{it>=0}
    fun fillCultivarReview(output:IntArray):Boolean=output.size>=5&&NativeIsland.fillCultivarReview(handle,output)
    fun plantCultivar(x:Int,z:Int,design:Int):Int?=NativeIsland.plantCultivar(handle,x,z,design).takeIf{it>=0}
    fun fillMarketReview(output:LongArray):Boolean=output.size>=9&&NativeIsland.fillMarketReview(handle,output)
    fun marketTrade(slot:Int,price:Int,held:Int,balance:Long,count:Int):Int?=NativeIsland.marketTrade(handle,slot,price,held,balance,count).takeIf{it>=0}
    fun saleQuote(kind:Int):Int?=NativeIsland.saleQuote(handle, kind).takeIf{it>=0}
    fun sellReviewed(kind:Int, expected:Int):Int?=NativeIsland.sellReviewed(handle, kind, expected).takeIf{it>=0}
    fun donationPreview(item:Int):Int?=NativeIsland.donationPreview(handle, item).takeIf{it>=0}
    fun donate(item:Int):Int?=NativeIsland.donate(handle, item).takeIf{it>=0}
    fun milestoneState():Int?=NativeIsland.milestoneState(handle).takeIf{it>=0}
    fun milestoneProgress(item:Int):Int?=NativeIsland.milestoneProgress(handle, item).takeIf{it>=0}
    fun claimMilestone(item:Int):Int?=NativeIsland.claimMilestone(handle, item).takeIf{it>=0}
    fun fillResidentReview(output:IntArray):Boolean=output.size>=IslandResident.SIZE && NativeIsland.fillResidentReview(handle,output)
    fun giftReviewed(who:Int,day:Int,item:Int):Int?=NativeIsland.giftReviewed(handle,who,day,item).takeIf{it>=0}
    fun errandReviewed(day:Int,status:Int,kind:Int):Int?=NativeIsland.errandReviewed(handle,day,status,kind).takeIf{it>=0}
    fun fillStorageReview(output:IntArray):Boolean=output.size>=IslandStorage.SIZE&&NativeIsland.fillStorageReview(handle,output)
    fun fillStorageReviewV4(output:IntArray):Boolean=output.size>=51&&NativeIsland.fillStorageReviewV4(handle,output)
    fun fillStorageReviewV3(output:IntArray):Boolean=output.size>=27&&NativeIsland.fillStorageReviewV3(handle,output)
    fun fillStorageReviewV2(output:IntArray):Boolean=output.size>=IslandStorageV2.SIZE&&NativeIsland.fillStorageReviewV2(handle,output)
    fun storagePreview(kind:Int,count:Int,deposit:Boolean):Int?=NativeIsland.storagePreview(handle,kind,count,deposit).takeIf{it>=0}
    fun storageTransferReviewed(kind:Int,count:Int,deposit:Boolean,expected:Long):Int?=NativeIsland.storageTransferReviewed(handle,kind,count,deposit,expected).takeIf{it>=0}
    fun fillStyleReview(output:IntArray):Boolean=output.size>=IslandStyle.SIZE&&NativeIsland.fillStyleReview(handle,output)
    fun changeStyle(kind:Int,expected:Int):Int?=NativeIsland.changeStyle(handle,kind,expected).takeIf{it>=0}
    fun fillAtlasReview(output:IntArray):Boolean=output.size>=IslandAtlas.SIZE&&NativeIsland.fillAtlasReview(handle,output)
    fun fillNatureReview(output:IntArray):Boolean=output.size>=28&&NativeIsland.fillNatureReview(handle,output)
    fun rugStyle():Int?=NativeIsland.rugStyle(handle).takeIf{it>=0}
    fun changeRug(expected:Int,design:Int):Int?=NativeIsland.changeRug(handle,expected,design).takeIf{it>=0}
    fun fillRugPose(output:IntArray):Boolean=output.size>=7&&NativeIsland.fillRugPose(handle,output)
    fun adjustRugPose(candidate:Int,dx:Int,dz:Int,rotate:Boolean):Int?=NativeIsland.adjustRugPose(handle,candidate,dx,dz,rotate).takeIf{it>=0}
    fun previewRugPose(expected:Int,desired:Int):Int?=NativeIsland.previewRugPose(handle,expected,desired).takeIf{it>=0}
    fun changeRugPose(expected:Int,desired:Int):Int?=NativeIsland.changeRugPose(handle,expected,desired).takeIf{it>=0}
    fun fillSeatReview(output:IntArray):Boolean=output.size>=9&&NativeIsland.fillSeatReview(handle,output)
    fun previewSeat(expected:Int,desired:Int):Int?=NativeIsland.previewSeat(handle,expected,desired).takeIf{it>=0}
    fun changeSeat(expected:Int,desired:Int):Int?=NativeIsland.changeSeat(handle,expected,desired).takeIf{it>=0}
    fun fillTableReview(output:IntArray):Boolean=output.size>=7&&NativeIsland.fillTableReview(handle,output)
    fun previewTable(expected:Int,desired:Int):Int?=NativeIsland.previewTable(handle,expected,desired).takeIf{it>=0}
    fun changeTable(expected:Int,desired:Int):Int?=NativeIsland.changeTable(handle,expected,desired).takeIf{it>=0}
    fun craftRecipe(recipe:Int):Int?=NativeIsland.craftRecipe(handle,recipe).takeIf{it>=0}
    fun fillCamera(view:Int,width:Int,height:Int,output:FloatArray):Boolean=NativeIsland.fillCamera(handle,view,width,height,output)
    fun prepareGeometry(output:LongArray):Boolean=NativeIsland.prepareGeometry(handle,output)
    /** Direct ByteBuffer capacity, not position/limit; never retains a Java pointer. */
    fun fillGeometry(token:Long,kind:Int,output:ByteBuffer):Boolean=NativeIsland.fillGeometry(handle,token,kind,output)
    fun drive(elapsedNanoseconds:Long,dx:Int,dz:Int,running:Boolean=false):Int?=
        NativeIsland.drive(handle,elapsedNanoseconds,dx,dz,running).takeIf{it>=0}
    fun resetDriver():Boolean=NativeIsland.resetDriver(handle)
    /** Five reusable words: token, terrain bytes, actor bytes, stride, changed mask. */
    fun refreshGeometry(output:LongArray):Boolean=NativeIsland.refreshGeometry(handle,output)
    fun controls(mask:Int,output:IntArray):Boolean=NativeIsland.controls(handle,mask,output)
    fun setControlProfile(profile:Int):Boolean=NativeIsland.setControlProfile(handle,profile)
    fun axis(value:Float):Int=NativeIsland.axis(value)
    fun snapshot(): ByteArray? = NativeIsland.snapshot(handle)

    fun restore(snapshot: ByteArray): Boolean = NativeIsland.restore(handle, snapshot)
    fun inspectBackup(input:ByteArray,output:LongArray):Boolean=output.size>=IslandBackup.SIZE&&NativeIsland.inspectBackup(input,output)
    fun restoreReviewed(input:ByteArray,expected:ByteArray):Int=NativeIsland.restoreReviewed(handle,input,expected)

    override fun close() {
        if (handle != 0L) {
            val old = handle
            handle = 0
            NativeIsland.destroy(old)
        }
    }
}
