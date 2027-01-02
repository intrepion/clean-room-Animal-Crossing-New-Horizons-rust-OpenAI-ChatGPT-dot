package org.intrepion.driftwillow

import android.content.Context
import android.opengl.GLES30
import android.opengl.GLSurfaceView
import android.util.AtomicFile
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.time.LocalDateTime
import javax.microedition.khronos.egl.EGLConfig
import javax.microedition.khronos.opengles.GL10

/**
 * Native GLES surface owner. All Rust session and GL operations execute on
 * GLSurfaceView's serial render thread; the activity queues input and clock work.
 */
data class ImprovementOption(val id:Int,val price:Int,val result:Int)

class IslandRenderer(
    private val context:Context,
    private val requestDraw:()->Unit,
    private val notify: (String)->Unit,
    private val pocketsRequested:(IntArray)->Unit,
    private val toolsRequested:(ToolRingMenu)->Unit,
    private val recipesRequested:(IntArray)->Unit,
    private val improvementsRequested:(List<ImprovementOption>,Long,Int)->Unit,
    private val landscapeRequested:(Int)->Unit,
    private val tradeRequested:(List<TradeOption>,Long)->Unit,
    private val marketRequested:(MarketMenu)->Unit,
    private val cultivarRequested:(CultivarMenu)->Unit,
    private val roofRequested:(RoofMenu)->Unit,
    private val careRequested:(CareMenu)->Unit,
    private val natureMenuRequested:(NatureMenu)->Unit,
    private val mailRequested:(MailMenu)->Unit,
    private val trailRequested:(TrailMenu)->Unit,
    private val catchDayRequested:(CatchDayMenu)->Unit,
    private val appearanceRequested:(AppearanceMenu)->Unit,
    private val flourishingRequested:(FlourishingMenu)->Unit,
    private val fenceRequested:(FenceMenu)->Unit,
    private val milestonesRequested:(List<MilestoneOption>,Int)->Unit,
    private val neighborRequested:(NeighborMenu)->Unit,
    private val chestRequested:(ChestMenu)->Unit,
    private val styleRequested:(List<HomeStyleOption>)->Unit,
    private val rugRequested:(RugPoseMenu)->Unit,
    private val tableRequested:(TablePoseMenu)->Unit,
    private val seatRequested:(SeatPoseMenu)->Unit,
    private val backupMenuRequested:()->Unit,
    private val atlasRequested:(AtlasSnapshot)->Unit,
    private val natureRequested:(FieldGuideSnapshot)->Unit,
    private val exportRequested:(ByteArray)->Unit,
    private val importReviewed:(ImportReview)->Unit,
    private val hudChanged:(String)->Unit,
):GLSurfaceView.Renderer {
    private var island:IslandSession?=null
    private val save=AtomicFile(File(context.filesDir,"driftwillow-island.hex"))
    private var retainDamagedSave=false
    private var backupActive=false
    private val recovery=AtomicFile(File(context.filesDir,"driftwillow-before-import.hex"))
    private var width=1
    private var height=1
    private var program=0
    private var cameraLocation=-1
    private var vao=0
    private val vbos=IntArray(2)
    private val bytes=IntArray(2)
    private val meshInfo=LongArray(5)
    private val camera=FloatArray(35)
    private val frame=LongArray(IslandFrame.SIZE)
    private val buttonResult=IntArray(15)
    private val clock=IntArray(IslandClock.SIZE)
    private val planner=DrawPlanner()
    private val staging=arrayOfNulls<ByteBuffer>(2)
    private var view=0
    private var previous=0L
    private var civilMinute:LocalDateTime?=null
    private var lastCivilCheck=0L
    private var dx=0
    private var dz=0
    private var running=false
    private var paused=false
    private var modal=false
    private var graphicsFailed=false
    private var shownCoins=Long.MIN_VALUE
    private var shownPockets=Long.MIN_VALUE
    private var shownCapacity=Long.MIN_VALUE
    private var shownMinute:LocalDateTime?=null
    private val mailFields=IntArray(18)
    private var unreadMail=0
    private var shownMail=-1
    private var lastHint:Int?=null

    private fun glShader(type:Int,asset:String):Int{
        val source=context.assets.open(asset).bufferedReader().use{it.readText()}
        val shader=GLES30.glCreateShader(type)
        GLES30.glShaderSource(shader,source);GLES30.glCompileShader(shader)
        val okay=IntArray(1);GLES30.glGetShaderiv(shader,GLES30.GL_COMPILE_STATUS,okay,0)
        if(okay[0]==0){val log=GLES30.glGetShaderInfoLog(shader);GLES30.glDeleteShader(shader);error("Island shader: $log")}
        return shader
    }

    override fun onSurfaceCreated(gl:GL10?,config:EGLConfig?){
        graphicsFailed=false
        try{initialize()}catch(failure:Exception){
            graphicsFailed=true;paused=true;resetInput();notify("Couldn't start the native graphics surface.")
        }
    }
    private fun initialize(){
        if(island==null){
            val s=checkNotNull(IslandSession.open(42))
            island=s
            val file=save.baseFile
            if(file.exists() || File(file.path+".bak").exists() || File(file.path+".new").exists()){
                val data=runCatching{
                    save.openRead().use{PortableBackup.read(it)}
                }.getOrNull()
                if(data==null || !s.restore(data)){retainDamagedSave=true;notify("Existing island save unreadable; retained without overwriting.")}
            }
        }
        val vertex=glShader(GLES30.GL_VERTEX_SHADER,"island.vert")
        val fragment=glShader(GLES30.GL_FRAGMENT_SHADER,"island.frag")
        program=GLES30.glCreateProgram()
        GLES30.glAttachShader(program,vertex);GLES30.glAttachShader(program,fragment)
        GLES30.glLinkProgram(program)
        val okay=IntArray(1);GLES30.glGetProgramiv(program,GLES30.GL_LINK_STATUS,okay,0)
        GLES30.glDeleteShader(vertex);GLES30.glDeleteShader(fragment)
        check(okay[0]!=0){GLES30.glGetProgramInfoLog(program)}
        cameraLocation=GLES30.glGetUniformLocation(program,"camera[0]")
        check(cameraLocation>=0)
        val name=IntArray(1);GLES30.glGenVertexArrays(1,name,0);vao=name[0]
        GLES30.glBindVertexArray(vao)
        GLES30.glEnableVertexAttribArray(0);GLES30.glEnableVertexAttribArray(1)
        GLES30.glGenBuffers(2,vbos,0)
        GLES30.glEnable(GLES30.GL_DEPTH_TEST)
        GLES30.glDepthFunc(GLES30.GL_LESS)
        planner.invalidate()
        previous=0L
        val s=checkNotNull(island)
        check(s.resetDriver())
        check(s.controls(0,buttonResult))
        syncClock()
        val info=LongArray(4);check(s.prepareGeometry(info))
        meshInfo[0]=info[0];meshInfo[1]=info[1];meshInfo[2]=info[2];meshInfo[3]=info[3];meshInfo[4]=3
        uploadChanged(s,3)
        requestDraw()
    }
    override fun onSurfaceChanged(gl:GL10?,w:Int,h:Int){
        width=w.coerceAtLeast(1);height=h.coerceAtLeast(1)
        GLES30.glViewport(0,0,width,height);planner.invalidate()
        requestDraw()
    }
    private fun refreshMailBadge(){
        if(island?.fillMailReview(mailFields)==true)unreadMail=mailFields[2]
    }
    private fun syncClock(){
        val now=LocalDateTime.now().withSecond(0).withNano(0)
        if(now!=civilMinute){
            if(island?.observeLocalClock(clock,now)==true){civilMinute=now;refreshMailBadge()}
        }
    }
    private fun reportHud(s:IslandSession){
        if(!s.fillFrame(frame))return
        val hint=s.contextHint
        if(hint!=lastHint){
            lastHint=hint
            if(hint==19)notify("A fish is biting! Interact now.")
        }
        val coins=frame[IslandFrame.COINS];val pockets=frame[IslandFrame.POCKETS];val capacity=frame[IslandFrame.CAPACITY]
        if(coins==shownCoins&&pockets==shownPockets&&capacity==shownCapacity&&civilMinute==shownMinute&&unreadMail==shownMail)return
        shownCoins=coins;shownPockets=pockets;shownCapacity=capacity;shownMinute=civilMinute;shownMail=unreadMail
        val time=civilMinute?.let{String.format(java.util.Locale.ROOT,"%02d:%02d",it.hour,it.minute)}?:"--:--"
        hudChanged("$time   •   Coins $coins   •   Pockets $pockets/$capacity   •   Mail $unreadMail")
    }
    private fun uploadChanged(s:IslandSession,flags:Int){
        for(i in 0..1){
            if((flags and (1 shl i))==0)continue
            val count=meshInfo[i+1].toInt()
            check(count>0 && count%24==0 && meshInfo[3]==24L)
            val buffer=staging[i]?.takeIf{it.capacity()>=count}
                ?:ByteBuffer.allocateDirect(count).order(ByteOrder.nativeOrder()).also{staging[i]=it}
            buffer.clear();check(s.fillGeometry(meshInfo[0],i+1,buffer));buffer.limit(count)
            GLES30.glBindBuffer(GLES30.GL_ARRAY_BUFFER,vbos[i])
            GLES30.glBufferData(GLES30.GL_ARRAY_BUFFER,count,buffer,GLES30.GL_STATIC_DRAW)
            bytes[i]=count
        }
    }
    private fun refreshVisual(s:IslandSession):Boolean{
        check(s.refreshGeometry(meshInfo))
        val flags=meshInfo[4].toInt()
        if(flags!=0) uploadChanged(s,flags)
        check(s.fillCamera(view,width,height,camera))
        reportHud(s)
        return planner.needsDraw(camera,flags.toLong(),width,height)
    }
    /** Called by a reused runnable from the activity's choreographer; no GPU draw if unchanged. */
    fun advance(now:Long){
        if(graphicsFailed)return
        val s=island?:return
        if(lastCivilCheck==0L || now-lastCivilCheck>=1_000_000_000L || now<lastCivilCheck){
            syncClock();lastCivilCheck=now
        }
        val elapsed=if(previous==0L||now<previous)0L else now-previous
        previous=now
        if(!paused&&!modal){check(s.drive(elapsed,dx,dz,running)!=null)}
        try{if(refreshVisual(s))requestDraw()}catch(failure:Exception){graphicsFailed=true;paused=true;resetInput();notify("Native rendering stopped. Reopen the island to retry.")}
    }
    fun profile(value:Int){
        if(island?.setControlProfile(value)==true){resetInput();island?.controls(0,buttonResult)}
    }
    fun motion(x:Int,z:Int){dx=x.coerceIn(-100,100);dz=z.coerceIn(-100,100)}
    fun analog(x:Float,z:Float){
        val s=island?:return
        motion(s.axis(x),s.axis(z))
    }
    fun buttons(mask:Int){
        if(graphicsFailed)return
        val s=island?:return
        if(modal)return
        // When paused, only the pause/resume edge may reach authoritative gameplay.
        check(s.controls(if(paused) mask and 128 else mask,buttonResult))
        if(buttonResult[4]!=0){
            paused=!paused;resetInput();notify(if(paused)"Paused" else "Island resumed")
        }
        if(!paused&&!modal){
            running=buttonResult[1]!=0
            if(buttonResult[2]!=0){
                modal=true;resetInput();val items=IntArray(34)
                check(s.fillSnackReview(items));pocketsRequested(items)
            }
            if(buttonResult[3]!=0)view=(view+1)%3
            if(buttonResult[7]!=0){
                notify(IslandFeedback.context(buttonResult[8]!=0,buttonResult[9],buttonResult[10]))
                if(buttonResult[8]==0&&(buttonResult[9]==7||buttonResult[9]==8)&&buttonResult[10]!=0){
                    val menu=IslandMenus.neighbor(s)
                    if(menu!=null){modal=true;resetInput();neighborRequested(menu)}
                }
                else if(buttonResult[8]==0&&buttonResult[9]==4&&buttonResult[10]==5){
                    requestNature()
                }
                else if(buttonResult[8]==0&&buttonResult[9]==4&&buttonResult[10]==6){
                    val menu=IslandMenus.chest(s)
                    if(menu!=null){modal=true;resetInput();chestRequested(menu)}
                }
            }
            if(buttonResult[5]!=0)notify(IslandFeedback.pickup(buttonResult[6]))
            if(buttonResult[11]!=0)notify(IslandFeedback.netCatch(buttonResult[12]))
            if(buttonResult[13]!=0)notify(IslandFeedback.tool(buttonResult[14]))
        }
        try{if(refreshVisual(s))requestDraw()}catch(failure:Exception){graphicsFailed=true;paused=true;resetInput();notify("Native rendering stopped. Reopen the island to retry.")}
    }
    fun requestAtlas(){
        if(modal||graphicsFailed)return
        val s=island?:return
        val atlas=AtlasPresentation.review(s)?:return
        modal=true;resetInput();atlasRequested(atlas)
    }
    fun requestBackup(){
        if(modal||graphicsFailed||island==null)return
        modal=true;backupActive=true;resetInput();backupMenuRequested()
    }
    fun requestBackupExport(){
        if(!backupActive)return
        val bytes=island?.snapshot()
        if(bytes==null){closeModal();notify("No island available to export.");return}
        exportRequested(bytes)
    }
    fun requestRecovery(){
        if(!backupActive)return
        val bytes=runCatching{recovery.openRead().use{PortableBackup.read(it)}}.getOrNull()
        if(bytes==null){closeModal();notify("No valid previous-island backup available.");return}
        reviewBackup(bytes)
    }
    fun reviewBackup(bytes:ByteArray){
        if(!backupActive){notify("Backup request expired. Reopen Backup.");return}
        val s=island?:run{closeModal();return}
        if(retainDamagedSave){
            closeModal();notify("Existing damaged save was preserved. Import is blocked until it is recovered separately.");return
        }
        val review=LongArray(IslandBackup.SIZE)
        val baseline=s.snapshot()
        if(baseline==null||!s.inspectBackup(bytes,review)){
            closeModal();notify("Invalid or unsupported backup. Current island unchanged.");return
        }
        importReviewed(ImportReview(bytes,baseline,review))
    }
    fun commitBackup(review:ImportReview){
        if(!backupActive)return
        val s=island?:run{closeModal();return}
        if(retainDamagedSave||graphicsFailed){closeModal();notify("Import unavailable; original saved island retained.");return}
        val current=s.snapshot()
        if(current==null||!current.contentEquals(review.baseline)){
            closeModal();notify("Island changed while reviewing. Reopen Backup.");return
        }
        if(!writeAtomic(recovery,review.baseline)){
            closeModal();notify("Could not preserve the previous island. Import canceled.");return
        }
        val result=s.restoreReviewed(review.proposal,review.baseline)
        if(result!=1){
            closeModal();notify("Backup not applied. Current island unchanged.");return
        }
        val imported=s.snapshot()
        if(imported==null||!writeAtomic(save,imported)){
            s.restore(review.baseline)
            writeAtomic(save,review.baseline)
            notify("Could not save imported island. Previous island restored; recovery copy retained.")
        }else{
            notify("Island imported. Previous island retained in Backup.")
        }
        civilMinute=null;lastCivilCheck=0;planner.invalidate()
        finishMenu(s)
    }
    fun commitChest(row:ChestRow,count:Int,deposit:Boolean){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Transfer canceled. Reopen the chest when ready.");return}
        val s=island?:return
        val result=s.storageTransferReviewed(row.kind,count,deposit,row.expected)?:0
        notify(if(result==1)(if(deposit)"Stored " else "Withdrew ")+count+" × "+IslandFeedback.itemName(row.kind)+"." else IslandFeedback.storageResult(result))
        finishMenu(s)
    }
    fun commitNeighbor(menu:NeighborMenu,option:NeighborOption){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Conversation paused. Speak to your neighbor again.");return}
        val s=island?:return
        if(!option.ready){closeModal();return}
        if(option.errand){
            val result=s.errandReviewed(menu.day,menu.errand,menu.kind)?:0
            if(result==1)saveIsland()
            notify(when(result){
                1->if(menu.errand==1)"Errand accepted. Return with the requested item." else "Delivered! Earned "+menu.reward+" coins."
                3->"You don't have the requested item."
                else->"The errand changed. Speak to Mira again."
            })
        }else{
            val result=s.giftReviewed(menu.who,menu.day,option.item)?:0
            if(result==1)saveIsland()
            notify(if(result==1)IslandFeedback.neighborName(menu.who)+" accepted your gift." else IslandFeedback.giftStatus(result))
        }
        finishMenu(s)
    }
    fun requestFence(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        val menu=FenceMenu.from(s)
        if(menu==null){notify("Buy a fence kit and face outdoor grass with hands free.");return}
        modal=true;resetInput();fenceRequested(menu)
    }
    fun commitFence(menu:FenceMenu,design:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Fence arrangement canceled.");return}
        val s=island?:return
        val result=if(menu.canApply(design))s.changeFence(menu.target,menu.expected,design)?:0 else 0
        notify(when(result){1->"Cedar fence placed.";2->"Cedar fence lifted to stock.";3->"Tile blocked.";4->"No free segments.";5->"Target changed. Review again.";6->"Would disconnect reachable land.";else->"Fence unavailable."})
        finishMenu(s)
    }
    fun requestFlourishing(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        val menu=FlourishingMenu.from(s)?:return
        modal=true;resetInput();flourishingRequested(menu)
    }
    fun requestAppearance(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        val menu=AppearanceMenu.from(s)?:return
        modal=true;resetInput();appearanceRequested(menu)
    }
    fun commitAppearance(menu:AppearanceMenu,desired:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Appearance selection canceled.");return}
        val s=island?:return
        val result=s.changeAppearance(menu.code,desired)?:0
        notify(when(result){1->"Explorer appearance updated.";2->"Visit home to change appearance.";3->"Invalid appearance.";4->"Appearance changed. Review again.";5->"Already selected.";else->"Appearance unavailable."})
        if(result==1)saveIsland()
        finishMenu(s)
    }
    fun requestCatchDay(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        syncClock()
        val menu=CatchDayMenu.from(s)?:return
        modal=true;resetInput();catchDayRequested(menu)
    }
    fun commitCatchDay(menu:CatchDayMenu){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Catch Day review canceled.");return}
        val s=island?:return;syncClock()
        val code=if(menu.canClaim())s.claimCatchDay(menu.day)?:0 else 4
        notify(when(code){1->"120 island coins and a pennant earned!";2->"Land three fish first.";3->"Already claimed.";4->"Review changed. Return to the pier.";else->"Catch Day is closed."})
        if(code==1)saveIsland()
        val updated=CatchDayMenu.from(s)
        if(updated==null){finishMenu(s);return}
        reportHud(s);catchDayRequested(updated)
    }
    fun requestTrail(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        syncClock()
        val menu=TrailMenu.from(s)?:return
        modal=true;resetInput();trailRequested(menu)
    }
    fun commitTrail(menu:TrailMenu){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Trail review canceled.");return}
        val s=island?:return
        syncClock()
        val code=if(menu.canStamp())s.stampTrail(menu.day,menu.station)?:0 else 4
        notify(when(code){1->"Shore stamped.";2->"Trail complete! Seasonal keepsake recorded.";3->"Already stamped.";4->"Trail or station changed. Review again.";else->"Trail closed."})
        if(code==1||code==2)saveIsland()
        val updated=TrailMenu.from(s)
        if(updated==null){finishMenu(s);return}
        reportHud(s);trailRequested(updated)
    }
    fun requestMail(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        syncClock()
        val menu=MailMenu.from(s)?:return
        if(!menu.available){notify("Face the cottage counter to check island mail.");return}
        modal=true;resetInput();mailRequested(menu)
    }
    fun commitMail(day:Int,kind:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Mail review canceled.");return}
        val s=island?:return
        syncClock()
        val code=s.readMail(day,kind)?:0
        notify(when(code){1->"Postcard marked as read.";2->"Face the cottage counter.";3->"The postcard changed. Review again.";4->"Already read.";else->"Mail unavailable."})
        if(code==1)saveIsland()
        refreshMailBadge()
        val updated=MailMenu.from(s)
        if(updated==null||!updated.available){finishMenu(s);return}
        reportHud(s);mailRequested(updated)
    }
    fun requestNature(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        syncClock()
        val menu=NatureMenu.from(s)?:return
        modal=true;resetInput();natureMenuRequested(menu)
    }
    fun requestCare(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        val menu=CareMenu.from(s)?:return
        modal=true;resetInput();careRequested(menu)
    }
    fun commitCare(menu:CareMenu){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Daily care canceled.");return}
        val s=island?:return
        val result=if(menu.ready())s.claimCareReward(menu.day)?:0 else 0
        notify(when(result){1->"Daily island care: 40 coins earned.";3->"Today's reward already claimed.";4->"The island day changed. Review again.";else->"Finish today's three goals first."})
        finishMenu(s)
    }
    fun requestRoof(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        val menu=RoofMenu.from(s)
        if(menu==null){notify("Face your expanded cottage to change the roof finish.");return}
        modal=true;resetInput();roofRequested(menu)
    }
    fun commitRoof(menu:RoofMenu,design:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Roof selection canceled.");return}
        val s=island?:return
        val result=if(menu.canApply(design))s.changeRoofFinish(menu.expected,design)?:0 else 0
        notify(when(result){1->RoofMenu.names[design]+" cottage roof applied.";3->"Roof changed. Review again.";else->"Roof finish unavailable."})
        finishMenu(s)
    }
    fun requestCultivar(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        val menu=CultivarMenu.from(s)
        if(menu==null){notify("Face an empty garden bed with hands free.");return}
        modal=true;resetInput();cultivarRequested(menu)
    }
    fun commitCultivar(menu:CultivarMenu,design:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Seed selection canceled.");return}
        val s=island?:return
        val result=s.plantCultivar(menu.x,menu.z,design)?:0
        notify(when(result){1->CultivarMenu.names.getOrElse(design){"Dawnbell"}+" dawnbell planted. Water the sprout.";4->"Discover this hybrid first.";5->"The garden target changed. Reopen seed selection.";else->"Seed planting unavailable."})
        finishMenu(s)
    }
    fun requestMarket(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        val menu=MarketMenu.from(s)?:return
        modal=true;resetInput();marketRequested(menu)
    }
    fun commitMarket(menu:MarketMenu,count:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Market review canceled.");return}
        val s=island?:return
        val result=s.marketTrade(menu.slot,menu.price,menu.held,menu.balance,count)?:0
        notify(when(result){1->(if(menu.side==1)"Purchased " else "Sold ")+count+" saltroot baskets.";2->"Quantity unavailable.";3->"Quote changed. Review again; nothing traded.";else->"Market closed."})
        finishMenu(s)
    }
    fun requestTrade(){
        val s=island?:return
        if(paused||modal||graphicsFailed||!s.fillFrame(frame))return
        val options=IslandMenus.trade(s)?:run{notify("Face the cottage counter to sell or donate finds.");return}
        modal=true;resetInput()
        tradeRequested(options,frame[IslandFrame.COINS])
    }
    fun commitTrade(option:TradeOption){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Selection canceled. Reopen trade when ready.");return}
        val s=island?:return
        if(option.result!=1){closeModal();return}
        if(option.donation){
            val result=s.donate(option.id)?:0
            notify(if(result==1)"One "+IslandFeedback.itemName(option.id)+" donated to the island collection." else IslandFeedback.donationResult(result))
        }else{
            val result=s.sellReviewed(option.id,option.quote)?:0
            notify(if(result==1)"Sale complete. Earned "+option.quote+" coins." else IslandFeedback.saleResult(result))
        }
        finishMenu(s)
    }
    fun requestNatureFromJournal(){
        val s=island?:return
        if(!modal||paused||graphicsFailed)return
        val guide=FieldGuidePresentation.review(s)
        if(guide==null){closeModal();notify("Field guide unavailable.");return}
        resetInput();natureRequested(guide)
    }
    fun requestMilestones(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        val options=IslandMenus.milestones(s)?:return
        modal=true;resetInput()
        milestonesRequested(options,s.islandStamps()?:0)
    }
    fun claimMilestone(id:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Selection canceled. Reopen journal when ready.");return}
        val s=island?:return
        val result=s.claimMilestone(id)?:0
        notify(when(result){1->"Island stamp earned: "+IslandFeedback.milestoneName(id)+".";2->"That stamp is already claimed.";else->"This milestone is still in progress."})
        finishMenu(s)
    }
    fun requestImprovements(){
        val s=island?:return
        if(paused||modal||graphicsFailed||!s.fillFrame(frame))return
        modal=true;resetInput()
        val style=IslandMenus.style(s)
        if(style!=null){styleRequested(style);return}
        val options=(0..12).map{ImprovementOption(it,s.improvementCost(it)?:0,s.improvementPreview(it)?:0)}
        improvementsRequested(options,frame[IslandFrame.COINS],s.islandStamps()?:0)
    }
    fun commitStyle(option:HomeStyleOption){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Style selection canceled.");return}
        val s=island?:return
        if(!option.ready){closeModal();return}
        if(option.kind==6){
            val plan=SeatPoseMenu.from(s)
            if(plan==null){closeModal();notify("Window seat arrangement unavailable. Stand up first.");return}
            seatRequested(plan);return
        }
        if(option.kind==5){
            val plan=TablePoseMenu.from(s)
            if(plan==null){closeModal();notify("Side table arrangement unavailable.");return}
            tableRequested(plan);return
        }
        if(option.kind==4){
            val menu=RugPoseMenu.from(s)
            if(menu==null){closeModal();notify("Rug arrangement unavailable.");return}
            rugRequested(menu);return
        }
        val result=if(option.kind==3)s.changeRug(option.expected,option.expected%3+1)?:0 else s.changeStyle(option.kind,option.expected)?:0
        if(result==1){
            val updated=IslandMenus.style(s)?.firstOrNull{it.kind==option.kind}
            notify(updated?.label ?: "Cottage style changed.")
        }else notify(if(option.kind==3)IslandFeedback.rugResult(result) else IslandFeedback.styleResult(result))
        finishMenu(s)
    }
    fun commitRugArrangement(menu:RugPoseMenu,candidate:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Rug arrangement canceled.");return}
        val s=island?:return
        val result=s.changeRugPose(menu.expected,candidate)?:0
        notify(when(result){1->if(candidate==1)"Rug stowed." else "Rug arrangement saved.";2->"Rug does not fit.";3->"Arrangement changed. Reopen to review.";else->"Rug arrangement unavailable."})
        finishMenu(s)
    }
    fun commitTableArrangement(menu:TablePoseMenu,candidate:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Side table arrangement canceled.");return}
        val s=island?:return
        val result=s.changeTable(menu.expected,candidate)?:0
        notify(when(result){1->if(candidate==1)"Side table stowed." else "Side table arrangement saved.";2->"Position blocks access.";3->"Arrangement changed. Reopen to review.";else->"Side table arrangement unavailable."})
        finishMenu(s)
    }
    fun commitSeatArrangement(menu:SeatPoseMenu,candidate:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Window seat arrangement canceled.");return}
        val s=island?:return
        val result=s.changeSeat(menu.expected,candidate)?:0
        notify(when(result){1->if(candidate==1)"Window seat stowed." else "Window seat arrangement saved.";2->"Footprint blocks access.";3->"Arrangement changed. Reopen to review.";else->"Window seat arrangement unavailable."})
        finishMenu(s)
    }
    fun purchaseImprovement(item:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Selection canceled. Reopen the menu when ready.");return}
        val s=island?:return
        val result=s.purchaseImprovement(item)?:0
        if(result==1)saveIsland()
        notify(if(result==1)IslandFeedback.improvementName(item)+" unlocked." else IslandFeedback.improvement(item,result))
        finishMenu(s)
    }
    fun requestLandscape(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        val state=s.landscapeState()?:return
        if((state and 1)==0){notify("Purchase a landscape permit at the cottage counter first.");return}
        modal=true;resetInput();landscapeRequested(state)
    }
    fun chooseLandscape(action:Int){
        if(!modal)return
        if(paused||graphicsFailed){closeModal();notify("Selection canceled. Reopen the menu when ready.");return}
        val s=island?:return
        if(action==0){
            val result=s.toggleLandscape()
            notify(when(result){1->"Landscape mode enabled. Interact to lay or remove paths.";2->"Landscape mode disabled.";else->"Landscape mode is unavailable indoors."})
        }else{
            notify(if(s.selectLandscapeMaterial(action)==1)IslandFeedback.landscapeMaterial(action)+" selected." else "Enable landscape mode before selecting a material.")
        }
        finishMenu(s)
    }
    private fun finishMenu(s:IslandSession){
        closeModal()
        if(!graphicsFailed)try{if(refreshVisual(s))requestDraw()}catch(failure:Exception){graphicsFailed=true;paused=true;resetInput();notify("Native rendering stopped. Reopen the island to retry.")}
    }
    fun requestRecipes(){
        val s=island?:return
        if(paused||modal||graphicsFailed)return
        modal=true;resetInput()
        val ids=intArrayOf(3,7,9,11,17,19)
        val codes=IntArray(ids.size){i->s.recipePreview(ids[i])?:0}
        recipesRequested(codes)
    }
    fun craft(recipe:Int){
        val s=island?:return
        val code=s.craftRecipe(recipe)?:0
        notify(if(code==1)"Crafted ${IslandFeedback.itemName(recipe).lowercase()}." else IslandFeedback.recipe(code))
        closeModal()
        if(!graphicsFailed)try{if(refreshVisual(s))requestDraw()}catch(failure:Exception){graphicsFailed=true;paused=true;resetInput();notify("Native rendering stopped. Reopen the island to retry.")}
    }
    fun requestToolRing(){
        if(paused||modal||graphicsFailed)return
        val s=island?:return
        val menu=ToolRingMenu.from(s)?:return
        modal=true;resetInput();toolsRequested(menu)
    }
    fun selectToolRing(expected:Int,desired:Int){
        if(paused||!modal)return
        val s=island?:return
        val code=s.chooseTool(expected,desired)?:0
        notify(when(code){1,2->listOf("Tools stowed.","Twig rod equipped.","Watering can equipped.","Twig shovel equipped.","Twig net equipped.","Stone axe equipped.").getOrElse(desired){"Tool unavailable."};3->"Craft this tool first.";4->"Tool selection changed. Review again.";else->"Choose tools outdoors."})
        closeModal()
        try{if(refreshVisual(s))requestDraw()}catch(failure:Exception){graphicsFailed=true;paused=true;resetInput();notify("Native rendering stopped. Reopen the island to retry.")}
    }
    fun eatPocket(index:Int,expected:Int,charges:Int){
        val s=island?:return
        val code=s.eatReviewed(index,expected,charges)?:0
        notify(when(code){1->"Enjoyed a sunpear! One landscaping charge earned.";3->"You already have three landscaping charges.";else->"Pocket selection changed. Reopen to review."})
        closeModal()
        try{if(refreshVisual(s))requestDraw()}catch(failure:Exception){graphicsFailed=true;paused=true;resetInput();notify("Native rendering stopped. Reopen the island to retry.")}
    }
    fun selectPocket(index:Int,expected:Int){
        val s=island?:return
        notify(IslandFeedback.pocket(expected and 65535,s.activatePocket(index,expected) ?: 0))
        modal=false;resetInput();s.controls(0,buttonResult)
        try{if(refreshVisual(s))requestDraw()}catch(failure:Exception){graphicsFailed=true;paused=true;resetInput();notify("Native rendering stopped. Reopen the island to retry.")}
    }
    fun closeModal(){modal=false;backupActive=false;resetInput();island?.controls(0,buttonResult)}
    fun resetInput(){
        dx=0;dz=0;running=false;previous=0;lastCivilCheck=0
        island?.resetDriver()
    }
    fun focusLost(){resetInput();if(!modal){paused=true;notify("Paused. Press Pause to resume.")}}
    fun suspend(){paused=true;resetInput();saveIsland()}
    fun resume(){resetInput();island?.controls(0,buttonResult);requestDraw()}
    private fun writeAtomic(target:AtomicFile,data:ByteArray):Boolean{
        if(data.isEmpty()||data.size>PortableBackup.MAX_BYTES)return false
        val stream=runCatching{target.startWrite()}.getOrNull()?:return false
        try{stream.write(data);target.finishWrite(stream)}
        catch(failure:Exception){target.failWrite(stream);return false}
        return runCatching{target.openRead().use{PortableBackup.read(it)?.contentEquals(data)==true}}.getOrDefault(false)
    }
    fun saveIsland(){
        if(retainDamagedSave)return
        val data=island?.snapshot()?:return
        if(!writeAtomic(save,data))notify("Island save failed; earlier save retained.")
    }
    fun release(){saveIsland();island?.close();island=null}
    override fun onDrawFrame(gl:GL10?){
        if(graphicsFailed)return
        try{drawIsland()}catch(failure:Exception){
            graphicsFailed=true;paused=true;resetInput();notify("The native graphics surface stopped. Reopen the island to retry.")
        }
    }
    private fun drawIsland(){
        val s=island?:return
        refreshVisual(s)
        GLES30.glClearColor(camera[0],camera[1],camera[2],1f)
        GLES30.glClear(GLES30.GL_COLOR_BUFFER_BIT or GLES30.GL_DEPTH_BUFFER_BIT)
        GLES30.glUseProgram(program);GLES30.glBindVertexArray(vao)
        for(i in 0..1){
            GLES30.glUniform4fv(cameraLocation,4,camera,3+16*i)
            GLES30.glBindBuffer(GLES30.GL_ARRAY_BUFFER,vbos[i])
            GLES30.glVertexAttribPointer(0,3,GLES30.GL_FLOAT,false,24,0)
            GLES30.glVertexAttribPointer(1,3,GLES30.GL_FLOAT,false,24,12)
            GLES30.glDrawArrays(GLES30.GL_TRIANGLES,0,bytes[i]/24)
        }
        check(GLES30.glGetError()==GLES30.GL_NO_ERROR)
        planner.didDraw(camera,width,height)
    }
}
