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
import android.widget.ArrayAdapter
import android.widget.Spinner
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
            {menu->runOnUiThread{if(alive)showToolRing(menu)}},
            {codes->runOnUiThread{if(alive)showRecipes(codes)}},
            {options,coins,stamps->runOnUiThread{if(alive)showImprovements(options,coins,stamps)}},
            {state->runOnUiThread{if(alive)showLandscape(state)}},
            {options,coins->runOnUiThread{if(alive)showTrade(options,coins)}},
            {menu->runOnUiThread{if(alive)showMarket(menu)}},
            {menu->runOnUiThread{if(alive)showCultivar(menu)}},
            {menu->runOnUiThread{if(alive)showRoof(menu)}},
            {menu->runOnUiThread{if(alive)showCare(menu)}},
            {menu->runOnUiThread{if(alive)showNature(menu)}},
            {menu->runOnUiThread{if(alive)showMail(menu)}},
            {menu->runOnUiThread{if(alive)showTrail(menu)}},
            {menu->runOnUiThread{if(alive)showCatchDay(menu)}},
            {menu->runOnUiThread{if(alive)showAppearance(menu)}},
            {menu->runOnUiThread{if(alive)showFlourishing(menu)}},
            {menu->runOnUiThread{if(alive)showFence(menu)}},
            {options,stamps->runOnUiThread{if(alive)showMilestones(options,stamps)}},
            {menu->runOnUiThread{if(alive)showNeighbor(menu)}},
            {menu->runOnUiThread{if(alive)showChest(menu)}},
            {options->runOnUiThread{if(alive)showStyle(options)}},
            {menu->runOnUiThread{if(alive)showRugArrangement(menu)}},
            {menu->runOnUiThread{if(alive)showTableArrangement(menu)}},
            {menu->runOnUiThread{if(alive)showSeatArrangement(menu)}},
            {runOnUiThread{if(alive)showBackupMenu()}},
            {atlas->runOnUiThread{if(alive)showAtlas(atlas)}},
            {guide->runOnUiThread{if(alive)showFieldGuide(guide)}},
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
        utilities.addView(Button(this).apply{text="Tool ring";isAllCaps=false;setOnClickListener{surface.queueEvent{renderer.requestToolRing()}}},LinearLayout.LayoutParams(0,-2,1f))
        root.addView(utilities)
        val menus=LinearLayout(this).apply{orientation=LinearLayout.HORIZONTAL}
        for((title,request) in listOf<Pair<String,()->Unit>>("Craft" to {renderer.requestRecipes()},"Home" to {renderer.requestImprovements()},"Paths" to {renderer.requestLandscape()},"Trade" to {renderer.requestTrade()},"Market" to {renderer.requestMarket()},"Seeds" to {renderer.requestCultivar()},"Roof" to {renderer.requestRoof()},"Care" to {renderer.requestCare()},"Fence" to {renderer.requestFence()},"Mail" to {renderer.requestMail()},"Trail" to {renderer.requestTrail()},"Catch Day" to {renderer.requestCatchDay()},"Looks" to {renderer.requestAppearance()},"Island" to {renderer.requestFlourishing()},"Nature" to {renderer.requestNature()},"Journal" to {renderer.requestMilestones()},"Map" to {renderer.requestAtlas()})){
            menus.addView(Button(this).apply{text=title;isAllCaps=false;minWidth=0;minimumWidth=0;setPadding(4,0,4,0);textSize=12f;setOnClickListener{surface.queueEvent{request()}}},LinearLayout.LayoutParams(-2,-2,1f))
        }
        root.addView(android.widget.HorizontalScrollView(this).apply{isFillViewport=true;isHorizontalScrollBarEnabled=false;addView(menus)})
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
        KeyEvent.KEYCODE_DPAD_LEFT->16; KeyEvent.KEYCODE_DPAD_RIGHT->32; KeyEvent.KEYCODE_DPAD_DOWN->256
        KeyEvent.KEYCODE_BUTTON_R1->64; KeyEvent.KEYCODE_BUTTON_START->128
        else->0
    }
    override fun dispatchKeyEvent(event:KeyEvent):Boolean{
        if(event.isFromSource(InputDevice.SOURCE_GAMEPAD)){
            val bit=keyBit(event.keyCode)
            if(bit!=0){
                val openRing=bit==256&&active&&!controllerNeedsNeutral&&event.action==KeyEvent.ACTION_DOWN&&event.repeatCount==0&&padButtons and bit==0
                if(event.action==KeyEvent.ACTION_DOWN){
                    if(event.repeatCount>0&&(padButtons and bit)==0)controllerNeedsNeutral=true
                    padButtons=padButtons or bit
                }
                if(event.action==KeyEvent.ACTION_UP)padButtons=padButtons and bit.inv()
                maybeRearm();pushButtons();if(openRing)surface.queueEvent{renderer.requestToolRing()};return true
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
    private fun showAtlas(atlas:AtlasSnapshot){
        val content=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(16,8,16,8)}
        val caption=TextView(this).apply{textSize=14f}
        val map=AtlasView(this,atlas){index->caption.text=AtlasPresentation.describe(index,atlas.tiles[index])}
        caption.text=AtlasPresentation.describe(atlas.playerTile,atlas.tiles[atlas.playerTile])
        val size=(270*resources.displayMetrics.density).toInt()
        content.addView(map,LinearLayout.LayoutParams(-1,size))
        content.addView(caption,LinearLayout.LayoutParams(-1,-2))
        val summary=TextView(this).apply{
            text=(if(atlas.indoors)"At home • " else "You are in "+AtlasPresentation.sector(atlas.playerTile)+" • ")+atlas.paths+" path tiles • "+atlas.plantedTrees+" planted trees"
        }
        content.addView(summary,LinearLayout.LayoutParams(-1,-2))
        val places=AtlasPresentation.landmarks(atlas)
        for(place in places){
            content.addView(Button(this).apply{
                text=place.name+" • "+(place.index?.let{AtlasPresentation.sector(it)} ?: place.detail);isAllCaps=false
                setOnClickListener{val index=place.index;if(index!=null)map.select(index) else caption.text=place.detail}
            })
        }
        val scroll=android.widget.ScrollView(this).apply{addView(content)}
        AlertDialog.Builder(this).setTitle("Island atlas • North ↑").setView(scroll)
            .setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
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
    private fun showSeatArrangement(menu:SeatPoseMenu){
        var candidate=menu.expected
        var turned=candidate>=66
        var dialog:AlertDialog?=null
        val content=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(16,8,16,8)}
        val detail=TextView(this).apply{textSize=16f}
        content.addView(detail)
        val cells=mutableListOf<Pair<Int,Button>>()
        fun update(){
            val n=(candidate-2).coerceAtLeast(0);val px=n%8;val pz=(n/8)%8
            detail.text=menu.label(candidate)+(if(candidate==1&&menu.ready(candidate)){if(turned)" · vertical" else " · horizontal"}else if(!menu.ready(candidate))" · blocked" else "")
            for((i,button) in cells){
                val x=i%8;val z=i/8;val code=2+i+(if(turned)64 else 0)
                val selected=candidate>1&&((x==px&&z==pz)||(x==px+(if(turned)0 else 1)&&z==pz+(if(turned)1 else 0)))
                button.isEnabled=menu.ready(code);button.isSelected=selected
                button.text=if(selected)"S" else if(z==menu.depth-1)"D" else if(button.isEnabled)"·" else "×"
                button.contentDescription=menu.label(code)+(if(button.isEnabled)"" else " blocked")+(if(selected)" selected" else "")
            }
            dialog?.getButton(AlertDialog.BUTTON_POSITIVE)?.isEnabled=menu.ready(candidate)
        }
        for(z in 0 until menu.depth){
            val row=LinearLayout(this).apply{orientation=LinearLayout.HORIZONTAL}
            for(x in 0 until menu.width){
                val i=x+8*z
                val button=Button(this).apply{
                    minWidth=0;minimumWidth=0;setPadding(0,0,0,0)
                    setOnClickListener{candidate=2+i+(if(turned)64 else 0);update()}
                }
                cells.add(i to button);row.addView(button,LinearLayout.LayoutParams(0,-2,1f))
            }
            content.addView(row)
        }
        content.addView(Button(this).apply{text="Rotate seat";isAllCaps=false;setOnClickListener{
            turned=!turned;if(candidate>=2)candidate=2+(candidate-2)%64+(if(turned)64 else 0);update()
        }})
        content.addView(Button(this).apply{text="Stow window seat";isAllCaps=false;setOnClickListener{candidate=1;update()}})
        dialog=AlertDialog.Builder(this).setTitle("Arrange window seat").setView(android.widget.ScrollView(this).apply{addView(content)})
            .setPositiveButton("Apply"){_,_->surface.queueEvent{renderer.commitSeatArrangement(menu,candidate)}}
            .setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
        update()
    }
    private fun showTableArrangement(menu:TablePoseMenu){
        var candidate=menu.expected
        var dialog:AlertDialog?=null
        val content=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(16,8,16,8)}
        val detail=TextView(this).apply{textSize=16f}
        content.addView(detail)
        val cells=mutableListOf<Pair<Int,Button>>()
        fun update(){
            detail.text=menu.label(candidate)+(if(!menu.ready(candidate)&&candidate!=1)" · blocked" else "")
            for((code,button) in cells){button.text=if(code==candidate)"T" else if((code-2)/8==menu.depth-1)"D" else if(menu.ready(code))"·" else "×";button.isSelected=code==candidate}
            dialog?.getButton(AlertDialog.BUTTON_POSITIVE)?.isEnabled=menu.ready(candidate)
        }
        for(z in 0 until menu.depth){
            val row=LinearLayout(this).apply{orientation=LinearLayout.HORIZONTAL}
            for(x in 0 until menu.width){
                val code=2+x+8*z
                val button=Button(this).apply{
                    minWidth=0;minimumWidth=0;setPadding(0,0,0,0);isEnabled=menu.ready(code)
                    contentDescription=menu.label(code)+(if(isEnabled)"" else " blocked")
                    setOnClickListener{candidate=code;update()}
                }
                cells.add(code to button);row.addView(button,LinearLayout.LayoutParams(0,-2,1f))
            }
            content.addView(row)
        }
        content.addView(Button(this).apply{text="Stow side table";isAllCaps=false;setOnClickListener{candidate=1;update()}})
        update()
        dialog=AlertDialog.Builder(this).setTitle("Arrange cedar side table").setView(android.widget.ScrollView(this).apply{addView(content)})
            .setPositiveButton("Apply"){_,_->surface.queueEvent{renderer.commitTableArrangement(menu,candidate)}}
            .setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
        update()
    }
    private fun showRugArrangement(menu:RugPoseMenu){
        var candidate=menu.expected
        val content=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(16,8,16,8)}
        val grid=TextView(this).apply{textSize=18f;typeface=android.graphics.Typeface.MONOSPACE}
        val detail=TextView(this).apply{textSize=16f}
        fun update(){grid.text=menu.grid(candidate);grid.contentDescription=menu.detail(candidate)+"; D marks the clear door row";detail.text=menu.detail(candidate)}
        content.addView(grid);content.addView(detail)
        for(row in listOf(
            listOf("West" to {-1 to 0},"East" to {1 to 0}),
            listOf("North" to {0 to -1},"South" to {0 to 1})
        )){
            val controls=LinearLayout(this).apply{orientation=LinearLayout.HORIZONTAL}
            for((label,delta) in row)controls.addView(Button(this).apply{
                text=label;isAllCaps=false;setOnClickListener{val (dx,dz)=delta();candidate=menu.moved(candidate,dx,dz);update()}
            },LinearLayout.LayoutParams(0,-2,1f))
            content.addView(controls)
        }
        for(label in listOf("Rotate rug","Center rug","Stow rug"))content.addView(Button(this).apply{
            text=label;isAllCaps=false;setOnClickListener{
                candidate=when(label){"Rotate rug"->menu.moved(candidate,0,0,true);"Center rug"->0;else->1}
                update()
            }
        })
        update()
        AlertDialog.Builder(this).setTitle("Arrange woven rug").setView(android.widget.ScrollView(this).apply{addView(content)})
            .setPositiveButton("Apply"){_,_->surface.queueEvent{renderer.commitRugArrangement(menu,candidate)}}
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
        AlertDialog.Builder(this).setTitle("Home chest • "+menu.total+"/"+menu.capacity).setItems(labels){_,index->
            val row=menu.rows[index]
            val depositMax=row.depositMax
            val withdrawMax=row.withdrawMax
            val choices=listOfNotNull(if(depositMax>0)true else null,if(withdrawMax>0)false else null)
            if(choices.isEmpty()){
                status.text=if(menu.total==menu.capacity&&row.held>0)"The chest is full." else if(row.stored>0)"Your pockets are full." else "Nothing to transfer."
                surface.queueEvent{renderer.closeModal()}
            }else{
                AlertDialog.Builder(this).setTitle(IslandFeedback.itemName(row.kind))
                    .setItems(choices.map{if(it)"Deposit (up to $depositMax)" else "Withdraw (up to $withdrawMax)"}.toTypedArray()){_,selection->
                        val deposit=choices[selection]
                        val max=if(deposit)depositMax else withdrawMax
                        val amount=android.widget.NumberPicker(this).apply{minValue=1;maxValue=max;value=1;wrapSelectorWheel=false}
                        AlertDialog.Builder(this).setTitle(if(deposit)"Deposit quantity" else "Withdraw quantity")
                            .setMessage(IslandFeedback.itemName(row.kind)).setView(LinearLayout(this@IslandActivity).apply{
                                orientation=LinearLayout.VERTICAL
                                addView(amount)
                                addView(android.widget.Button(this@IslandActivity).apply{
                                    text="Select maximum ($max)"
                                    setOnClickListener{amount.value=max}
                                })
                            })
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
            addView(TextView(this@IslandActivity).apply{text=menu.line;textSize=18f})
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
    private fun showFence(menu:FenceMenu){
        var desired=menu.expected
        val labels=FenceMenu.names.mapIndexed{i,name->name+" · "+menu.detail(i)}.toTypedArray()
        val dialog=AlertDialog.Builder(this)
            .setTitle("Cedar fence • ${menu.stock}/8 in stock")
            .setSingleChoiceItems(labels,desired){d,design->
                desired=design;(d as AlertDialog).getButton(AlertDialog.BUTTON_POSITIVE).isEnabled=menu.canApply(desired)
            }.setPositiveButton("Apply"){_,_->surface.queueEvent{renderer.commitFence(menu,desired)}}
            .setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.create()
        dialog.show();dialog.getButton(AlertDialog.BUTTON_POSITIVE).isEnabled=menu.canApply(desired)
    }
    private fun showFlourishing(menu:FlourishingMenu){
        val text=menu.detail()+"\n\n"+menu.measures.joinToString("\n\n"){it.title+" · "+it.score+" / 20\n"+it.suggestion}+"\n\nThis review does not spend coins or change the island."
        AlertDialog.Builder(this).setTitle("Island flourishing").setMessage(text)
            .setPositiveButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showAppearance(menu:AppearanceMenu){
        val form=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(24,12,24,12)}
        form.addView(TextView(this).apply{text=if(menu.available)"Change your appearance for free. Preview choices before applying." else "Visit your cottage to change appearance."})
        val selectors=ArrayList<Spinner>(4)
        for((group,title) in listOf("Skin tone","Hair color","Eye color","Hairstyle").withIndex()){
            form.addView(TextView(this).apply{text=title})
            val spinner=Spinner(this).apply{
                adapter=ArrayAdapter(this@IslandActivity,android.R.layout.simple_spinner_dropdown_item,menu.groups[group].map{it.name})
                setSelection(menu.selected(group));isEnabled=menu.available;contentDescription=title
            }
            selectors.add(spinner);form.addView(spinner)
        }
        val dialog=AlertDialog.Builder(this).setTitle("Explorer appearance").setView(form)
            .setPositiveButton("Apply"){_,_->
                val desired=menu.desired(selectors.map{it.selectedItemPosition})
                surface.queueEvent{if(desired!=null)renderer.commitAppearance(menu,desired)else renderer.closeModal()}
            }.setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.create()
        dialog.show();dialog.getButton(AlertDialog.BUTTON_POSITIVE).isEnabled=menu.available
    }
    private fun showCatchDay(menu:CatchDayMenu){
        val dialog=AlertDialog.Builder(this).setTitle("Northlight Catch Day").setMessage(menu.detail())
            .setPositiveButton("Claim 120 coins"){_,_->surface.queueEvent{renderer.commitCatchDay(menu)}}
            .setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.create()
        dialog.show();dialog.getButton(AlertDialog.BUTTON_POSITIVE).isEnabled=menu.canClaim()
    }
    private fun showTrail(menu:TrailMenu){
        val dialog=AlertDialog.Builder(this).setTitle("Tideglass Trail").setMessage(menu.detail())
            .setPositiveButton("Stamp this shore"){_,_->surface.queueEvent{renderer.commitTrail(menu)}}
            .setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.create()
        dialog.show();dialog.getButton(AlertDialog.BUTTON_POSITIVE).isEnabled=menu.canStamp()
    }
    private fun showMail(menu:MailMenu){
        val content=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(24,12,24,12)}
        content.addView(TextView(this).apply{text="${menu.unread} unread · ${menu.cards.size} / 7 postcards";textSize=16f})
        var dialog:AlertDialog?=null
        if(menu.cards.isEmpty())content.addView(TextView(this).apply{text="No postcards yet. Check again on a new island day."})
        for(card in menu.cards){
            content.addView(TextView(this).apply{text=card.sender+" · "+card.date+(if(card.read)" · Read" else " · New");setPadding(0,16,0,4);textSize=17f})
            content.addView(TextView(this).apply{text=card.text;textSize=15f})
            content.addView(Button(this).apply{text=if(card.read)"Read" else "Mark as read";isAllCaps=false;isEnabled=!card.read
                contentDescription="Read postcard from "+card.sender+", "+card.date
                setOnClickListener{dialog?.dismiss();surface.queueEvent{renderer.commitMail(card.day,card.kind)}}
            })
        }
        dialog=AlertDialog.Builder(this).setTitle("Island mail").setView(android.widget.ScrollView(this).apply{addView(content)})
            .setPositiveButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showNature(menu:NatureMenu){
        AlertDialog.Builder(this).setTitle("Nature journal").setMessage(menu.detail())
            .setPositiveButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showCare(menu:CareMenu){
        val dialog=AlertDialog.Builder(this).setTitle("Daily island care").setMessage(menu.detail())
            .setPositiveButton("Claim 40 coins"){_,_->surface.queueEvent{renderer.commitCare(menu)}}
            .setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.create()
        dialog.show();dialog.getButton(AlertDialog.BUTTON_POSITIVE).isEnabled=menu.ready()
    }
    private fun showRoof(menu:RoofMenu){
        var desired=menu.expected
        val dialog=AlertDialog.Builder(this).setTitle("Cottage roof · no additional cost")
            .setSingleChoiceItems(RoofMenu.names.toTypedArray(),desired){d,design->
                desired=design;(d as AlertDialog).getButton(AlertDialog.BUTTON_POSITIVE).isEnabled=menu.canApply(desired)
            }.setPositiveButton("Apply"){_,_->surface.queueEvent{renderer.commitRoof(menu,desired)}}
            .setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.create()
        dialog.show();dialog.getButton(AlertDialog.BUTTON_POSITIVE).isEnabled=false
    }
    private fun showCultivar(menu:CultivarMenu){
        val content=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(24,12,24,8)}
        content.addView(TextView(this).apply{text="Water coral and cream dawnbells within two grid steps of an empty bed. Water the hybrid sprout to discover its seed strain."})
        val labels=CultivarMenu.names.mapIndexed{i,name->(if(menu.ready(i))"Plant " else "Discover ")+name+" dawnbell"}.toTypedArray()
        AlertDialog.Builder(this).setTitle("Dawnbell seeds").setView(content).setItems(labels){_,design->
            if(menu.ready(design)){surface.queueEvent{renderer.commitCultivar(menu,design)}}else{status.text="Discover this hybrid first.";surface.queueEvent{renderer.closeModal()}}
        }.setNegativeButton("Cancel"){_,_->surface.queueEvent{renderer.closeModal()}}.setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showMarket(menu:MarketMenu){
        val content=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(24,12,24,12)}
        val description=TextView(this).apply{text="Sunday 5 AM–noon buy; Mon–Sat 8 AM–10 PM sell. New price at noon. Baskets spoil next Sunday.\n"+menu.detail()+"\n"+menu.held+" held · "+menu.spoiled+" spoiled · "+menu.balance+" coins."}
        content.addView(description)
        val count=android.widget.NumberPicker(this).apply{minValue=1;maxValue=menu.limit.coerceAtLeast(1);value=1;wrapSelectorWheel=false;isEnabled=menu.open&&menu.limit>0}
        val total=TextView(this).apply{text=if(menu.open&&menu.limit>0)menu.total(1) else "No trade available."}
        count.setOnValueChangedListener{_,_,value->total.text=menu.total(value)}
        content.addView(count);content.addView(total)
        val dialog=AlertDialog.Builder(this).setTitle("Saltroot market").setView(content)
            .setPositiveButton(if(menu.side==1)"Confirm purchase" else "Confirm sale"){_,_->surface.queueEvent{renderer.commitMarket(menu,count.value)}}
            .setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).isEnabled=menu.open&&menu.limit>0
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
    private fun showFieldGuide(guide:FieldGuideSnapshot){
        val content=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(20,10,20,10)}
        content.addView(TextView(this).apply{
            text=guide.discovered.toString()+"/5 discovered • "+guide.exhibited+"/5 exhibited";textSize=18f
        })
        for(entry in guide.entries){
            content.addView(TextView(this).apply{
                text=entry.name+" • "+entry.progress;textSize=18f;setPadding(0,16,0,4)
            })
            content.addView(TextView(this).apply{
                text=entry.habitat+"\nLifetime: "+entry.lifetime+" • Pockets: "+entry.held+" • Chest: "+entry.stored
                textSize=14f
            })
        }
        val scroll=android.widget.ScrollView(this).apply{addView(content)}
        AlertDialog.Builder(this).setTitle("Island field guide").setView(scroll)
            .setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.show()
    }
    private fun showMilestones(options:List<MilestoneOption>,stamps:Int){
        val labels=options.map{option->IslandFeedback.milestoneName(option.id)+" — "+option.progress+"/"+option.goal+" — "+option.status}.toTypedArray()
        AlertDialog.Builder(this).setTitle("Island journal • $stamps stamps").setItems(labels){_,index->
            val option=options[index]
            if(option.ready)surface.queueEvent{renderer.claimMilestone(option.id)}
            else {status.text=option.status;surface.queueEvent{renderer.closeModal()}}
        }.setNeutralButton("Field guide"){_,_->surface.queueEvent{renderer.requestNatureFromJournal()}}.setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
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
    private fun showToolRing(menu:ToolRingMenu){
        val content=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(24,8,24,8)}
        lateinit var dialog:AlertDialog
        for(option in menu.options){
            content.addView(Button(this).apply{
                text=option.name+(if(option.active)" · Equipped" else if(!option.owned)" · Locked" else "")
                isAllCaps=false;isEnabled=option.owned
                setOnClickListener{dialog.dismiss();surface.queueEvent{renderer.selectToolRing(menu.expected,option.id)}}
            },LinearLayout.LayoutParams(-1,-2))
        }
        dialog=AlertDialog.Builder(this).setTitle("Tool ring").setView(content)
            .setNegativeButton("Close"){_,_->surface.queueEvent{renderer.closeModal()}}
            .setOnCancelListener{surface.queueEvent{renderer.closeModal()}}.create()
        dialog.show()
    }
    private fun showPockets(review:IntArray){
        val menu=SnackPocketMenu.from(review)
        if(menu==null){surface.queueEvent{renderer.closeModal()};return}
        val labels=menu.choices.map{it.label}.toTypedArray()
        AlertDialog.Builder(this).setTitle(menu.title).setItems(labels){_,item->
            val choice=menu.choices[item]
            surface.queueEvent{
                if(choice.eat)renderer.eatPocket(choice.index,choice.expected,menu.charges)
                else renderer.selectPocket(choice.index,choice.expected)
            }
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


private class AtlasView(context:android.content.Context,private val atlas:AtlasSnapshot,private val onSelect:(Int)->Unit):View(context){
    private val tileSize=8
    private val side=32*tileSize
    private val base=android.graphics.Bitmap.createBitmap(side,side,android.graphics.Bitmap.Config.ARGB_8888)
    private val paint=android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG)
    private val bounds=android.graphics.RectF()
    private var selected=atlas.playerTile
    init{
        val canvas=android.graphics.Canvas(base)
        paint.isAntiAlias=false
        atlas.tiles.forEachIndexed{index,word->
            paint.color=AtlasPresentation.color(word)
            val x=(index%32*tileSize).toFloat();val z=(index/32*tileSize).toFloat()
            canvas.drawRect(x,z,x+tileSize,z+tileSize,paint)
        }
        paint.color=0x44315547;paint.strokeWidth=1f
        for(i in 8..24 step 8){val p=(i*tileSize).toFloat();canvas.drawLine(p,0f,p,side.toFloat(),paint);canvas.drawLine(0f,p,side.toFloat(),p,paint)}
        paint.isAntiAlias=true
        isFocusable=true;isClickable=true
        contentDescription="North-up island map. "+AtlasPresentation.describe(selected,atlas.tiles[selected])
    }
    fun select(index:Int){
        selected=index.coerceIn(0,1023)
        val description=AtlasPresentation.describe(selected,atlas.tiles[selected])
        contentDescription="North-up island map. "+description;onSelect(selected);announceForAccessibility(description);invalidate()
    }
    override fun onDraw(canvas:android.graphics.Canvas){
        super.onDraw(canvas)
        val extent=minOf(width,height).toFloat()
        val left=(width-extent)/2;val top=(height-extent)/2
        bounds.set(left,top,left+extent,top+extent)
        paint.style=android.graphics.Paint.Style.FILL;paint.color=0xffffffff.toInt()
        canvas.drawBitmap(base,null,bounds,paint)
        val step=extent/32
        paint.color=0xffb86542.toInt()
        canvas.drawCircle(left+atlas.x/1000f*step,top+atlas.z/1000f*step,maxOf(4f,step*0.48f),paint)
        paint.style=android.graphics.Paint.Style.STROKE;paint.strokeWidth=2f;paint.color=0xfffff5d9.toInt()
        canvas.drawRect(left+(selected%32)*step,top+(selected/32)*step,left+(selected%32+1)*step,top+(selected/32+1)*step,paint)
        paint.style=android.graphics.Paint.Style.FILL
    }
    override fun onTouchEvent(event:MotionEvent):Boolean{
        if(event.actionMasked==MotionEvent.ACTION_UP&&bounds.contains(event.x,event.y)){
            val x=((event.x-bounds.left)/bounds.width()*32).toInt().coerceIn(0,31)
            val z=((event.y-bounds.top)/bounds.height()*32).toInt().coerceIn(0,31)
            select(z*32+x);performClick();return true
        }
        return event.actionMasked==MotionEvent.ACTION_DOWN
    }
    override fun performClick():Boolean{super.performClick();return true}
    override fun onKeyDown(keyCode:Int,event:KeyEvent):Boolean{
        val x=selected%32;val z=selected/32
        val next=when(keyCode){KeyEvent.KEYCODE_DPAD_LEFT->z*32+maxOf(0,x-1);KeyEvent.KEYCODE_DPAD_RIGHT->z*32+minOf(31,x+1);KeyEvent.KEYCODE_DPAD_UP->maxOf(0,z-1)*32+x;KeyEvent.KEYCODE_DPAD_DOWN->minOf(31,z+1)*32+x;else->return super.onKeyDown(keyCode,event)}
        select(next);return true
    }
}
