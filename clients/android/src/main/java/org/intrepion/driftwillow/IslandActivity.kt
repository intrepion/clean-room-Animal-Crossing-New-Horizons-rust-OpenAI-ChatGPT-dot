package org.intrepion.driftwillow

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.graphics.Color
import android.hardware.input.InputManager
import android.os.Handler
import android.os.Looper
import android.opengl.GLSurfaceView
import android.os.Bundle
import android.os.Build
import android.view.WindowInsets
import android.view.Choreographer
import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.abs

/** Original native touch/gamepad surface. Rust retains sole simulation ownership. */
class IslandActivity:Activity() {
    private lateinit var surface:GLSurfaceView
    private lateinit var renderer:IslandRenderer
    private lateinit var status:TextView
    private lateinit var hud:TextView
    private var active=false
    private var pendingExport:ByteArray?=null
    private val backupIo=java.util.concurrent.Executors.newSingleThreadExecutor()
    private companion object{
        const val EXPORT_BACKUP=7201
        const val IMPORT_BACKUP=7202
    }
    private var alive=true
    private var touchButtons=0
    private var padButtons=0
    private var padTilt=false
    private var directions=0
    private var stickX=0f
    private var stickZ=0f
    private var controllerNeedsNeutral=true
    private var profile=0
    private val pending=AtomicBoolean(false)
    private val inputManager:InputManager by lazy{checkNotNull(getSystemService(InputManager::class.java))}
    private val deviceListener=object:InputManager.InputDeviceListener{
        override fun onInputDeviceAdded(id:Int){controllerNeedsNeutral=true}
        override fun onInputDeviceChanged(id:Int){controllerNeedsNeutral=true;clearInput();surface.queueEvent{renderer.resetInput()}}
        override fun onInputDeviceRemoved(id:Int){clearInput();surface.queueEvent{renderer.resetInput()}}
    }
    private val advanceTask=Runnable {
        try { renderer.advance(System.nanoTime()) }
        finally { pending.set(false) }
    }
    private val callback=object:Choreographer.FrameCallback{
        override fun doFrame(time:Long){
            if(!active)return
            if(pending.compareAndSet(false,true))surface.queueEvent(advanceTask)
            Choreographer.getInstance().postFrameCallback(this)
        }
    }
    override fun onCreate(savedInstanceState:Bundle?){
        super.onCreate(savedInstanceState)
        val root=LinearLayout(this).apply {
            orientation=LinearLayout.VERTICAL
            setBackgroundColor(Color.rgb(29,49,45))
        }
        status=TextView(this).apply {
            text="Driftwillow";setTextColor(Color.rgb(240,236,207));textSize=18f
            setPadding(16,12,16,8)
        }
        val heading=LinearLayout(this).apply{orientation=LinearLayout.HORIZONTAL}
        heading.addView(status,LinearLayout.LayoutParams(0,-2,1f))
        val profiles=Button(this).apply{
            text="Switch controls";isAllCaps=false
            setOnClickListener{
                profile=1-profile;text=if(profile==0)"Switch controls" else "Xbox controls"
                clearInput();val selected=profile;surface.queueEvent{renderer.profile(selected)}
            }
        }
        heading.addView(profiles,LinearLayout.LayoutParams(-2,-2))
        root.addView(heading)
        hud=TextView(this).apply{setTextColor(Color.rgb(240,236,207));setPadding(16,0,16,4);textSize=13f}
        val hudRow=LinearLayout(this).apply{orientation=LinearLayout.HORIZONTAL}
        hudRow.addView(hud,LinearLayout.LayoutParams(0,-2,1f))
        hudRow.addView(Button(this).apply{text="Backup";isAllCaps=false;setOnClickListener{surface.queueEvent{renderer.requestBackup()}}},LinearLayout.LayoutParams(-2,-2))
        root.addView(hudRow,LinearLayout.LayoutParams(-1,-2))
        surface=GLSurfaceView(this).apply {
            setEGLContextClientVersion(3)
            setEGLConfigChooser(8,8,8,8,24,0)
            preserveEGLContextOnPause=true
            isFocusable=true;isFocusableInTouchMode=true
        }
        renderer=IslandRenderer(applicationContext,{surface.requestRender()},{message->
            runOnUiThread{if(alive)status.text=message}
        },{items->runOnUiThread{if(alive)showPockets(items)}},
            {codes->runOnUiThread{if(alive)showRecipes(codes)}},
            {options,coins,stamps->runOnUiThread{if(alive)showImprovements(options,coins,stamps)}},
            {state->runOnUiThread{if(alive)showLandscape(state)}},
            {options,coins->runOnUiThread{if(alive)showTrade(options,coins)}},
            {options,stamps->runOnUiThread{if(alive)showMilestones(options,stamps)}},
            {menu->runOnUiThread{if(alive)showNeighbor(menu)}},
            {menu->runOnUiThread{if(alive)showChest(menu)}},
            {options->runOnUiThread{if(alive)showStyle(options)}},
            {runOnUiThread{if(alive)showBackupMenu()}},
            {bytes->runOnUiThread{if(alive)launchExport(bytes)}},
            {review->runOnUiThread{if(alive)showImportReview(review)}},
            {text->runOnUiThread{if(alive)hud.text=text}})
        surface.setRenderer(renderer);surface.renderMode=GLSurfaceView.RENDERMODE_WHEN_DIRTY
        root.addView(surface,LinearLayout.LayoutParams(-1,0,1f))
        val movement=LinearLayout(this).apply{orientation=LinearLayout.HORIZONTAL}
        for((label,bit) in listOf("←" to 2,"↑" to 1,"↓" to 4,"→" to 8)){
            val b=holdButton(label){held->
                directions=if(held) directions or bit else directions and bit.inv()
                pushMotion()
            }
            movement.addView(b,LinearLayout.LayoutParams(0,-2,1f))
        }
        root.addView(movement)
        val actions=LinearLayout(this).apply{orientation=LinearLayout.HORIZONTAL}
        for((label,logical) in listOf("Interact" to 0,"Run" to 1,"Pick up" to 2,"Pockets" to 3)){
            actions.addView(holdButton(label){held->
                val bit=when(logical){0->if(profile==0)2 else 1;1->if(profile==0)1 else 2;2->if(profile==0)4 else 8;else->if(profile==0)8 else 4}
                touchBit(bit,held)
            },LinearLayout.LayoutParams(0,-2,1f))
        }
        root.addView(actions)
        val utilities=LinearLayout(this).apply{orientation=LinearLayout.HORIZONTAL}
        for((label,bit) in listOf("Tool ◀" to 16,"Tool ▶" to 32,"Camera" to 64,"Pause" to 128)){
            utilities.addView(holdButton(label){held->touchBit(bit,held)},LinearLayout.LayoutParams(0,-2,1f))
        }
        root.addView(utilities)
        val menus=LinearLayout(this).apply{orientation=LinearLayout.HORIZONTAL}
        for((title,request) in listOf<Pair<String,()->Unit>>("Craft" to {renderer.requestRecipes()},"Home" to {renderer.requestImprovements()},"Paths" to {renderer.requestLandscape()},"Trade" to {renderer.requestTrade()},"Journal" to {renderer.requestMilestones()})){
            menus.addView(Button(this).apply{text=title;isAllCaps=false;minWidth=0;minimumWidth=0;setPadding(4,0,4,0);textSize=12f;setOnClickListener{surface.queueEvent{request()}}},LinearLayout.LayoutParams(0,-2,1f))
        }
        root.addView(menus)
        if(Build.VERSION.SDK_INT>=30){
            window.setDecorFitsSystemWindows(false)
            root.setOnApplyWindowInsetsListener{view,insets->
                val bars=insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
                view.setPadding(bars.left,bars.top,bars.right,bars.bottom)
                insets
            }
        }
        setContentView(root)
        root.requestApplyInsets()
    }

    /** Ordinary touch holds and accessibility clicks both deliver a fresh press and release. */
    private fun holdButton(label:String,held:(Boolean)->Unit):Button {
        var touchHandled=false
        val button=Button(this).apply{text=label;isAllCaps=false}
        button.setOnClickListener{
            if(!touchHandled&&active){
                held(true);button.postDelayed({if(active)held(false)},90)
            }
        }
        button.setOnTouchListener{v,event->
            when(event.actionMasked){
                MotionEvent.ACTION_DOWN->{touchHandled=true;v.isPressed=true;held(true);true}
                MotionEvent.ACTION_UP->{held(false);v.isPressed=false;v.performClick();touchHandled=false;true}
                MotionEvent.ACTION_CANCEL->{held(false);touchHandled=false;v.isPressed=false;true}
                else->true
            }
        }
        return button
    }
    private fun touchBit(bit:Int,held:Boolean){
        touchButtons=if(held) touchButtons or bit else touchButtons and bit.inv()
        pushButtons()
    }
    private fun pushButtons(){
        if(!active)return
        val mask=touchButtons or (if(controllerNeedsNeutral)0 else padButtons or (if(padTilt)64 else 0))
        surface.queueEvent{renderer.buttons(mask)}
    }
    private fun pushMotion(){
        if(!active)return
        val tx=(if(directions and 8 != 0)100 else 0)-(if(directions and 2 != 0)100 else 0)
        val tz=(if(directions and 4 != 0)100 else 0)-(if(directions and 1 != 0)100 else 0)
        val x=stickX;val z=stickZ
        val useStick=directions==0&&!controllerNeedsNeutral
        surface.queueEvent{if(useStick)renderer.analog(x,z)else renderer.motion(tx,tz)}
    }
    private fun maybeRearm(){
        if(controllerNeedsNeutral&&padButtons==0&&!padTilt&&abs(stickX)<=0.15f&&abs(stickZ)<=0.15f)controllerNeedsNeutral=false
    }
    private fun keyBit(code:Int):Int=when(code){
        KeyEvent.KEYCODE_BUTTON_A->1; KeyEvent.KEYCODE_BUTTON_B->2
        KeyEvent.KEYCODE_BUTTON_X->4; KeyEvent.KEYCODE_BUTTON_Y->8
        KeyEvent.KEYCODE_DPAD_LEFT->16; KeyEvent.KEYCODE_DPAD_RIGHT->32
        KeyEvent.KEYCODE_BUTTON_R1->64; KeyEvent.KEYCODE_BUTTON_START->128
        else->0
    }
    override fun dispatchKeyEvent(event:KeyEvent):Boolean{
        if(event.isFromSource(InputDevice.SOURCE_GAMEPAD)){
            val bit=keyBit(event.keyCode)
            if(bit!=0){
                if(event.action==KeyEvent.ACTION_DOWN){
                    if(event.repeatCount>0&&(padButtons and bit)==0)controllerNeedsNeutral=true
                    padButtons=padButtons or bit
                }
                if(event.action==KeyEvent.ACTION_UP)padButtons=padButtons and bit.inv()
                maybeRearm();pushButtons();return true
            }
        }
        return super.dispatchKeyEvent(event)
    }
    override fun onGenericMotionEvent(event:MotionEvent):Boolean{
        if(event.isFromSource(InputDevice.SOURCE_JOYSTICK)&&event.action==MotionEvent.ACTION_MOVE){
            stickX=event.getAxisValue(MotionEvent.AXIS_X);stickZ=event.getAxisValue(MotionEvent.AXIS_Y)
            if(!stickX.isFinite())stickX=0f
            if(!stickZ.isFinite())stickZ=0f
            val wasTilt=padTilt;val wasRearm=controllerNeedsNeutral
            val rz=event.getAxisValue(MotionEvent.AXIS_RZ);val ry=event.getAxisValue(MotionEvent.AXIS_RY)
            padTilt=(rz.isFinite()&&abs(rz)>0.65f)||(ry.isFinite()&&abs(ry)>0.65f)
            maybeRearm()
            if(padTilt!=wasTilt||controllerNeedsNeutral!=wasRearm)pushButtons()
            pushMotion();return true
        }
        return super.onGenericMotionEvent(event)
    }
    private fun showBackupMenu(){
        val labels=arrayOf("Export portable island","Import portable island","Review previous island")
        AlertDialog.Builder(this).setTitle("Island backup").setItems(labels){_,choice->
            when(choice){
                0->surface.queueEvent{renderer.requestBackupExport()}
                1->launchImport()
                2->surface.queueEvent{renderer.requestRecovery()}
            }
        }.setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun closeBackup(message:String){
        status.text=message
        surface.queueEvent{renderer.closeModal()}
    }
    @Suppress("DEPRECATION")
    private fun launchExport(bytes:ByteArray){
        pendingExport=bytes
        val intent=Intent(Intent.ACTION_CREATE_DOCUMENT).apply{
            addCategory(Intent.CATEGORY_OPENABLE);type="text/plain";putExtra(Intent.EXTRA_TITLE,"driftwillow-island.hex")
        }
        try{startActivityForResult(intent,EXPORT_BACKUP)}
        catch(failure:Exception){pendingExport=null;closeBackup("No document picker available. Island unchanged.")}
    }
    @Suppress("DEPRECATION")
    private fun launchImport(){
        val intent=Intent(Intent.ACTION_OPEN_DOCUMENT).apply{addCategory(Intent.CATEGORY_OPENABLE);type="*/*"}
        try{startActivityForResult(intent,IMPORT_BACKUP)}
        catch(failure:Exception){closeBackup("No document picker available. Island unchanged.")}
    }
    @Suppress("DEPRECATION")
    override fun onActivityResult(requestCode:Int,resultCode:Int,data:Intent?){
        super.onActivityResult(requestCode,resultCode,data)
        if(requestCode!=EXPORT_BACKUP&&requestCode!=IMPORT_BACKUP)return
        val uri=data?.data
        if(resultCode!=RESULT_OK||uri==null){pendingExport=null;closeBackup("Backup canceled.");return}
        if(requestCode==EXPORT_BACKUP){
            val bytes=pendingExport;pendingExport=null
            if(bytes==null){closeBackup("Export request expired. Reopen Backup.");return}
            backupIo.execute{
                val saved=runCatching{contentResolver.openOutputStream(uri,"w")?.use{it.write(bytes)}!=null}.getOrDefault(false)
                runOnUiThread{if(alive)closeBackup(if(saved)"Portable island exported." else "Could not write the selected backup.")}
            }
        }else{
            backupIo.execute{
                val bytes=runCatching{contentResolver.openInputStream(uri)?.use{PortableBackup.read(it)}}.getOrNull()
                runOnUiThread{if(alive){
                    if(bytes==null)closeBackup("Backup unreadable or oversized. Island unchanged.")
                    else surface.queueEvent{renderer.reviewBackup(bytes)}
                }}
            }
        }
    }
    private fun showImportReview(review:ImportReview){
        AlertDialog.Builder(this).setTitle("Replace current island?")
            .setMessage(PortableBackup.description(review.details)+"\n\nYour current island will be saved to the previous-island recovery slot, replacing that slot if it exists.")
            .setPositiveButton("Replace island"){_,_->surface.queueEvent{renderer.commitBackup(review)}}
            .setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showStyle(options:List<HomeStyleOption>){
        val labels=options.map{it.label}.toTypedArray()
        AlertDialog.Builder(this).setTitle("Cottage style").setItems(labels){_,index->
            val option=options[index]
            if(option.ready)surface.queueEvent{renderer.commitStyle(option)}
            else{
                status.text=if(option.kind==0)"Step clear of the new furniture first." else "Unlock this improvement at the cottage counter."
                surface.queueEvent{renderer.closeModal()}
            }
        }.setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showChest(menu:ChestMenu){
        val labels=menu.rows.map{row->IslandFeedback.itemName(row.kind)+" — Held "+row.held+" • Stored "+row.stored}.toTypedArray()
        AlertDialog.Builder(this).setTitle("Home chest • "+menu.total+"/100").setItems(labels){_,index->
            val row=menu.rows[index]
            val depositMax=minOf(row.held,100-menu.total)
            val withdrawMax=row.stored
            val choices=listOfNotNull(if(depositMax>0)true else null,if(withdrawMax>0)false else null)
            if(choices.isEmpty()){
                status.text=if(menu.total==100&&row.held>0)"The chest is full." else "Nothing to transfer."
                surface.queueEvent{renderer.closeModal()}
            }else{
                AlertDialog.Builder(this).setTitle(IslandFeedback.itemName(row.kind))
                    .setItems(choices.map{if(it)"Deposit" else "Withdraw"}.toTypedArray()){_,selection->
                        val deposit=choices[selection]
                        val max=if(deposit)depositMax else withdrawMax
                        val amount=android.widget.NumberPicker(this).apply{minValue=1;maxValue=max;value=1;wrapSelectorWheel=false}
                        AlertDialog.Builder(this).setTitle(if(deposit)"Deposit quantity" else "Withdraw quantity")
                            .setMessage(IslandFeedback.itemName(row.kind)).setView(amount)
                            .setPositiveButton("Transfer"){_,_->val count=amount.value;surface.queueEvent{renderer.commitChest(row,count,deposit)}}
                            .setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
                            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
                    }.setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
                    .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
            }
        }.setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showNeighbor(menu:NeighborMenu){
        val labels=menu.options.map{it.label}.toTypedArray()
        val content=LinearLayout(this).apply{
            orientation=LinearLayout.VERTICAL
            setPadding(24,12,24,8)
            addView(TextView(this@IslandActivity).apply{text=IslandFeedback.neighborLine(menu.who,menu.line);textSize=18f})
            addView(TextView(this@IslandActivity).apply{text="Friendship "+menu.friendship+"/100";textSize=14f})
        }
        AlertDialog.Builder(this).setTitle(IslandFeedback.neighborName(menu.who)).setView(content)
            .setItems(labels){_,index->
                val option=menu.options[index]
                if(!option.ready){status.text=option.label;surface.queueEvent{renderer.closeModal()}}
                else{
                    AlertDialog.Builder(this).setTitle(if(option.errand)"Review errand" else "Offer gift")
                        .setMessage(option.label+"?")
                        .setPositiveButton("Confirm"){_,_->surface.queueEvent{renderer.commitNeighbor(menu,option)}}
                        .setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
                        .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
                }
            }.setNegativeButton("Goodbye"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showTrade(options:List<TradeOption>,coins:Long){
        val labels=options.map{option->
            if(option.donation)"Donate "+IslandFeedback.itemName(option.id)+" — "+IslandFeedback.donationResult(option.result)
            else "Sell "+IslandFeedback.saleName(option.id)+" — "+if(option.quote>0)option.quote.toString()+" coins (all retained)" else "None retained"
        }.toTypedArray()
        AlertDialog.Builder(this).setTitle("Cottage counter • $coins coins").setItems(labels){_,index->
            val option=options[index]
            if(option.result!=1){
                status.text=if(option.donation)IslandFeedback.donationResult(option.result) else "No retained finds of this kind."
                surface.queueEvent{renderer.closeModal()}
            }else{
                val message=if(option.donation)"Donate one "+IslandFeedback.itemName(option.id)+" to the collection? No coin reward."
                    else "Sell all retained "+IslandFeedback.saleName(option.id).lowercase()+" for "+option.quote+" coins?"
                AlertDialog.Builder(this).setTitle("Review transaction").setMessage(message)
                    .setPositiveButton("Confirm"){_,_->surface.queueEvent{renderer.commitTrade(option)}}
                    .setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
                    .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
            }
        }.setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showMilestones(options:List<MilestoneOption>,stamps:Int){
        val labels=options.map{option->IslandFeedback.milestoneName(option.id)+" — "+option.progress+"/"+option.goal+" — "+option.status}.toTypedArray()
        AlertDialog.Builder(this).setTitle("Island journal • $stamps stamps").setItems(labels){_,index->
            val option=options[index]
            if(option.ready)surface.queueEvent{renderer.claimMilestone(option.id)}
            else {status.text=option.status;surface.queueEvent{renderer.closeModal()}}
        }.setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showImprovements(options:List<ImprovementOption>,coins:Long,stamps:Int){
        val labels=options.map{option->
            IslandFeedback.improvementName(option.id)+" — "+IslandFeedback.improvementPrice(option.id,option.price)+" — "+IslandFeedback.improvement(option.id,option.result)
        }.toTypedArray()
        AlertDialog.Builder(this).setTitle("Island improvements • $coins coins • $stamps stamps")
            .setItems(labels){_,index->
                val option=options[index]
                if(option.result!=1){
                    status.text=IslandFeedback.improvement(option.id,option.result)
                    surface.queueEvent{renderer.closeModal()}
                }else{
                    AlertDialog.Builder(this).setTitle(IslandFeedback.improvementName(option.id))
                        .setMessage("Unlock for "+IslandFeedback.improvementPrice(option.id,option.price)+"?")
                        .setPositiveButton("Confirm"){_,_->surface.queueEvent{renderer.purchaseImprovement(option.id)}}
                        .setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
                        .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
                }
            }.setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showLandscape(state:Int){
        val active=(state and 2)!=0
        val material=(state ushr 8) and 255
        val actions=if(active)intArrayOf(0,1,2,3) else intArrayOf(0)
        val labels=actions.map{action->
            if(action==0){if(active)"Finish landscaping" else "Begin landscaping"}
            else IslandFeedback.landscapeMaterial(action)+(if(action==material)" (selected)" else "")
        }.toTypedArray()
        AlertDialog.Builder(this).setTitle("Landscape").setItems(labels){_,index->surface.queueEvent{renderer.chooseLandscape(actions[index])}}
            .setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showRecipes(codes:IntArray){
        val ids=intArrayOf(3,7,9,11,17,19)
        val labels=ids.indices.map{index->"${IslandFeedback.itemName(ids[index])} — ${IslandFeedback.recipe(codes[index])}"}.toTypedArray()
        AlertDialog.Builder(this).setTitle("Workbench").setItems(labels){_,index->surface.queueEvent{renderer.craft(ids[index])}}
            .setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showPockets(slots:IntArray){
        val occupied=slots.indices.filter{slots[it]!=0}
        val labels=occupied.map{index->val code=slots[index];"${IslandFeedback.itemName(code and 65535)} ×${code ushr 16}"}.toTypedArray()
        AlertDialog.Builder(this).setTitle("Pockets").setItems(labels){_,item->
            val index=occupied[item];val expected=slots[index]
            surface.queueEvent{renderer.selectPocket(index,expected)}
        }.setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun clearInput(){
        touchButtons=0;padButtons=0;padTilt=false;directions=0;stickX=0f;stickZ=0f;controllerNeedsNeutral=true
    }
    override fun onResume(){
        super.onResume();surface.onResume();active=true;clearInput()
        inputManager.registerInputDeviceListener(deviceListener,Handler(Looper.getMainLooper()))
        surface.queueEvent{renderer.resume()}
        Choreographer.getInstance().postFrameCallback(callback)
    }
    override fun onPause(){
        active=false;clearInput();Choreographer.getInstance().removeFrameCallback(callback)
        inputManager.unregisterInputDeviceListener(deviceListener)
        surface.queueEvent{renderer.suspend()};surface.onPause()
        super.onPause()
    }
    override fun onWindowFocusChanged(hasFocus:Boolean){
        super.onWindowFocusChanged(hasFocus)
        if(::renderer.isInitialized){
            if(!hasFocus){clearInput();surface.queueEvent{renderer.focusLost()}}
            else {clearInput();surface.queueEvent{renderer.resume()}}
        }
    }
    override fun onDestroy(){
        alive=false;active=false;backupIo.shutdownNow();Choreographer.getInstance().removeFrameCallback(callback)
        if(::renderer.isInitialized)surface.queueEvent{renderer.release()}
        super.onDestroy()
    }
}
