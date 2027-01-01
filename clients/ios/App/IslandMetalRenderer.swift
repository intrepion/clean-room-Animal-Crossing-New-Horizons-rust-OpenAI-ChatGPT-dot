import Foundation
@preconcurrency import MetalKit
@preconcurrency import GameController
import SwiftUI
import DriftwillowMobile

/// Main-actor owner of native render buffers and the independent Rust island.
@MainActor
final class IslandModel:ObservableObject {
    @Published var status="Driftwillow"
    @Published var pocketItems:[UInt32] = []
    @Published var showPockets=false
    @Published var paused=false
    private(set) var island=IslandSession(seed:42)
    private var damagedSave=false
    private var touchMask:UInt32=0
    private var padMask:UInt32=0
    private var padIdentity:ObjectIdentifier?
    private var padNeedsNeutral=true
    private var padX:Int32=0
    private var padZ:Int32=0
    private var x:Int32=0
    private var z:Int32=0
    private var running=false
    private var view:UInt32=0
    private var lastTime:UInt64=0
    private var previousMinute:DateComponents?
    private var lastCivilCheck:UInt64=0
    private var lastHint:UInt32?
    private var saveURL:URL? {
        let root=FileManager.default.urls(for:.applicationSupportDirectory,in:.userDomainMask).first
        return root?.appendingPathComponent("Driftwillow/island.hex")
    }
    weak var renderer:IslandMetalRenderer?
    init(){
        if let file=saveURL,FileManager.default.fileExists(atPath:file.path){
            guard let attributes=try? FileManager.default.attributesOfItem(atPath:file.path),
                  let size=attributes[.size] as? NSNumber,size.uint64Value<=8192,
                  let bytes=try? Data(contentsOf:file), island?.restore(bytes)==true else{
                damagedSave=true;status="Existing save unreadable; retained.";return
            }
        }
        _=island?.resetDriver()
        _=island?.controls(mask:0)
    }
    func save(){
        guard !damagedSave,let url=saveURL,let data=island?.snapshot() else{return}
        do {
            try FileManager.default.createDirectory(at:url.deletingLastPathComponent(),withIntermediateDirectories:true)
            try data.write(to:url,options:.atomic)
        } catch {status="Save failed; earlier island retained."}
    }
    func resetInput(){
        touchMask=0;padMask=0;x=0;z=0;padX=0;padZ=0;running=false;lastTime=0;lastCivilCheck=0;padNeedsNeutral=true;_=island?.resetDriver()
    }
    func acceptNeutral(){resetInput();_=island?.controls(mask:0)}
    func focusLost(){resetInput();if !showPockets{paused=true;status="Paused. Press Pause to resume."};save()}
    func motion(_ dx:Int32,_ dz:Int32){x=dx;z=dz}
    func press(_ bit:UInt32,_ pressed:Bool){
        touchMask=pressed ? touchMask|bit : touchMask & ~bit
        submitButtons()
    }
    func setProfile(_ profile:UInt32){if island?.setControlProfile(profile)==true{resetInput()}}
    private func submitButtons(){
        let mask=touchMask|padMask
        guard !showPockets,let feedback=island?.controls(mask:paused ? mask&128 : mask) else{return}
        if feedback.pause != 0 {paused.toggle();resetInput();status=paused ? "Paused" : "Island resumed"}
        if !paused {
            running=feedback.running != 0
            if feedback.pockets != 0 {
                var slots=Array(repeating:UInt32(0),count:30)
                if island?.fillPockets(&slots)==true{pocketItems=slots;showPockets=true;resetInput()}
            }
            if feedback.camera != 0 {view=(view+1)%3}
            if feedback.action_valid != 0 {status="Interacted with the island."}
            if feedback.pickup_valid != 0 {
                status=feedback.pickup==0 ? "Nothing within reach." : feedback.pickup==2 ? "Your pockets are full." : "Collected an item."
            }
            if feedback.catch_valid != 0 {
                status=feedback.catch_code==1 ? "Caught a cedarwing!" : feedback.catch_code==4 ? "Caught an amber lantern moth!" : "The net missed."
            }
        }
        renderer?.requestVisual()
    }
    func selectPocket(_ index:Int){
        guard pocketItems.indices.contains(index) else{return}
        let expected=pocketItems[index]
        if let result=island?.activatePocket(index:index,expected:expected),result==1{status="Pocket item used."}
        else {status="Pocket selection changed or is unavailable."}
        showPockets=false;acceptNeutral();renderer?.requestVisual()
    }
    /// Standard physical gamepad positions use the same Rust edge/neutral policy as desktop.
    private func pollController(){
        let controller=GCController.current
        let identity=controller.map(ObjectIdentifier.init)
        if identity != padIdentity {padIdentity=identity;resetInput()}
        guard let pad=controller?.extendedGamepad else {
            if padMask != 0 || padX != 0 || padZ != 0 {resetInput()}
            return
        }
        let mx=IslandSession.axis(pad.leftThumbstick.xAxis.value)
        let mz=IslandSession.axis(-pad.leftThumbstick.yAxis.value)
        var physical:UInt32=0
        if pad.buttonA.isPressed {physical|=1}
        if pad.buttonB.isPressed {physical|=2}
        if pad.buttonX.isPressed {physical|=4}
        if pad.buttonY.isPressed {physical|=8}
        if pad.dpad.left.isPressed {physical|=16}
        if pad.dpad.right.isPressed {physical|=32}
        if abs(pad.rightThumbstick.yAxis.value)>0.65 {physical|=64}
        if pad.buttonMenu.isPressed {physical|=128}
        if padNeedsNeutral {
            if physical==0 && mx==0 && mz==0 {padNeedsNeutral=false}
            return
        }
        padX=mx;padZ=mz
        if padMask != physical {padMask=physical;submitButtons()}
    }
    func advance(now:UInt64){
        guard let island else{return}
        pollController()
        if lastCivilCheck==0 || now<lastCivilCheck || now-lastCivilCheck>=1_000_000_000{
            let current=Calendar.current.dateComponents([.year,.month,.day,.hour,.minute],from:Date())
            if current != previousMinute{
                if island.observeLocalClock() != nil {previousMinute=current}
            }
            lastCivilCheck=now
        }
        let elapsed=lastTime==0 || now<lastTime ? 0 : now-lastTime
        lastTime=now
        if !paused && !showPockets{
            let usePad=x==0 && z==0
            _=island.drive(elapsedNanoseconds:elapsed,dx:usePad ? padX : x,dz:usePad ? padZ : z,running:running)
        }
        if island.contextHint != lastHint{
            lastHint=island.contextHint
            if lastHint==19 {status="A fish is biting! Interact now."}
        }
        renderer?.requestVisual()
    }
    func camera(width:UInt32,height:UInt32)->DwMobileCameraV1?{island?.camera(view:view,width:width,height:height)}
}

@MainActor
final class IslandMetalRenderer:NSObject, MTKViewDelegate {
    weak var view:MTKView?
    private unowned let model:IslandModel
    private let device:MTLDevice
    private let queue:MTLCommandQueue
    private let pipeline:MTLRenderPipelineState
    private let depth:MTLDepthStencilState
    private var terrain:MTLBuffer?
    private var actor:MTLBuffer?
    private var drawing:CADisplayLink?
    private var previousCamera:DwMobileCameraV1?
    private var pendingCamera:DwMobileCameraV1?
    private var needsUpload=true
    init?(view:MTKView,model:IslandModel){
        guard let device=view.device,let queue=device.makeCommandQueue(),
              let library=device.makeDefaultLibrary(),
              let vs=library.makeFunction(name:"islandVertex"),let fs=library.makeFunction(name:"islandFragment") else{return nil}
        let pipeline=MTLRenderPipelineDescriptor();pipeline.vertexFunction=vs;pipeline.fragmentFunction=fs
        pipeline.colorAttachments[0].pixelFormat=view.colorPixelFormat;pipeline.depthAttachmentPixelFormat=view.depthStencilPixelFormat
        guard let p=try? device.makeRenderPipelineState(descriptor:pipeline) else{return nil}
        let depth=MTLDepthStencilDescriptor();depth.depthCompareFunction = .less; depth.isDepthWriteEnabled=true
        guard let d=device.makeDepthStencilState(descriptor:depth) else{return nil}
        self.view=view;self.model=model;self.device=device;self.queue=queue;self.pipeline=p;self.depth=d
        super.init()
        view.delegate=self;view.isPaused=true;view.enableSetNeedsDisplay=true
        model.renderer=self
        let link=CADisplayLink(target:self,selector:#selector(tick));link.add(to:.main,forMode:.common);drawing=link
    }
    func stop(){drawing?.invalidate();drawing=nil;model.save()}
    @objc private func tick(){model.advance(now:DispatchTime.now().uptimeNanoseconds)}
    private func upload(_ info:DwMobileGeometryV1,_ kind:UInt32)->MTLBuffer?{
        let n=Int(kind==1 ? info.terrain_bytes : info.actor_bytes)
        guard n>0,info.stride==24 else{return nil}
        var bytes=Data(count:n)
        guard model.island?.fillGeometry(token:info.token,kind:kind,output:&bytes)==true else{return nil}
        return bytes.withUnsafeBytes { raw in
            guard let p=raw.baseAddress else{return nil}
            return device.makeBuffer(bytes:p,length:n,options:.storageModeShared)
        }
    }
    func requestVisual(){
        guard let view,let island=model.island else{return}
        let update=island.refreshGeometry()
        guard let update else{return}
        if needsUpload || (update.changed & 1) != 0{terrain=upload(update.geometry,1)}
        if needsUpload || (update.changed & 2) != 0{actor=upload(update.geometry,2)}
        guard terrain != nil,actor != nil else{needsUpload=true;return}
        let uploadOccurred=needsUpload || update.changed != 0
        needsUpload=false
        guard var camera=model.camera(width:UInt32(max(1,Int(view.drawableSize.width))),height:UInt32(max(1,Int(view.drawableSize.height)))) else{return}
        let changed:Bool
        if var previous=previousCamera {
            changed=withUnsafeBytes(of:&camera){current in
                withUnsafeBytes(of:&previous){!current.elementsEqual($0)}
            }
        }else{changed=true}
        pendingCamera=camera
        if changed||uploadOccurred{view.setNeedsDisplay()}
    }
    func mtkView(_ view:MTKView,drawableSizeWillChange size:CGSize){previousCamera=nil;requestVisual()}
    func draw(in view:MTKView){
        guard var camera=pendingCamera,let terra=terrain,let avatar=actor,
              let drawable=view.currentDrawable,let pass=view.currentRenderPassDescriptor,
              let command=queue.makeCommandBuffer() else{return}
        pass.colorAttachments[0].loadAction = .clear
        pass.colorAttachments[0].storeAction = .store
        pass.depthAttachment.loadAction = .clear
        pass.depthAttachment.storeAction = .dontCare
        pass.depthAttachment.clearDepth = 1.0
        pass.colorAttachments[0].clearColor=MTLClearColor(red:Double(camera.sky.0),green:Double(camera.sky.1),blue:Double(camera.sky.2),alpha:1)
        guard let draw=command.makeRenderCommandEncoder(descriptor:pass) else{return}
        draw.setRenderPipelineState(pipeline);draw.setDepthStencilState(depth)
        draw.setVertexBuffer(terra,offset:0,index:0)
        withUnsafeBytes(of:&camera.terrain){if let p=$0.baseAddress {draw.setVertexBytes(p,length:64,index:1)}}
        draw.drawPrimitives(type:.triangle,vertexStart:0,vertexCount:terra.length/24)
        draw.setVertexBuffer(avatar,offset:0,index:0)
        withUnsafeBytes(of:&camera.actor){if let p=$0.baseAddress {draw.setVertexBytes(p,length:64,index:1)}}
        draw.drawPrimitives(type:.triangle,vertexStart:0,vertexCount:avatar.length/24)
        draw.endEncoding();command.present(drawable);command.commit()
        previousCamera=camera
    }
}
